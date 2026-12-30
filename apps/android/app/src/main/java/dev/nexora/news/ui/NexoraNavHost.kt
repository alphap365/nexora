package dev.nexora.news.ui

import androidx.compose.runtime.Composable
import androidx.navigation.NavType
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.rememberNavController
import androidx.navigation.navArgument
import dev.nexora.news.ui.article.ArticleScreen
import dev.nexora.news.ui.feed.FeedScreen

@Composable
fun NexoraNavHost() {
    val navController = rememberNavController()
    NavHost(navController = navController, startDestination = "feed") {
        composable("feed") {
            FeedScreen(
                onOpenArticle = { id -> navController.navigate("article/$id") },
            )
        }
        composable(
            route = "article/{articleId}",
            arguments = listOf(
                navArgument("articleId") { type = NavType.StringType },
            ),
        ) { backStackEntry ->
            val articleId = backStackEntry.arguments?.getString("articleId") ?: return@composable
            ArticleScreen(
                articleId = articleId,
                onBack = { navController.popBackStack() },
            )
        }
    }
}
