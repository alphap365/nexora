package dev.nexora.news.data

import dev.nexora.news.data.model.Article
import kotlinx.serialization.Serializable
import kotlinx.serialization.decodeFromString
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL

@Serializable
private data class AuthRequest(val username: String, val password: String)

@Serializable
data class AuthResponse(val token: String = "", val username: String = "")

/** Whole-state sync payload shared with the backend (`GET/PUT /api/sync`). */
@Serializable
data class SyncPayload(
    val bookmarks: List<Article> = emptyList(),
    val recent_searches: List<String> = emptyList(),
)

/**
 * Blocking HTTP client for the account/sync backend, using only
 * HttpURLConnection (no extra dependency). Call from Dispatchers.IO.
 * The reading engine stays embedded (JNI); this client is used solely
 * for sign-in and cross-device sync of bookmarks/recent searches.
 */
object AuthClient {

    private val json = Json {
        ignoreUnknownKeys = true
        explicitNulls = false
        isLenient = true
    }

    fun register(baseUrl: String, username: String, password: String): AuthResponse =
        json.decodeFromString(
            call("POST", "$baseUrl/api/auth/register", body = json.encodeToString(AuthRequest(username, password))),
        )

    fun login(baseUrl: String, username: String, password: String): AuthResponse =
        json.decodeFromString(
            call("POST", "$baseUrl/api/auth/login", body = json.encodeToString(AuthRequest(username, password))),
        )

    fun logout(baseUrl: String, token: String) {
        runCatching { call("POST", "$baseUrl/api/auth/logout", token = token) }
    }

    fun pullSync(baseUrl: String, token: String): SyncPayload =
        json.decodeFromString(call("GET", "$baseUrl/api/sync", token = token))

    fun pushSync(baseUrl: String, token: String, payload: SyncPayload) {
        call("PUT", "$baseUrl/api/sync", token = token, body = json.encodeToString(payload))
    }

    private fun call(method: String, url: String, token: String? = null, body: String? = null): String {
        val conn = (URL(url).openConnection() as HttpURLConnection).apply {
            requestMethod = method
            connectTimeout = 10_000
            readTimeout = 15_000
            setRequestProperty("Accept", "application/json")
            if (token != null) setRequestProperty("Authorization", "Bearer $token")
            if (body != null) {
                doOutput = true
                setRequestProperty("Content-Type", "application/json")
            }
        }
        try {
            if (body != null) {
                conn.outputStream.use { it.write(body.toByteArray(Charsets.UTF_8)) }
            }
            val code = conn.responseCode
            val text = (if (code in 200..299) conn.inputStream else conn.errorStream)
                ?.readBytes()?.toString(Charsets.UTF_8).orEmpty()
            if (code !in 200..299) {
                throw IOException("HTTP $code: ${text.take(200)}")
            }
            return text
        } finally {
            conn.disconnect()
        }
    }
}
