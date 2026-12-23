@echo off
rem The kit m6b, part 4: the game waits for its sounds, as the original does.
setlocal
cd /d "%~dp0"
set "GAME=D:\Heroes3\HoMM 3 Complete"
if not "%~1"=="" set "GAME=%~1"
if not exist "%GAME%\Data\H3bitmap.lod" (
  echo Heroes III was not found in "%GAME%".
  echo Start it as:  m6b-sounds.cmd "X:\the\right\folder"
  pause
  exit /b 1
)
if not exist out mkdir out
echo The game opens in its own window. This one closes when you leave the game (Escape on the map).
h3-map-view.exe play maps\sounds.h3m.gz --seed 0 --wait-for-sounds on --install "%GAME%" --records out --replay out\waits-on-game.toml --cues out\waits-on-sounds.txt > out\waits-on.txt 2>&1
if errorlevel 1 (
  echo The game ended with an error. The last lines of out\waits-on.txt say which; please send the folder out back.
  pause
)
