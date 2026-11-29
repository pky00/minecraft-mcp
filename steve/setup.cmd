@echo off
rem One-time setup for the STEVE-1 worker. Safe to run again: it skips whatever is already there.
rem It needs git, conda and an NVIDIA GPU. It downloads about 4.3 GB into this folder:
rem   - the STEVE-1 and MineCLIP source from GitHub, at the commits this was tested with
rem   - Python 3.10, PyTorch for CUDA 12.6 (2.6 GB) and the libraries in requirements.txt
rem   - the model weights (1.6 GB), from the links in STEVE-1's own download_weights.sh
rem The worker's first run also fetches MineCLIP's tokenizer files from Hugging Face, a few MB.
setlocal
cd /d "%~dp0"

where git >nul 2>nul || (echo git wasn't found on PATH. & exit /b 1)
where conda >nul 2>nul || (echo conda wasn't found on PATH. & exit /b 1)

call :source STEVE-1 https://github.com/Shalev-Lifshitz/STEVE-1.git 903b244796322f4d0073a8f62c05f51eac3aed52 || exit /b 1
call :source MineCLIP https://github.com/MineDojo/MineCLIP.git e6c06a0245fac63dceb38bc9bd4fecd033dae735 || exit /b 1

if not exist env\python.exe (
    call conda create -y -p env python=3.10 || exit /b 1
)
rem PyTorch comes from its own index: that's where the builds with GPU support for Windows are.
env\python.exe -m pip install torch==2.14.1 --index-url https://download.pytorch.org/whl/cu126 --resume-retries 20 --no-warn-script-location || exit /b 1
env\python.exe -m pip install -r requirements.txt --resume-retries 20 --no-warn-script-location || exit /b 1

if not exist weights mkdir weights
call :fetch 2x.model 4369 "https://openaipublic.blob.core.windows.net/minecraft-rl/models/2x.model" || exit /b 1
call :drive steve1_prior.pt 9474805 1OdX5wiybK8jALVfP5_dEo0CWm9BQbDES || exit /b 1
call :drive attn.pth 634321445 1uaZM1ZLBz2dZWcn85rZmjP7LV6Sg5PZW || exit /b 1
call :drive steve1.weights 998232471 1E3fd_-H1rRZqMkUKHfiMhx-ppLLehQPI || exit /b 1

echo.
echo Setup is done. Check it with: run.cmd --self-test
exit /b 0


:source
rem %1 is the folder, %2 the repository and %3 the commit. Fetches exactly that commit.
if exist "%~1\.git" exit /b 0
git init -q "%~1" || exit /b 1
git -C "%~1" remote add origin %2 || exit /b 1
git -C "%~1" fetch -q --depth 1 origin %3 || exit /b 1
git -C "%~1" checkout -q FETCH_HEAD || exit /b 1
exit /b 0


:drive
rem %1 is the file name, %2 its size in bytes and %3 its Google Drive id.
call :fetch %1 %2 "https://drive.usercontent.google.com/download?id=%3&export=download&confirm=t"
exit /b %errorlevel%


:fetch
rem %1 is the file name, %2 its size in bytes and %3 where it comes from.
rem A dropped connection is common on files this big, so this picks a partial file up where it
rem stopped and keeps trying. The size says when it's whole.
set "file=weights\%~1"
set tries=0
:fetch_again
for %%F in ("%file%") do if "%%~zF"=="%~2" exit /b 0
if %tries% geq 40 (
    echo %~1 is still incomplete after %tries% tries. Delete %file% and run setup again.
    exit /b 1
)
if %tries% gtr 0 ping -n 11 127.0.0.1 >nul
set /a tries+=1
echo Downloading %~1, try %tries%...
curl -L -C - --fail -sS -o "%file%" %3
goto fetch_again
