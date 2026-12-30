@echo off
rem Uso: b!play nome da musica   (sem aspas — %* repassa o resto da linha)
setlocal EnableExtensions
set "ROOT=%~dp0.."
if "%ROOT:~-1%"=="\" set "ROOT=%ROOT:~0,-1%"
call "%ROOT%\b.cmd" play %*
exit /b %ERRORLEVEL%