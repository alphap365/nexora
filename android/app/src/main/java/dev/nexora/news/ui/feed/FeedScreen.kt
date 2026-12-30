package dev.nexora.news.ui.feed

import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.AccountCircle
import androidx.compose.material.icons.filled.ArrowBack
import androidx.compose.material.icons.filled.Bookmark
import androidx.compose.material.icons.filled.BookmarkBorder
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.outlined.Refresh
import androidx.compose.material.icons.outlined.Search
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilledIconButton
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.TextButton
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.material3.Text
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import coil.compose.AsyncImage
import dev.nexora.news.data.model.Article
import dev.nexora.news.data.model.Category
import dev.nexora.news.ui.theme.Accent
import dev.nexora.news.ui.theme.AccentTint
import dev.nexora.news.ui.theme.Ink
import dev.nexora.news.ui.theme.InkSoft
import dev.nexora.news.ui.theme.Line
import dev.nexora.news.ui.theme.Muted
import dev.nexora.news.ui.theme.Paper
import dev.nexora.news.ui.theme.PaperDeep
import dev.nexora.news.ui.theme.PaperWhite
import dev.nexora.news.ui.theme.NexoraTypography
import dev.nexora.news.util.TimeFormat

private val TOPIC_TITLES = mapOf(
    "top" to "Latest dispatches",
    "world" to "World",
    "tech" to "Technology",
    "science" to "Science",
    "business" to "Business",
    "culture" to "Culture",
    "saved" to "Saved stories",
)

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun FeedScreen(onOpenArticle: (String) -> Unit, viewModel: FeedViewModel = viewModel()) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val account by viewModel.accountState.collectAsStateWithLifecycle()
    var searchOpen by remember { androidx.compose.runtime.mutableStateOf(false) }
    var showAccount by remember { androidx.compose.runtime.mutableStateOf(false) }

    if (showAccount) {
        AccountDialog(
            state = account,
            onDismiss = { showAccount = false },
            onLogin = { user, pass, base -> viewModel.login(user, pass, base) },
            onRegister = { user, pass, base -> viewModel.register(user, pass, base) },
            onLogout = { viewModel.logout() },
        )
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(Paper)
            .systemBarsPadding(),
    ) {
        Masthead(
            searchOpen = searchOpen,
            onSearchToggle = { searchOpen = !searchOpen },
            onRefresh = { viewModel.refresh() },
            onAccountClick = { showAccount = true },
            signedIn = account.username != null,
            dateline = remember { android.text.format.DateFormat.format("EEEE, MMMM d", java.util.Calendar.getInstance()).toString() },
        )
        if (searchOpen) {
            SearchField(
                value = state.query,
                onValueChange = { viewModel.onQueryChange(it) },
                onClear = { searchOpen = false; viewModel.clearQuery() },
            )
        }
        if (searchOpen && state.query.isBlank() && state.recentSearches.isNotEmpty()) {
            RecentSearchRow(
                recent = state.recentSearches,
                onPick = { viewModel.onQueryChange(it) },
                onClear = { viewModel.clearRecentSearches() },
            )
        }
        Spacer(Modifier.height(14.dp))
        TopicRow(
            categories = state.categories + Category(SAVED_CATEGORY, "Saved", state.bookmarkCount),
            selected = state.selectedCategory,
            onSelect = { viewModel.selectCategory(it) },
        )
        HorizontalDivider(color = Line)
        PullToRefreshBox(
            isRefreshing = state.loading,
            onRefresh = { viewModel.refresh() },
            modifier = Modifier.weight(1f),
        ) {
            Box(Modifier.fillMaxSize()) {
            when {
                state.loading && state.articles.isEmpty() -> FeedSkeleton()
                state.error != null && state.articles.isEmpty() -> ErrorPane(
                    message = state.error!!,
                    onRetry = { viewModel.retry() },
                )
                state.articles.isEmpty() -> EmptyPane(
                    query = state.query,
                    onClear = { viewModel.clearQuery() },
                )
                else -> FeedList(
                    state = state,
                    onOpenArticle = onOpenArticle,
                    onToggleBookmark = { viewModel.toggleBookmark(it) },
                )
            }
            }
        }
    }
}

@Composable
fun AccountDialog(
    state: AccountUiState,
    onDismiss: () -> Unit,
    onLogin: (String, String, String) -> Unit,
    onRegister: (String, String, String) -> Unit,
    onLogout: () -> Unit,
) {
    var user by remember { androidx.compose.runtime.mutableStateOf("") }
    var pass by remember { androidx.compose.runtime.mutableStateOf("") }
    var base by remember(state.baseUrl) { androidx.compose.runtime.mutableStateOf(state.baseUrl) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("Nexora account") },
        text = {
            Column {
                if (state.username != null) {
                    Text("Signed in as ${state.username}.")
                    Text("Bookmarks and recent searches sync across devices.")
                    if (state.synced) {
                        Text("Sync on — changes push automatically.")
                    }
                } else {
                    Text("Sign in to sync bookmarks and recent searches across devices.")
                    Spacer(Modifier.height(10.dp))
                    OutlinedTextField(
                        value = user,
                        onValueChange = { user = it },
                        label = { Text("Username") },
                        singleLine = true,
                    )
                    Spacer(Modifier.height(8.dp))
                    OutlinedTextField(
                        value = pass,
                        onValueChange = { pass = it },
                        label = { Text("Password") },
                        singleLine = true,
                        visualTransformation = PasswordVisualTransformation(),
                    )
                    Spacer(Modifier.height(8.dp))
                    OutlinedTextField(
                        value = base,
                        onValueChange = { base = it },
                        label = { Text("Server URL") },
                        singleLine = true,
                    )
                    TextButton(onClick = { onRegister(user, pass, base) }) {
                        Text("Create account instead")
                    }
                }
                if (state.busy) {
                    Spacer(Modifier.height(10.dp))
                    CircularProgressIndicator(modifier = Modifier.size(24.dp))
                }
                state.error?.let { error ->
                    Spacer(Modifier.height(10.dp))
                    Text(error, color = Accent)
                }
            }
        },
        confirmButton = {
            if (state.username != null) {
                TextButton(onClick = onLogout, enabled = !state.busy) { Text("Sign out") }
            } else {
                TextButton(
                    onClick = { onLogin(user, pass, base) },
                    enabled = !state.busy && user.isNotBlank() && pass.isNotBlank(),
                ) { Text("Sign in") }
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text("Close") }
        },
    )
}

@Composable
fun Masthead(
    searchOpen: Boolean,
    onSearchToggle: () -> Unit,
    onRefresh: () -> Unit,
    onAccountClick: () -> Unit,
    signedIn: Boolean,
    dateline: String,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 20.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = "NEXORA",
            style = MaterialTheme.typography.displaySmall,
            color = Ink,
        )
        Text(
            text = ".",
            style = MaterialTheme.typography.displaySmall.copy(fontSize = 22.sp),
            color = Accent,
        )
        Spacer(Modifier.weight(1f))
        FilledIconButton(
            onClick = onAccountClick,
            colors = IconButtonDefaults.filledIconButtonColors(
                containerColor = PaperDeep,
                contentColor = if (signedIn) Accent else Ink,
            ),
        ) {
            Icon(
                imageVector = Icons.Filled.AccountCircle,
                contentDescription = "Account",
                modifier = Modifier.size(20.dp),
            )
        }
        Spacer(Modifier.width(8.dp))
        FilledIconButton(
            onClick = onSearchToggle,
            colors = IconButtonDefaults.filledIconButtonColors(
                containerColor = PaperDeep,
                contentColor = if (searchOpen) Ink else InkSoft,
            ),
        ) {
            Icon(
                imageVector = Icons.Outlined.Search,
                contentDescription = "Search",
                modifier = Modifier.size(20.dp),
            )
        }
        Spacer(Modifier.width(8.dp))
        FilledIconButton(
            onClick = onRefresh,
            colors = IconButtonDefaults.filledIconButtonColors(
                containerColor = PaperDeep,
                contentColor = InkSoft,
            ),
        ) {
            Icon(
                imageVector = Icons.Outlined.Refresh,
                contentDescription = "Refresh",
                modifier = Modifier.size(20.dp),
            )
        }
    }
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 20.dp, vertical = 0.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = dateline.uppercase(),
            style = MaterialTheme.typography.labelSmall,
            color = Muted,
        )
        Spacer(Modifier.weight(1f))
        if (searchOpen) {
            IconButton(onClick = onSearchToggle) {
                Icon(
                    imageVector = Icons.Filled.Close,
                    contentDescription = "Close search",
                    tint = Muted,
                    modifier = Modifier.size(20.dp),
                )
            }
        }
    }
}

@Composable
fun SearchField(value: String, onValueChange: (String) -> Unit, onClear: () -> Unit) {
    val focusRequester = remember { FocusRequester() }
    LaunchedEffect(Unit) { focusRequester.requestFocus() }
    BasicTextField(
        value = value,
        onValueChange = onValueChange,
        singleLine = true,
        textStyle = MaterialTheme.typography.bodyMedium.copy(color = Ink),
        cursorBrush = SolidColor(Accent),
        modifier = Modifier
            .fillMaxWidth()
            .height(48.dp)
            .focusRequester(focusRequester),
        decorationBox = { innerTextField ->
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(52.dp)
                    .clip(RoundedCornerShape(999.dp))
                    .background(PaperDeep)
                    .border(1.dp, Line, RoundedCornerShape(999.dp))
                    .padding(horizontal = 16.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(
                    imageVector = Icons.Outlined.Search,
                    contentDescription = null,
                    tint = Muted,
                    modifier = Modifier.size(18.dp),
                )
                Spacer(Modifier.width(10.dp))
                Box(Modifier.weight(1f)) {
                    if (value.isEmpty()) {
                        Text(
                            text = "Search headlines, sources…",
                            style = MaterialTheme.typography.bodyMedium,
                            color = Muted.copy(alpha = 0.7f),
                        )
                    }
                    innerTextField()
                }
                if (value.isNotEmpty()) {
                    IconButton(
                        onClick = onClear,
                        modifier = Modifier
                            .height(48.dp)
                            .width(48.dp),
                    ) {
                        Icon(
                            imageVector = Icons.Filled.Close,
                            contentDescription = "Clear search",
                            tint = Accent,
                            modifier = Modifier.size(18.dp),
                        )
                    }
                }
            }
        },
    )
}

@Composable
fun RecentSearchRow(recent: List<String>, onPick: (String) -> Unit, onClear: () -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 20.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = "RECENT",
            style = MaterialTheme.typography.labelSmall,
            color = Muted,
        )
        Spacer(Modifier.width(10.dp))
        LazyRow(
            modifier = Modifier.weight(1f),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            items(recent, key = { it }) { query ->
                Row(
                    modifier = Modifier
                        .clip(RoundedCornerShape(999.dp))
                        .border(1.dp, Line, RoundedCornerShape(999.dp))
                        .clickable { onPick(query) }
                        .padding(horizontal = 12.dp, vertical = 6.dp),
                ) {
                    Text(
                        text = query,
                        style = MaterialTheme.typography.labelMedium,
                        color = InkSoft,
                    )
                }
            }
        }
        Text(
            text = "Clear",
            style = MaterialTheme.typography.labelSmall.copy(
                textDecoration = androidx.compose.ui.text.style.TextDecoration.Underline,
            ),
            color = Accent,
            modifier = Modifier
                .clickable { onClear() }
                .padding(6.dp),
        )
    }
}

@Composable
fun TopicRow(categories: List<Category>, selected: String, onSelect: (String) -> Unit) {
    LazyRow(
        contentPadding = PaddingValues(horizontal = 20.dp),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        modifier = Modifier.fillMaxWidth(),
    ) {
        items(categories, key = { it.id }) { category ->
            val active = category.id == selected
            Row(
                modifier = Modifier
                    .clip(RoundedCornerShape(999.dp))
                    .background(
                        if (active) Ink else Color.Transparent,
                    )
                    .then(
                        if (active) Modifier
                        else Modifier
                            .height(34.dp)
                            .border(1.dp, Line, RoundedCornerShape(999.dp)),
                    )
                    .clickable { onSelect(category.id) }
                    .padding(horizontal = 14.dp, vertical = 8.dp),
            ) {
                Text(
                    text = category.label.uppercase(),
                    style = MaterialTheme.typography.labelSmall,
                    color = if (active) Paper else Muted,
                )
            }
        }
    }
}

@Composable
fun SectionHead(title: String, meta: String?) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = title,
            style = MaterialTheme.typography.titleLarge,
        )
        Spacer(Modifier.width(12.dp))
        HorizontalDivider(
            modifier = Modifier.weight(1f),
            color = Line,
        )
        if (meta != null) {
            Spacer(Modifier.width(12.dp))
            Text(
                text = meta.uppercase(),
                style = MaterialTheme.typography.labelSmall,
                color = Muted,
            )
        }
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun FeedList(
    state: FeedUiState,
    onOpenArticle: (String) -> Unit,
    onToggleBookmark: (Article) -> Unit,
) {
    LazyColumn(
        contentPadding = PaddingValues(horizontal = 20.dp, vertical = 22.dp),
    ) {
        state.leadArticle?.let { lead ->
            item(key = "hero") {
                Box(Modifier.animateItem()) {
                    Column {
                        HeroCard(
                            lead,
                            isBookmarked = lead.id in state.bookmarkedIds,
                            onToggleBookmark = { onToggleBookmark(lead) },
                        ) { onOpenArticle(lead.id) }
                        Spacer(Modifier.height(30.dp))
                        SectionHead(
                            title = TOPIC_TITLES[state.selectedCategory] ?: "Latest",
                            meta = "${state.total} ${if (state.total == 1) "story" else "stories"}",
                        )
                        Spacer(Modifier.height(18.dp))
                    }
                }
            }
        }
        if (state.leadArticle == null) {
            item(key = "head") {
                SectionHead(
                    title = if (state.query.isBlank())
                        TOPIC_TITLES[state.selectedCategory] ?: "Latest"
                    else
                        "Results for “${state.query}”",
                    meta = null,
                )
                Spacer(Modifier.height(18.dp))
            }
        }
        items(
            items = state.remaining,
            key = { it.id },
        ) { article ->
            Box(Modifier.animateItem()) {
                StoryRow(
                    article,
                    isBookmarked = article.id in state.bookmarkedIds,
                    onToggleBookmark = { onToggleBookmark(article) },
                ) { onOpenArticle(article.id) }
            }
        }
    }
}

/** Small rounded category/source badge shared by feed + article screens. */
@Composable
fun CategoryPill(text: String, filled: Boolean = false) {
    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(999.dp))
            .background(if (filled) Accent else AccentTint)
            .padding(horizontal = 10.dp, vertical = 4.dp),
    ) {
        Text(
            text = text.uppercase(),
            style = MaterialTheme.typography.labelSmall,
            color = if (filled) PaperWhite else Accent,
        )
    }
}

@Composable
fun HeroCard(
    article: Article,
    isBookmarked: Boolean = false,
    onToggleBookmark: () -> Unit = {},
    onClick: () -> Unit,
) {
    Card(
        modifier = Modifier
            .fillMaxWidth()
            .clickable(onClick = onClick),
        shape = RoundedCornerShape(20.dp),
        colors = CardDefaults.cardColors(containerColor = PaperWhite),
        elevation = CardDefaults.cardElevation(defaultElevation = 0.dp),
        border = BorderStroke(1.dp, Line),
    ) {
        Column {
            ArticleMedia(
                article,
                modifier = Modifier
                    .fillMaxWidth()
                    .aspectRatio(16f / 7f),
            )
            Column(Modifier.padding(18.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    CategoryPill("Lead story")
                    Spacer(Modifier.width(8.dp))
                    Text(
                        text = if (article.source.isNotBlank())
                            article.source.uppercase()
                        else
                            "NEWS",
                        style = MaterialTheme.typography.labelSmall,
                        color = Muted,
                    )
                    Spacer(Modifier.weight(1f))
                    IconButton(onClick = onToggleBookmark, modifier = Modifier.size(36.dp)) {
                        Icon(
                            imageVector = if (isBookmarked) Icons.Filled.Bookmark else Icons.Filled.BookmarkBorder,
                            contentDescription = if (isBookmarked) "Remove bookmark" else "Bookmark",
                            tint = if (isBookmarked) Accent else Muted,
                            modifier = Modifier.size(20.dp),
                        )
                    }
                }
                Spacer(Modifier.height(12.dp))
                Text(
                    text = article.title,
                    style = MaterialTheme.typography.headlineMedium,
                )
                Spacer(Modifier.height(10.dp))
                Text(
                    text = article.summary,
                    style = MaterialTheme.typography.bodyLarge.copy(color = InkSoft),
                    maxLines = 3,
                    overflow = TextOverflow.Ellipsis,
                )
                Spacer(Modifier.height(14.dp))
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        text = "Read the story  →",
                        style = MaterialTheme.typography.labelSmall.copy(
                            textDecoration = androidx.compose.ui.text.style.TextDecoration.Underline,
                        ),
                        color = Accent,
                    )
                    Spacer(Modifier.weight(1f))
                    Text(
                        text = "${TimeFormat.ago(article.publishedAt)} · ${article.readMinutes} min read",
                        style = MaterialTheme.typography.labelSmall,
                        color = Muted,
                    )
                }
            }
        }
    }
}

@Composable
fun StoryRow(
    article: Article,
    isBookmarked: Boolean = false,
    onToggleBookmark: () -> Unit = {},
    onClick: () -> Unit,
) {
    Card(
        modifier = Modifier
            .fillMaxWidth()
            .padding(bottom = 12.dp)
            .clickable(onClick = onClick),
        shape = RoundedCornerShape(16.dp),
        colors = CardDefaults.cardColors(containerColor = PaperWhite),
        elevation = CardDefaults.cardElevation(defaultElevation = 0.dp),
        border = BorderStroke(1.dp, Line),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(14.dp),
            horizontalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Column(modifier = Modifier.weight(1f)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    CategoryPill(article.categoryLabel.ifBlank { "News" })
                    Spacer(Modifier.width(8.dp))
                    Text(
                        text = article.source.ifBlank { "NEWS" }.uppercase(),
                        style = MaterialTheme.typography.labelSmall,
                        color = Muted,
                    )
                }
                Spacer(Modifier.height(6.dp))
                Text(
                    text = article.title,
                    style = MaterialTheme.typography.titleMedium,
                    maxLines = 3,
                    overflow = TextOverflow.Ellipsis,
                )
                Spacer(Modifier.height(8.dp))
                Text(
                    text = "${article.source.ifBlank { "NEWS" }} · ${TimeFormat.ago(article.publishedAt)} · ${article.readMinutes} min read",
                    style = MaterialTheme.typography.labelSmall,
                    color = Muted,
                )
            }
            Column(horizontalAlignment = Alignment.End) {
                ArticleMedia(
                    article,
                    modifier = Modifier
                        .width(104.dp)
                        .aspectRatio(1.15f),
                )
                IconButton(onClick = onToggleBookmark, modifier = Modifier.size(36.dp)) {
                    Icon(
                        imageVector = if (isBookmarked) Icons.Filled.Bookmark else Icons.Filled.BookmarkBorder,
                        contentDescription = if (isBookmarked) "Remove bookmark" else "Bookmark",
                        tint = if (isBookmarked) Accent else Muted,
                        modifier = Modifier.size(20.dp),
                    )
                }
            }
        }
    }
}

@Composable
fun ArticleMedia(article: Article, modifier: Modifier = Modifier) {
    val hue = remember(article.id) { hueOf(article.id) }
    // Calm desaturated placeholders (no garish blocks): near-white tint
    // wash + the source initial while the real image loads / if none.
    val start = remember(hue) { Color.hsl(hue, 0.22f, 0.93f) }
    val end = remember(hue) { Color.hsl((hue + 36f) % 360f, 0.18f, 0.85f) }
    Box(
        modifier = modifier
            .clip(RoundedCornerShape(18.dp))
            .background(Brush.linearGradient(listOf(start, end))),
        contentAlignment = Alignment.Center,
    ) {
        val image = article.image
        if (!image.isNullOrBlank()) {
            AsyncImage(
                model = image,
                contentDescription = null,
                contentScale = androidx.compose.ui.layout.ContentScale.Crop,
                modifier = Modifier.fillMaxSize(),
            )
        } else {
            Text(
                text = article.source.ifBlank { "N" }.first().uppercase(),
                style = MaterialTheme.typography.titleLarge,
                color = Ink.copy(alpha = 0.35f),
            )
        }
    }
}

private fun hueOf(id: String): Float {
    var hash = 0
    for (char in id) hash = (hash * 31 + char.code) % 360
    return hash.toFloat()
}

@Composable
fun FeedSkeleton() {
    val infiniteTransition = rememberInfiniteTransition(label = "shimmer")
    val alpha by infiniteTransition.animateFloat(
        initialValue = 0.06f,
        targetValue = 0.13f,
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = 900),
            repeatMode = RepeatMode.Reverse,
        ),
        label = "shimmer",
    )
    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 20.dp, vertical = 22.dp),
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .aspectRatio(16f / 10f)
                .clip(RoundedCornerShape(20.dp))
                .background(Ink.copy(alpha = alpha)),
        )
        Spacer(Modifier.height(18.dp))
        repeat(3) {
            Box(
                modifier = Modifier
                    .fillMaxWidth(0.9f)
                    .height(16.dp)
                    .clip(RoundedCornerShape(4.dp))
                    .background(Ink.copy(alpha = alpha)),
            )
            Spacer(Modifier.height(10.dp))
            Box(
                modifier = Modifier
                    .fillMaxWidth(0.6f)
                    .height(12.dp)
                    .clip(RoundedCornerShape(4.dp))
                    .background(Ink.copy(alpha = alpha)),
            )
            Spacer(Modifier.height(24.dp))
        }
    }
}

@Composable
fun ErrorPane(message: String, onRetry: () -> Unit) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(24.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        Text(
            text = "The newsroom is unreachable",
            style = MaterialTheme.typography.titleLarge,
            color = Ink,
        )
        Spacer(Modifier.height(10.dp))
        Text(
            text = message,
            style = MaterialTheme.typography.bodyMedium,
            color = Muted,
        )
        Spacer(Modifier.height(20.dp))
        Text(
            text = "Retry",
            modifier = Modifier.clickable { onRetry() },
            style = MaterialTheme.typography.labelSmall.copy(
                textDecoration = androidx.compose.ui.text.style.TextDecoration.Underline,
            ),
            color = Accent,
        )
    }
}

@Composable
fun EmptyPane(query: String, onClear: () -> Unit) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(24.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        Text(
            text = if (query.isNotBlank())
                "Nothing matches “$query”"
            else
                "No stories in this topic yet",
            style = MaterialTheme.typography.titleLarge,
            color = Ink,
        )
        Spacer(Modifier.height(10.dp))
        Text(
            text = if (query.isNotBlank())
                "Try a broader word, or browse another topic above."
            else
                "Pull the latest edition from the newsroom and try again.",
            style = MaterialTheme.typography.bodyMedium,
            color = Muted,
        )
        Spacer(Modifier.height(20.dp))
        Text(
            text = "Refresh edition",
            modifier = Modifier.clickable { onClear() },
            style = MaterialTheme.typography.labelSmall.copy(
                textDecoration = androidx.compose.ui.text.style.TextDecoration.Underline,
            ),
            color = Accent,
        )
    }
}
