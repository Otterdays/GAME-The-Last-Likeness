@echo off
setlocal enabledelayedexpansion

echo [1/3] Creating output directories...
if not exist .\dist mkdir .\dist

echo [2/3] Installing dependencies...
call bun install

echo [3/3] Compiling TypeScript to standalone EXE...
call bun build --compile .\src\index.ts --outfile .\dist\app.exe

if %ERRORLEVEL% neq 0 (
    echo [ERROR] Build failed!
    exit /b %ERRORLEVEL%
)

echo.
echo ==========================================
echo [SUCCESS] Standalone EXE created at:
echo .\dist\app.exe
echo ==========================================
