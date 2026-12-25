//! JNI bridge for the Android app (`dev.nexora.news.data.RsnewsEngine`).
//!
//! Kotlin calls `nativeFeed` / `nativeArticle`; both block on the shared
//! engine (fetching on first use, then serving the cache) and return the
//! same JSON the HTTP API returns. Callers must invoke these off the
//! Android main thread (the Kotlin repository uses Dispatchers.IO).

use jni::objects::{JObject, JString};
use jni::sys::{jint, jstring};
use jni::JNIEnv;

fn to_jstring(env: &mut JNIEnv, value: String) -> jstring {
    match env.new_string(value) {
        Ok(s) => (**s).into(),
        Err(_) => std::ptr::null_mut(),
    }
}

fn from_jstring(env: &mut JNIEnv, value: &JString) -> String {
    match env.get_string(value) {
        Ok(s) => unsafe { std::ffi::CStr::from_ptr(s.get_raw()) }
            .to_string_lossy()
            .into_owned(),
        Err(_) => String::new(),
    }
}

/// `RsnewsEngine.nativeFeed(category: String, query: String, limit: Int): String`
#[no_mangle]
pub extern "system" fn Java_dev_nexora_news_data_RsnewsEngine_nativeFeed(
    mut env: JNIEnv,
    _this: JObject,
    category: JString,
    query: JString,
    limit: jint,
) -> jstring {
    let category = from_jstring(&mut env, &category);
    let query = from_jstring(&mut env, &query);
    let limit = if limit < 1 { 60 } else { limit as usize };
    to_jstring(&mut env, crate::feed_json(&category, &query, limit, 0))
}

/// `RsnewsEngine.nativeArticle(id: String): String` — "" when not found.
#[no_mangle]
pub extern "system" fn Java_dev_nexora_news_data_RsnewsEngine_nativeArticle(
    mut env: JNIEnv,
    _this: JObject,
    id: JString,
) -> jstring {
    let id = from_jstring(&mut env, &id);
    to_jstring(&mut env, crate::article_json(&id))
}
