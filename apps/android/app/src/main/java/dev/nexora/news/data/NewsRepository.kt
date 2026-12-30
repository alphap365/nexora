package dev.nexora.news.data

import dev.nexora.core.Article as RustArticle
import dev.nexora.core.Category as RustCategory
import dev.nexora.core.Feed as RustFeed
import dev.nexora.core.article as rustArticle
import dev.nexora.core.feed as rustFeed
import dev.nexora.core.refresh as rustRefresh
import dev.nexora.news.data.model.Article
import dev.nexora.news.data.model.Category
import dev.nexora.news.data.model.Feed
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/**
 * Talks to the embedded Rust engine through the generated UniFFI
 * bindings (`dev.nexora.core`, backed by libnexora_core.so) instead of
 * an HTTP backend: the app is self-contained and needs no server
 * running. Generated records are mapped onto the UI models here so the
 * screens stay decoupled from the bindings.
 */
class NewsRepository {

    suspend fun feed(category: String, query: String): Result<Feed> = runCatching {
        withContext(Dispatchers.IO) {
            rustFeed(category, query.trim(), FEED_LIMIT.toUInt()).toModel()
        }
    }

    suspend fun article(id: String): Result<Article> = runCatching {
        withContext(Dispatchers.IO) {
            rustArticle(id)?.toModel() ?: throw NoSuchElementException("Article not found")
        }
    }

    /** Force the engine to re-fetch every feed now (pull-to-refresh). */
    suspend fun refresh(): Result<Unit> = runCatching {
        withContext(Dispatchers.IO) { rustRefresh() }
    }

    private fun RustArticle.toModel() = Article(
        id = id,
        title = title,
        summary = summary,
        body = body,
        source = source,
        category = category,
        categoryLabel = categoryLabel,
        url = url,
        image = image,
        publishedAt = publishedAt,
        readMinutes = readMinutes.toInt(),
    )

    private fun RustCategory.toModel() = Category(
        id = id,
        label = label,
        count = count.toInt(),
    )

    private fun RustFeed.toModel() = Feed(
        articles = articles.map { it.toModel() },
        total = total.toInt(),
        updatedAt = updatedAt,
        categories = categories.map { it.toModel() },
        live = live,
    )

    private companion object {
        const val FEED_LIMIT = 60
    }
}
