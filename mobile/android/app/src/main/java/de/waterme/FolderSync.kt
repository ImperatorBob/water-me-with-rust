package de.waterme

import android.content.Context
import android.content.Intent
import android.database.ContentObserver
import android.database.Cursor
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.provider.DocumentsContract
import android.util.Base64
import android.util.Log
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import org.json.JSONArray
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
 * DocumentsProvider without OAuth client IDs or app registration.
 *
 * 1. read every snapshot in the folder and merge it into the local store
 *    (`backup_import`: append-only events, last-write-wins plants, conflicts
 *    reported instead of silently overwriting local edits);
 * 2. export the merged store to this device's own file
 *    `water-me-sync-<id>.json` and, if it adds anything, to the shared file
 *    `water-me-sync.json`.
 *
 * [SnapshotExchange] explains why both files are needed.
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
    ) {
        operator fun plus(other: RemotePhotoRefs) =
            RemotePhotoRefs(profile + other.profile, diary + other.diary)
    }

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
        val ownName = ownFileName()
        val listed = listDocuments(tree)
        val children = LinkedHashMap<String, Uri>()
        listed.forEach { children[it.name] = documentUri(tree, it.id) }

        val exchange = SnapshotExchange(SafFolder(tree), ownName, loadKnownDocs(tree), ::log)
        val snapshots = exchange.read(listed)
        val roots = snapshots.mapNotNull { snapshot -> parseSnapshot(snapshot)?.let { snapshot to it } }
        val ownRoot = exchange.own?.let(::parseSnapshot)

        val photoErrors = ArrayList<String>()
        val unresolved = LinkedHashSet<String>()
        val remoteRoots = roots.mapTo(ArrayList()) { it.second }
        // Read before merging: translateIncoming replaces the relative photo
        // names in these objects with local paths.
        var remoteRefs = parseRemotePhotoRefs(remoteRoots + listOfNotNull(ownRoot))
        val conflictLines = LinkedHashSet<String>()
        var photosDownloaded = 0
        var uploaded = 0
        var addedTotal = 0
        var updatedTotal = 0
        var eventsTotal = 0
        var exportStats: Pair<Int, String> = 0 to "-"

        val incomingStats = eventStats(remoteRoots)
        val localPhotos = photoDir().listFiles()
            ?.count { it.isFile && it.name.endsWith(PHOTO_SUFFIX) } ?: 0
        val localStats = runCatching { repo.stats() }.getOrNull()
        log(
            "start files=${roots.size} read=${snapshots.size} " +
                "jsonBytes=${snapshots.sumOf { it.text.length }} folderFiles=${listed.size} " +
                "folderPhotos=${children.keys.count { remotePhotoName(it) != null }} " +
                "localPhotos=$localPhotos photoSync=${photosEnabled()} " +
                "localEvents=${localStats?.optInt("events") ?: "?"} " +
                "localPlants=${localStats?.optInt("plants") ?: "?"} " +
                "inlinePhotos=${parseInlinePhotos(remoteRoots).size} " +
                "wantedPhotos=${wantedPhotos(remoteRoots).size} " +
                "incomingEvents=${incomingStats.first} " +
                "newestIncomingEvent=${incomingStats.second} " +
                "own=$ownName authority=${tree.authority} " +
                "names=[${listed.map { it.name }.sorted().take(20).joinToString(",")}]",
        )

        /** Merge one snapshot; false if this app version cannot read it. */
        suspend fun merge(name: String, root: JSONObject): Boolean {
            val prepared = translateIncoming(
                root,
                tree,
                children,
                localPhotoRefs(repo),
                parseInlinePhotos(remoteRoots),
                unresolved,
                photoErrors,
            )
            photosDownloaded += prepared.second
            val report = try {
                repo.backupImport(prepared.first)
            } catch (error: CancellationException) {
                throw error
            } catch (error: Exception) {
                log("could not import $name skipped: ${error.message ?: error.javaClass.simpleName}")
                return false
            }
            val added = report.optInt("plants_added")
            val updated = report.optInt("plants_updated")
            val events = report.optInt("events_added")
            addedTotal += added
            updatedTotal += updated
            eventsTotal += events
            val conflicts = report.optJSONArray("conflicts")?.let { array ->
                (0 until array.length()).map { index ->
                    val item = array.getJSONObject(index)
                    "${item.optString("entity")} ${item.optString("id")}: " +
                        item.optString("detail")
                }
            }.orEmpty()
            conflictLines.addAll(conflicts)
            log(
                "import file=$name added=$added updated=$updated " +
                    "events=$events conflicts=${conflicts.size}",
            )
            return true
        }

        suspend fun export(): String {
            runCatching { repo.refreshSchedules() }.onFailure { error ->
                log("refresh schedules failed: ${error.message ?: error.javaClass.simpleName}")
            }
            val exported = exportPhotos(
                repo.backupExport(),
                tree,
                children,
                remoteRefs,
                allowUpload = photosEnabled(),
                wanted = wantedPhotos(remoteRoots),
                unresolved = unresolved,
                errors = photoErrors,
            )
            uploaded += exported.uploaded
            exportStats = eventStats(listOf(JSONObject(exported.json)))
            return exported.json
        }

        val rejected = HashSet<String>()
        for ((snapshot, root) in roots) {
            if (!merge(snapshot.doc.name, root)) rejected.add(snapshot.doc.id)
        }
        log(
            "import added=$addedTotal updated=$updatedTotal events=$eventsTotal " +
                "conflicts=${conflictLines.size}",
        )
        try {
            exchange.publish(export(), rejected) { changed ->
                val root = parseSnapshot(changed)
                if (root != null) {
                    remoteRoots.add(root)
                    remoteRefs += parseRemotePhotoRefs(listOf(root))
                }
                if (root == null || merge(changed.doc.name, root)) export() else null
            }
        } finally {
            saveKnownDocs(tree, exchange.known)
            photoErrors.forEach { Log.w(TAG, "photo sync: $it") }
        }

        val conflicts = conflictLines.toList()
        val errors = photoErrors.distinct()
        errors.forEach { EventLog.append(context, "photo", it) }
        log(
            "done added=$addedTotal updated=$updatedTotal events=$eventsTotal " +
                "incomingFiles=${snapshots.size} incomingEvents=${incomingStats.first} " +
                "exportEvents=${exportStats.first} " +
                "newestIncoming=${incomingStats.second} newestExport=${exportStats.second} " +
                "photosUp=$uploaded photosDown=$photosDownloaded " +
                "conflicts=${conflicts.size} photoErrors=${errors.size}",
        )
        return FolderSyncResult(
            plantsAdded = addedTotal,
            plantsUpdated = updatedTotal,
            eventsAdded = eventsTotal,
            conflicts = conflicts,
            photosUploaded = uploaded,
            photosDownloaded = photosDownloaded,
            photoErrors = errors,
        )
    }

    private fun log(message: String) = EventLog.append(context, "sync", message)

    /** One unreadable snapshot must not block merging the others. */
    private fun parseSnapshot(snapshot: Snapshot): JSONObject? {
        if (snapshot.text.isBlank()) return null
        return runCatching { JSONObject(snapshot.text) }
            .onFailure { log("invalid json in ${snapshot.doc.name} skipped: ${it.message}") }
            .getOrNull()
    }

    private suspend fun localPhotoRefs(repo: WaterMeRepository): Map<String, LocalPhotoRefs> =
        runCatching {
            val array = repo.plants(includeArchived = true)
            (0 until array.length()).mapNotNull { index ->
                val plant = array.optJSONObject(index) ?: return@mapNotNull null
                val diary = HashMap<String, String>()
                val photos = plant.optJSONArray("diary_photos")
                if (photos != null) {
                    for (photoIndex in 0 until photos.length()) {
                        val photo = photos.optJSONObject(photoIndex) ?: continue
                        val path = photo.optNullableString("path")
                        if (path.isNotBlank()) diary[photo.optString("id")] = path
                    }
                }
                plant.optString("id") to LocalPhotoRefs(
                    profile = plant.optNullableString("photo_path"),
                    diary = diary,
                )
            }.toMap()
        }.getOrDefault(emptyMap())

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

    /** Photos other devices could not find in the folder and asked for. */
    private fun wantedPhotos(roots: Collection<JSONObject>): Set<String> =
        roots.flatMapTo(HashSet()) { SnapshotContent.wantedPhotos(it) }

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
        wanted: Set<String>,
        unresolved: Set<String>,
        errors: MutableList<String>,
    ): Exported {
        val root = runCatching { JSONObject(json) }.getOrNull() ?: return Exported(json, 0)
        val plants = root.optJSONArray("plants") ?: return Exported(json, 0)
        var uploaded = 0
        val referenced = LinkedHashSet<String>()
        val embedded = LinkedHashMap<String, String>()

        /**
         * A device whose provider hides the photo files gets the photos it
         * asked for embedded as base64 in the snapshot JSON.
         */
        fun embed(name: String, bytes: ByteArray) {
            if (name in wanted && !embedded.containsKey(name)) {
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
                if (name in wanted && cached.isFile && cached.length() > 0L) {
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
        if (embedded.isNotEmpty()) {
            root.put("inline_photos", JSONObject(embedded as Map<*, *>))
        }
        // Pass on requests nobody could answer yet: writing the shared file
        // would otherwise drop them before a device with the photo reads it.
        val stillWanted = (wanted + unresolved).filter { it in referenced && it !in embedded }
        if (stillWanted.isNotEmpty()) {
            root.put(SnapshotContent.WANTED_PHOTOS, JSONArray(stillWanted.sorted()))
            // Understood by builds before the list was introduced.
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

    private fun documentUri(tree: Uri, id: String): Uri =
        DocumentsContract.buildDocumentUriUsingTree(tree, id)

    /**
     * All files in the folder. Cloud providers answer from a local cache first
     * and flag the result as still loading while they ask the server, so wait
     * for the fresh listing instead of trusting the first answer.
     */
    private suspend fun listDocuments(tree: Uri): List<SyncDoc> {
        val treeDocId = DocumentsContract.getTreeDocumentId(tree)
        runCatching { resolver.refresh(documentUri(tree, treeDocId), null, null) }
        val childrenUri = DocumentsContract.buildChildDocumentsUriUsingTree(tree, treeDocId)
        val projection = arrayOf(
            DocumentsContract.Document.COLUMN_DOCUMENT_ID,
            DocumentsContract.Document.COLUMN_DISPLAY_NAME,
            DocumentsContract.Document.COLUMN_MIME_TYPE,
            DocumentsContract.Document.COLUMN_LAST_MODIFIED,
        )
        val deadline = SystemClock.elapsedRealtime() + LISTING_TIMEOUT_MS
        while (true) {
            val docs = ArrayList<SyncDoc>()
            val cursor = resolver.query(childrenUri, projection, null, null, null) ?: return docs
            val complete = cursor.use {
                while (it.moveToNext()) {
                    val name = it.getString(1) ?: continue
                    if (it.getString(2) == DocumentsContract.Document.MIME_TYPE_DIR) continue
                    docs.add(SyncDoc(it.getString(0), name, it.getLong(3)))
                }
                val loading = it.extras?.getBoolean(DocumentsContract.EXTRA_LOADING) == true
                val remaining = deadline - SystemClock.elapsedRealtime()
                if (loading && remaining <= 0) log("folder listing still loading; using partial list")
                if (loading && remaining > 0) {
                    // Keep the cursor open: closing it may cancel the request.
                    awaitChange(it, minOf(remaining, LISTING_RETRY_MS))
                    false
                } else {
                    true
                }
            }
            if (complete) return docs
        }
    }

    private suspend fun awaitChange(cursor: Cursor, timeoutMs: Long) {
        val changed = CompletableDeferred<Unit>()
        val observer = object : ContentObserver(Handler(Looper.getMainLooper())) {
            override fun onChange(selfChange: Boolean) {
                changed.complete(Unit)
            }
        }
        cursor.registerContentObserver(observer)
        try {
            withTimeoutOrNull(timeoutMs) { changed.await() }
        } finally {
            cursor.unregisterContentObserver(observer)
        }
    }

    private inner class SafFolder(private val tree: Uri) : SnapshotFolder {
        override fun read(doc: SyncDoc): String = readText(documentUri(tree, doc.id))

        override fun write(doc: SyncDoc, text: String) =
            writeBytes(documentUri(tree, doc.id), text.toByteArray(Charsets.UTF_8))

        override fun create(name: String): SyncDoc {
            val uri = createFile(tree, "application/json", name)
            return SyncDoc(DocumentsContract.getDocumentId(uri), name)
        }

        override fun find(name: String): SyncDoc? = searchDocument(tree, name)
            ?.let { SyncDoc(DocumentsContract.getDocumentId(it), name) }
    }

    /** Snapshot files used before, valid only for the folder they belong to. */
    private fun loadKnownDocs(tree: Uri): List<SyncDoc> = runCatching {
        val stored = JSONObject(prefs.getString(KEY_KNOWN_DOCS, null) ?: return emptyList())
        if (stored.optString("tree") != tree.toString()) return emptyList()
        val docs = stored.getJSONObject("docs")
        docs.keys().asSequence().map { SyncDoc(it, docs.getString(it)) }.toList()
    }.getOrDefault(emptyList())

    private fun saveKnownDocs(tree: Uri, docs: List<SyncDoc>) {
        val names = JSONObject()
        docs.forEach { names.put(it.id, it.name) }
        val stored = JSONObject().put("tree", tree.toString()).put("docs", names)
        prefs.edit().putString(KEY_KNOWN_DOCS, stored.toString()).apply()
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
        return SnapshotExchange.OWN_PREFIX + compact + SnapshotExchange.SUFFIX
    }

    private fun readText(uri: Uri): String =
        resolver.openInputStream(uri)?.bufferedReader(Charsets.UTF_8)?.use { reader ->
            reader.readText()
        } ?: error("Could not read ${uri.lastPathSegment ?: "document"}")

    private fun writeBytes(uri: Uri, bytes: ByteArray) {
        // Prefer truncate mode; not every provider supports every mode.
        val stream = runCatching { resolver.openOutputStream(uri, "wt") }.getOrNull()
            ?: runCatching { resolver.openOutputStream(uri, "rwt") }.getOrNull()
            ?: runCatching { resolver.openOutputStream(uri, "w") }.getOrNull()
            ?: error("Could not write ${uri.lastPathSegment ?: "document"}")
        stream.use { out ->
            out.write(bytes)
            out.flush()
        }
    }

    companion object {
        /** Serializes syncs across UI, SyncWorker and other components. */
        private val processMutex = Mutex()
        private const val TAG = "WaterMe"
        private const val KEY_KNOWN_DOCS = "sync_known_docs"
        private const val LISTING_TIMEOUT_MS = 10_000L
        private const val LISTING_RETRY_MS = 1_500L
        private const val PHOTO_PREFIX = "water-me-photo-"
        private const val PHOTO_SUFFIX = ".jpg"
        private const val PHOTO_MIME = "image/jpeg"
        private const val PHOTO_FALLBACK_MIME = "application/octet-stream"
        private const val PHOTO_HASH_BYTES = 8
        private const val HEX_DIGITS = "0123456789abcdef"
    }
}
