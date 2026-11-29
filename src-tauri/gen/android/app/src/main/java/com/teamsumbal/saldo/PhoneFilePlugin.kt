package com.teamsumbal.saldo

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File

// Android revokes every grant on a document that is deleted or moved through its document system, so a sync that
// replaces the copy that way ends access to the file even when a new one appears at its path.
@TauriPlugin
class PhoneFilePlugin(private val activity: Activity) : Plugin(activity) {
    private val prefs = activity.getSharedPreferences("phone_file", Context.MODE_PRIVATE)

    @Volatile
    private var copiedVersion: String? = null

    private class Found(val uri: Uri, val version: String)

    @Command
    fun pick(invoke: Invoke) {
        startActivityForResult(invoke, Intent(Intent.ACTION_OPEN_DOCUMENT_TREE), "picked")
    }

    @ActivityCallback
    fun picked(invoke: Invoke, result: ActivityResult) {
        val folder = result.data?.data
        if (result.resultCode != Activity.RESULT_OK || folder == null) {
            invoke.resolve(JSObject().put("state", "cancelled"))
            return
        }
        activity.contentResolver.takePersistableUriPermission(folder, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        prefs.edit().putString(FOLDER_KEY, folder.toString()).apply()
        copy(invoke, folder, onlyWhenChanged = false)
    }

    @Command
    fun refresh(invoke: Invoke) {
        val stored = prefs.getString(FOLDER_KEY, null)
        if (stored == null) {
            invoke.resolve(JSObject().put("state", "noFolder"))
            return
        }
        copy(invoke, Uri.parse(stored), onlyWhenChanged = true)
    }

    // A pick and the refresh that follows the picker's return can copy at the same time.
    private fun copy(invoke: Invoke, folder: Uri, onlyWhenChanged: Boolean) {
        try {
            val found = find(folder)
            if (found == null) {
                copiedVersion = null
                invoke.resolve(JSObject().put("state", "missing"))
                return
            }
            if (onlyWhenChanged && found.version == copiedVersion) {
                invoke.resolve(JSObject().put("state", "unchanged"))
                return
            }
            val dest = File.createTempFile("incoming-", ".db", activity.cacheDir)
            try {
                val input = activity.contentResolver.openInputStream(found.uri)
                    ?: throw IllegalStateException("The file could not be opened")
                input.use { source -> dest.outputStream().use { source.copyTo(it) } }
            } catch (e: Exception) {
                dest.delete()
                throw e
            }
            copiedVersion = found.version
            invoke.resolve(JSObject().put("state", "copied").put("path", dest.absolutePath))
        } catch (e: SecurityException) {
            invoke.resolve(JSObject().put("state", "noAccess"))
        } catch (e: Exception) {
            invoke.reject(e.message ?: e.toString())
        }
    }

    private fun find(folder: Uri): Found? {
        val children = DocumentsContract.buildChildDocumentsUriUsingTree(folder, DocumentsContract.getTreeDocumentId(folder))
        val columns = arrayOf(Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_LAST_MODIFIED, Document.COLUMN_SIZE)
        activity.contentResolver.query(children, columns, null, null, null)?.use { rows ->
            while (rows.moveToNext()) {
                if (rows.getString(1) == FILE_NAME) {
                    val id = rows.getString(0)
                    val version = "$id ${rows.getLong(2)} ${rows.getLong(3)}"
                    return Found(DocumentsContract.buildDocumentUriUsingTree(folder, id), version)
                }
            }
        }
        return null
    }

    companion object {
        private const val FOLDER_KEY = "folder"
        private const val FILE_NAME = "saldo-phone.db"
    }
}
