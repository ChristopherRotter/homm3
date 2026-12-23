@echo off
rem The kit m6b, part 5: the same game without the waits, as with the HD mod.
setlocal
cd /d "%~dp0"
set "GAME=D:\Heroes3\HoMM 3 Complete"
if not "%~1"=="" set "GAME=%~1"
if not exist "%GAME%\Data\H3bitmap.lod" (
  echo Heroes III was not found in "%GAME%".
  echo Start it as:  m6b-sounds-off.cmd "X:\the\right\folder"
  pause
  exit /b 1
)
if not exist out mkdir out
echo The game opens in its own window. This one closes when you leave the game (Escape on the map).
h3-map-view.exe play maps\sounds.h3m.gz --seed 0 --wait-for-sounds off --install "%GAME%" --records out --replay out\waits-off-game.toml --cues out\waits-off-sounds.txt > out\waits-off.txt 2>&1
if errorlevel 1 (
  echo The game ended with an error. The last lines of out\waits-off.txt say which; please send the folder out back.
  pause
)
