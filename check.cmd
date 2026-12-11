@echo off
setlocal
cd /d "%~dp0"
cargo fmt --check || exit /b 1
cargo clippy --all-targets -- -D warnings || exit /b 1
cargo build || exit /b 1
cargo test --all-targets || exit /b 1
echo checks-pass
