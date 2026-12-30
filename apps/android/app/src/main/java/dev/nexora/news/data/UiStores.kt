package dev.nexora.news.data

import android.content.Context
import dev.nexora.news.data.model.Article
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.serialization.decodeFromString
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json

private val storeJson = Json {
    ignoreUnknownKeys = true
    explicitNulls = false
    isLenient = true
}

/**
 * Locally saved stories ("Saved" topic). Articles are persisted whole
 * (headline, summary, body snapshot) so the saved list works offline and
 * survives feed refreshes. Backed by SharedPreferences; exposed as a
 * StateFlow so the feed and article screens stay in sync.
 */
class BookmarkStore(context: Context) {

    private val prefs = context.applicationContext
        .getSharedPreferences("nexora_bookmarks", Context.MODE_PRIVATE)

    private val _bookmarks = MutableStateFlow(loadFromPrefs())
    val bookmarks: StateFlow<List<Article>> = _bookmarks.asStateFlow()

    fun isBookmarked(id: String): Boolean = _bookmarks.value.any { it.id == id }

    fun toggle(article: Article) {
        _bookmarks.value = if (isBookmarked(article.id)) {
            _bookmarks.value.filterNot { it.id == article.id }
        } else {
            listOf(article) + _bookmarks.value
        }
        persist()
    }

    /** Union with the server copy (server first, then local extras). */
    fun mergeFromServer(server: List<Article>) {
        val serverIds = server.map { it.id }.toSet()
        _bookmarks.value = server + _bookmarks.value.filterNot { it.id in serverIds }
        persist()
    }

    private fun loadFromPrefs(): List<Article> = runCatching {
        val raw = prefs.getString("list", null) ?: return emptyList()
        storeJson.decodeFromString<List<Article>>(raw)
    }.getOrDefault(emptyList())

    private fun persist() {
        prefs.edit().putString("list", storeJson.encodeToString(_bookmarks.value)).apply()
    }
}

/** Most-recent search queries (max 5, newest first) for the search field. */
class RecentSearchesStore(context: Context) {

    private val prefs = context.applicationContext
        .getSharedPreferences("nexora_recent_searches", Context.MODE_PRIVATE)

    private val _recent = MutableStateFlow(loadFromPrefs())
    val recent: StateFlow<List<String>> = _recent.asStateFlow()

    fun add(query: String) {
        val q = query.trim()
        if (q.isBlank()) return
        val next = (listOf(q) + _recent.value.filterNot { it.equals(q, ignoreCase = true) })
            .take(MAX_RECENT)
        if (next != _recent.value) {
            _recent.value = next
            persist()
        }
    }

    fun clear() {
        _recent.value = emptyList()
        persist()
    }

    /** Union with the server copy (server first, then local extras). */
    fun mergeFromServer(server: List<String>) {
        val merged = (server + _recent.value.filterNot { local ->
            server.any { it.equals(local, ignoreCase = true) }
        }).take(MAX_RECENT)
        _recent.value = merged
        persist()
    }

    private fun loadFromPrefs(): List<String> = runCatching {
        val raw = prefs.getString("list", null) ?: return emptyList()
        storeJson.decodeFromString<List<String>>(raw)
    }.getOrDefault(emptyList())

    private fun persist() {
        prefs.edit().putString("list", storeJson.encodeToString(_recent.value)).apply()
    }

    private companion object {
        const val MAX_RECENT = 5
    }
}

/** Signed-in account + bearer token for the sync backend, persisted locally. */
data class AccountState(
    val token: String,
    val username: String,
    val baseUrl: String,
)

class AccountStore(context: Context) {

    private val prefs = context.applicationContext
        .getSharedPreferences("nexora_account", Context.MODE_PRIVATE)

    private val _account = MutableStateFlow(loadFromPrefs())
    val account: StateFlow<AccountState?> = _account.asStateFlow()

    fun save(token: String, username: String, baseUrl: String) {
        _account.value = AccountState(token, username, baseUrl.trimEnd('/'))
        prefs.edit()
            .putString("token", token)
            .putString("username", username)
            .putString("base_url", baseUrl.trimEnd('/'))
            .apply()
    }

    fun clear() {
        _account.value = null
        prefs.edit().clear().apply()
    }

    private fun loadFromPrefs(): AccountState? {
        val token = prefs.getString("token", null) ?: return null
        val username = prefs.getString("username", null) ?: return null
        val baseUrl = prefs.getString("base_url", null) ?: DEFAULT_BASE_URL
        return AccountState(token, username, baseUrl)
    }

    companion object {
        /** Backend reachable from an emulator; edit in the account dialog for a device. */
        const val DEFAULT_BASE_URL = "http://10.0.2.2:8000"
    }
}
