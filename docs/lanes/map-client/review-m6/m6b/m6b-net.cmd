@echo off
rem The kit m6b, parts 1 to 3: two windows on this PC, the kit's own server between them.
setlocal
cd /d "%~dp0"
set "GAME=D:\Heroes3\HoMM 3 Complete"
if not "%~1"=="" set "GAME=%~1"
if not exist "%GAME%\Data\H3bitmap.lod" (
  echo Heroes III was not found in "%GAME%".
  echo Start it as:  m6b-net.cmd "X:\the\right\folder"
  pause
  exit /b 1
)
if not exist out mkdir out
rem What an earlier start left running or behind: ended, its files kept once as out\net-before.
taskkill /f /im m6b-server.exe >nul 2>&1
if exist out\net-before rmdir /s /q out\net-before
if exist out\net move out\net out\net-before >nul
mkdir out\net
echo Starting the kit's server (on this PC only) ...
start "" /b m6b-server.exe server.toml > out\net\server.txt 2>&1
set /a N=0
:server
findstr /c:"listening on" out\net\server.txt >nul 2>&1 && goto red
set /a N+=1
if %N% geq 30 goto failed
ping -n 2 127.0.0.1 >nul
goto server
:red
echo Starting Red's window ...
start "" /b h3-map-view.exe connect ws://127.0.0.1:7984 --upload maps\Red.h3m.gz --rules custom --player 0 --computer 2 --name Red --pins out\net\red.pins --seats out\net\red.seats --record out\net\red.jsonl --cues out\net\red-sounds.txt --packs packs --window --scale 1 --install "%GAME%" > out\net\red.txt 2>&1
set /a N=0
:game
if exist out\net\server\whole\1.journal goto blue
set /a N+=1
if %N% geq 60 goto failed
ping -n 2 127.0.0.1 >nul
goto game
:blue
echo Starting Blue's window ...
start "" /b h3-map-view.exe connect ws://127.0.0.1:7984 --game 1 --player 1 --name Blue --pins out\net\blue.pins --seats out\net\blue.seats --record out\net\blue.jsonl --cues out\net\blue-sounds.txt --packs packs --window --scale 1 --install "%GAME%" > out\net\blue.txt 2>&1
echo.
echo Two windows open in a moment, one on top of the other: Red's and Blue's.
echo Leave this black window open while you play.
echo.
echo When you are done: press Escape on the map in both windows, then come back here.
pause
taskkill /f /im m6b-server.exe >nul 2>&1
findstr /b /c:"h3-map-view connect:" out\net\red.txt out\net\blue.txt && (
  echo One of the windows ended with an error, see above. Please send the folder out back.
  pause
)
exit /b 0
:failed
echo The kit's server did not start. Its last words:
type out\net\server.txt
if exist out\net\red.txt type out\net\red.txt
taskkill /f /im m6b-server.exe >nul 2>&1
echo Please send the folder out back.
pause
exit /b 1
