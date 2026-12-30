package de.waterme

import org.json.JSONArray
import org.json.JSONObject
import java.time.Instant
import java.time.OffsetDateTime

/** One document in the sync folder. Names are not unique on Google Drive. */
internal data class SyncDoc(val id: String, val name: String, val modifiedAt: Long = 0L)

internal class Snapshot(val doc: SyncDoc, val text: String)

/** The few folder operations the exchange needs; faked in the unit tests. */
internal interface SnapshotFolder {
    fun read(doc: SyncDoc): String
    fun write(doc: SyncDoc, text: String)
    fun create(name: String): SyncDoc

    /** Look for a document the folder listing does not show. */
    fun find(name: String): SyncDoc?
}

/**
 * Decides which snapshot files are read and written during one folder sync.
 *
 * What a device sees in the folder is unreliable: Google Drive's document
 * provider can hide files that another device created, show an outdated
 * listing, and hold several files with the same name. The exchange therefore
 * uses two routes at once:
 *
 * - every device writes its own file, which nobody else overwrites;
 * - every device also contributes to the shared file ([SHARED_NAME]), which
 *   reaches devices that cannot see each other's own files.
 *
 * All same-named files are merged instead of picking an arbitrary one, and
 * files seen once are remembered by id so they stay reachable when a later
 * listing omits them. The shared file is only written when this device adds
 * something to it, so a device with an outdated view does not roll it back.
 */
internal class SnapshotExchange(
    private val folder: SnapshotFolder,
    private val ownName: String,
    private val remembered: List<SyncDoc>,
    private val log: (String) -> Unit,
) {
    private val shared = ArrayList<Snapshot>()
    private val readable = LinkedHashMap<String, SyncDoc>()
    private var ownDoc: SyncDoc? = null
    private var sharedListed = false

    /** This device's previous snapshot, if it could be read. */
    var own: Snapshot? = null
        private set

    /** Documents to remember for the next sync. */
    val known: List<SyncDoc> get() = readable.values.toList()

    /** Read every other snapshot, shared files first. */
    fun read(listed: List<SyncDoc>): List<Snapshot> {
        val listedIds = listed.mapTo(HashSet()) { it.id }
        val rememberedIds = remembered.mapTo(HashSet()) { it.id }
        val candidates = (listed + remembered.filter { it.id !in listedIds })
            .filter { isSnapshotName(it.name) }
            .groupBy { it.name }
            .toMutableMap()
        for (name in listOf(SHARED_NAME, ownName)) {
            if (name !in candidates) folder.find(name)?.let { candidates[name] = listOf(it) }
        }

        // Stick to the own file used last time; a duplicate would go stale.
        val ownCandidates = candidates.remove(ownName).orEmpty().sortedWith(
            compareByDescending<SyncDoc> { it.id in listedIds }
                .thenByDescending { it.id in rememberedIds }
                .thenByDescending { it.modifiedAt }
        )
        own = ownCandidates.firstNotNullOfOrNull(::tryRead)
        // A listed file that is unreadable right now (e.g. offline) still
        // exists; creating another one would only add duplicates.
        ownDoc = own?.doc ?: ownCandidates.firstOrNull { it.id in listedIds }
        sharedListed = candidates[SHARED_NAME].orEmpty().any { it.id in listedIds }

        val result = ArrayList<Snapshot>()
        val names = candidates.keys.sortedWith(compareBy<String> { it != SHARED_NAME }.thenBy { it })
        for (name in names) {
            val docs = candidates.getValue(name).sortedByDescending { it.modifiedAt }
            if (docs.size > 1) log("duplicate files name=$name count=${docs.size}")
            val snapshots = docs.take(MAX_SAME_NAME).mapNotNull(::tryRead)
            if (name == SHARED_NAME) shared.addAll(snapshots)
            result.addAll(snapshots)
        }
        return result
    }

    /**
     * Write the merged state. [rejected] holds the ids of snapshots that could
     * not be merged; they are never overwritten. When a shared file changed
     * since it was read, [mergeAndExport] merges the new content (null = could
     * not be merged) and returns the updated export.
     */
    suspend fun publish(
        export: String,
        rejected: Set<String>,
        mergeAndExport: suspend (Snapshot) -> String?,
    ) {
        var current = export
        var delivered = false
        var failure: Throwable? = null

        val targets = if (shared.isNotEmpty() || sharedListed) {
            shared
        } else {
            runCatching { listOf(Snapshot(folder.create(SHARED_NAME), "")) }
                .onFailure {
                    failure = it
                    log("could not create $SHARED_NAME: ${describe(it)}")
                }
                .getOrDefault(emptyList())
        }
        for (target in targets) {
            if (target.doc.id in rejected) continue
            var seen = target.text
            var usable = true
            for (attempt in 1..MAX_ATTEMPTS) {
                val latest = runCatching { folder.read(target.doc) }.getOrNull() ?: break
                if (latest == seen) break
                log("shared file changed during sync attempt=$attempt; merging again")
                seen = latest
                if (latest.isBlank()) break
                val merged = mergeAndExport(Snapshot(target.doc, latest))
                if (merged == null) {
                    usable = false
                    break
                }
                current = merged
            }
            if (!usable) continue
            if (!SnapshotContent.addsTo(current, seen)) {
                log("shared file up to date id=${target.doc.id.takeLast(6)}")
                delivered = true
                continue
            }
            runCatching { folder.write(target.doc, current) }
                .onSuccess {
                    delivered = true
                    readable[target.doc.id] = target.doc
                    log("shared file written id=${target.doc.id.takeLast(6)} bytes=${current.length}")
                }
                .onFailure {
                    failure = it
                    log("shared file not written: ${describe(it)}")
                }
        }

        // The own file comes last so it includes anything merged above.
        runCatching {
            val doc = ownDoc ?: folder.create(ownName)
            folder.write(doc, current)
            doc
        }.onSuccess { doc ->
            delivered = true
            ownDoc = doc
            readable[doc.id] = doc
            log("export file=$ownName bytes=${current.length}")
        }.onFailure {
            failure = it
            log("own file not written: ${describe(it)}")
        }
        if (!delivered) throw failure ?: IllegalStateException("No sync file could be written")
    }

    private fun tryRead(doc: SyncDoc): Snapshot? =
        runCatching { Snapshot(doc, folder.read(doc)) }
            .onSuccess { readable[doc.id] = doc }
            .onFailure { log("could not read ${doc.name} skipped: ${describe(it)}") }
            .getOrNull()

    private fun describe(error: Throwable) = error.message ?: error.javaClass.simpleName

    companion object {
        const val SHARED_NAME = "water-me-sync.json"
        const val OWN_PREFIX = "water-me-sync-"
        const val SUFFIX = ".json"

        /** Every file is a full snapshot, so the newest few are enough. */
        private const val MAX_SAME_NAME = 4
        private const val MAX_ATTEMPTS = 3

        fun isSnapshotName(name: String): Boolean =
            name == SHARED_NAME ||
                (name.startsWith(OWN_PREFIX) && name.endsWith(SUFFIX) &&
                    name.length > OWN_PREFIX.length + SUFFIX.length)
    }
}

/** Compares snapshots by what they carry, ignoring counters and derived fields. */
internal object SnapshotContent {

    /** Whether [export] holds anything that [target] does not have yet. */
    fun addsTo(export: String, target: String): Boolean {
        val mine = JSONObject(export)
        val theirs = runCatching { JSONObject(target) }.getOrNull() ?: return true
        if (!ids(theirs, "events", "id").containsAll(ids(mine, "events", "id"))) return true
        if (hasNewer(mine, theirs, "plants", "id")) return true
        if (hasNewer(mine, theirs, "species", "key")) return true
        val theirPhotos = photoRefs(theirs)
        if (photoRefs(mine).any { (key, name) -> theirPhotos[key] != name }) return true
        if (!inlineNames(theirs).containsAll(inlineNames(mine))) return true
        return wantedPhotos(mine) != wantedPhotos(theirs)
    }

    /** Photo names a device asks the others to embed in the snapshot. */
    fun wantedPhotos(root: JSONObject): Set<String> {
        val array = root.optJSONArray(WANTED_PHOTOS) ?: return emptySet()
        return (0 until array.length()).mapTo(HashSet()) { array.optString(it) }
    }

    const val WANTED_PHOTOS = "photo_inline_wanted"

    private fun items(root: JSONObject, key: String): List<JSONObject> {
        val array = root.optJSONArray(key) ?: JSONArray()
        return (0 until array.length()).mapNotNull { array.optJSONObject(it) }
    }

    private fun ids(root: JSONObject, key: String, id: String): Set<String> =
        items(root, key).mapTo(HashSet()) { it.optString(id) }

    private fun hasNewer(mine: JSONObject, theirs: JSONObject, key: String, id: String): Boolean {
        val versions = items(theirs, key).associate { it.optString(id) to updatedAt(it) }
        return items(mine, key).any { item ->
            val other = versions[item.optString(id)] ?: return@any true
            updatedAt(item) > other
        }
    }

    private fun updatedAt(item: JSONObject): Instant =
        runCatching { OffsetDateTime.parse(item.optString("updated_at")).toInstant() }
            .getOrDefault(Instant.EPOCH)

    private fun inlineNames(root: JSONObject): Set<String> =
        root.optJSONObject("inline_photos")?.keys()?.asSequence()?.toSet().orEmpty()

    private fun photoRefs(root: JSONObject): Map<String, String> {
        val refs = HashMap<String, String>()
        for (plant in items(root, "plants")) {
            val id = plant.optString("id")
            if (!plant.isNull("photo_path")) refs[id] = plant.optString("photo_path")
            for (photo in items(plant, "diary_photos")) {
                if (!photo.isNull("path")) {
                    refs["$id/${photo.optString("id")}"] = photo.optString("path")
                }
            }
        }
        return refs
    }
}
