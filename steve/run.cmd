@echo off
rem Starts the STEVE-1 worker, which runs the model on your GPU for the game's steve tool.
rem Leave it running while you play, and stop it with Ctrl+C. Run setup.cmd once first.
rem   run.cmd              waits for the game and plays when the steve tool is called
rem   run.cmd --self-test  loads the models, times them on a blank frame, and exits

if not exist "%~dp0env\python.exe" (
    echo The Python environment is missing. Run setup.cmd first.
    exit /b 1
)
"%~dp0env\python.exe" "%~dp0worker.py" %*
