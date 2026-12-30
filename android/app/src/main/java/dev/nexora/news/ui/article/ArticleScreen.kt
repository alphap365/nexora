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
        TopBar(onBack = onBack)
        Box(modifier = Modifier.weight(1f).verticalScroll(rememberScrollState())) {
            ArticleBody(article)
        }
        Surface(color = PaperWhite, shadowElevation = 8.dp, modifier = Modifier.fillMaxWidth()) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp, vertical = 12.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                OutlinedButton(
                    onClick = {
                        ServiceLocator.bookmarks.toggle(article)
                        bookmarked = !bookmarked
                    },
                    modifier = Modifier.weight(1f),
                ) {
                    Icon(
                        imageVector = if (bookmarked) Icons.Filled.Bookmark else Icons.Filled.BookmarkBorder,
                        contentDescription = null,
                        tint = if (bookmarked) Accent else InkSoft,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(Modifier.width(6.dp))
                    Text(if (bookmarked) "Saved" else "Save")
                }
                OutlinedButton(onClick = share, modifier = Modifier.weight(1f)) {
                    Icon(
                        imageVector = Icons.Filled.Share,
                        contentDescription = null,
                        tint = InkSoft,
                        modifier = Modifier.size(18.dp),
                    )
                    Spacer(Modifier.width(6.dp))
                    Text("Share")
                }
                if (article.url.isNotBlank()) {
                    Button(
                        onClick = { openUrl(context, article.url) },
                        modifier = Modifier.weight(1f),
                        colors = ButtonDefaults.buttonColors(
                            containerColor = Ink,
                            contentColor = Paper,
                        ),
                    ) {
                        Text("Original")
                    }
                }
            }
        }
    }
}

@Composable
private fun TopBar(onBack: () -> Unit) {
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
            CategoryPill(article.categoryLabel.ifBlank { "News" }, filled = true)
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
            val paragraphText = paragraphs[i]
            if (i == 0 && paragraphText.isNotEmpty()) {
                Text(
                    text = buildAnnotatedString {
                        withStyle(
                            SpanStyle(
                                color = Accent,
                                fontSize = 40.sp,
                                fontFamily = FontFamily.Serif,
                                fontWeight = FontWeight.Bold,
                            ),
                        ) {
                            append(paragraphText.first().toString())
                        }
                        append(paragraphText.drop(1))
                    },
                    style = style,
                )
            } else {
                Text(
                    text = paragraphText,
                    style = style,
                )
            }
            if (i < paragraphs.lastIndex) {
                Spacer(Modifier.height(18.dp))
            }
        }
        Spacer(Modifier.height(24.dp))
        HorizontalDivider(color = Line)
        Spacer(Modifier.height(14.dp))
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
