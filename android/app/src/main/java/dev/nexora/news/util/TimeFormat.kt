package dev.nexora.news.util

import java.time.Duration
import java.time.Instant
import java.time.format.DateTimeFormatter

object TimeFormat {
    private val clock = DateTimeFormatter.ofPattern("MMM d").withZone(java.time.ZoneId.systemDefault())

    fun ago(iso: String): String {
        if (iso.isBlank()) return ""
        return runCatching {
            val then = Instant.parse(iso)
            val seconds = Duration.between(then, Instant.now()).seconds.coerceAtLeast(0)
            when {
                seconds < 90 -> "just now"
                seconds < 3600 -> "${seconds / 60} min ago"
                seconds < 86_400 -> "${seconds / 3600} h ago"
                seconds < 604_800 -> "${seconds / 86_400} d ago"
                else -> clock.format(then)
            }
        }.getOrDefault("")
    }
}
