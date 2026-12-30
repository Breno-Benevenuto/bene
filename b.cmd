@echo off
setlocal EnableExtensions
set "ROOT=%~dp0"
if "%ROOT:~-1%"=="\" set "ROOT=%ROOT:~0,-1%"

if /i "%~1"=="host" goto run_host

call :find_bene BENE_EXE
if not defined BENE_EXE (
  echo [b.cmd] bene.exe nao encontrado. Compile com:
  echo   cargo build --release -p bene-cli -p bene-server
  exit /b 1
)
"%BENE_EXE%" %*
exit /b %ERRORLEVEL%

:run_host
shift
cd /d "%ROOT%"
call :find_bened BENED_EXE
if not defined BENED_EXE (
  echo [b.cmd] bened.exe nao encontrado. Compile com:
  echo   cargo build --release -p bene-server
  exit /b 1
)
if defined BENE_LAN if not defined BENE_ADDR set "BENE_ADDR=0.0.0.0:8787"
"%BENED_EXE%" %*
exit /b %ERRORLEVEL%

:find_bene
set "%~1="
if exist "%ROOT%\target\release\bene.exe" set "%~1=%ROOT%\target\release\bene.exe" & exit /b 0
if exist "%ROOT%\target\debug\bene.exe" set "%~1=%ROOT%\target\debug\bene.exe" & exit /b 0
exit /b 1

:find_bened
set "%~1="
if exist "%ROOT%\target\release\bened.exe" set "%~1=%ROOT%\target\release\bened.exe" & exit /b 0
if exist "%ROOT%\target\debug\bened.exe" set "%~1=%ROOT%\target\debug\bened.exe" & exit /b 0
exit /b 1