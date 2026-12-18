import java.util.Properties

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}

// Release signing: keystore.properties (git-ignored, see keystore.properties.example) or SAOLA_ANDROID_* variables.
val signing = Properties().apply {
    rootProject.file("keystore.properties").takeIf { it.exists() }?.inputStream()?.use { load(it) }
}
fun signingValue(key: String, env: String): String? = signing.getProperty(key)?.ifBlank { null } ?: System.getenv(env)

android {
    namespace = "org.saolabs.docs"
    compileSdk = 36
    defaultConfig {
        applicationId = "org.saolabs.docs"
        minSdk = 26
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
    }
    signingConfigs {
        signingValue("storeFile", "SAOLA_ANDROID_KEYSTORE")?.let { keystore ->
            create("release") {
                storeFile = rootProject.file(keystore)
                storePassword = signingValue("storePassword", "SAOLA_ANDROID_STORE_PASSWORD")
                keyAlias = signingValue("keyAlias", "SAOLA_ANDROID_KEY_ALIAS")
                keyPassword = signingValue("keyPassword", "SAOLA_ANDROID_KEY_PASSWORD")
            }
        }
    }
    buildTypes {
        getByName("release") { signingConfig = signingConfigs.findByName("release") }
    }
    buildFeatures { compose = true }
    sourceSets {
        getByName("main") {
            kotlin.srcDirs("src/main/kotlin", "../generated")
        }
    }
}

dependencies {
    implementation(project(":saolanative"))
    implementation(platform("androidx.compose:compose-bom:2025.09.00"))
    implementation("androidx.compose.material3:material3")
    implementation("androidx.activity:activity-compose:1.10.1")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.9.2")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.10.2")
}
if (rootProject.file("saola-ui-libraries.app.gradle.kts").exists()) apply(from = rootProject.file("saola-ui-libraries.app.gradle.kts"))
