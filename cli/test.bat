@echo off
setlocal
cd /d "%~dp0.."
cargo test --workspace %*
