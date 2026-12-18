@echo off
rem Finds the Java runtime that Minecraft itself uses. It includes the compiler,
rem so nothing else has to be installed. Sets JAVA for the calling script.

set "COMPONENT=java-runtime-epsilon"
set "STORE_RUNTIME=%LOCALAPPDATA%\Packages\Microsoft.4297127D64EC6_8wekyb3d8bbwe\LocalCache\Local\runtime"
set "CLASSIC_RUNTIME=%APPDATA%\.minecraft\runtime"

set "JAVA="
if exist "%STORE_RUNTIME%\%COMPONENT%\windows-x64\%COMPONENT%\bin\java.exe" set "JAVA=%STORE_RUNTIME%\%COMPONENT%\windows-x64\%COMPONENT%\bin\java.exe"
if not defined JAVA if exist "%CLASSIC_RUNTIME%\%COMPONENT%\windows-x64\%COMPONENT%\bin\java.exe" set "JAVA=%CLASSIC_RUNTIME%\%COMPONENT%\windows-x64\%COMPONENT%\bin\java.exe"
if not defined JAVA if defined JAVA_HOME if exist "%JAVA_HOME%\bin\java.exe" set "JAVA=%JAVA_HOME%\bin\java.exe"

if not defined JAVA (
    echo Could not find Java 25. Start Minecraft once from the official launcher so it downloads its runtime.
    exit /b 1
)
exit /b 0
