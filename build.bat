@echo off
setlocal
cd /d "%~dp0"

if /I "%~1"=="onefile" (
    call npm run tauri build -- --no-bundle -- --locked
) else (
    call npm run tauri build -- -- --locked
)
exit /b %errorlevel%
