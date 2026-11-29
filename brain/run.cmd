@echo off
rem Runs the brain. Build it once first with build.cmd.
rem   run.cmd watch      connect to the game, watch you play and learn from it
rem   run.cmd play       the same, and the brain plays too; touch the keyboard or mouse and it lets go
rem   run.cmd practice   test it in a small built-in world, no game needed
rem   run.cmd help       every command and option

if not exist "%~dp0..\build\brain.exe" (
    echo The brain isn't built yet. Run build.cmd first.
    exit /b 1
)
"%~dp0..\build\brain.exe" %*
