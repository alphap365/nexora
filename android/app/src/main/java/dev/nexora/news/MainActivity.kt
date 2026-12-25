package dev.nexora.news

import android.Manifest
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Surface
import androidx.compose.ui.Modifier
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import dev.nexora.news.data.NewsCheckWorker
import dev.nexora.news.data.ServiceLocator
import dev.nexora.news.ui.NexoraNavHost
import dev.nexora.news.ui.theme.NexoraTheme
import java.util.concurrent.TimeUnit

class MainActivity : ComponentActivity() {

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        ServiceLocator.init(applicationContext)
        scheduleNewsChecks()
        if (Build.VERSION.SDK_INT >= 33) {
            requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 0)
        }
        setContent {
            NexoraTheme {
                Surface(modifier = Modifier.fillMaxSize()) {
                    NexoraNavHost()
                }
            }
        }
    }

    private fun scheduleNewsChecks() {
        val request = PeriodicWorkRequestBuilder<NewsCheckWorker>(15, TimeUnit.MINUTES).build()
        WorkManager.getInstance(this).enqueueUniquePeriodicWork(
            NEWS_CHECK_WORK,
            ExistingPeriodicWorkPolicy.KEEP,
            request,
        )
    }

    private companion object {
        const val NEWS_CHECK_WORK = "nexora_news_check"
    }
}
