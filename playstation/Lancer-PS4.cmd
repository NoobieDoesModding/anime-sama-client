@echo off
setlocal
cd /d "%~dp0"
if not defined SHADPS4 set "SHADPS4=%LOCALAPPDATA%\Programs\shadPS4\core\shadPS4.exe"
if not exist "%SHADPS4%" (
    echo shadPS4 introuvable. Definissez SHADPS4 avec le chemin de shadPS4.exe.
    pause
    exit /b 1
)
set "run=%LOCALAPPDATA%\Anime-Sama\shadPS4"
if not exist "%run%\user" mkdir "%run%\user" || exit /b 1
if not exist "%run%\user\config.json" echo {"GPU":{"internal_screen_width":1920,"internal_screen_height":1080},"Network":{"connected_to_network":true,"enable_upnp":false}}>"%run%\user\config.json"
copy /y "%SHADPS4%" "%run%\shadPS4.exe" >nul || exit /b 1
start "" /d "%run%" "%run%\shadPS4.exe" -g "%~dp0ANSM00001\eboot.bin"
