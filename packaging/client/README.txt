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

The first start looks for your installation where GOG's installer puts it (on Linux in Wine's
folders). If it finds none it asks for the folder once and remembers it. You can also say it
yourself, and change it later, in a console opened in this folder (a terminal on Linux; on Windows
hold Shift, right-click into the folder and choose the terminal or PowerShell):

  Windows   .\hommage install "D:\Games\HoMM 3 Complete"
  Linux     ./hommage install "$HOME/Games/HoMM 3 Complete"

The other commands are typed the same way, with .\ or ./ before them: "hommage install" alone
tells which installation is used, "hommage check" whether this package is whole, "hommage help"
the rest. A variable H3_INSTALL in your system's settings comes before what you said here.


Play with others
----------------

One of you runs the server: a download of its own, hommage-server, whose README.md tells how. It and
every player's client must be of the same release (0.1.0 and 0.1.3 go together, 0.2.0 does not). Who
runs it tells the others its address, for example "wss://h3.example.org", or "ws://192.168.1.5:7878"
at home. It must be given letter by letter as told, also on the server's own computer.

  1. The address, once: open the file settings.toml in your own folder (next section) with a text
     editor, or make it if there is none, and add these two lines at its end:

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

Settings, keys, high scores, saved games, account keys and your places in games on servers are kept
in a folder of your own, not in this one:

  Windows   %APPDATA%\hommage
  Linux     ~/.local/share/hommage

accounts.txt and seats.toml in it are secret: whoever has them can log in as you, or take your place
in a game; with a save of a game on a server he can load it. Send them to nobody. Back the folder up if you care for your saves; saves of one version
may not load in another (0.x). If the folder cannot be made the program says so and does not start;
the variable H3_PLAYER_DIR names another one.

If you start the program in a folder that already holds a settings.toml, keys.toml, scores.toml,
accounts.txt or pins.txt, or a folder "games" with saves of this program in it, that file or folder
is used instead of your own folder's; seats.toml goes where pins.txt is.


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
