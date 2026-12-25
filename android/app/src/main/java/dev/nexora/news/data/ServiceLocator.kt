package dev.nexora.news.data

/**
 * Minimal manual dependency graph - no Hilt in a demo this size.
 * The repository is backed by the embedded Rust engine (JNI), so there
 * is no network client to configure here.
 */
object ServiceLocator {
    val repository: NewsRepository = NewsRepository()
}
