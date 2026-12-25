package dev.nexora.news.data

import dev.nexora.news.data.model.Article
import dev.nexora.news.data.model.Feed
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.decodeFromString
import kotlinx.serialization.json.Json

/**
 * Talks to the embedded Rust engine (rsnews via JNI) instead of an HTTP
 * backend: the app is self-contained and needs no server running.
 */
class NewsRepository {

    private val json = Json {
        ignoreUnknownKeys = true
        explicitNulls = false
        isLenient = true
    }

    suspend fun feed(category: String, query: String): Result<Feed> = runCatching {
        withContext(Dispatchers.IO) {
            json.decodeFromString<Feed>(
                RsnewsEngine.nativeFeed(category, query.trim(), FEED_LIMIT),
            )
        }
    }

    suspend fun article(id: String): Result<Article> = runCatching {
        withContext(Dispatchers.IO) {
            json.decodeFromString<Article>(RsnewsEngine.nativeArticle(id))
        }
    }

    private companion object {
        const val FEED_LIMIT = 60
    }
}
