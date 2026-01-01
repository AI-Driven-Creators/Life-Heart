@echo off
setlocal

REM Life Heart APK Build Script
echo ========================================
echo Life Heart APK Build Script
echo ========================================

REM Set environment variables
set ANDROID_HOME=C:\Users\User\AppData\Local\Android\Sdk
set ANDROID_SDK_ROOT=C:\Users\User\AppData\Local\Android\Sdk
set NDK_HOME=C:\Users\User\AppData\Local\Android\Sdk\ndk\29.0.14206865
set JAVA_HOME=C:\Program Files\Eclipse Adoptium\jdk-21.0.7.6-hotspot

REM Get script directory
set SCRIPT_DIR=%~dp0
cd /d "%SCRIPT_DIR%"

echo.
echo Step 1: Building Rust for Android (aarch64)...
echo ----------------------------------------
call npm run tauri android build -- --target aarch64
REM Tauri build may fail on symlink but .so should be created

REM Check if .so file exists
if not exist "src-tauri\target\aarch64-linux-android\release\liblife_heart_lib.so" (
    echo ERROR: Rust build failed - .so file not found!
    exit /b 1
)
echo Rust build completed successfully.

echo.
echo Step 2: Copying .so file...
echo ----------------------------------------
if not exist "src-tauri\gen\android\app\src\main\jniLibs\arm64-v8a" (
    mkdir "src-tauri\gen\android\app\src\main\jniLibs\arm64-v8a"
)
copy /Y "src-tauri\target\aarch64-linux-android\release\liblife_heart_lib.so" "src-tauri\gen\android\app\src\main\jniLibs\arm64-v8a\liblife_heart_lib.so"
if %ERRORLEVEL% neq 0 (
    echo ERROR: Failed to copy .so file!
    exit /b 1
)
echo .so file copied.

echo.
echo Step 3: Copying assets to Android...
echo ----------------------------------------
if not exist "src-tauri\gen\android\app\src\main\assets" (
    mkdir "src-tauri\gen\android\app\src\main\assets"
)
copy /Y "src-tauri\config.toml" "src-tauri\gen\android\app\src\main\assets\" >nul
xcopy /E /Y /I /Q "src-tauri\assets\*" "src-tauri\gen\android\app\src\main\assets\"
echo Assets copied.

echo.
echo Step 4: Building APK with Gradle...
echo ----------------------------------------
cd /d "%SCRIPT_DIR%src-tauri\gen\android"

REM Run Gradle with environment variables
call "%SCRIPT_DIR%src-tauri\gen\android\gradlew.bat" assembleArm64Release --no-daemon

if %ERRORLEVEL% neq 0 (
    echo ERROR: Gradle build failed!
    cd /d "%SCRIPT_DIR%"
    exit /b 1
)

cd /d "%SCRIPT_DIR%"

echo.
echo ========================================
echo BUILD SUCCESSFUL!
echo ========================================
echo.
echo APK location:
echo   %SCRIPT_DIR%src-tauri\gen\android\app\build\outputs\apk\arm64\release\app-arm64-release.apk
echo.

endlocal
