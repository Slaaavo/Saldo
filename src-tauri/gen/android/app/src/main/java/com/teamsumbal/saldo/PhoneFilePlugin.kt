package com.teamsumbal.saldo

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File

@TauriPlugin
class PhoneFilePlugin(private val activity: Activity) : Plugin(activity) {
    private val prefs = activity.getSharedPreferences("phone_file", Context.MODE_PRIVATE)

    @Command
    fun pick(invoke: Invoke) {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
        }
        startActivityForResult(invoke, intent, "picked")
    }

    @ActivityCallback
    fun picked(invoke: Invoke, result: ActivityResult) {
        val uri = result.data?.data
        if (result.resultCode != Activity.RESULT_OK || uri == null) {
            invoke.resolve(JSObject().put("state", "cancelled"))
            return
        }
        activity.contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        prefs.edit().putString(URI_KEY, uri.toString()).apply()
        copy(invoke, uri)
    }

    @Command
    fun refresh(invoke: Invoke) {
        val stored = prefs.getString(URI_KEY, null)
        if (stored == null) {
            invoke.resolve(JSObject().put("state", "none"))
            return
        }
        copy(invoke, Uri.parse(stored))
    }

    // A pick and the refresh that follows the picker's return can copy at the same time.
    private fun copy(invoke: Invoke, uri: Uri) {
        val dest = File.createTempFile("incoming-", ".db", activity.cacheDir)
        try {
            val input = activity.contentResolver.openInputStream(uri)
                ?: throw IllegalStateException("The file could not be opened")
            input.use { source -> dest.outputStream().use { source.copyTo(it) } }
            invoke.resolve(JSObject().put("state", "copied").put("path", dest.absolutePath))
        } catch (e: SecurityException) {
            dest.delete()
            invoke.resolve(JSObject().put("state", "noAccess"))
        } catch (e: Exception) {
            dest.delete()
            invoke.reject(e.message ?: e.toString())
        }
    }

    companion object {
        private const val URI_KEY = "uri"
    }
}
