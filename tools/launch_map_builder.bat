@echo off
echo Starting The Last Likeness map builder...
cargo run --bin map-builder
if %ERRORLEVEL% neq 0 (
    echo [ERROR] Map builder failed to run.
    pause
    exit /b %ERRORLEVEL%
)
