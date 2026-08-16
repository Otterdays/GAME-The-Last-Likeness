@echo off
echo ==========================================
echo [1/2] Building Bevy Game (Rust)
echo ==========================================

cargo build

if %ERRORLEVEL% neq 0 (
    echo [ERROR] Cargo build failed!
    pause
    exit /b %ERRORLEVEL%
)

echo.
echo ==========================================
echo [SUCCESS] Rust build completed!
echo ==========================================
