import java.util.Properties

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("rust")
}

val tauriProperties = Properties().apply {
    val propFile = file("tauri.properties")
    if (propFile.exists()) {
        propFile.inputStream().use { load(it) }
    }
}

val releaseKey = file("${System.getProperty("user.home")}/.android/saldo-release.jks")
val buildsRelease = gradle.startParameter.taskNames.any { it.contains("Release") }

android {
    signingConfigs {
        if (releaseKey.exists() && buildsRelease) {
            create("release") {
                val lookup = providers.exec {
                    commandLine("security", "find-generic-password", "-s", "saldo-android-release", "-w")
                    isIgnoreExitValue = true
                }
                val exitValue = lookup.result.get().exitValue
                if (exitValue != 0) {
                    throw GradleException(
                        "Could not read the password of $releaseKey from the login keychain (security exited $exitValue). " +
                            "If it is missing, store it with: security add-generic-password -a saldo -s saldo-android-release -w"
                    )
                }
                val password = lookup.standardOutput.asText.get().trimEnd('\n')
                storeFile = releaseKey
                storePassword = password
                keyAlias = "saldo"
                keyPassword = password
            }
        }
    }
    compileSdk = 36
    namespace = "com.teamsumbal.saldo"
    defaultConfig {
        manifestPlaceholders["usesCleartextTraffic"] = "false"
        applicationId = "com.teamsumbal.saldo"
        minSdk = 24
        targetSdk = 36
        versionCode = tauriProperties.getProperty("tauri.android.versionCode", "1").toInt()
        versionName = tauriProperties.getProperty("tauri.android.versionName", "1.0")
    }
    buildTypes {
        getByName("debug") {
            manifestPlaceholders["usesCleartextTraffic"] = "true"
            isDebuggable = true
            isJniDebuggable = true
            isMinifyEnabled = false
            packaging {                jniLibs.keepDebugSymbols.add("*/arm64-v8a/*.so")
                jniLibs.keepDebugSymbols.add("*/armeabi-v7a/*.so")
                jniLibs.keepDebugSymbols.add("*/x86/*.so")
                jniLibs.keepDebugSymbols.add("*/x86_64/*.so")
            }
        }
        getByName("release") {
            signingConfig = signingConfigs.findByName("release")
            isMinifyEnabled = true
            proguardFiles(
                *fileTree(".") { include("**/*.pro") }
                    .plus(getDefaultProguardFile("proguard-android-optimize.txt"))
                    .toList().toTypedArray()
            )
        }
    }
    kotlinOptions {
        jvmTarget = "1.8"
    }
    buildFeatures {
        buildConfig = true
    }
}

val signsRelease = android.signingConfigs.findByName("release") != null
val universalReleaseApks = layout.buildDirectory.dir("outputs/apk/universal/release")

tasks.matching { it.name == "assembleUniversalRelease" }.configureEach {
    doLast {
        val dir = universalReleaseApks.get().asFile
        val saldoApk = dir.resolve("saldo.apk")
        saldoApk.delete()
        if (signsRelease) {
            dir.resolve("app-universal-release.apk").copyTo(saldoApk)
        }
    }
}

rust {
    rootDirRel = "../../../"
}

dependencies {
    implementation("androidx.webkit:webkit:1.14.0")
    implementation("androidx.appcompat:appcompat:1.7.1")
    implementation("androidx.activity:activity-ktx:1.10.1")
    implementation("com.google.android.material:material:1.12.0")
    testImplementation("junit:junit:4.13.2")
    androidTestImplementation("androidx.test.ext:junit:1.1.4")
    androidTestImplementation("androidx.test.espresso:espresso-core:3.5.0")
}

apply(from = "tauri.build.gradle.kts")