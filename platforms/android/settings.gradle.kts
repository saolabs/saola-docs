pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }
dependencyResolutionManagement { repositories { google(); mavenCentral() } }
rootProject.name = "saola-android"
include(":app", ":saolanative")
val saolaNativeDir = System.getenv("SAOLA_NATIVE_DIR")
project(":saolanative").projectDir = if (!saolaNativeDir.isNullOrBlank()) {
    file("$saolaNativeDir/kotlin/saolanative")
} else {
    file("../../../saola-native/kotlin/saolanative")
}
if (file("saola-ui-libraries.settings.gradle.kts").exists()) apply(from = "saola-ui-libraries.settings.gradle.kts")
