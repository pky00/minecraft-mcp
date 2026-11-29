@echo off
rem Builds the brain into ..\build\brain.exe. It needs two things already installed:
rem Visual Studio with the C++ tools, and the NVIDIA CUDA toolkit.
setlocal
cd /d "%~dp0"

rem Visual Studio's own setup script looks for its tools in the current folder, which this setting forbids.
set "NoDefaultCurrentDirectoryInExePath="

set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if not exist "%VSWHERE%" (
    echo Visual Studio isn't installed. The brain needs its C++ compiler.
    exit /b 1
)
set "VS="
for /f "usebackq delims=" %%i in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VS=%%i"
if not defined VS (
    echo Visual Studio is installed, but without the C++ tools. Add "Desktop development with C++" in its installer.
    exit /b 1
)
call "%VS%\VC\Auxiliary\Build\vcvars64.bat" >nul || exit /b 1

where nvcc >nul 2>nul
if errorlevel 1 (
    echo The CUDA toolkit isn't installed: nvcc was not found.
    exit /b 1
)

if not exist "..\build" mkdir "..\build"
rem --fmad=false stops the GPU from merging a multiply and an add into one step, which rounds
rem differently from the CPU. With it off, both give exactly the same numbers.
nvcc -O2 -std=c++17 --fmad=false -Xcompiler "/EHsc,/W3,/fp:precise,/utf-8,/D_CRT_SECURE_NO_WARNINGS,/DNOMINMAX,/DWIN32_LEAN_AND_MEAN" ^
    -o "..\build\brain.exe" ^
    src\main.cpp src\brain.cpp src\record.cpp src\senses.cpp src\link.cpp src\practice.cpp src\inspect.cpp src\gpu.cu
if errorlevel 1 exit /b 1
echo Built ..\build\brain.exe
