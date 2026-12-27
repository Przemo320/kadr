@echo off
setlocal
cd /d "%~dp0"
where cargo >nul 2>nul || (echo Zainstaluj Rust z Cargo i Visual Studio Build Tools. & pause & exit /b 1)
set "CARGO_TARGET_DIR=%CD%\target"
cargo build --locked --release || (pause & exit /b 1)
echo Gotowe. Program jest w target\release\kadr.exe
pause
