@echo off
rem The kit m6b, part 6: a new game whose starting artifact completes a combination.
setlocal
cd /d "%~dp0"
set "GAME=D:\Heroes3\HoMM 3 Complete"
if not "%~1"=="" set "GAME=%~1"
if not exist "%GAME%\Data\H3bitmap.lod" (
  echo Heroes III was not found in "%GAME%".
  echo Start it as:  m6b-start.cmd "X:\the\right\folder"
  pause
  exit /b 1
)
if not exist out mkdir out
echo The game opens in its own window. This one closes when you leave the game (Escape on the map).
h3-map-view.exe play maps\start.h3m.gz --seed 0 --humans 0 --bonus artifact --install "%GAME%" --records out --replay out\start-game.toml --cues out\start-sounds.txt > out\start.txt 2>&1
if errorlevel 1 (
  echo The game ended with an error. The last lines of out\start.txt say which; please send the folder out back.
  pause
)
