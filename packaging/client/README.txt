HoMMage, an unofficial rules engine for Heroes III: the client
==============================================================

A program for fans that plays Heroes of Might and Magic III Complete with a rules engine of its
own. It is not affiliated with or endorsed by Ubisoft or any other owner of the game.

YOU NEED THE GAME. This package holds no graphics, sound, video, map or text file of the game. The
program reads them from your own installation of Heroes of Might and Magic III Complete (as sold by
GOG.com). It only reads it and never changes, adds or removes a file there. Ubisoft's "HD Edition"
on Steam lacks the expansions' files and does not work.

ALONE OR TOGETHER. You play against the computer, with several people who take turns at one computer
(hot seat), or with others over a network, on a server that one of you runs ("Play with others").
"Online", accounts and ranked play are not there yet.


Start
-----

Unpack the archive into a folder of your own and keep it together: the program needs the folder
"data" beside it.

  Windows   Start hommage.exe. Windows warns of an unknown publisher the first time ("Windows
            protected your PC"), because the program carries no bought certificate: "More info",
            then "Run anyway". To be sure first that the archive comes from this project, check it
            with the command the download page gives ("Where they come from"). SHA256SUMS there
            tells only that a download is whole (PowerShell: Get-FileHash <archive>).
            Needs 64-bit Windows 10 or later. A console window opens with the game: it tells what
            goes wrong.

  Linux     Run ./hommage in a terminal. Needs a 64-bit PC (x86_64) with glibc 2.31 or later
            (Debian 11, Ubuntu 20.04, Fedora 32 and anything newer) and a desktop with X11 or
            Xwayland. Not for Alpine (musl).

The first start asks, each question once, in a window of the system's (or in the console, where
there is none; on Linux start it in a terminal, it asks nothing without one):

  1. New install, or the update of an older one? A new install stays in this folder. An update puts
     this version in the place of the older install in that one's folder ("Update and removal").
  2. Where is Heroes III? It looks where GOG's installer puts it (on Linux in Wine's folders) and
     shows what it found; you can choose another folder.
  3. Copy its files? "Copy" copies the files the program needs, and only those, into the folder
     "game" here (about 1 GB, more than half of it videos). It then reads the copy, and your
     installation is neither needed nor touched any more; a map you get later goes into game/Maps.
     "Read in place" reads them where they are.

Who quits is asked again at the next start. Do not unpack the archive into the folder of Heroes III:
the program writes nothing in there, so it can keep neither your saves nor a copy beside it. It says
so, and offers to go into another folder.

The same without a window, and to change it later, in a console opened in this folder (a terminal on
Linux; on Windows hold Shift, right-click into the folder and choose the terminal or PowerShell):

  Windows   .\hommage install --copy "D:\Games\HoMM 3 Complete"
  Linux     ./hommage install --copy "$HOME/Games/HoMM 3 Complete"

Without --copy the files are read in place; a copy that is there already comes first, so delete the
folder "game" then.

The other commands are typed the same way, with .\ or ./ before them: "hommage install" alone
tells which installation is used and where your own files lie, "hommage check" whether this package
is whole, "hommage help" the rest. A variable H3_INSTALL in your system's settings comes before what
you said here, and nothing is asked then.


Play with others
----------------

One of you runs the server: a download of its own, hommage-server, whose README.md tells how. It and
every player's client must be of the same release (0.1.0 and 0.1.3 go together, 0.2.0 does not). Who
runs it tells the others its address, for example "wss://h3.example.org", or "ws://192.168.1.5:7878"
at home. It must be given letter by letter as told, also on the server's own computer.

  1. The address, once: open the file settings.toml in this folder (next section) with a text editor,
     or make it if there is none, and add these two lines at its end:

         [network]
         server = "wss://h3.example.org"

     Without "ws://" or "wss://" before it an address means ws:// and port 7878, so at home
     "192.168.1.5" is enough. Without the lines, the button Search in step 2 asks for the address;
     that lasts until you close the program, and a long address does not fit in there.

  2. In the game: New Game, Multiplayer, TCP/IP, after you typed your name there. You see the games
     of this server.

  3. One of you presses Host and picks the map: one from the folder "Maps" of the own installation,
     for two or more human players, its file at most 1 MB. The others mark that game in the list and
     press Join; they need no copy of the map. Choose town, hero and bonus and talk in the chat. The
     host then presses Begin.

Not possible yet: "Online", accounts and ranked play, the other kinds of connection (IPX, modem,
direct), a random map with others, a saved game with others that you began without a server, single
battles. A server that asks for an account
does not let you play.

If the connection breaks, the program calls the server again by itself. Your place is kept for five
minutes, unless the server says otherwise; then the computer plays on in your place. Main Menu and
Quit, once you confirm them, give your place up for good.

Every player can save at any time (the key S, or Save Game in the options); the game goes on and
nobody is told. The program also saves by itself at the end of each of your turns (AUTOSAVE). To go
on another day all of you close the program: a game nobody is in any more stops after two minutes,
unless the server says otherwise. Then Load Game, Multiplayer, TCP/IP: one of you presses Host and
picks his save, the others mark that game in the list and press Join, and the host presses Load. The
others need no save. A colour that nobody takes is the computer's. The server keeps the games, your
files only lead to them: they load on the same server alone, and as long as it runs the same version.

If your program closed while others play on, go back the same way: Load Game, Multiplayer, TCP/IP,
mark your game in the list and press Join.

If Host only leads back to the menu, the console (on Linux, the terminal) tells why. "TooManyGames":
you have as many unfinished games on this server as it allows, two if nobody changed that. Return
to one and finish it or give it up.


Your own files
--------------

In this folder, beside the program:

  settings.toml     the settings, your name and the address of your server
  keys.toml         the keyboard, if you change it
  scores.toml       the high scores
  saves             your saved games
  install.txt       which Heroes III is read
  game              the copy of its files, if you made one

To keep them, or to take them to another computer, copy this whole folder. Do not give it to others
once you used it: the copy of the game's files in it is yours alone. Give them the download. Two
people who share the computer and this folder share its saves too; whoever wants his own unpacks the
archive once more.

What is secret is not in it, but in a folder of your own that other users of the computer cannot
read:

  Windows   %APPDATA%\hommage
  Linux     ~/.local/share/hommage

  accounts.txt      the keys of your accounts on servers
  seats.toml        your places in games on servers
  pins.txt          the servers you met
  games             your saves of games on servers, each with the key to it
  installs.txt      where you installed this program (not secret)

Whoever has the first two can log in as you, or take your place in a game; with a save of a game on
a server he can load it. Send them to nobody. Back that folder up as well, and take it along if you
play on servers.

Settings, scores and saves of an earlier try that lie in that folder are copied into this one when
you answer the first start's questions, and stay there as well. Nothing secret is copied.

If this folder cannot be written any more (a disk that is read-only), the program asks once whether
to go on, and reads and keeps your settings, scores and saves in your own folder until it can. Saves
of one version may not load in another (0.x). The variable H3_PLAYER_DIR names another folder for
all of these files.


Links to servers (hommage://)
-----------------------------

A server's web page can offer links that begin with hommage://. To have your system start this
program for them (for you alone, no administrator needed):

  Windows   .\hommage register-link
  Linux     ./hommage register-link

unregister-link takes it back. Another program that opens these links already is left as it is: you
are told. Register again after moving the folder.

This version cannot open such links yet. On Windows a console says so; on Linux nothing is to be
seen, unless you type "./hommage open <link>" yourself.


Update and removal
------------------

Update: unpack the new version into a new folder and start it there. Its first question is whether
it is a new install or an update; for the update it proposes your last install, or asks for its
folder. Only the program's own files there are replaced (FILES.txt names them); settings, saves and
the copy of the game stay. Close the old program first. If something goes wrong, the old version is
put back; if the computer stopped on the way, start the new version once more and choose Update
again. From then on start it in the old folder. The program tells you when the new one can be
deleted: when nothing but the package is in it. The links (above) follow it.
In a console: .\hommage install --update "<the older install's folder>" (on Linux ./hommage).

Do not delete an install's folder to update it: your settings and saves are in it.

Removal: unregister-link (above) if you registered the links, then delete this folder, with your
settings, your saves and the copy of the game in it (if you unpacked the program among other things
of yours, only what FILES.txt names and what is listed above), and your own folder (above). The
files of the copy are marked read-only, so that nobody changes them by mistake: Windows may ask once
whether to delete them all the same. Your installation of Heroes III stays as it is. To remove the
copy alone, delete the folder "game", after you moved maps of your own out of it; the next start
asks where Heroes III is.

If you gave the program another name, the update leaves that one as it is: it is still the old
version. The update says so, and which program to start.

If the program says that its folder is not whole, a file is missing in it, often because a virus
scanner took it away: your settings and saves are untouched, and it says what to put back.


Licence
-------

This program is free software under the GNU General Public License, version 3 (LICENSE-GPL-3.txt),
without any warranty. Its own source is under version 2 of that licence or, at your option, any
later version (LICENSE-GPL-2.txt). SOURCE.txt says where the source of this very build is,
NOTICES.txt whose work is in it.
