@echo off
REM Nao depende da ExecutionPolicy do PowerShell do usuario.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0setup-tools.ps1"
exit /b %ERRORLEVEL%