@echo off
rem Starts SC HUD Extras with the built-in fake game, for trying it without Star Citizen.
cd /d "%~dp0app"
if not exist node_modules call npm install
call npm run app:mock
pause
