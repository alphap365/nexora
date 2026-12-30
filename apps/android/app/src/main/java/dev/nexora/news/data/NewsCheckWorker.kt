package dev.nexora.news.data

import android.Manifest
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import androidx.core.app.ActivityCompat
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.work.CoroutineWorker
import androidx.work.WorkerParameters
import dev.nexora.news.MainActivity
import dev.nexora.news.data.model.Article

/**
 * Periodic new-story check (scheduled from MainActivity every 15 min,
 * WorkManager's minimum period): runs the embedded engine, compares the
 * top story id with the last-seen one, and posts a notification when
 * the front page changes. The first ever run only records the baseline.
 */
class NewsCheckWorker(
    appContext: Context,
    params: WorkerParameters,
) : CoroutineWorker(appContext, params) {

    override suspend fun doWork(): Result {
        ServiceLocator.init(applicationContext)
        val feed = ServiceLocator.repository.feed("top", "").getOrElse { return Result.retry() }
        val top = feed.articles.firstOrNull() ?: return Result.success()

        val prefs = applicationContext.getSharedPreferences("nexora_notifier", Context.MODE_PRIVATE)
        val last = prefs.getString("last_top_id", null)
        prefs.edit().putString("last_top_id", top.id).apply()

        if (!last.isNullOrEmpty() && last != top.id) {
            notifyUser(top)
        }
        return Result.success()
    }

    private fun notifyUser(top: Article) {
        if (ActivityCompat.checkSelfPermission(
                applicationContext,
                Manifest.permission.POST_NOTIFICATIONS,
            ) != PackageManager.PERMISSION_GRANTED
        ) {
            return
        }
        val manager = NotificationManagerCompat.from(applicationContext)
        manager.createNotificationChannel(
            NotificationChannel(CHANNEL_ID, "New stories", NotificationManager.IMPORTANCE_DEFAULT),
        )
        val intent = Intent(applicationContext, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TASK
        }
        val pendingIntent = PendingIntent.getActivity(
            applicationContext,
            0,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        val notification = NotificationCompat.Builder(applicationContext, CHANNEL_ID)
            .setSmallIcon(android.R.drawable.ic_dialog_info)
            .setContentTitle("New stories in Nexora")
            .setContentText(top.title)
            .setStyle(NotificationCompat.BigTextStyle().bigText(top.title))
            .setContentIntent(pendingIntent)
            .setAutoCancel(true)
            .build()
        manager.notify(NOTIFICATION_ID, notification)
    }

    private companion object {
        const val CHANNEL_ID = "new_stories"
        const val NOTIFICATION_ID = 1001
    }
}
