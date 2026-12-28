package com.notesyou.app.reminder

import android.app.AlarmManager
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.Build
import androidx.work.Data
import androidx.work.ExistingWorkPolicy
import androidx.work.OneTimeWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.Worker
import androidx.work.WorkerParameters
import com.notesyou.app.R
import java.util.concurrent.TimeUnit

object ReminderScheduler {
    const val CHANNEL_ID = "notes_you_reminders"
    const val EXTRA_TASK_ID = "task_id"
    const val EXTRA_TASK_TITLE = "task_title"
    const val ACTION_MARK_DONE = "com.notesyou.app.ACTION_MARK_DONE"
    const val ACTION_SNOOZE = "com.notesyou.app.ACTION_SNOOZE"

    fun ensureChannel(context: Context) {
        val manager = context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        val channel = NotificationChannel(
            CHANNEL_ID,
            context.getString(R.string.notif_channel_reminders),
            NotificationManager.IMPORTANCE_HIGH,
        ).apply {
            description = context.getString(R.string.notif_channel_reminders_desc)
        }
        manager.createNotificationChannel(channel)
    }

    fun schedule(context: Context, taskId: String, title: String, triggerAtMillis: Long) {
        val now = System.currentTimeMillis()
        if (triggerAtMillis <= now) return

        val alarmManager = context.getSystemService(Context.ALARM_SERVICE) as AlarmManager
        val canExact = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            alarmManager.canScheduleExactAlarms()
        } else {
            true
        }

        if (canExact) {
            val intent = Intent(context, ReminderReceiver::class.java).apply {
                putExtra(EXTRA_TASK_ID, taskId)
                putExtra(EXTRA_TASK_TITLE, title)
            }
            val pi = PendingIntent.getBroadcast(
                context,
                taskId.hashCode(),
                intent,
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
            alarmManager.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAtMillis, pi)
        } else {
            val delayMs = (triggerAtMillis - now).coerceAtLeast(1_000L)
            val data = Data.Builder()
                .putString(EXTRA_TASK_ID, taskId)
                .putString(EXTRA_TASK_TITLE, title)
                .build()
            val req = OneTimeWorkRequestBuilder<ReminderFallbackWorker>()
                .setInitialDelay(delayMs, TimeUnit.MILLISECONDS)
                .setInputData(data)
                .build()
            WorkManager.getInstance(context).enqueueUniqueWork(
                "reminder_$taskId",
                ExistingWorkPolicy.REPLACE,
                req,
            )
        }
    }

    fun cancel(context: Context, taskId: String) {
        val alarmManager = context.getSystemService(Context.ALARM_SERVICE) as AlarmManager
        val intent = Intent(context, ReminderReceiver::class.java)
        val pi = PendingIntent.getBroadcast(
            context,
            taskId.hashCode(),
            intent,
            PendingIntent.FLAG_NO_CREATE or PendingIntent.FLAG_IMMUTABLE,
        )
        if (pi != null) alarmManager.cancel(pi)
        WorkManager.getInstance(context).cancelUniqueWork("reminder_$taskId")
    }
}

class ReminderFallbackWorker(
    context: Context,
    params: WorkerParameters,
) : Worker(context, params) {
    override fun doWork(): Result {
        val taskId = inputData.getString(ReminderScheduler.EXTRA_TASK_ID) ?: return Result.failure()
        val title = inputData.getString(ReminderScheduler.EXTRA_TASK_TITLE) ?: return Result.failure()
        ReminderNotifier.show(applicationContext, taskId, title)
        return Result.success()
    }
}
