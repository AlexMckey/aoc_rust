@echo off
setlocal
cd /d "%~dp0.."

if "%~1"=="" (
  echo Usage:
  echo   day.bat ^<day^>
  echo   day.bat ^<year^> ^<day^>
  echo.
  echo Examples:
  echo   day.bat 1
  echo   day.bat 2024 1
  exit /b 1
)

cargo run -- %*
