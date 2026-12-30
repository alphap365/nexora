package dev.nexora.news.ui.article

import android.content.Intent
import android.net.Uri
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
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.ArrowBack
import androidx.compose.material.icons.filled.Bookmark
import androidx.compose.material.icons.filled.BookmarkBorder
import androidx.compose.material.icons.filled.Share
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.nexora.news.data.ServiceLocator
import dev.nexora.news.data.model.Article
import dev.nexora.news.ui.feed.ArticleMedia
import dev.nexora.news.ui.feed.CategoryPill
import dev.nexora.news.ui.theme.Accent
import dev.nexora.news.ui.theme.Ink
import dev.nexora.news.ui.theme.InkSoft
import dev.nexora.news.ui.theme.Line
import dev.nexora.news.ui.theme.Muted
import dev.nexora.news.ui.theme.Paper
import dev.nexora.news.ui.theme.PaperWhite
import dev.nexora.news.ui.theme.NexoraTypography
import dev.nexora.news.util.TimeFormat

@Composable
fun ArticleScreen(articleId: String, onBack: () -> Unit) {
    val state = produceState<Article?>(
        initialValue = null,
        articleId,
    ) {
        value = runCatching {
            ServiceLocator.repository.article(articleId).getOrThrow()
        }.getOrNull()
    }

    val article = state.value ?: return@ArticleScreen
    val context = LocalContext.current
    var bookmarked by remember(article.id) {
        mutableStateOf(ServiceLocator.bookmarks.isBookmarked(article.id))
    }
    val share: () -> Unit = {
        val send = Intent(Intent.ACTION_SEND).apply {
            type = "text/plain"
            putExtra(Intent.EXTRA_SUBJECT, article.title)
            putExtra(Intent.EXTRA_TEXT, "${article.title}\n${article.url}")
        }
        runCatching {
            context.startActivity(Intent.createChooser(send, "Share story"))
        }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(Paper)
            .systemBarsPadding(),
    ) {
        TopBar(
            onBack = onBack,
            bookmarked = bookmarked,
            onBookmark = {
                ServiceLocator.bookmarks.toggle(article)
                bookmarked = !bookmarked
            },
            onShare = share,
        )
        Box(modifier = Modifier.weight(1f).verticalScroll(rememberScrollState())) {
            ArticleBody(article)
        }
        if (article.url.isNotBlank()) {
            Button(
                onClick = { openUrl(context, article.url) },
                modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 10.dp).height(52.dp),
                shape = RoundedCornerShape(16.dp),
                colors = ButtonDefaults.buttonColors(containerColor = Ink, contentColor = PaperWhite),
            ) { Text("Read original") }
        }
    }
}

@Composable
private fun TopBar(onBack: () -> Unit, bookmarked: Boolean, onBookmark: () -> Unit, onShare: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        IconButton(onClick = onBack) { Icon(Icons.Filled.ArrowBack, "Back", tint = Ink) }
        Spacer(Modifier.weight(1f))
        IconButton(onClick = onBookmark) {
            Icon(
                if (bookmarked) Icons.Filled.Bookmark else Icons.Filled.BookmarkBorder,
                if (bookmarked) "Remove bookmark" else "Bookmark",
                tint = if (bookmarked) Accent else Ink,
            )
        }
        IconButton(onClick = onShare) { Icon(Icons.Filled.Share, "Share", tint = Ink) }
    }
}

@Composable
private fun ArticleBody(article: Article) {
    Column(Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 8.dp)) {
        if (!article.image.isNullOrBlank()) {
            ArticleMedia(article, Modifier.fillMaxWidth().aspectRatio(4f / 3f))
            Spacer(Modifier.height(20.dp))
        }
        CategoryPill(article.categoryLabel.ifBlank { "News" })
        Spacer(Modifier.height(12.dp))
        Text(article.title, style = NexoraTypography.headlineMedium.copy(fontSize = 28.sp, lineHeight = 34.sp), color = Ink)
        Spacer(Modifier.height(12.dp))
        Text(
            listOf(article.source, TimeFormat.ago(article.publishedAt), "${article.readMinutes} min read")
                .filter { it.isNotBlank() }.joinToString(" · "),
            style = NexoraTypography.bodySmall,
            color = Muted,
        )
        Spacer(Modifier.height(16.dp))
        HorizontalDivider(color = Line)
        Spacer(Modifier.height(20.dp))
        article.body.ifEmpty { listOf(article.summary) }.forEach {
            Text(it, style = NexoraTypography.bodyLarge.copy(fontSize = 17.sp, lineHeight = 28.sp), color = InkSoft)
            Spacer(Modifier.height(18.dp))
        }
        Text(
            "Aggregated by the Nexora engine. Headlines and summaries belong to their publishers.",
            style = NexoraTypography.bodySmall,
            color = Muted,
        )
        Spacer(Modifier.height(32.dp))
    }
}

private fun openUrl(context: android.content.Context, url: String) {
    try {
        val intent = Intent(Intent.ACTION_VIEW, Uri.parse(url))
        context.startActivity(intent)
    } catch (_: Exception) { /* Intent not available on some previews */ }
}
