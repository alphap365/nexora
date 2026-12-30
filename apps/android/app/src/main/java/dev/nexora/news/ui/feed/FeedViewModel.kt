package dev.nexora.news.ui.feed

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.nexora.news.data.AccountStore
import dev.nexora.news.data.AuthClient
import dev.nexora.news.data.NewsRepository
import dev.nexora.news.data.ServiceLocator
import dev.nexora.news.data.SyncPayload
import dev.nexora.news.data.model.Article
import dev.nexora.news.data.model.Category
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

const val SAVED_CATEGORY = "saved"

data class AccountUiState(
    val username: String? = null,
    val baseUrl: String = AccountStore.DEFAULT_BASE_URL,
    val busy: Boolean = false,
    val error: String? = null,
    val synced: Boolean = false,
)

data class FeedUiState(
    val articles: List<Article> = emptyList(),
    val categories: List<Category> = emptyList(),
    val selectedCategory: String = "top",
    val query: String = "",
    val loading: Boolean = true,
    val error: String? = null,
    val updatedAt: String? = null,
    val live: Boolean = false,
    val total: Int = 0,
    val bookmarkedIds: Set<String> = emptySet(),
    val bookmarkCount: Int = 0,
    val recentSearches: List<String> = emptyList(),
) {
    val leadArticle: Article?
        get() = if (query.isBlank()) articles.firstOrNull() else null

    val remaining: List<Article>
        get() = if (leadArticle != null) articles.drop(1) else articles
}

class FeedViewModel : ViewModel() {

    private val repository: NewsRepository = ServiceLocator.repository

    private val _state = MutableStateFlow(FeedUiState())
    val state: StateFlow<FeedUiState> = _state.asStateFlow()

    private val _account = MutableStateFlow(
        AccountUiState(
            username = ServiceLocator.accounts.account.value?.username,
            baseUrl = ServiceLocator.accounts.account.value?.baseUrl
                ?: AccountStore.DEFAULT_BASE_URL,
        ),
    )
    val accountState: StateFlow<AccountUiState> = _account.asStateFlow()

    /** True once a pull-merge with the server completed this session. */
    @Volatile
    private var syncReady = false

    private var searchJob: Job? = null

    init {
        // Keep bookmark indicators/count and the Saved list live even
        // when toggled from the article screen.
        viewModelScope.launch {
            ServiceLocator.bookmarks.bookmarks.collect { list ->
                val ids = list.map { it.id }.toSet()
                _state.update { cur ->
                    if (cur.selectedCategory == SAVED_CATEGORY && cur.query.isBlank()) {
                        cur.copy(
                            bookmarkedIds = ids,
                            bookmarkCount = list.size,
                            articles = list,
                            total = list.size,
                            loading = false,
                            error = null,
                        )
                    } else {
                        cur.copy(bookmarkedIds = ids, bookmarkCount = list.size)
                    }
                }
                if (syncReady) pushSyncNow()
            }
        }
        viewModelScope.launch {
            ServiceLocator.recents.recent.collect { list ->
                _state.update { it.copy(recentSearches = list) }
                if (syncReady) pushSyncNow()
            }
        }
        viewModelScope.launch {
            ServiceLocator.accounts.account.collect { acc ->
                _account.update {
                    it.copy(
                        username = acc?.username,
                        baseUrl = acc?.baseUrl ?: it.baseUrl,
                    )
                }
            }
        }
        // Returning user: pull + merge server state before pushing.
        if (ServiceLocator.accounts.account.value != null) {
            viewModelScope.launch { pullAndMerge() }
        }
        load(clear = true)
    }

    fun login(username: String, password: String, baseUrl: String) =
        authenticate(register = false, username, password, baseUrl)

    fun register(username: String, password: String, baseUrl: String) =
        authenticate(register = true, username, password, baseUrl)

    fun logout() {
        val acc = ServiceLocator.accounts.account.value
        ServiceLocator.accounts.clear()
        syncReady = false
        _account.update { it.copy(username = null, busy = false, error = null, synced = false) }
        if (acc != null) {
            viewModelScope.launch(Dispatchers.IO) {
                AuthClient.logout(acc.baseUrl, acc.token)
            }
        }
    }

    private fun authenticate(register: Boolean, username: String, password: String, baseUrl: String) {
        _account.update { it.copy(busy = true, error = null, baseUrl = baseUrl) }
        viewModelScope.launch {
            val result = runCatching {
                withContext(Dispatchers.IO) {
                    val resp = if (register) {
                        AuthClient.register(baseUrl, username, password)
                    } else {
                        AuthClient.login(baseUrl, username, password)
                    }
                    ServiceLocator.accounts.save(resp.token, resp.username, baseUrl)
                    resp
                }
            }
            result.fold(
                onSuccess = { pullAndMerge() },
                onFailure = { e ->
                    _account.update { it.copy(busy = false, error = e.message) }
                },
            )
        }
    }

    private suspend fun pullAndMerge() {
        val acc = ServiceLocator.accounts.account.value
        if (acc == null) {
            _account.update { it.copy(busy = false) }
            return
        }
        runCatching {
            withContext(Dispatchers.IO) { AuthClient.pullSync(acc.baseUrl, acc.token) }
        }.fold(
            onSuccess = { remote ->
                ServiceLocator.bookmarks.mergeFromServer(remote.bookmarks)
                ServiceLocator.recents.mergeFromServer(remote.recent_searches)
                syncReady = true
                _account.update {
                    it.copy(username = acc.username, busy = false, error = null, synced = true)
                }
                pushSyncNow()
            },
            onFailure = { e ->
                _account.update {
                    it.copy(busy = false, error = "Signed in, but sync failed: ${e.message}")
                }
            },
        )
    }

    private suspend fun pushSyncNow() {
        val acc = ServiceLocator.accounts.account.value ?: return
        runCatching {
            withContext(Dispatchers.IO) {
                AuthClient.pushSync(
                    acc.baseUrl,
                    acc.token,
                    SyncPayload(
                        bookmarks = ServiceLocator.bookmarks.bookmarks.value,
                        recent_searches = ServiceLocator.recents.recent.value,
                    ),
                )
            }
        }
    }

    fun selectCategory(id: String) {
        if (_state.value.selectedCategory == id) return
        _state.update { it.copy(selectedCategory = id) }
        load(clear = true)
    }

    fun onQueryChange(value: String) {
        _state.update { it.copy(query = value) }
        searchJob?.cancel()
        searchJob = viewModelScope.launch {
            delay(300)
            load(clear = true)
        }
    }

    fun clearQuery() {
        _state.update { it.copy(query = "") }
        load(clear = true)
    }

    fun clearRecentSearches() {
        ServiceLocator.recents.clear()
    }

    fun toggleBookmark(article: Article) {
        ServiceLocator.bookmarks.toggle(article)
    }

    fun retry() = load(clear = true)

    fun refresh() {
        if (_state.value.selectedCategory == SAVED_CATEGORY) {
            load(clear = false)
            return
        }
        viewModelScope.launch {
            repository.refresh()
            load(clear = false)
        }
    }

    private fun load(clear: Boolean) {
        viewModelScope.launch {
            val snapshot = _state.value

            // "Saved" is a local pseudo-topic: no engine call, and it
            // also honours the search box by filtering the saved list.
            if (snapshot.selectedCategory == SAVED_CATEGORY) {
                val saved = ServiceLocator.bookmarks.bookmarks.value
                val needle = snapshot.query.trim().lowercase()
                val filtered = if (needle.isEmpty()) {
                    saved
                } else {
                    saved.filter {
                        needle in it.title.lowercase() ||
                            needle in it.summary.lowercase() ||
                            needle in it.source.lowercase()
                    }
                }
                _state.update {
                    it.copy(
                        loading = false,
                        error = null,
                        articles = filtered,
                        total = filtered.size,
                    )
                }
                return@launch
            }

            _state.update {
                it.copy(
                    loading = true,
                    error = null,
                    articles = if (clear) emptyList() else it.articles,
                )
            }
            repository.feed(snapshot.selectedCategory, snapshot.query)
                .onSuccess { feed ->
                    if (snapshot.query.isNotBlank()) {
                        ServiceLocator.recents.add(snapshot.query)
                    }
                    _state.update { current ->
                        current.copy(
                            articles = feed.articles,
                            categories = feed.categories.ifEmpty { current.categories },
                            total = feed.total,
                            updatedAt = feed.updatedAt,
                            live = feed.live,
                            loading = false,
                            error = null,
                        )
                    }
                }
                .onFailure { failure ->
                    _state.update {
                        it.copy(
                            loading = false,
                            error = failure.message ?: "The newsroom is unreachable.",
                        )
                    }
                }
        }
    }
}
