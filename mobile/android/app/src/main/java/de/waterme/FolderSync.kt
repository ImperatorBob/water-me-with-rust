package de.waterme

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONObject

/** Result of merging the folder bundle into the local store. */
data class FolderSyncResult(
    val plantsAdded: Int,
    val plantsUpdated: Int,
    val eventsAdded: Int,
    val conflicts: List<String>,
)

/**
 * Two-way sync through a user-picked Storage Access Framework folder.
 *
 * Works with Google Drive, OneDrive, Nextcloud, local storage and any other
 * DocumentsProvider without OAuth client IDs or app registration. The folder
 * keeps a single `water-me-sync.json`:
 *
 * 1. read the existing file and merge it into the local store
 *    (`backup_import`: append-only events, last-write-wins plants, conflicts
 *    reported instead of silently overwriting local edits);
 * 2. export the merged store and write it back to the same file.
 *
 * Two devices converge on their next sync because each sync pulls before it
 * pushes. The chosen tree URI and its persistable read/write grant are stored
 * in [MainActivity.PREFS], so background sync works without any UI.
 */
class FolderSync(private val context: Context) {

    private val prefs = context.getSharedPreferences(MainActivity.PREFS, Context.MODE_PRIVATE)
    private val resolver = context.contentResolver

    fun treeUri(): Uri? = prefs.getString(MainActivity.KEY_SYNC_FOLDER_URI, null)
        ?.takeIf { it.isNotBlank() }
        ?.let(Uri::parse)

    fun isConfigured(): Boolean = treeUri() != null

    /** Persist the read/write grant and remember the chosen folder. */
    fun connect(uri: Uri) {
        val readWrite = Intent.FLAG_GRANT_READ_URI_PERMISSION or
            Intent.FLAG_GRANT_WRITE_URI_PERMISSION
        try {
            resolver.takePersistableUriPermission(uri, readWrite)
        } catch (_: SecurityException) {
            // Some providers only grant read access persistently; the URI is
            // still kept so the user can pick a writable folder on error.
            try {
                resolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
            } catch (_: SecurityException) {
                // Grant is session-only; sync will report the error.
            }
        }
        prefs.edit().putString(MainActivity.KEY_SYNC_FOLDER_URI, uri.toString()).apply()
    }

    fun disconnect() {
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

    /** Pull `water-me-sync.json`, merge it locally and write the merged state back. */
    suspend fun sync(repo: WaterMeRepository): FolderSyncResult = withContext(Dispatchers.IO) {
        val tree = treeUri() ?: error("No sync folder connected")
        val fileUri = findOrCreateFile(tree)
        val existing = readText(fileUri)
        val report = if (existing.isBlank()) {
            JSONObject()
        } else {
            repo.backupImport(existing)
        }
        writeText(fileUri, repo.backupExport())

        val conflicts = report.optJSONArray("conflicts")?.let { array ->
            (0 until array.length()).map { index ->
                val item = array.getJSONObject(index)
                "${item.optString("entity")} ${item.optString("id")}: " +
                    item.optString("detail")
            }
        } ?: emptyList()
        FolderSyncResult(
            plantsAdded = report.optInt("plants_added"),
            plantsUpdated = report.optInt("plants_updated"),
            eventsAdded = report.optInt("events_added"),
            conflicts = conflicts,
        )
    }

    private fun findOrCreateFile(tree: Uri): Uri {
        val treeDocId = DocumentsContract.getTreeDocumentId(tree)
        findChild(tree, treeDocId)?.let { return it }

        val parentUri = DocumentsContract.buildDocumentUriUsingTree(tree, treeDocId)
        val created = try {
            DocumentsContract.createDocument(
                resolver,
                parentUri,
                "application/json",
                FILE_NAME,
            )
        } catch (e: Exception) {
            // Providers may race on creation or report a conflict; re-query first.
            findChild(tree, treeDocId) ?: throw e
        }
        return created ?: findChild(tree, treeDocId)
            ?: error("Could not create $FILE_NAME")
    }

    private fun findChild(tree: Uri, parentDocId: String): Uri? {
        val childrenUri = DocumentsContract.buildChildDocumentsUriUsingTree(tree, parentDocId)
        val projection = arrayOf(
            DocumentsContract.Document.COLUMN_DOCUMENT_ID,
            DocumentsContract.Document.COLUMN_DISPLAY_NAME,
            DocumentsContract.Document.COLUMN_MIME_TYPE,
        )
        resolver.query(childrenUri, projection, null, null, null)?.use { cursor ->
            while (cursor.moveToNext()) {
                val name = cursor.getString(1)
                val mime = cursor.getString(2)
                if (name == FILE_NAME &&
                    mime != DocumentsContract.Document.MIME_TYPE_DIR
                ) {
                    return DocumentsContract.buildDocumentUriUsingTree(
                        tree,
                        cursor.getString(0),
                    )
                }
            }
        }
        return null
    }

    private fun readText(uri: Uri): String =
        resolver.openInputStream(uri)?.bufferedReader(Charsets.UTF_8)?.use { reader ->
            reader.readText()
        } ?: error("Could not read $FILE_NAME")

    private fun writeText(uri: Uri, text: String) {
        val bytes = text.toByteArray(Charsets.UTF_8)
        // Prefer truncate mode; not every provider supports every mode.
        val stream = runCatching { resolver.openOutputStream(uri, "wt") }.getOrNull()
            ?: runCatching { resolver.openOutputStream(uri, "rwt") }.getOrNull()
            ?: runCatching { resolver.openOutputStream(uri, "w") }.getOrNull()
            ?: error("Could not write $FILE_NAME")
        stream.use { out ->
            out.write(bytes)
            out.flush()
        }
    }

    companion object {
        const val FILE_NAME = "water-me-sync.json"
    }
}
