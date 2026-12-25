package dev.nexora.news.data

import android.content.Context

/**
 * Minimal manual dependency graph - no Hilt in a demo this size.
 * [init] must be called once from MainActivity before setContent;
 * the repository is backed by the embedded Rust engine (JNI).
 */
object ServiceLocator {

    lateinit var repository: NewsRepository
        private set

    lateinit var bookmarks: BookmarkStore
        private set

    lateinit var recents: RecentSearchesStore
        private set

    lateinit var accounts: AccountStore
        private set

    @Synchronized
    fun init(context: Context) {
        if (::repository.isInitialized) return
        val app = context.applicationContext
        repository = NewsRepository()
        bookmarks = BookmarkStore(app)
        recents = RecentSearchesStore(app)
        accounts = AccountStore(app)
    }
}
