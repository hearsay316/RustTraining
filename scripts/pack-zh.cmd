@echo off
rem One-click packaging of the Chinese editions (EPUB + PDF) into dist\.
rem Diagrams are rendered online, so this needs internet access.
rem PDF needs Chrome, Edge or Chromium installed.
rem The dist\ folder is opened automatically when the build is done.
rem Usage: double-click this file, or run:  scripts\pack-zh.cmd
setlocal
cd /d "%~dp0.."

where cargo >nul 2>nul
if errorlevel 1 (
    echo [!] cargo was not found in PATH. Install Rust first: https://rustup.rs/
    pause
    exit /b 1
)

cargo xtask pack --zh --open
echo.
pause
