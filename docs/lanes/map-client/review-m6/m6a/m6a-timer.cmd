@echo off
rem The kit m6a, part 6: Red alone, one minute a turn.
setlocal
cd /d "%~dp0"
set "GAME=D:\Heroes3\HoMM 3 Complete"
if not "%~1"=="" set "GAME=%~1"
if not exist "%GAME%\Data\H3bitmap.lod" (
  echo Heroes III was not found in "%GAME%".
  echo Start it as:  m6a-timer.cmd "X:\the\right\folder"
  pause
  exit /b 1
)
if not exist out mkdir out
echo ==== m6a, part 6, %DATE% %TIME% ==== >> m6a.txt
echo The game opens in its own window. This one closes when you leave the game (Escape on the map).
h3-map-view.exe play maps\m6a-timer.h3m.gz --seed 0 --humans 0 --duration 0 --install "%GAME%" --records out --replay out\m6a-timer-game.toml --cues out\m6a-timer-sounds.txt >> m6a.txt 2>&1
if errorlevel 1 (
  echo The game ended with an error. The last lines of m6a.txt say which; please send m6a.txt back.
  pause
)
