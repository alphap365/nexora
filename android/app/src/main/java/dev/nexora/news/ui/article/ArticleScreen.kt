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
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.nexora.news.data.ServiceLocator
import dev.nexora.news.data.model.Article
import dev.nexora.news.ui.feed.ArticleMedia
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

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(Paper)
            .systemBarsPadding(),
    ) {
        TopBar(
            onBack = onBack,
            isBookmarked = bookmarked,
            onToggleBookmark = {
                ServiceLocator.bookmarks.toggle(article)
                bookmarked = !bookmarked
            },
            onShare = {
                val send = Intent(Intent.ACTION_SEND).apply {
                    type = "text/plain"
                    putExtra(Intent.EXTRA_SUBJECT, article.title)
                    putExtra(Intent.EXTRA_TEXT, "${article.title}\n${article.url}")
                }
                runCatching {
                    context.startActivity(Intent.createChooser(send, "Share story"))
                }
            },
        )
        Box(modifier = Modifier.weight(1f).verticalScroll(rememberScrollState())) {
            ArticleBody(article)
        }
    }
}

@Composable
private fun TopBar(
    onBack: () -> Unit,
    isBookmarked: Boolean,
    onToggleBookmark: () -> Unit,
    onShare: () -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .systemBarsPadding()
            .padding(horizontal = 20.dp, vertical = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        IconButton(onClick = onBack) {
            Icon(
                imageVector = Icons.Filled.ArrowBack,
                contentDescription = "Back",
                tint = Ink,
                modifier = Modifier.size(22.dp),
            )
        }
        Text(
            text = "FRONT PAGE",
            style = MaterialTheme.typography.labelSmall,
            color = Muted,
        )
        Spacer(Modifier.weight(1f))
        IconButton(onClick = onShare) {
            Icon(
                imageVector = Icons.Filled.Share,
                contentDescription = "Share story",
                tint = Muted,
                modifier = Modifier.size(20.dp),
            )
        }
        IconButton(onClick = onToggleBookmark) {
            Icon(
                imageVector = if (isBookmarked) Icons.Filled.Bookmark else Icons.Filled.BookmarkBorder,
                contentDescription = if (isBookmarked) "Remove bookmark" else "Bookmark",
                tint = if (isBookmarked) Accent else Muted,
                modifier = Modifier.size(20.dp),
            )
        }
    }
    HorizontalDivider(color = Line)
}

@Composable
private fun ArticleBody(article: Article) {
    val context = LocalContext.current
    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 24.dp, vertical = 24.dp),
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = article.categoryLabel.ifBlank { "News" },
                style = MaterialTheme.typography.labelSmall,
                color = Accent,
            )
            Spacer(Modifier.width(8.dp))
            Text(
                text = article.source.ifBlank { "NEWS" },
                style = MaterialTheme.typography.labelSmall,
                color = Muted,
            )
        }
        Spacer(Modifier.height(14.dp))
        Text(
            text = article.title,
            style = NexoraTypography.displayLarge,
            color = Ink,
        )
        Spacer(Modifier.height(12.dp))
        Text(
            text = article.summary,
            style = NexoraTypography.bodyLarge.copy(
                fontSize = 18.sp,
                lineHeight = 28.sp,
                color = InkSoft,
            ),
            maxLines = 3,
            overflow = androidx.compose.ui.text.style.TextOverflow.Ellipsis,
        )
        Spacer(Modifier.height(16.dp))
        HorizontalDivider(color = Line)
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 4.dp, vertical = 12.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(
                text = "${TimeFormat.ago(article.publishedAt)} · ${article.readMinutes} min read",
                style = MaterialTheme.typography.labelSmall,
                color = Muted,
            )
            if (article.url.isNotBlank()) {
                Text(
                    text = "ORIGINAL AT ${article.source.uppercase()}",
                    modifier = Modifier
                        .clickable { openUrl(context, article.url) }
                        .padding(horizontal = 8.dp, vertical = 2.dp)
                        .border(1.dp, Line, RoundedCornerShape(999.dp))
                        .background(PaperWhite)
                        .padding(horizontal = 10.dp, vertical = 4.dp),
                    style = MaterialTheme.typography.labelSmall,
                    color = Ink,
                )
            }
        }
        HorizontalDivider(color = Line)
        Spacer(Modifier.height(18.dp))
        if (article.image != null) {
            ArticleMedia(article, modifier = Modifier.fillMaxWidth().aspectRatio(16f / 9f))
            Spacer(Modifier.height(18.dp))
        }
        if (article.body.size > 1 || article.body.firstOrNull().orEmpty().length > 600) {
            // Enriched on open by rsnews full-text extraction (core).
            Text(
                text = "FULL TEXT — EXTRACTED BY RSNEWS",
                style = MaterialTheme.typography.labelSmall,
                color = Accent,
            )
            Spacer(Modifier.height(10.dp))
        }
        val paragraphs = article.body.ifEmpty { listOf(article.summary) }
        for (i in paragraphs.indices) {
            // First paragraph gets a slightly larger size as a soft drop cap.
            val style = if (i == 0) {
                NexoraTypography.bodyLarge.copy(
                    fontSize = 19.sp,
                    lineHeight = 30.sp,
                    color = InkSoft,
                    fontWeight = FontWeight.Normal,
                )
            } else {
                NexoraTypography.bodyLarge.copy(color = InkSoft)
            }
            Text(
                text = paragraphs[i],
                style = style,
            )
            if (i < paragraphs.lastIndex) {
                Spacer(Modifier.height(18.dp))
            }
        }
        Spacer(Modifier.height(24.dp))
        HorizontalDivider(color = Line)
        Spacer(Modifier.height(14.dp))
        if (article.url.isNotBlank()) {
            Button(
                onClick = { openUrl(context, article.url) },
                colors = ButtonDefaults.buttonColors(
                    containerColor = Ink,
                    contentColor = Paper,
                ),
                shape = RoundedCornerShape(999.dp),
                contentPadding = androidx.compose.foundation.layout.PaddingValues(
                    horizontal = 22.dp,
                    vertical = 14.dp,
                ),
            ) {
                Text(
                    text = "READ AT ${article.source.uppercase()}",
                    style = MaterialTheme.typography.labelSmall,
                )
            }
            Spacer(Modifier.height(16.dp))
        }
        Text(
            text = "Aggregated by the Nexora engine. Headlines and summaries belong to their publishers.",
            style = MaterialTheme.typography.bodySmall,
            color = Muted,
        )
        Spacer(Modifier.height(48.dp))
    }
}

private fun openUrl(context: android.content.Context, url: String) {
    try {
        val intent = Intent(Intent.ACTION_VIEW, Uri.parse(url))
        context.startActivity(intent)
    } catch (_: Exception) { /* Intent not available on some previews */ }
}
