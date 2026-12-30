@echo off
echo run.cmd started> COM1
set DISK=%~d0
set DATA=%LOCALAPPDATA%\DiscordPhoenix
mkdir %DATA%\moonlight\plugins
copy /y %DISK%\fake\*.json %DATA%\ > nul
copy /y %DISK%\plugins\*.wasm %DATA%\moonlight\plugins\ > nul
rem The probe installs the canary itself, and a first start would open MoonLight's welcome dialog.
del %DATA%\moonlight\plugins\canary.wasm
echo onboarded=true> %DATA%\moonlight\launcher.conf
powershell -NoProfile -ExecutionPolicy Bypass -File %DISK%\setup.ps1 %DISK% > %TEMP%\setup.txt 2>&1
type %TEMP%\setup.txt > COM1
echo setup done> COM1
set MOONLIGHT_DEVTOOLS=1
mkdir %LOCALAPPDATA%\MoonLight
copy /y %DISK%\moonlight\* %LOCALAPPDATA%\MoonLight\ > nul
start "" /b cmd /c "%LOCALAPPDATA%\MoonLight\moonlight.exe --discord %DISK%\discord > %TEMP%\moonlight.txt 2>&1"
set /p CLIENT=<%DISK%\client.txt
%DISK%\plugin-harness.exe live 127.0.0.1:4242 %DATA% 10.0.2.100:8080 %DISK%\discord\%CLIENT% %DISK%\plugins\canary.wasm > COM1 2>&1
set RESULT=%errorlevel%
type %TEMP%\moonlight.txt > COM1
echo live exit %RESULT% > COM1
shutdown /s /t 0
wpeutil shutdown
