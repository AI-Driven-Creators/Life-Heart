import java.io.File
import java.nio.file.Files
import java.nio.file.StandardCopyOption
import org.apache.tools.ant.taskdefs.condition.Os
import org.gradle.api.DefaultTask
import org.gradle.api.GradleException
import org.gradle.api.logging.LogLevel
import org.gradle.api.tasks.Input
import org.gradle.api.tasks.TaskAction

open class BuildTask : DefaultTask() {
    @Input
    var rootDirRel: String? = null
    @Input
    var target: String? = null
    @Input
    var release: Boolean? = null

    @TaskAction
    fun assemble() {
        val rootDirRel = rootDirRel ?: throw GradleException("rootDirRel cannot be null")
        val target = target ?: throw GradleException("target cannot be null")
        val release = release ?: throw GradleException("release cannot be null")

        // Map target to Android ABI and Rust target triple
        val (abi, rustTarget) = when (target) {
            "aarch64" -> "arm64-v8a" to "aarch64-linux-android"
            "armv7" -> "armeabi-v7a" to "armv7-linux-androideabi"
            "i686" -> "x86" to "i686-linux-android"
            "x86_64" -> "x86_64" to "x86_64-linux-android"
            else -> throw GradleException("Unknown target: $target")
        }

        val profile = if (release) "release" else "debug"
        val srcTauriDir = File(project.projectDir, rootDirRel)
        val soFile = File(srcTauriDir, "target/$rustTarget/$profile/liblife_heart_lib.so")
        val destDir = File(project.projectDir, "src/main/jniLibs/$abi")
        val destFile = File(destDir, "liblife_heart_lib.so")

        if (soFile.exists()) {
            // .so file already exists, just copy it
            logger.lifecycle("Copying pre-built .so from ${soFile.absolutePath} to ${destFile.absolutePath}")
            destDir.mkdirs()
            Files.copy(soFile.toPath(), destFile.toPath(), StandardCopyOption.REPLACE_EXISTING)
        } else {
            // Need to build, call tauri cli
            val executable = """npm"""
            try {
                runTauriCli(executable)
            } catch (e: Exception) {
                if (Os.isFamily(Os.FAMILY_WINDOWS)) {
                    val fallbacks = listOf("$executable.exe", "$executable.cmd", "$executable.bat")
                    var lastException: Exception = e
                    for (fallback in fallbacks) {
                        try {
                            runTauriCli(fallback)
                            return
                        } catch (fallbackException: Exception) {
                            lastException = fallbackException
                        }
                    }
                    throw lastException
                } else {
                    throw e
                }
            }
        }
    }

    fun runTauriCli(executable: String) {
        val rootDirRel = rootDirRel ?: throw GradleException("rootDirRel cannot be null")
        val target = target ?: throw GradleException("target cannot be null")
        val release = release ?: throw GradleException("release cannot be null")
        val args = listOf("run", "--", "tauri", "android", "android-studio-script")

        project.exec {
            workingDir(File(project.projectDir, rootDirRel))
            executable(executable)
            args(args)
            if (project.logger.isEnabled(LogLevel.DEBUG)) {
                args("-vv")
            } else if (project.logger.isEnabled(LogLevel.INFO)) {
                args("-v")
            }
            if (release) {
                args("--release")
            }
            args(listOf("--target", target))
        }.assertNormalExitValue()
    }
}