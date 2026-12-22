homm3, the client (unofficial)
==============================

A program for fans that plays Heroes of Might and Magic III Complete with a rules engine of its
own. It is not affiliated with or endorsed by Ubisoft or any other owner of the game.

YOU NEED THE GAME. This package holds no graphics, sound, video, map or text file of the game. The
program reads them from your own installation of Heroes of Might and Magic III Complete (as sold by
GOG.com). It only reads it and never changes, adds or removes a file there. Ubisoft's "HD Edition"
on Steam lacks the expansions' files and does not work.

ONE MACHINE, SO FAR. The client cannot play on a server yet: it plays against the computer, or with
several people who take turns at it (hot seat).


Start
-----

Unpack the archive into a folder of your own and keep it together: the program needs the folder
"data" beside it.

  Windows   Start h3-client.exe. Windows warns of an unknown publisher the first time ("Windows
            protected your PC"), because the program carries no bought certificate: "More info",
            then "Run anyway". To be sure first that the archive comes from this project, check it
            with the command the download page gives ("Where they come from"). SHA256SUMS there
            tells only that a download is whole (PowerShell: Get-FileHash <archive>).
            Needs 64-bit Windows 10 or later. A console window opens with the game: it tells what
            goes wrong.

  Linux     Run ./h3-client in a terminal. Needs a 64-bit PC (x86_64) with glibc 2.31 or later
            (Debian 11, Ubuntu 20.04, Fedora 32 and anything newer) and a desktop with X11 or
            Xwayland. Not for Alpine (musl).

The first start looks for your installation where GOG's installer puts it (on Linux in Wine's
folders). If it finds none it asks for the folder once and remembers it. You can also say it
yourself, and change it later, in a console opened in this folder (a terminal on Linux; on Windows
hold Shift, right-click into the folder and choose the terminal or PowerShell):

  Windows   .\h3-client install "D:\Games\HoMM 3 Complete"
  Linux     ./h3-client install "$HOME/Games/HoMM 3 Complete"

The other commands are typed the same way, with .\ or ./ before them: "h3-client install" alone
tells which installation is used, "h3-client check" whether this package is whole, "h3-client help"
the rest. A variable H3_INSTALL in your system's settings comes before what you said here.


Your own files
--------------

Settings, keys, high scores, saved games and account keys are kept in a folder of your own, not in
this one:

  Windows   %APPDATA%\homm3
  Linux     ~/.local/share/homm3

accounts.txt in it is secret: whoever has it can log in as you. Back the folder up if you care for
your saves; saves of one version may not load in another (0.x). If the folder cannot be made the
program says so and does not start; the variable H3_PLAYER_DIR names another one.

If you start the program in a folder that already holds a settings.toml, keys.toml, scores.toml,
accounts.txt or pins.txt, or a folder "games" with saves of this program in it, that file or folder
is used instead of your own folder's.


Links to servers (h3://)
------------------------

A server's web page can offer links that begin with h3://. To have your system start this program
for them (for you alone, no administrator needed):

  Windows   .\h3-client register-link
  Linux     ./h3-client register-link

unregister-link takes it back. Another program that opens these links already is left as it is: you
are told. Register again after moving the folder.

This version cannot open such links yet. On Windows a console says so; on Linux nothing is to be
seen, unless you type "./h3-client open <link>" yourself.


Update and removal
------------------

Update: unpack the new version into a new folder and delete the old one. Your own files stay. If you
registered the links, type register-link (above) again in the new folder.
Removal: unregister-link (above) if you registered the links, then delete this folder, and your
own folder (above) if you want to be rid of your saves too.


Licence
-------

This program is free software under the GNU General Public License, version 3 (LICENSE-GPL-3.txt),
without any warranty. Its own source is under version 2 of that licence or, at your option, any
later version (LICENSE-GPL-2.txt). SOURCE.txt says where the source of this very build is,
NOTICES.txt whose work is in it.
