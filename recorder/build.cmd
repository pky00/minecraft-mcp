@echo off
setlocal
cd /d "%~dp0"
call "%~dp0java-env.cmd" || exit /b 1
"%JAVA%" src\Build.java %*
exit /b %ERRORLEVEL%
