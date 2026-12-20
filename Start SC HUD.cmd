@echo off
rem Starts the SC HUD overlay (development build) from the right folder.
cd /d "%~dp0app"
if not exist node_modules call npm install
call npm run app
pause
