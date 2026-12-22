package de.waterme

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import android.util.Base64
import android.util.Log
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.security.MessageDigest
import java.util.UUID

/** Result of merging the folder bundle into the local store. */
data class FolderSyncResult(
    val plantsAdded: Int,
    val plantsUpdated: Int,
    val eventsAdded: Int,
    val conflicts: List<String>,
    val photosUploaded: Int = 0,
    val photosDownloaded: Int = 0,
    val photoErrors: List<String> = emptyList(),
)

/**
 * Two-way sync through a user-picked Storage Access Framework folder.
 *
 * Works with Google Drive, OneDrive, Nextcloud, local storage and any other
 * DocumentsProvider without OAuth client IDs or app registration. Every
 * installation writes its own snapshot file `water-me-sync-<id>.json`:
 *
 * 1. read every snapshot in the folder (including the legacy shared
 *    `water-me-sync.json`) and merge them into the local store
 *    (`backup_import`: append-only events, last-write-wins plants, conflicts
 *    reported instead of silently overwriting local edits);
 * 2. export the merged store and write it to this device's own snapshot file.
 *
 * Because no device ever overwrites another device's snapshot, a stale read or
 * concurrent sync on one phone cannot drop watering events from the other.
 * The legacy shared file is still read and mirrored on a best-effort basis so
 * devices on older builds keep converging during the upgrade.
 *
 * Photos are device-local paths in the plant JSON. When the optional photo
 * sync is enabled, they are stored next to the JSON as content-addressed
 * `water-me-photo-<hash>.jpg` files (the bundle carries the relative name),
 * and resolved back into `filesDir/photos/` on import. Already transferred
 * photos are never uploaded twice.
 *
 * Two devices converge on their next sync because each sync pulls all
 * snapshots before it pushes its own. The chosen tree URI and its persistable
 * read/write grant are stored in [MainActivity.PREFS], so background sync
 * works without any UI.
 */
class FolderSync(private val context: Context) {

    private val prefs = context.getSharedPreferences(MainActivity.PREFS, Context.MODE_PRIVATE)
    private val resolver = context.contentResolver
    private var sessionOnlyGrant = false
    private var searchErrorLogged = false

    private class Exported(val json: String, val uploaded: Int)

    /** Local profile + diary photo paths of one plant, keyed by photo id. */
    private data class LocalPhotoRefs(
        val profile: String,
        val diary: Map<String, String>,
    )

    /** Relative photo references from the existing shared sync file. */
    private data class RemotePhotoRefs(
        val profile: Map<String, String>,
        val diary: Map<String, String>,
    )

    fun treeUri(): Uri? = prefs.getString(MainActivity.KEY_SYNC_FOLDER_URI, null)
        ?.takeIf { it.isNotBlank() }
        ?.let(Uri::parse)

    /**
     * A stored URI is only usable while the persistable read permission is
     * still granted. Android Auto Backup restores SharedPreferences on a
     * fresh install without restoring persisted SAF permissions, so the old
     * URI would otherwise look "connected" but fail on every sync. A
     * session-only grant (provider that cannot persist) is tracked in memory
     * for the current process only.
     */
    fun isConfigured(): Boolean {
        val uri = treeUri() ?: return false
        if (sessionOnlyGrant) return true
        val permissions = runCatching { resolver.persistedUriPermissions }
            .getOrElse { return false }
        return permissions.any { it.uri == uri && it.isReadPermission }
    }

    /** Whether plant photos are copied into the sync folder (default on). */
    fun photosEnabled(): Boolean =
        prefs.getBoolean(MainActivity.KEY_SYNC_PHOTOS, true)

    fun setPhotosEnabled(enabled: Boolean) {
        prefs.edit().putBoolean(MainActivity.KEY_SYNC_PHOTOS, enabled).apply()
    }

    /** Persist the read/write grant and remember the chosen folder. */
    fun connect(uri: Uri) {
        val readWrite = Intent.FLAG_GRANT_READ_URI_PERMISSION or
            Intent.FLAG_GRANT_WRITE_URI_PERMISSION
        var persisted = false
        try {
            resolver.takePersistableUriPermission(uri, readWrite)
            persisted = true
        } catch (_: SecurityException) {
            // Some providers only grant read access persistently; the URI is
            // still kept so the user can pick a writable folder on error.
            try {
                resolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
                persisted = true
            } catch (_: SecurityException) {
                // Grant is session-only; keep it for this process.
            }
        }
        sessionOnlyGrant = !persisted
        prefs.edit().putString(MainActivity.KEY_SYNC_FOLDER_URI, uri.toString()).apply()
    }

    fun disconnect() {
        sessionOnlyGrant = false
        treeUri()?.let { uri ->
            val readWrite = Intent.FLAG_GRANT_READ_URI_PERMISSION or
                Intent.FLAG_GRANT_WRITE_URI_PERMISSION
            try {
                resolver.releasePersistableUriPermission(uri, readWrite)
            } catch (_: SecurityException) {
                // The grant may already be gone (e.g. provider removed).
            }
        }
        prefs.edit().remove(MainActivity.KEY_SYNC_FOLDER_URI).apply()
    }

    /** Human-readable name of the connected folder (fallback: URI tail). */
    fun folderName(): String? {
        val uri = treeUri() ?: return null
        val docId = try {
            DocumentsContract.getTreeDocumentId(uri)
        } catch (_: Exception) {
            return uri.toString()
        }
        val docUri = DocumentsContract.buildDocumentUriUsingTree(uri, docId)
        return try {
            resolver.query(
                docUri,
                arrayOf(DocumentsContract.Document.COLUMN_DISPLAY_NAME),
                null,
                null,
                null,
            )?.use { cursor ->
                if (cursor.moveToFirst()) cursor.getString(0) else null
            } ?: docId
        } catch (_: Exception) {
            docId.substringAfterLast('/').substringAfterLast(':').ifBlank { docId }
        }
    }

    /** Pull all snapshot files in the sync folder, merge them and write our own snapshot. */
    suspend fun sync(repo: WaterMeRepository): FolderSyncResult = withContext(Dispatchers.IO) {
        // UI auto-sync, manual sync and the background SyncWorker can overlap;
        // serialize them process-wide so an older read cannot overwrite a
        // fresher merged export.
        processMutex.withLock { syncLocked(repo) }
    }

    private suspend fun syncLocked(repo: WaterMeRepository): FolderSyncResult {
        val tree = treeUri() ?: error("No sync folder connected")
        searchErrorLogged = false
        val children = listChildren(tree)

        val photoErrors = ArrayList<String>()
        val unresolved = LinkedHashSet<String>()
        var photosDownloaded = 0
        var uploaded = 0
        var addedTotal = 0
        var updatedTotal = 0
        var eventsTotal = 0
        val conflictLines = LinkedHashMap<String, String>()

        // Every device writes its own snapshot file (`water-me-sync-<id>.json`)
        // and every sync merges all of them. The old shared
        // `water-me-sync.json` is still read and mirrored for older builds.
        // Because no device ever overwrites another device's file, a stale
        // read or concurrent sync can no longer drop another device's
        // watering events. Each file is a complete snapshot, so as soon as one
        // device has seen an event, every other device's next sync gets it.
        val ownName = ownFileName()
        // Providers with stale folder listings (observed with Samsung's Drive
        // integration) may hide our own snapshot from the child query.
        if (!children.containsKey(ownName)) {
            searchDocument(tree, ownName)?.let { children[ownName] = it }
        }
        // Legacy shared file first, per-device snapshots after it, so newer
        // per-device photo references win when the legacy file is stale.
        val incomingNames = children.keys
            .filter { isSyncFile(it) && it != ownName }
            .sortedWith(compareBy<String> { it != FILE_NAME }.thenBy { it })
        val incoming = LinkedHashMap<String, String>()
        for (name in incomingNames) {
            runCatching { readText(children.getValue(name)) }
                .onSuccess { text -> incoming[name] = text }
                .onFailure { error ->
                    EventLog.append(
                        context,
                        "sync",
                        "could not read $name skipped: " +
                            (error.message ?: error.javaClass.simpleName),
                    )
                }
        }
        val roots = LinkedHashMap<String, JSONObject>()
        for ((name, text) in incoming) {
            if (text.isBlank()) continue
            val parsed = runCatching { JSONObject(text) }
            val root = parsed.getOrNull()
            if (root == null) {
                // One unreadable snapshot must not block merging the others;
                // its owner rewrites a fresh complete file on the next sync.
                val error = parsed.exceptionOrNull()
                EventLog.append(
                    context,
                    "sync",
                    "invalid json in $name skipped: " +
                        (error?.message ?: error?.javaClass?.simpleName ?: "unknown"),
                )
                continue
            }
            roots[name] = root
        }
        val ownRoot = children[ownName]?.let { uri ->
            runCatching { readText(uri) }.getOrNull()
                ?.takeIf { it.isNotBlank() }
                ?.let { text -> runCatching { JSONObject(text) }.getOrNull() }
        }
        val remoteRefs = parseRemotePhotoRefs(roots.values + listOfNotNull(ownRoot))
        val incomingInline = parseInlinePhotos(roots.values)
        // Pending requests only come from current per-device files; the legacy
        // shared file may still carry a stale request from an older build.
        val incomingInlineRequest = roots
            .filterKeys { it != FILE_NAME }
            .values
            .any { it.optBoolean("photo_inline_request", false) }
        val incomingStats = eventStats(roots.values)
        val incomingBytes = incoming.values.sumOf { it.length }
        val folderNames = children.keys.sorted().take(20).joinToString(",")
        val localPhotos = photoDir().listFiles()
            ?.count { it.isFile && it.name.endsWith(PHOTO_SUFFIX) } ?: 0
        val localStats = runCatching { repo.stats() }.getOrNull()
        EventLog.append(
            context,
            "sync",
            "start files=${roots.size} read=${incoming.size} jsonBytes=$incomingBytes " +
                "folderFiles=${children.size} " +
                "folderPhotos=${children.keys.count { remotePhotoName(it) != null }} " +
                "localPhotos=$localPhotos photoSync=${photosEnabled()} " +
                "localEvents=${localStats?.optInt("events") ?: "?"} " +
                "localPlants=${localStats?.optInt("plants") ?: "?"} " +
                "inlinePhotos=${incomingInline.size} inlineRequest=$incomingInlineRequest " +
                "incomingEvents=${incomingStats.first} " +
                "newestIncomingEvent=${incomingStats.second} " +
                "own=$ownName authority=${tree.authority} names=[$folderNames]",
        )

        if (roots.isNotEmpty()) {
            val localPhotoPaths = runCatching {
                val array = repo.plants(includeArchived = true)
                (0 until array.length()).mapNotNull { index ->
                    val plant = array.optJSONObject(index) ?: return@mapNotNull null
                    val diary = HashMap<String, String>()
                    val photos = plant.optJSONArray("diary_photos")
                    if (photos != null) {
                        for (photoIndex in 0 until photos.length()) {
                            val photo = photos.optJSONObject(photoIndex) ?: continue
                            val path = photo.optNullableString("path")
                            if (path.isNotBlank()) {
                                diary[photo.optString("id")] = path
                            }
                        }
                    }
                    plant.optString("id") to LocalPhotoRefs(
                        profile = plant.optNullableString("photo_path"),
                        diary = diary,
                    )
                }.toMap()
            }.getOrDefault(emptyMap())
            for ((name, root) in roots) {
                val prepared = translateIncoming(
                    root,
                    tree,
                    children,
                    localPhotoPaths,
                    incomingInline,
                    unresolved,
                    photoErrors,
                )
                photosDownloaded += prepared.second
                val report = repo.backupImport(prepared.first)
                val added = report.optInt("plants_added")
                val updated = report.optInt("plants_updated")
                val events = report.optInt("events_added")
                addedTotal += added
                updatedTotal += updated
                eventsTotal += events
                val fileConflicts = report.optJSONArray("conflicts")?.let { array ->
                    (0 until array.length()).map { index ->
                        val item = array.getJSONObject(index)
                        "${item.optString("entity")} ${item.optString("id")}: " +
                            item.optString("detail")
                    }
                } ?: emptyList()
                fileConflicts.forEach { conflictLines.putIfAbsent(it, it) }
                EventLog.append(
                    context,
                    "sync",
                    "import file=$name added=$added updated=$updated " +
                        "events=$events conflicts=${fileConflicts.size}",
                )
            }
        }
        EventLog.append(
            context,
            "sync",
            "import added=$addedTotal updated=$updatedTotal events=$eventsTotal " +
                "conflicts=${conflictLines.size}",
        )
        runCatching { repo.refreshSchedules() }.onFailure { error ->
            EventLog.append(
                context,
                "sync",
                "refresh schedules failed: ${error.message ?: error.javaClass.simpleName}",
            )
        }

        val exportJson = repo.backupExport()
        val exported = exportPhotos(
            exportJson,
            tree,
            children,
            remoteRefs,
            allowUpload = photosEnabled(),
            inlineRequested = incomingInlineRequest,
            unresolved = unresolved,
            errors = photoErrors,
        )
        uploaded = exported.uploaded
        if (unresolved.isNotEmpty() && !incomingInlineRequest) {
            EventLog.append(
                context,
                "photo",
                "requested inline photo transfer for ${unresolved.size} missing photos",
            )
        }
        val exportStats = eventStats(listOf(JSONObject(exported.json)))
        try {
            val ownUri = ownFileUri(tree, children, ownName)
            writeText(ownUri, exported.json)
            val readbackStats = runCatching {
                eventStats(listOf(JSONObject(readText(ownUri))))
            }.getOrNull()
            EventLog.append(
                context,
                "sync",
                "export file=$ownName events=${exportStats.first} " +
                    "newestEvent=${exportStats.second} bytes=${exported.json.length} " +
                    "readbackEvents=${readbackStats?.first ?: "?"}",
            )
            // Keep the legacy shared file up to date for phones still on an
            // older build. Never overwrite it if an older phone changed it
            // concurrently: our own snapshot already holds everything we know,
            // and the next sync will read its newer events first.
            children[FILE_NAME]?.let { legacyUri ->
                val current = runCatching { readText(legacyUri) }.getOrNull()
                val expected = incoming[FILE_NAME] ?: ""
                if (current != null && current == expected) {
                    runCatching { writeText(legacyUri, exported.json) }.onFailure { error ->
                        EventLog.append(
                            context,
                            "sync",
                            "legacy mirror failed: " +
                                (error.message ?: error.javaClass.simpleName),
                        )
                    }
                } else if (current != null) {
                    EventLog.append(
                        context,
                        "sync",
                        "legacy mirror skipped: legacy file changed during sync",
                    )
                }
            }
            val conflicts = conflictLines.values.toList()
            val errors = photoErrors.distinct()
            EventLog.append(
                context,
                "sync",
                "done added=$addedTotal updated=$updatedTotal events=$eventsTotal " +
                    "incomingFiles=${incoming.size} incomingEvents=${incomingStats.first} " +
                    "exportEvents=${exportStats.first} " +
                    "readbackEvents=${readbackStats?.first ?: "?"} " +
                    "newestIncoming=${incomingStats.second} " +
                    "newestExport=${exportStats.second} " +
                    "photosUp=$uploaded photosDown=$photosDownloaded " +
                    "conflicts=${conflicts.size} photoErrors=${errors.size}",
            )
            errors.forEach { EventLog.append(context, "photo", it) }
            if (
                addedTotal + updatedTotal + eventsTotal > 0 || uploaded > 0 ||
                photosDownloaded > 0 || conflicts.isNotEmpty() || errors.isNotEmpty()
            ) {
                EventLog.append(
                    context,
                    "sync",
                    "ok added=$addedTotal updated=$updatedTotal events=$eventsTotal " +
                        "photosUp=$uploaded photosDown=$photosDownloaded " +
                        "conflicts=${conflicts.size} photoErrors=${errors.size} " +
                        "photoSync=${photosEnabled()}",
                )
            }
            return FolderSyncResult(
                plantsAdded = addedTotal,
                plantsUpdated = updatedTotal,
                eventsAdded = eventsTotal,
                conflicts = conflicts,
                photosUploaded = uploaded,
                photosDownloaded = photosDownloaded,
                photoErrors = errors,
            )
        } finally {
            photoErrors.forEach { Log.w(TAG, "photo sync: $it") }
        }
    }

    // --- Photos -----------------------------------------------------------

    private fun photoDir(): File = File(context.filesDir, "photos").apply { mkdirs() }

    /** Read a nullable JSON string as "" instead of Android's "null" text. */
    private fun JSONObject.optNullableString(key: String): String =
        if (!has(key) || isNull(key)) "" else optString(key, "")

    /** Relative content-addressed photo names never contain a path separator. */
    private fun remotePhotoName(path: String): String? =
        path.takeIf {
            it.startsWith(PHOTO_PREFIX) && it.endsWith(PHOTO_SUFFIX) && !it.contains('/')
        }

    private fun photoName(bytes: ByteArray): String {
        val digest = MessageDigest.getInstance("SHA-256").digest(bytes)
        val hex = buildString(PHOTO_HASH_BYTES * 2) {
            for (index in 0 until PHOTO_HASH_BYTES) {
                val value = digest[index].toInt() and 0xff
                append(HEX_DIGITS[value ushr 4])
                append(HEX_DIGITS[value and 0x0f])
            }
        }
        return "$PHOTO_PREFIX$hex$PHOTO_SUFFIX"
    }

    /**
     * Resolve the bundle's relative photo names into local files (downloading
     * missing ones when photo sync is on). Device-local paths from another
     * phone are cleared so the UI does not try to decode a nonexistent file.
     *
     * The content-addressed export name is not the device-local file name:
     * keep an existing local photo path when its content matches, and repair a
     * dead local path by copying the synced content there. Otherwise every
     * sync would report a same-timestamp conflict for every plant with a
     * photo.
     */
    private fun translateIncoming(
        root: JSONObject,
        tree: Uri,
        children: MutableMap<String, Uri>,
        localPhotoPaths: Map<String, LocalPhotoRefs>,
        inlinePhotos: Map<String, String>,
        unresolved: MutableSet<String>,
        errors: MutableList<String>,
    ): Pair<String, Int> {
        val plants = root.optJSONArray("plants") ?: return root.toString() to 0
        val download = photosEnabled()
        var downloaded = 0

        fun resolve(raw: String, localPath: String): String? {
            if (raw.isBlank()) return null
            val remoteName = remotePhotoName(raw)
            if (remoteName == null) {
                if (File(raw).isFile) return raw
                errors.add("remote photo path unavailable: $raw")
                return null
            }
            // A relative content-addressed name is not a device-local path;
            // never try to copy into it or treat it as an absolute file.
            val localFile = localPath
                .takeIf { it.isNotBlank() && remotePhotoName(it) == null }
                ?.let(::File)
            if (
                localFile != null && localFile.isFile &&
                photoNameOf(localFile) == remoteName
            ) {
                return localPath
            }
            // Need the content-addressed local copy (download once).
            val cached = File(photoDir(), remoteName)
            if (cached.isFile && cached.length() == 0L) cached.delete()
            if (!cached.isFile && download) {
                var doc = children[remoteName]
                if (doc == null) {
                    // Some SAF providers return a stale or filtered folder
                    // listing (observed with Samsung's Drive integration):
                    // the file is visible in the Drive app but absent from
                    // the tree query. Search the provider directly by name;
                    // the downloaded content is hash-checked below, so a
                    // wrong result cannot corrupt the photo.
                    doc = searchDocument(tree, remoteName)
                    if (doc != null) {
                        children[remoteName] = doc
                        EventLog.append(
                            context,
                            "photo",
                            "provider search found $remoteName (authority=${tree.authority})",
                        )
                    }
                }
                if (doc == null) {
                    // Last transport fallback: the shared JSON can carry
                    // base64 photos when the provider hides the photo files
                    // from the folder listing. The hash check keeps a wrong
                    // or corrupt inline entry from being used.
                    val inline = inlinePhotos[remoteName]
                    if (inline != null) {
                        val bytes = runCatching { Base64.decode(inline, Base64.DEFAULT) }
                            .getOrNull()
                        if (bytes != null && photoName(bytes) == remoteName) {
                            cached.parentFile?.mkdirs()
                            if (runCatching { cached.writeBytes(bytes) }.isSuccess) {
                                downloaded++
                                EventLog.append(
                                    context,
                                    "photo",
                                    "inline photo restored: $remoteName",
                                )
                            }
                        } else {
                            errors.add("inline photo corrupt: $remoteName")
                        }
                    }
                }
                if (doc == null && !cached.isFile) {
                    errors.add(
                        "photo missing in sync folder: $remoteName " +
                            "(authority=${tree.authority})"
                    )
                }
                if (doc != null && !cached.isFile) {
                    if (copyToLocal(doc, cached)) {
                        if (photoNameOf(cached) != remoteName) {
                            cached.delete()
                            errors.add("photo download corrupt: $remoteName")
                        } else {
                            downloaded++
                        }
                    } else {
                        errors.add("photo download failed: $remoteName")
                    }
                }
            }
            if (!cached.isFile) {
                // A local file with different content still beats a dangling
                // relative reference: the export can upload it again under a
                // fresh hash instead of storing a non-file path in the plant.
                if (localFile != null && localFile.isFile) return localPath
                // Ask devices that do have the photo to embed it in the next
                // shared JSON update (the provider hid the photo files here).
                if (download) unresolved.add(remoteName)
                // Keep the relative reference intact when photo download is
                // disabled or the file is not in the folder yet. Erasing it
                // would wipe the photo path from the shared bundle.
                return raw
            }
            if (localFile != null && !localFile.isFile && copyFile(cached, localFile)) {
                // Repair a dead device-local photo path.
                return localPath
            }
            return cached.absolutePath
        }

        for (index in 0 until plants.length()) {
            val plant = plants.optJSONObject(index) ?: continue
            val refs = localPhotoPaths[plant.optString("id")]
            val raw = plant.optNullableString("photo_path")
            if (raw.isNotBlank()) {
                val resolved = resolve(raw, refs?.profile.orEmpty())
                if (resolved == null) {
                    plant.put("photo_path", JSONObject.NULL)
                } else {
                    plant.put("photo_path", resolved)
                }
            }
            val photos = plant.optJSONArray("diary_photos")
            if (photos != null) {
                for (photoIndex in 0 until photos.length()) {
                    val photo = photos.optJSONObject(photoIndex) ?: continue
                    val pathRaw = photo.optNullableString("path")
                    if (pathRaw.isBlank()) {
                        photo.put("path", JSONObject.NULL)
                        continue
                    }
                    val localPath = refs?.diary?.get(photo.optString("id")).orEmpty()
                    val resolved = resolve(pathRaw, localPath)
                    if (resolved == null) {
                        photo.put("path", JSONObject.NULL)
                    } else {
                        photo.put("path", resolved)
                    }
                }
            }
        }
        return root.toString() to downloaded
    }

    private fun photoNameOf(file: File): String? =
        runCatching { photoName(file.readBytes()) }.getOrNull()

    private fun copyFile(source: File, dest: File): Boolean = runCatching {
        dest.parentFile?.mkdirs()
        source.inputStream().use { input ->
            FileOutputStream(dest).use { out -> input.copyTo(out) }
        }
    }.isSuccess

    /** Base64 photos embedded in snapshot JSON as a transport fallback. */
    private fun parseInlinePhotos(roots: Collection<JSONObject>): Map<String, String> {
        val result = HashMap<String, String>()
        for (root in roots) {
            val inline = root.optJSONObject("inline_photos") ?: continue
            for (name in inline.keys()) {
                if (remotePhotoName(name) == null) continue
                val value = inline.optString(name, "")
                if (value.isNotEmpty()) result[name] = value
            }
        }
        return result
    }

    /**
     * Number of unique events across all sync/backup bundles and a short label
     * of the newest one (`<id8>@<occurred_at>`), for diagnosing watering sync.
     */
    private fun eventStats(roots: Collection<JSONObject>): Pair<Int, String> {
        val ids = HashSet<String>()
        var newestKey = ""
        var newest = "-"
        for (root in roots) {
            val events = root.optJSONArray("events") ?: continue
            for (index in 0 until events.length()) {
                val event = events.optJSONObject(index) ?: continue
                val id = event.optString("id")
                if (id.isNotEmpty()) ids.add(id)
                val occurred = event.optString("occurred_at")
                if (occurred > newestKey) {
                    newestKey = occurred
                    newest = "${id.take(8)}@$occurred"
                }
            }
        }
        return ids.size to newest
    }

    private fun parseRemotePhotoRefs(roots: Collection<JSONObject>): RemotePhotoRefs {
        val profile = HashMap<String, String>()
        val diary = HashMap<String, String>()
        for (root in roots) {
            val plants = root.optJSONArray("plants") ?: continue
            for (index in 0 until plants.length()) {
                val plant = plants.optJSONObject(index) ?: continue
                val plantId = plant.optString("id")
                val rawProfile = plant.optNullableString("photo_path")
                remotePhotoName(rawProfile)?.let { profile[plantId] = it }
                val photos = plant.optJSONArray("diary_photos") ?: continue
                for (photoIndex in 0 until photos.length()) {
                    val photo = photos.optJSONObject(photoIndex) ?: continue
                    val raw = photo.optNullableString("path")
                    remotePhotoName(raw)?.let {
                        diary["$plantId/${photo.optString("id")}"] = it
                    }
                }
            }
        }
        return RemotePhotoRefs(profile, diary)
    }

    /**
     * Replace local photo paths with content-addressed names in the exported
     * bundle and copy any photo not yet present in the sync folder. When
     * photo upload is disabled or a local file is missing, keep an existing
     * relative reference from the shared file instead of erasing it.
     */
    private fun exportPhotos(
        json: String,
        tree: Uri,
        children: MutableMap<String, Uri>,
        fallback: RemotePhotoRefs,
        allowUpload: Boolean,
        inlineRequested: Boolean,
        unresolved: Set<String>,
        errors: MutableList<String>,
    ): Exported {
        val root = runCatching { JSONObject(json) }.getOrNull() ?: return Exported(json, 0)
        val plants = root.optJSONArray("plants") ?: return Exported(json, 0)
        var uploaded = 0
        val referenced = LinkedHashSet<String>()
        val embedded = LinkedHashMap<String, String>()

        /**
         * A provider that hides the photo files from its folder listing (or a
         * second device that asked for them) gets the bytes embedded as base64
         * in the shared JSON, which every device can read reliably.
         */
        fun embed(name: String, bytes: ByteArray) {
            if (!inlineRequested) return
            if (!embedded.containsKey(name)) {
                embedded[name] = Base64.encodeToString(bytes, Base64.NO_WRAP)
            }
        }

        /** Create the content-addressed file in the folder; null on failure. */
        fun upload(name: String, bytes: ByteArray): String? {
            if (children.containsKey(name)) return name
            val doc = createPhotoFile(tree, name, errors) ?: return null
            val written = runCatching { writeBytes(doc, bytes) }
            if (written.isFailure) {
                errors.add(
                    "could not write photo ${name}: ${written.exceptionOrNull()?.message ?: "unknown"}"
                )
                runCatching { DocumentsContract.deleteDocument(resolver, doc) }
                return null
            }
            children[name] = doc
            uploaded++
            return name
        }

        fun exportPhoto(raw: String, previous: String?): String? {
            // Empty means the user removed the photo; never resurrect a
            // previous remote reference in that case.
            if (raw.isBlank()) return null
            // Already a relative content-addressed name (e.g. photo sync was
            // off on this device during import, or the file is not local):
            // keep the reference. If the cached copy is still in files/photos
            // but the sync folder lost the file, upload it again instead of
            // leaving a dangling reference forever.
            remotePhotoName(raw)?.let { name ->
                val cached = File(photoDir(), name)
                if (inlineRequested && cached.isFile && cached.length() > 0L) {
                    val cachedBytes = runCatching { cached.readBytes() }.getOrNull()
                    if (cachedBytes != null && photoName(cachedBytes) == name) {
                        embed(name, cachedBytes)
                    }
                }
                if (!allowUpload || children.containsKey(name)) return name
                if (!cached.isFile || cached.length() == 0L) return name
                val bytes = runCatching { cached.readBytes() }.getOrNull() ?: return name
                if (photoName(bytes) != name) return name
                return upload(name, bytes) ?: name
            }
            if (!allowUpload) return previous
            val file = File(raw)
            if (!file.isFile) {
                errors.add("local photo file missing: $raw")
                return previous
            }
            val bytes = runCatching { file.readBytes() }.getOrNull()
            if (bytes == null) {
                errors.add("could not read local photo: ${file.name}")
                return previous
            }
            val name = photoName(bytes)
            embed(name, bytes)
            // The shared JSON already points at this exact content: no need
            // to create the file again in a folder whose listing may hide it.
            if (name == previous) return name
            return upload(name, bytes) ?: previous
        }

        fun record(name: String?): String? {
            if (name != null) referenced.add(name)
            return name
        }

        for (index in 0 until plants.length()) {
            val plant = plants.optJSONObject(index) ?: continue
            val plantId = plant.optString("id")
            val raw = plant.optNullableString("photo_path")
            val name = record(exportPhoto(raw, fallback.profile[plantId]))
            if (name == null) {
                plant.put("photo_path", JSONObject.NULL)
            } else {
                plant.put("photo_path", name)
            }
            val photos = plant.optJSONArray("diary_photos")
            if (photos != null) {
                for (photoIndex in 0 until photos.length()) {
                    val photo = photos.optJSONObject(photoIndex) ?: continue
                    val photoId = photo.optString("id")
                    val photoRaw = photo.optNullableString("path")
                    val name = record(exportPhoto(photoRaw, fallback.diary["$plantId/$photoId"]))
                    if (name == null) {
                        photo.put("path", JSONObject.NULL)
                    } else {
                        photo.put("path", name)
                    }
                }
            }
        }
        if (inlineRequested) {
            val allEmbedded = referenced.all { embedded.containsKey(it) }
            if (embedded.isNotEmpty()) {
                root.put("inline_photos", JSONObject(embedded as Map<*, *>))
            }
            root.put("photo_inline_request", !allEmbedded || unresolved.isNotEmpty())
        } else if (unresolved.isNotEmpty()) {
            root.put("photo_inline_request", true)
        }
        return Exported(root.toString(), uploaded)
    }

    private fun copyToLocal(doc: Uri, dest: File): Boolean {
        val dir = dest.parentFile ?: return false
        if (!dir.exists() && !dir.mkdirs()) return false
        val temp = File(dir, "${dest.name}.part")
        return try {
            val input = resolver.openInputStream(doc)
            if (input == null) {
                false
            } else {
                input.use { source ->
                    FileOutputStream(temp).use { output -> source.copyTo(output) }
                }
                if (temp.renameTo(dest)) {
                    true
                } else {
                    temp.copyTo(dest, overwrite = true)
                    temp.delete()
                    true
                }
            }
        } catch (_: Exception) {
            temp.delete()
            false
        }
    }

    // --- SAF helpers ------------------------------------------------------

    private fun listChildren(tree: Uri): MutableMap<String, Uri> {
        val treeDocId = DocumentsContract.getTreeDocumentId(tree)
        val childrenUri = DocumentsContract.buildChildDocumentsUriUsingTree(tree, treeDocId)
        val projection = arrayOf(
            DocumentsContract.Document.COLUMN_DOCUMENT_ID,
            DocumentsContract.Document.COLUMN_DISPLAY_NAME,
            DocumentsContract.Document.COLUMN_MIME_TYPE,
        )
        val children = LinkedHashMap<String, Uri>()
        resolver.query(childrenUri, projection, null, null, null)?.use { cursor ->
            while (cursor.moveToNext()) {
                val name = cursor.getString(1) ?: continue
                val mime = cursor.getString(2)
                if (mime == DocumentsContract.Document.MIME_TYPE_DIR) continue
                children[name] = DocumentsContract.buildDocumentUriUsingTree(
                    tree,
                    cursor.getString(0),
                )
            }
        }
        return children
    }

    /**
     * Ask the provider itself for a document with this display name. Some
     * SAF providers (Samsung's Drive integration was observed) return a
     * stale or filtered tree listing while the file is present in Drive.
     * The caller verifies the downloaded bytes against the content hash, so
     * a wrong/foreign search hit cannot be used.
     */
    private fun searchDocument(tree: Uri, name: String): Uri? {
        val authority = tree.authority ?: return null
        val rootId = runCatching { DocumentsContract.getTreeDocumentId(tree) }.getOrNull()
            ?: return null
        return runCatching {
            val searchUri = DocumentsContract.buildSearchDocumentsUri(authority, rootId, name)
            resolver.query(
                searchUri,
                arrayOf(
                    DocumentsContract.Document.COLUMN_DOCUMENT_ID,
                    DocumentsContract.Document.COLUMN_DISPLAY_NAME,
                ),
                null,
                null,
                null,
            )?.use { cursor ->
                while (cursor.moveToNext()) {
                    if (cursor.getString(1) == name) {
                        return@use DocumentsContract.buildDocumentUriUsingTree(
                            tree,
                            cursor.getString(0),
                        )
                    }
                }
                null
            }
        }.getOrElse { error ->
            if (!searchErrorLogged) {
                searchErrorLogged = true
                EventLog.append(
                    context,
                    "photo",
                    "provider search failed (authority=$authority): " +
                        (error.message ?: error.javaClass.simpleName),
                )
            }
            null
        }
    }

    private fun createFile(tree: Uri, mime: String, name: String): Uri {
        val treeDocId = DocumentsContract.getTreeDocumentId(tree)
        val parentUri = DocumentsContract.buildDocumentUriUsingTree(tree, treeDocId)
        return DocumentsContract.createDocument(resolver, parentUri, mime, name)
            ?: error("Could not create $name")
    }

    /**
     * Some SAF providers reject a creation with the specific image MIME type;
     * fall back to a generic binary MIME (the `.jpg` extension still carries
     * the image type in Drive) before giving up.
     */
    private fun createPhotoFile(
        tree: Uri,
        name: String,
        errors: MutableList<String>,
    ): Uri? {
        val first = runCatching { createFile(tree, PHOTO_MIME, name) }
        first.getOrNull()?.let { return it }
        first.exceptionOrNull()?.let {
            errors.add("create($PHOTO_MIME) failed: ${it.message ?: it.javaClass.simpleName}")
        }
        val second = runCatching { createFile(tree, PHOTO_FALLBACK_MIME, name) }
        second.getOrNull()?.let { return it }
        second.exceptionOrNull()?.let {
            errors.add("create($PHOTO_FALLBACK_MIME) failed: ${it.message ?: it.javaClass.simpleName}")
        }
        return null
    }

    /**
     * Stable per-installation id used for this device's own snapshot file.
     * Stored in `noBackupFilesDir` (not in Android Auto Backup) so a fresh
     * install never reuses the old device's file name while the old phone is
     * still syncing.
     */
    private fun ownFileName(): String {
        val file = File(context.noBackupFilesDir, "sync-device-id")
        var id = runCatching { file.readText().trim() }.getOrNull().orEmpty()
        if (id.isEmpty()) {
            id = UUID.randomUUID().toString()
            runCatching {
                file.parentFile?.mkdirs()
                file.writeText(id)
            }
        }
        val compact = id.filter { it.isLetterOrDigit() }.take(16)
            .ifEmpty { UUID.randomUUID().toString().filter { it.isLetterOrDigit() }.take(16) }
        return "$SYNC_FILE_PREFIX$compact$FILE_SUFFIX"
    }

    /** Legacy shared snapshot or one of the per-device snapshot files. */
    private fun isSyncFile(name: String): Boolean =
        name == FILE_NAME ||
            (
                name.startsWith(SYNC_FILE_PREFIX) &&
                    name.endsWith(FILE_SUFFIX) &&
                    name.length > SYNC_FILE_PREFIX.length + FILE_SUFFIX.length
                )

    private fun ownFileUri(tree: Uri, children: MutableMap<String, Uri>, name: String): Uri {
        children[name]?.let { return it }
        // A stale provider folder listing may hide our own snapshot; search
        // the provider before creating a second file with the same name.
        searchDocument(tree, name)?.let { found ->
            children[name] = found
            return found
        }
        val created = runCatching { createFile(tree, "application/json", name) }.getOrNull()
        if (created != null) {
            children[name] = created
            return created
        }
        // Providers may race on creation or report a conflict; re-query first.
        return listChildren(tree)[name] ?: error("Could not create $name")
    }

    private fun readText(uri: Uri): String =
        resolver.openInputStream(uri)?.bufferedReader(Charsets.UTF_8)?.use { reader ->
            reader.readText()
        } ?: error("Could not read ${uri.lastPathSegment ?: FILE_NAME}")

    private fun writeText(uri: Uri, text: String) {
        writeBytes(uri, text.toByteArray(Charsets.UTF_8))
    }

    private fun writeBytes(uri: Uri, bytes: ByteArray) {
        // Prefer truncate mode; not every provider supports every mode.
        val stream = runCatching { resolver.openOutputStream(uri, "wt") }.getOrNull()
            ?: runCatching { resolver.openOutputStream(uri, "rwt") }.getOrNull()
            ?: runCatching { resolver.openOutputStream(uri, "w") }.getOrNull()
            ?: error("Could not write ${uri.lastPathSegment ?: FILE_NAME}")
        stream.use { out ->
            out.write(bytes)
            out.flush()
        }
    }

    companion object {
        /** Serializes syncs across UI, SyncWorker and other components. */
        private val processMutex = Mutex()
        private const val TAG = "WaterMe"
        const val FILE_NAME = "water-me-sync.json"
        private const val SYNC_FILE_PREFIX = "water-me-sync-"
        private const val FILE_SUFFIX = ".json"
        private const val PHOTO_PREFIX = "water-me-photo-"
        private const val PHOTO_SUFFIX = ".jpg"
        private const val PHOTO_MIME = "image/jpeg"
        private const val PHOTO_FALLBACK_MIME = "application/octet-stream"
        private const val PHOTO_HASH_BYTES = 8
        private const val HEX_DIGITS = "0123456789abcdef"
    }
}
