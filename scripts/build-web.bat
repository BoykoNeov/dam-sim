@echo off
rem Build on Windows via PowerShell script (double-click friendly).
powershell -ExecutionPolicy Bypass -File "%~dp0build-web.ps1"
pause
