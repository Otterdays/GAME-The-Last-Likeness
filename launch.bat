@echo off
echo Starting The Last Likeness...
cargo run
if %ERRORLEVEL% neq 0 (
    echo [ERROR] Game failed to run.
    pause
    exit /b %ERRORLEVEL%
)
