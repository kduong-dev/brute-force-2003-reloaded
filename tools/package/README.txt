Brute Force Reloaded
====================

An unofficial, fan-made rebuild of Brute Force (Digital Anvil / Microsoft Game
Studios, Xbox, 2003) for Windows. It plays the original game's own files from
your own copy of the disc: this download contains none of the game's files.

This is an alpha release: unfinished, and it has bugs. CHANGELOG.md lists what
it has and what is known not to work. The title screen shows its version.

Brute Force Reloaded is not affiliated with or endorsed by Microsoft. Brute
Force and its assets belong to their owners.


What you need
-------------

* Windows 10 or 11, 64-bit.
* A graphics card with DirectX 12 or Vulkan and 2 GB of video memory
  recommended. The largest levels measured use about 950 MB at their peak,
  so a graphics card with 1 GB has almost no headroom; a graphics card with
  512 MB runs out of memory, and Reloaded then says so and closes.
* An image of your Brute Force disc (an .iso: an "xiso", or a full image of
  the disc) made from the European (PAL) disc. That is the disc Reloaded is
  made and tested with, and the only one this release supports. A Japan/Asia
  disc imports with a warning but isn't supported (its menu text comes out
  garbled), and no US disc has been tested.
* About 3.4 GB free for the game's files, on the drive you unzip Reloaded to
  unless you choose another folder for them, not counting Reloaded itself
  (about 0.1 GB). It is the estimate the setup's first page gives: 1.17 GB
  copied from your disc, and about 2.2 GB it allows for the movies and the
  title's DEMOS converted from them.
* ffmpeg, free and optional, for the movies (see "The movies" below).


Quick start
-----------

1. Unzip the BruteForceReloaded folder somewhere you can write to, such as
   C:\Games: not C:\Program Files, and not your Documents either, which
   OneDrive may sync. Reloaded keeps its log in that folder, and the game's
   files (over 3 GB) too, unless you choose another folder for them.
2. Start BruteForceReloaded.exe. The exe isn't signed, so Windows SmartScreen
   may say "Windows protected your PC": click "More info", then "Run anyway".
3. The first time, Reloaded's setup takes you through a few pages, with Back
   and Next: your disc image (Browse for it, or drag it onto the window),
   where the game's files go (the folder "game" beside the exe at first, or
   a folder of your own), ffmpeg for the movies (the page can install it with
   winget, or go on without it), and the copy: the files it needs out of the
   image, once (1.17 GB, under a minute), then the disc's movies if ffmpeg is
   there (a few minutes). The last page has two tick boxes: "Check for new
   releases when Reloaded starts" (see "New releases") and "Create a
   desktop shortcut" (see "The desktop shortcut"). Then Play. Keep the
   image until the movies are converted (see "The movies"): after that
   Reloaded never reads it again, and you can delete it.

To put the game's files in another folder later: the main menu's OPTIONS,
the GAME FILES tab, Game Folder. It copies them there from your disc again,
and leaves the old folder for you to delete.

You can also drop the .iso onto BruteForceReloaded.exe itself in Explorer, or
import it from a command line, in Reloaded's folder. In a Command Prompt
(cmd.exe), start /wait keeps the prompt until the import ends:

    start /wait BruteForceReloaded.exe --import "D:\Games\Brute Force.iso"

In PowerShell (Windows Terminal's usual prompt), Start-Process -Wait does the
same:

    Start-Process -Wait .\BruteForceReloaded.exe '--import "D:\Games\Brute Force.iso"'

A folder you copied the disc into works the same way as an image. Importing
again copies nothing that is already there, and an import that was stopped
goes on from where it stopped.


The desktop shortcut
--------------------

The setup's last page has a tick box, "Create a desktop shortcut",
ticked at first. On Play it writes the game's icon picture (from your
disc's own files) as BruteForceReloaded.ico into the game's folder and
puts a shortcut, Brute Force Reloaded.lnk, on your desktop that starts
Reloaded with that icon. If a shortcut of that name is already on the
desktop, Reloaded asks before replacing it. Before the game's files are
imported the window has Windows' default icon; after that it has the game's
picture, whether the box is ticked or not.


The movies
----------

The menu's background, the opening, the credits and the mission briefings are
the disc's Bink movies, which the import converts with ffmpeg; the title's
DEMOS (the disc's Game Demos launcher) is made the same way. Reloaded doesn't
include ffmpeg. The setup's ffmpeg page can install it with winget, or
install it before the import yourself, from a command prompt:

    winget install Gyan.FFmpeg

or put ffmpeg.exe (from https://ffmpeg.org) beside BruteForceReloaded.exe.
Without it the game plays without the movies (the menu shows on black) and
without DEMOS. To convert them later, drop the disc image onto
BruteForceReloaded.exe in Explorer again, or run the import again from a
command line (above): Reloaded copies nothing it already has. Its window takes
a dropped image only while it asks for the game's files.


Controls
--------

In play, the keyboard and mouse. A gamepad works in the menus, drives the
hummer and aims and fires a turret, but doesn't control you on foot yet.

    W A S D          move
    Mouse            look and aim (click the window to take the mouse)
    Left button      fire
    Right button     aim (hold)
    Shift            sprint
    Ctrl             walk
    Space            jump
    C                dodge roll
    Z                crouch / stand
    Q                switch weapon
    R                reload
    G                use the item in the item box (a grenade: hold to charge,
                     let go to throw)
    Tab              the next item (hold: the item list)
    B                use a medkit
    E (hold)         use: panels, consoles, turrets, the hummer, the chopper
    E                get out of the hummer or the chopper; let a turret go
    V                special skill on / off
    1 2 3 4          play as Brutus, Flint, Hawk or Tex
    1-4 (hold)       squad commands for that member
    Backspace        objectives in a mission, score board in a match
    I                the mission's objectives
    Escape / pad B   close the score board
    P                first-person view on / off (Reloaded's own: the game
                     has none)
    Esc              pause menu (with the settings)

Aboard the hummer: W throttle, S brake (reverse at a stop), A D steer, Space
brake (holds it still, never reverses), H horn, Q flip it back onto its
wheels. Aboard the chopper: W S forward and back, A D turn, Space climb (and
lift off), Shift descend. On a gamepad, X gets out of both and A lets a turret
go.

The menus take the arrows, Enter and Esc, the mouse, or a gamepad. The main
menu's OPTIONS has the settings (audio, video and gameplay) and the game
files' folder, and the pause menu has the settings too.


Where Reloaded keeps things
---------------------------

* The game's files: the folder "game" beside the exe, or the one you chose
  in the setup (noted in the saves' install.toml; OPTIONS, GAME FILES shows
  it).
* The log: logs\latest.log beside the exe, and the run before it in
  logs\previous.log when the last log could be moved. A concurrent copy, or
  one whose last log is held open by another program, writes its own
  logs\latest-<number>.log. These logs remain until you remove them.
  (If Reloaded's folder can't be written, they are in
  %LOCALAPPDATA%\BruteForceReloaded\logs instead.)
* Settings: %APPDATA%\BruteForceReloaded\settings.toml.
* Saves (profiles, campaigns, unlocks): %APPDATA%\BruteForceReloaded\saves\
* The map editor's maps: %APPDATA%\BruteForceReloaded\maps\
* A cache of the editor's pictures: %LOCALAPPDATA%\BruteForceReloaded\thumbs\

To remove Reloaded, delete its folder; delete %APPDATA%\BruteForceReloaded and
%LOCALAPPDATA%\BruteForceReloaded too if you don't want its settings and saves.


New releases
------------

The setup's last page has a tick box, "Check for new releases when Reloaded
starts", ticked at first. While it is ticked, Reloaded asks GitHub once
each time it starts, once it has the game's files (never while the setup is
up), whether a newer release is out, and if one is, the title screen says
so under its version. The request carries Reloaded's version and nothing
about you (GitHub sees your IP address, as with any web page), and nothing
is downloaded: get the new release yourself from
https://github.com/kduong-dev/brute-force-2003-reloaded/releases
To turn the check off or on later: the main menu's OPTIONS, the GAME FILES
tab, Check for Updates.


Reporting a bug
---------------

Open an issue at
https://github.com/kduong-dev/brute-force-2003-reloaded/issues
saying what you did and what happened, and attach the logs\latest*.log or
logs\previous.log whose first line gives the process ID and start time of
that run. A copy's own log uses its process ID as the number. A reused ID may
have an extra number in the filename.


Licence
-------

Brute Force Reloaded's code is MIT licensed (LICENSE.txt). It is built with
open-source libraries and Bevy's Fira Mono font, whose licences are in
THIRD-PARTY-NOTICES.txt. Brute Force and its assets belong to their owners;
this download contains none of them.
