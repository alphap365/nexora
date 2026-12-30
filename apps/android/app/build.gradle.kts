plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.android)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.kotlin.serialization)
}

android {
    namespace = "dev.nexora.news"
    compileSdk = 35

    defaultConfig {
        applicationId = "dev.nexora.news"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "1.0"

        // No API_BASE_URL: the app embeds the Rust engine (rsnews via
        // JNI, libnexora_core.so in jniLibs) and fetches feeds on-device.
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro",
            )
        }
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    packaging {
        resources {
            excludes += "/META-INF/{AL2.0,LGPL2.1}"
        }
    }
}

dependencies {
    implementation(platform(libs.androidx.compose.bom))

    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.lifecycle.runtime.ktx)
    implementation(libs.androidx.lifecycle.viewmodel.compose)
    implementation(libs.androidx.activity.compose)

    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.graphics)
    implementation(libs.androidx.compose.ui.tooling.preview)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.compose.material.icons)
    implementation(libs.androidx.navigation.compose)

    implementation(libs.kotlinx.serialization.json)
    // UniFFI Kotlin runtime (generated bindings load libnexora_core.so via JNA).
    implementation("net.java.dev.jna:jna:5.14.0@aar")
    implementation(libs.coil.compose)
    implementation(libs.work.ktx)

    debugImplementation(libs.androidx.compose.ui.tooling)
}
