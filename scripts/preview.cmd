@echo off
rem One-click local preview: build every book, serve http://localhost:3000
rem and open the browser. Books are rebuilt automatically when a source file
rem changes. Close this window (or press Ctrl+C) to stop.
rem Usage: double-click this file, or run:  scripts\preview.cmd
setlocal
cd /d "%~dp0.."

where cargo >nul 2>nul
if errorlevel 1 (
    echo [!] cargo was not found in PATH. Install Rust first: https://rustup.rs/
    pause
    exit /b 1
)

cargo xtask serve --open
echo.
pause
