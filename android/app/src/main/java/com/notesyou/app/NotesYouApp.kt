package com.notesyou.app

import android.app.Application
import com.notesyou.app.data.UserPreferencesRepository
import com.notesyou.app.reminder.ReminderScheduler
import uniffi.notes_you_core.NotesYouCore
import java.io.File

class NotesYouApp : Application() {
    lateinit var core: NotesYouCore
        private set

    lateinit var preferences: UserPreferencesRepository
        private set

    override fun onCreate() {
        super.onCreate()
        val dbFile = File(filesDir, "notes_you.db")
        core = NotesYouCore.open(dbFile.absolutePath)
        preferences = UserPreferencesRepository(this)
        ReminderScheduler.ensureChannel(this)
    }
}
