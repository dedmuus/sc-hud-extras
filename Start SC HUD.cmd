@echo off
rem Starts SC HUD Extras (development build) from the right folder.
cd /d "%~dp0app"
if not exist node_modules call npm install
call npm run app
pause
