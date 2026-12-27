package com.notesyou.app.reminder

import android.Manifest
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import com.notesyou.app.MainActivity
import com.notesyou.app.NotesYouApp
import com.notesyou.app.R

object ReminderNotifier {
    fun show(context: Context, taskId: String, title: String) {
        ReminderScheduler.ensureChannel(context)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS)
            != PackageManager.PERMISSION_GRANTED
        ) {
            return
        }

        val openIntent = Intent(context, MainActivity::class.java)
        val openPi = PendingIntent.getActivity(
            context,
            taskId.hashCode(),
            openIntent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

        val doneIntent = Intent(context, ReminderReceiver::class.java).apply {
            action = ReminderScheduler.ACTION_MARK_DONE
            putExtra(ReminderScheduler.EXTRA_TASK_ID, taskId)
        }
        val donePi = PendingIntent.getBroadcast(
            context,
            taskId.hashCode() + 1,
            doneIntent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

        val snoozeIntent = Intent(context, ReminderReceiver::class.java).apply {
            action = ReminderScheduler.ACTION_SNOOZE
            putExtra(ReminderScheduler.EXTRA_TASK_ID, taskId)
            putExtra(ReminderScheduler.EXTRA_TASK_TITLE, title)
        }
        val snoozePi = PendingIntent.getBroadcast(
            context,
            taskId.hashCode() + 2,
            snoozeIntent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

        val notif = NotificationCompat.Builder(context, ReminderScheduler.CHANNEL_ID)
            .setSmallIcon(android.R.drawable.ic_popup_reminder)
            .setContentTitle(context.getString(R.string.app_name))
            .setContentText(title)
            .setPriority(NotificationCompat.PRIORITY_HIGH)
            .setAutoCancel(true)
            .setContentIntent(openPi)
            .addAction(0, context.getString(R.string.notif_action_done), donePi)
            .addAction(0, context.getString(R.string.notif_action_snooze), snoozePi)
            .build()

        NotificationManagerCompat.from(context).notify(taskId.hashCode(), notif)
    }
}

class ReminderReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val taskId = intent.getStringExtra(ReminderScheduler.EXTRA_TASK_ID) ?: return
        val title = intent.getStringExtra(ReminderScheduler.EXTRA_TASK_TITLE) ?: ""

        when (intent.action) {
            ReminderScheduler.ACTION_MARK_DONE -> {
                val app = context.applicationContext as? NotesYouApp
                runCatching { app?.core?.toggleTaskCompleted(taskId, true) }
                NotificationManagerCompat.from(context).cancel(taskId.hashCode())
            }
            ReminderScheduler.ACTION_SNOOZE -> {
                NotificationManagerCompat.from(context).cancel(taskId.hashCode())
                val triggerAt = System.currentTimeMillis() + 15L * 60L * 1000L
                ReminderScheduler.schedule(context, taskId, title, triggerAt)
            }
            else -> ReminderNotifier.show(context, taskId, title)
        }
    }
}

class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action != Intent.ACTION_BOOT_COMPLETED) return
        val app = context.applicationContext as? NotesYouApp ?: return
        val now = System.currentTimeMillis()
        runCatching {
            app.core.listTasks(includeCompleted = false).forEach { task ->
                val reminderAt = task.reminderAt
                if (reminderAt != null && reminderAt > now) {
                    ReminderScheduler.schedule(context, task.id, task.title, reminderAt)
                }
            }
        }
    }
}
