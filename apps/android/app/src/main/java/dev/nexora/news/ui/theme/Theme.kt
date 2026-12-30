package dev.nexora.news.ui.theme

import android.app.Activity
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalView
import androidx.core.view.WindowCompat

private val NexoraColors = lightColorScheme(
    primary = Accent,
    onPrimary = Paper,
    secondary = InkSoft,
    onSecondary = Paper,
    background = Paper,
    onBackground = Ink,
    surface = Paper,
    onSurface = Ink,
    surfaceVariant = PaperDeep,
    onSurfaceVariant = Muted,
    outline = Line,
    outlineVariant = Line,
    error = Color(0xFFB3261E),
)

@Composable
fun NexoraTheme(content: @Composable () -> Unit) {
    val view = LocalView.current
    if (view != null) {
        SideEffect {
            val window = (view.context as Activity).window
            window.statusBarColor = NexoraColors.background.toArgb()
            window.navigationBarColor = NexoraColors.background.toArgb()
            WindowCompat.getInsetsController(window, view).apply {
                isAppearanceLightStatusBars = true
                isAppearanceLightNavigationBars = true
            }
        }
    }
    MaterialTheme(colorScheme = NexoraColors, typography = NexoraTypography, content = content)
}
