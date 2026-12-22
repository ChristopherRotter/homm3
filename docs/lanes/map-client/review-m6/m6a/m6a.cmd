@echo off
rem The kit m6a, parts 1 to 5: a hot seat of Red and Blue on the kit's own map.
setlocal
cd /d "%~dp0"
set "GAME=D:\Heroes3\HoMM 3 Complete"
if not "%~1"=="" set "GAME=%~1"
if not exist "%GAME%\Data\H3bitmap.lod" (
  echo Heroes III was not found in "%GAME%".
  echo Start it as:  m6a.cmd "X:\the\right\folder"
  pause
  exit /b 1
)
if not exist "%GAME%\Data\Video.vid" echo Note: no Data\Video.vid there: the Tavern's film will be missing in part 5.
if not exist out mkdir out
echo ==== m6a, parts 1 to 5, %DATE% %TIME% ==== >> m6a.txt
echo The game opens in its own window. This one closes when you leave the game (Escape on the map).
h3-map-view.exe play maps\m6a.h3m.gz --seed 0 --install "%GAME%" --records out --replay out\m6a-game.toml --cues out\m6a-sounds.txt >> m6a.txt 2>&1
if errorlevel 1 (
  echo The game ended with an error. The last lines of m6a.txt say which; please send m6a.txt back.
  pause
)
