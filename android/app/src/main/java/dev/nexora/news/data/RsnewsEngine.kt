package dev.nexora.news.data

/**
 * JNI bridge to the embedded Rust engine (nexora-core + rsnews, shipped
 * as libnexora_core.so). No HTTP endpoint is involved: the first call
 * fetches the feeds on-device, later calls serve the in-process cache.
 * All functions block — call them off the main thread (the repository
 * uses Dispatchers.IO) and never from composition directly.
 */
object RsnewsEngine {

    init {
        System.loadLibrary("nexora_core")
    }

    /** `GET /api/articles` equivalent, as JSON. */
    external fun nativeFeed(category: String, query: String, limit: Int): String

    /** `GET /api/articles/{id}` equivalent, as JSON; "" when not found. */
    external fun nativeArticle(id: String): String
}
