@echo off
rem One-click packaging of every book, English and Chinese (EPUB + PDF), into dist\.
rem Diagrams are rendered online, so this needs internet access.
rem PDF needs Chrome, Edge or Chromium installed.
rem The dist\ folder is opened automatically when the build is done.
rem Usage: double-click this file, or run:  scripts\pack-all.cmd
setlocal
cd /d "%~dp0.."

where cargo >nul 2>nul
if errorlevel 1 (
    echo [!] cargo was not found in PATH. Install Rust first: https://rustup.rs/
    pause
    exit /b 1
)

cargo xtask pack --open
echo.
pause
