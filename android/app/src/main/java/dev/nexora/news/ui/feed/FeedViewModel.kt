package dev.nexora.news.ui.feed

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.nexora.news.data.NewsRepository
import dev.nexora.news.data.ServiceLocator
import dev.nexora.news.data.model.Article
import dev.nexora.news.data.model.Category
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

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

    private var searchJob: Job? = null

    init {
        load(clear = true)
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

    fun retry() = load(clear = true)
    fun refresh() = load(clear = false)

    private fun load(clear: Boolean) {
        viewModelScope.launch {
            val snapshot = _state.value
            _state.update {
                it.copy(
                    loading = true,
                    error = null,
                    articles = if (clear) emptyList() else it.articles,
                )
            }
            repository.feed(snapshot.selectedCategory, snapshot.query)
                .onSuccess { feed ->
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
