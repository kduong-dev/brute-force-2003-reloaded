# The first-run setup (#801, of the release epic #44)

`src/bin/play_setup.rs` (the pages, their input and test hooks), `src/bin/play_setup_look.rs` (how they
are drawn), `src/bin/play_game_files.rs` (when the setup comes up), `src/bin/play_settings_menu.rs` and
`src/bin/play_menu.rs` (OPTIONS' Game Folder, which opens it over the menu), and the import's machinery under it:
`src/bin/play_import.rs` (`Running`, the import's thread: the copy, the movies and the Game Demos
launcher, #763, #764, #790), `src/import.rs` (the disc's check and the folder's survey), `src/movies.rs`
and `src/demos.rs`. Where the chosen folder is kept: `src/bin/play_saves.rs` (`GameFiles`) and
`src/game_dir.rs` (`choose`).

A player who starts Reloaded without the game's files gets a setup of six pages, with Back and Next, in
Reloaded's own words: choose the disc, choose where its files go, get ffmpeg (or go on without it), copy,
play. It takes the place of #762's message and #763's "drop your disc image on this window" screen
([game-files.md](game-files.md), [import.md](import.md)); the import underneath is theirs, unchanged. The
product owner asked for it on 2026-12-18 ("a wizard with friendly UX"). OPTIONS' GAME FILES tab opens the
same pages later, to copy the files into another folder ("OPTIONS' Game Folder", below).

## For a player

1. Start `bf_play.exe`. Without the game's files the setup's first page comes up: what Reloaded needs (an
   image of the Brute Force disc or a folder it was copied into, the European disc, about 3.4 GB, ffmpeg).
2. **Your Brute Force disc:** Browse for the `.iso` (or for the folder the disc was copied into), or drop
   it on the window. The page says at once what it is.
3. **Where the game's files go:** `game` beside `bf_play.exe` at first; Browse for another folder or
   drive. The page says the space needed and free, and refuses a folder that can't be used, with why.
4. **Movies and demos:** whether ffmpeg is on the PC. Without it: install it with winget from the page,
   or by hand, or continue without the movies and the title's DEMOS.
5. **Copying:** one bar, the step, the time left; Cancel asks first ("Cancel the copy?"), and Copy again
   goes on from where it stopped.
6. **Ready to play:** what was copied, what is missing and how to add it later, and two tick boxes,
   both ticked: **Check for new releases when Reloaded starts** (it asks GitHub once each start, sending
   only Reloaded's version; a press is kept at once, however the setup is left; OPTIONS, GAME FILES
   changes it later), and **Create a desktop shortcut** (#849: on Play it writes the game's icon picture
   as `BruteForceReloaded.ico` into the game folder and creates `Brute Force Reloaded.lnk` on the
   desktop, pointing at the exe, which starts in its folder, with that `.ico` as its icon; it never
   replaces a shortcut of that name without asking). Play starts the game.

A start that doesn't find the files in the folder the setup noted (a drive unplugged, the folder moved or
deleted) names that folder on the first page, with **Look again** beside Next. To put the files in another
folder later: OPTIONS, GAME FILES, Game Folder.

The next start finds the files in the chosen folder and goes straight to the title. An `.iso` dropped
on `bf_play.exe` itself opens the setup with that disc chosen; `bf_play.exe --import <image>` still
imports on the console (import.md, "The console").

**A folder that can't be reached** (#872). A network share whose server is off or gone takes Windows some
21 s to answer. Reloaded looks for the files on the boot's thread (play_menu.rs `boot_thread`), not on the
window's: the window comes up at once; after a second without an answer the boot screen says "Looking for
the game's files..." with the folder under it (play_setup_look.rs `waiting_words`), and the setup's page
(or the title) follows when the answer comes. A folder on a disk answers in milliseconds, and the boot
screen is as before (`start_boot` waits up to 250 ms for the look, so its pictures are in the first frame).
The window's icon (play_icon.rs) is looked for on a thread too. Look again works the same way, and lets the
player give the folder up after a second ("The pages", Welcome, #873).

With the title or a page up, the window's thread waits for no folder that may not answer (#1026). It asks
what the boot's look found, which is kept for the run (game_dir.rs `Kept`,
[game-files.md](game-files.md) "The order"): OPTIONS' Game Folder, the credits and the movies read from
that folder, and nothing before its place is touched again. A folder picked in Browse is looked at on a
thread ("The pages", below). The disc an import manifest names, and whether a copy would be made inside the
folder in use, are looked up on a thread the window waits a quarter of a second for (`LOOK_SOON`): without
an answer the disc is filled in when it comes ("OPTIONS' Game Folder", below), and the two folders are
compared by their names.

## The pages

The page number and the six squares at the top right are the step (`Page::step`); a page has its words,
its buttons (Browse ..., in the body) and Back and the way on in the row under the panel.

1. **Welcome to Brute Force Reloaded** (`welcome`): what Reloaded is, that the setup copies what it needs
   once, and what is needed: the image or folder, the European (PAL) disc ("Reloaded is made and tested
   with it, and other discs aren't supported yet"), "about 3.4 GB free on a drive: 1.17 GB of the game's
   files, and about 2.2 GB of movies and demos" (the PAL disc's 1,169,186,390 bytes, and the movies' and
   the launcher's planned room, `MOVIES_BYTES` and `DEMOS_BYTES`: the plans' "about 1.60 GB" and "about
   0.64 GB" on #763's console; they come to 1.45 and 0.47 GB), and ffmpeg. Quit and Next.
   * Files that are there but **don't read** (a broken `common.tgz`, game-files.md): "The game's files
     need copying again", the folder and the error first. The copy into that folder is then fresh (every
     file copied again, import.md "The repair").
   * An image **named on the command line** while the files are there: "The game's files are in this
     folder already", and **Play now** in Quit's place (the files as they are), or Next (copy what is
     missing, convert what isn't there).
   * The install file's folder **without the files** (`Came::Gone`, #801's review: a returning player
     whose drive is unplugged): "The game's files aren't there", "Reloaded reads them from this folder,
     and can't find them there now:" and the folder, then what is wrong, in amber: "Its drive isn't there.
     If it is a drive you unplugged, plug it in, then press Look again." (no part of its path is there),
     "That folder isn't there now: it was moved, renamed or deleted. If you moved it back, press Look
     again." or "The folder is there, but the game's files aren't in it now. If you put them back, press
     Look again."; then Next to set them up again. Quit, **Look again** (in focus: the boot reads again,
     and this page comes back if they still aren't there) and Next. Not with `BF_GAME_DIR` set (its own
     folder is the lookup's then). The page looks at the folder on a worker
     (`GoneCheck`), at most once a second and with only one look under way. It keeps the last answer
     while the disk is slow, and says "Checking the folder..." until the first answer. Files
     put back while it is up are seen on a later look: "The game's files look to be back", "Reloaded reads them
     from this folder:", the folder, and "The game's files look to be in it again: press Look again." in
     green (#825: before, it went on saying the folder was there without them). "Look to be" (#825's
     review): the page sees only their key file, `data\common.tgz`, which may not read; Look again's boot
     reads it, and one that doesn't read gives "The game's files need copying again". While Look again's
     boot runs (#825), the page says "Looking for the game's files...", Look again says "Looking...", and
     none of its buttons can be pressed, as the last page's Play while its boot runs (`Again::Looking`): a
     second press can't start a second boot. The look is on the boot's thread (#872), so the window goes on
     drawing and taking input while it lasts (#873: before, the boot read the DNA unlocks on the window's
     thread first, which held it until the folder answered). After a second without an answer
     (`LOOK_GRACE`: a network folder that can't be reached answers after some 21 s) the page says "Still
     looking: that folder hasn't answered yet. Next sets them up again without waiting.", and Next and Quit
     are on, no button in focus, so that a second Enter or A does nothing; START presses Next. Next, or a
     disc dropped on the window (not taken before then), gives the look up (`abandon_look`): play_menu.rs
     `finish_boot` drops the thread's channel while the setup is up, so the late answer changes nothing.
     A look that finds the files after that goes on to "Starting the game..." (`Again::Found`), with nothing
     to press; a quick one (a folder on a disk) reads on under "Looking...", as before. When the files are
     back, the title comes in; when they still aren't there, the page comes back saying "Reloaded looked
     again: they still aren't there." under what is wrong (`Again::Missed`), as soon as the boot returns,
     even while the folder look is pending (#830). (The buttons were off during a boot before #825 too,
     under "Starting the game...", `Setup::content`; #825 gave Look again its own words, and the line
     after.)
2. **Your Brute Force disc** (`disc_page`): the chosen disc in a box ("No disc chosen yet"), **Browse for
   an image...** and **Browse for a folder...** (Windows' own dialogs: Windows has no dialog that picks a
   file or a folder, so two buttons), and the check's answer, made on a thread with #763's checks
   (`import::open`, `check`) as soon as a disc is chosen:
   * the PAL disc: "Brute Force, version 7, Europe (PAL): the disc Reloaded is made with." in green, and
     what will be copied (173 files, 1.17 GB, then the movies and the launcher to convert). A region-free
     copy says "A region-free copy of it." before the count;
   * **a copy Reloaded made** of the disc's files, chosen as the disc (the game's files folder, its root or
     its `data` folder), says "A copy Reloaded made of it." and is the disc its `import.toml` records:
     `import::check` takes the record only when both its SHA-1s, of `default.xbe` and `common.tgz`, match
     the folder's, and takes the region from it where the copy's own files can't say (import.md "The disc:
     its region and version"). Such a copy has neither the disc's movies nor its Game Demos launcher
     (`Report::movies` is 0, `launcher` false), so the page says "It has none of the disc's movies or its
     Game Demos launcher to convert: for them, choose your disc or its image." (also of a copy of someone's
     own that lacks them; one that lacks only one says which). Before #840 the PAL copy checked as "the US
     (NTSC-U)" in green, and the next pages said the movies and the launcher were all in the folder already
     (a plan with nothing to make);
   * a Browse whose window met an error Reloaded didn't expect (its thread panicked, `pick_failed`):
     "The window to choose it in didn't work", then the error and "Try Browse again, or drop the image on
     this window." (on the folder page, "Try Browse again."), until the next Browse, choice or page. Before
     #840 it was taken as a cancelled pick, without a word;
   * another Brute Force disc (the Japan/Asia one, a US one): its title, version and region, the import's
     warning in amber, and the way on is **Use it anyway**: the product owner's decision 4 of 2026-12-13
     on #767 (and #765), "warn and continue". #801's text lists "a non-PAL disc" among the refusals; the
     setup keeps to the product owner's decision;
   * a refusal in the import's own words, in orange: not an Xbox disc image, an Xbox disc but not Brute
     Force ("it is BLiNX: The Time Sweeper (title id 4D530013)"), compressed, part of a split image, a
     folder with no `default.xbe`; then "Choose another image or folder." Next stays off. A check that
     met an error Reloaded didn't expect (its thread panicked: `Job`) is refused as "Reloaded can't read
     it", the disc, and "Reloaded met an error it didn't expect (said on the console)" (`unexpected`; a
     release build's names its log, below: "An error Reloaded didn't expect").
3. **Where the game's files go** (`folder_page`): the folder in its box, what it is ("The usual place: a
   folder named game beside Reloaded.", "A new folder, Brute Force, in the one you chose, which holds other
   things.", the one an earlier setup chose), **Browse...** and **Use the usual place** (when the folder
   isn't it). A folder picked that holds other things gets a `Brute Force` folder of its own in it
   (`game_folder_in`: an empty folder, one that doesn't exist yet, or one with a copy in it is used as it
   is). It is looked at on a thread before it is chosen (`looking_at`, #1026: a network folder that can't
   be reached holds one some 21 s, and held the window as long): until it answers, the page says "Looking
   at the folder you chose..." and Next is off. When that `Brute Force` folder is there already
   (`How::Picked`'s `there`, looked at as the folder is picked), the page says so: "The Brute Force folder in
   the one you chose is there already: the game's files go into it, and the rest of what it holds is left as
   it is." (#828: it said "A new folder" of it too). That is what the copy does there (import.md
   "Importing again"): what an earlier copy of the same disc left whole is kept, the disc's other files are
   copied over any of the same name, the files an earlier copy of another disc left that this one hasn't are
   taken away, and nothing else is touched. The folder is looked at on a thread (`survey`, for the disc
   chosen) and the page says:
   * "Space needed: about 3.40 GB (the game's files 1.17 GB, the movies 1.60 GB, the Game Demos launcher
     0.64 GB). Free on the drive: 101.20 GB." (`space_lines`: the import's plan there, with what an
     earlier copy left counted out, and the movies' and launcher's plans), then "Reloaded can write here,
     and the drive has the room." in green; with a disc that has neither movies nor launcher (a copy
     Reloaded made), "Space needed: about 1.17 GB (the game's files: what you chose has no movies or
     launcher to convert).", or "The game's files are all in this folder already: nothing to copy." (#840:
     both said the movies and launcher were there);
   * warnings: room for the game's files but not for the movies and demos ("... (about 1.97 GB more):
     free some room, or choose another drive."), and a folder in OneDrive (under `%OneDrive%`,
     `%OneDriveConsumer%` or `%OneDriveCommercial%`: "which would upload the gigabytes, and fetch those it
     keeps online only as Reloaded reads them. A folder outside OneDrive is better.");
   * refusals (`Refusal`), each with what to do, Next off: a folder kept with Reloaded's builds (a cargo
     build's folder, under a target folder or `.cargo`: play_import.rs `with_builds`, import.md "Where it
     writes"); one Windows keeps for installed programs ("Programs can't write under Program Files or the
     Windows folder without an administrator's rights. Choose another folder: C:\Games, say, or a folder on
     another drive.", Windows' words under it: not Documents, which OneDrive may hold, #801's review);
     another one Windows doesn't let Reloaded write in; a
     drive that isn't there; a file in the way; the folder the disc was copied into; a drive without the
     room for the game's files ("The game's files need 1.24 GB free on the drive (with a little to
     spare), and it has 0.30 GB."). Whether Reloaded can write is tried as the copy writes
     (`import::can_write`): a probe file made and taken away in the folder; when the folder isn't there
     yet, the folders missing from its path are made under the nearest one that is, the probe made in the
     folder, then the probe and only the folders it made taken away, so nothing is left before the copy.
     #801's review: a probe in the nearest folder that is there refused `C:\` (Windows lets a user make
     folders there, not files), so `C:\Brute Force`, or a noted `C:\Games\Brute Force` after `C:\Games`
     was deleted, was refused with "Access is denied".
   * a look that met an error Reloaded didn't expect (the survey's thread panicked: `Refusal::Failed`):
     "Reloaded couldn't look at that folder" in orange, the error ("Reloaded met an error it didn't expect
     (said on the console)"), and "Choose another folder, or choose this one again to look again.", Next
     off. The refusal is kept for that disc and folder until the disc or the folder is chosen again, the
     same one too (#829: the survey's answer was dropped, the page looked again the next frame and said
     "Checking the folder..." without end, a panic each time).

   Until the survey answers, the page says "Checking the folder..." (and while the disc is still being
   checked: the survey waits for it). A survey is kept for the disc as it was chosen (`Survey::source`,
   `surveyed`), not as its check names it: a copy's `data` folder chosen as the disc checks as the copy's
   root, the folder above it (import.md "For a player"), and a survey kept for that root never matched the
   disc chosen, so the page looked at the folder again as each look ended (925 times in a 40-second run
   of main's exe, below) and said "Checking the folder..." without end, Next off. A survey goes with the
   choice of the disc as with the folder's (`choose_disc`, `choose_folder`): a disc chosen again, the same
   one too (a drop, Browse), is checked again and the folder looked at again once it has checked. Before
   #833's review the same disc chosen again kept the last survey, a refusal for one that panicked, or one
   from before a copy into that folder, whose space needed the copy had made stale (an image dropped on
   the last page after a whole copy, Next: "the game's files 1.17 GB" still to copy).
4. **Movies and demos** (`ffmpeg_page`): why ffmpeg is needed and about how long the conversions take
   ("about 4 more minutes (40 movies, 24 parts of the launcher)", at `FRAME_RATE` and `DEMO_RATE`). ffmpeg
   is looked for as movies.rs `find` does (beside the exe, PATH, the PATH Windows has now, winget's Links
   folder: import.md "The PATH Windows has now"), on a thread.
   * Found: "ffmpeg 7.1-essentials_build-www.gyan.dev is ready (in winget's Links folder):" and its path;
     Next.
   * Not found: what is left out without it (in amber), **Install with winget** (winget in a console
     window of its own, where it shows its progress and asks its questions: `winget install --id
     Gyan.FFmpeg --exact --source winget`; the setup installs nothing by itself), **Look again**, the
     command, and
     ffmpeg.org's way (its `ffmpeg.exe` beside Reloaded, the exe's folder named); the way on is
     **Continue without**. While the page waits it looks again every 3 s (`RECHECK`), so an ffmpeg
     installed meanwhile, by the button or by hand, is found without starting Reloaded again; when winget
     ends without one, the page says so ("winget ended without installing it (exit code 1): its window
     says why, until a key is pressed there."), and when winget isn't there (cmd.exe's exit code 9009,
     `NOT_FOUND_CODE`), "winget isn't on this PC (Windows 10 and 11 have it with the Microsoft Store's
     App Installer). Download ffmpeg from ffmpeg.org instead."
   * With a disc that has neither movies nor launcher (above), the page says "What you chose has none of
     them, so there's nothing to convert. For them, go back and choose your disc or its image." in place
     of the rest: no ffmpeg line, no winget (#840).
   * **winget's window** (`winget_line`, #801's review): Reloaded runs `cmd.exe /d /v:off /c start
     "Installing ffmpeg for Brute Force Reloaded" /wait cmd.exe /d /v:on /c "winget install ... & set
     "rc=!errorlevel!" & if not "!rc!"=="0" (echo ... & pause) & exit !rc!"` with no window of its own.
     `start` opens a new console for the inner cmd.exe, with that console's own input and output: Rust's
     `Command` hands a child Reloaded's own handles (`STARTF_USESTDHANDLES`), so a console made for winget
     itself stayed blank and couldn't be answered, and a release build's output goes to its log file
     (#765, release.md). When winget fails, the window says its exit code and waits for a key, so what
     winget said stays up; `start /wait` hands the exit code back to the page.
5. **Copying** (`copy_page`): From and Into, the step ("Step 1 of 3: copying the game's files", "Step 2 of
   3: converting the movies", "Step 3 of 3: converting the Game Demos launcher"), **one bar** over the
   three, the file, movie or part at hand ("294 of 1,169 MB (25%): data\m09_c.tgz, 34 of 173", "mb01, 21
   of 40: 3,576 of 3,982 frames (50% of the movies)"), and the time left ("Working out the time left...",
   then "Less than a minute left", "About a minute left", "About 3 minutes left"). Without ffmpeg there is
   one step and the launcher's parts that need none. **Cancel** (or Esc, B) asks first: "Cancel the
   copy?" in amber, "What is copied so far is kept, and Copy again goes on from where it stopped.", with
   **Cancel the copy** and **Keep copying** (#801's review). Keep copying is in focus, so a second Enter,
   Space or A doesn't stop the copy by chance; Esc or B on the question keeps copying, and START never
   presses Cancel or Cancel the copy. Cancel the copy, or the window's close, stops it as #763's Esc did: the file being copied isn't kept (`.part`), `common.tgz` comes last so the folder
   isn't the game's until the copy is whole, and a movie or launcher part is made under a temporary name,
   so nothing half made is ever read. The page then says what was kept, with Back and **Copy again**
   (which goes on from where it stopped: import.md "Importing again"). A copy that fails says why in the
   import's words, with Back and Copy again. When the files are in and only their conversion was cancelled
   or stopped on an error, the page offers **Play without them** too, which goes on to the last page
   (below: what that leaves out, and the tick box) rather than straight into the game (#770's review).
6. **Ready to play** (`done_page`): "The game's files are in:" and the folder; the copy's summary
   ("Copied 106 files (0.58 GB) in 9.7 s, 59 MB/s; 67 were there already."), the movies' and the
   launcher's; what is missing and how to add it later (an ffmpeg the conversions ran with counts as
   there, so it isn't asked for, though the ffmpeg page didn't find one: installed during the copy, #841) ("To add them later, install ffmpeg (...), then
   drop your disc image on bf_play.exe: Reloaded copies nothing it has already, and converts them."), and
   where the folder is noted. **Play**: the boot runs again in the same run (play_menu.rs `finish_boot`,
   as after #763's import), the page saying "Starting the game..." with its buttons off until the boot
   has read the files, then the title comes in. (OPTIONS' Game Folder's last page: below.)

   **The tick box** (#770, the product owner's change of 2026-12-19; `UPDATES`, `Setup::updates`): under
   the page's lines, **Check for new releases when Reloaded starts**, then "Reloaded asks GitHub once each
   start, and sends it only Reloaded's version. You can change this later in OPTIONS, GAME FILES." It is
   a button of the page with its box before its words (play_setup_look.rs `button`: a 14-unit square in the
   field's dark with the selected word's edge, U+2714 HEAVY CHECK MARK in it from Windows' Segoe UI
   Symbol, `TICK_FONT`, whose letters the setup's other fonts don't have, at 14 units, `TICK_SIZE`: about
   71% by 75% of the box, with some of its dark round the tick; an "x" where that file isn't there), so the
   focus, the keys, the pad and the mouse reach it as any button (Tab or the arrows to it, then Enter,
   Space, A or a click ticks or clears it; the focus starts on Play, so Enter still plays). It is ticked
   as the settings' `game_files.check_updates` is when the setup opens: on, the setting's default, unless
   the player's settings say off. **Each press keeps it** in that setting at once (`keep_updates`, #834),
   and Play keeps it again: in a player's run the settings file writes a change at once (or when the
   second since its last write is up) and once more as Reloaded exits ([settings.md](settings.md),
   `WRITE_EVERY`), so the box holds however the page is left: Play, or the window closed (Esc and B do
   nothing on this page: it has no Back, and its legend leaves them out, "The look" below). Before #834
   only Play kept it, and a box cleared before the window was closed was lost, the next start asking
   GitHub. Its buttons are off with the rest while the boot runs.
   **Nothing is asked while the setup is up**: the check for a newer release waits until the boot has
   read the game's files and no setup is up (play_update.rs `ready`, [menu.md](menu.md) "A newer
   release"), then follows the setting, so a cleared box asks nothing. "Play without them" on the copy
   page (the files in, their conversion cancelled or stopped) comes to this page too, so every first-run
   setup that ends in the game passes the box (#770's review: it went straight into the game, the setting
   left at its default). The page then says what was copied, "The conversion was cancelled: what was
   converted so far is kept, and the game goes on without the rest." (or "stopped on an error (said on
   the console)", below), and "To convert the rest later, drop your disc image on bf_play.exe: Reloaded
   copies nothing it has already, and converts what is missing." **Without ffmpeg** that line gives way to
   the ffmpeg one, which then ends "and converts what is missing." (#833: the page said to drop the disc
   image twice, once in each): the movies or the launcher waiting for ffmpeg, "To add them later, install
   ffmpeg (winget ...), then drop your disc image on bf_play.exe: Reloaded copies nothing it has already,
   and converts what is missing." A conversion that stopped before its movies' part could say there was
   no ffmpeg (an error as it began, or a cancel then) has no ffmpeg line, so where the setup found none
   the line on the rest says it: "To convert the rest later, install ffmpeg (winget ...), then drop your
   disc image on bf_play.exe: ..." (#833's review: it said the drop alone, which without ffmpeg makes only
   the launcher's parts that need none). OPTIONS' Game Folder's last page has no tick box: the setting is
   on the tab it was opened from.

   **The icon file and the desktop shortcut** (#849; `SHORTCUT`, `Setup::shortcut`, `finish_extras`): the last page's second tick box, **Create a desktop shortcut**, ticked at first and off while Play's boot runs (not on OPTIONS' Game Folder's page). On Play of the first-run setup: the game's icon picture `h_10198036` is read from the imported files (`splash_screen.tgz`) and written as `BruteForceReloaded.ico` (the six sizes) into the game folder, and when the box is ticked `Brute Force Reloaded.lnk` is made on the desktop by COM's `IShellLinkW` (`IPersistFile::Save`): target the exe, working folder the exe's folder, icon that `.ico`, description "Brute Force Reloaded". A shortcut of that name already there is never replaced without asking: a yes/no message box, owned by Reloaded's window, asks, and No keeps it; a test run opens no dialog and keeps it, or `BF_TEST_REPLACE=yes|no` answers it. What can't be done is said on the console and Play goes on. Test hook `BF_TEST_DESKTOP=<folder>` names the folder to put the shortcut in instead of the player's desktop (a test run without it makes no shortcut). Checked on this branch: `icon::tests` (bf_play's tests) make a real `Brute Force Reloaded.lnk` in a scratch folder with COM's `IShellLinkW` and check that an existing one is kept on No and replaced on Yes; `icon_art`'s tests cover the `.ico` file. Not checked: the setup's Play with game data, the message box, and the shortcut on a real desktop (no game data, no Windows Sandbox here). Round 2: `cargo build --bins` with no warnings (with only the `windows` features Win32_Foundation, Win32_System_Com and Win32_UI_Shell), `cargo test --lib` 295 passed, 2 ignored, `cargo test --bin bf_play` 1,687 passed, 1 ignored; `BF_TEST_REPLACE` answers the replace question in a test run, the box is owned by Reloaded's window, and the tests never touch the real desktop.

**`BF_DATA_DIR` naming a folder without the files** has no setup: the run reads only that folder, so the
page is the trouble's words ("Brute Force Reloaded can't find the game's files", game-files.md) with
Quit, and no step squares.

### An error Reloaded didn't expect

A bug (a panic on the disc check's, the folder survey's or the import's thread) is said on the page in
Reloaded's own words, which send the player to the error's own: "(said on the console)" in a debug build.
A release build has no console (#765: its lines go to `logs\latest.log` beside the exe, release.md "The
log"), so there the words name that file (play_release.rs `said_where`, #833): "Reloaded met an error it
didn't expect (said in logs\latest.log beside bf_play.exe)" on the disc and folder pages (`unexpected`),
"The conversion stopped on an error (said in logs\latest.log beside bf_play.exe): ..." on the last page,
and "Reloaded met something it didn't expect, said in logs\latest.log beside bf_play.exe." under "The
import stopped on an error" on the copy page (play_import.rs `panicked`). The file is the one the run
opened: `latest-<pid>.log` when `latest.log` couldn't be renamed away, its whole path when it is in
`%LOCALAPPDATA%\BruteForceReloaded\logs` (an exe in a folder that can't be written), and the exe by its
own name; a release run with no log file says neither.

**The boot's own thread** (the look for the files, then the read of them: play_menu.rs `boot_thread`) can
stop the same way (#1027). The window's thread took a thread that had stopped for one with nothing to say
yet (`hear`'s `try_recv().ok()`), and the boot screen stayed up for good. Now `spawn_boot` keeps the panic's
words before the thread's channel closes, and `hear` says `Stopped` when it finds the channel closed with an
answer still owed. A page of its own takes the boot screen's place, or the setup's when the boot runs behind
it (`Came::Stopped`, `stopped`): "Reloaded couldn't start", "It met an error it didn't expect while reading
the game's files, and it can't go on.", the error's words (the first 300 characters of a long one), "Quit,
then start Reloaded again.", where the error is said too, and Quit alone (Esc and B press it; a drop isn't
taken). A run with no screen for a player exits with 1. The console, or the log, has the panic's own line and
`startup: the thread that reads the game's files stopped without an answer: <words>`.

### The bar and the time left

The bar is the share of the whole: each step weighs the time it is guessed to take at the fits
(`pace`: the bytes at `COPY_RATE`, 60 MB/s, #763's slowest import here; the movies' frames at
`FRAME_RATE`, 380 a second, #764's on the screen; the launcher's videos' at `DEMO_RATE`, 300 a second,
this setup's run below; `PARTS_TIME`, 3 s, for the launcher's other parts), so it moves at about one
pace through the three, and never goes back. The time left is the step's units left at the rate the
step has gone (after `TIMED_AFTER`, 3 s), and the later steps' at their fits: the movies at the rate
they have timed ffmpeg once they have, the launcher's videos at the slower of that and `DEMO_RATE`.
In the run below the movies went at 468 frames a second and the launcher's videos at about 300: the
movies' rate alone made the time left half way through the movies "about a minute" for 2 min 20 s.

## OPTIONS' Game Folder

The front end's OPTIONS (menu.md, "OPTIONS") has a tab after GAMEPLAY, **GAME FILES** (Reloaded's own: the
game has no such option, its files being on the disc), with one row, **Game Folder:**. Its value is the
folder the game's files are read from, its start cut off to the control's box ("...\Games\Brute Force");
its description names it on a line of its own ("The game's files are in:", the folder, its start cut off
to the description's box, then "A copies them from your disc into another folder." (`folder_about`: three lines, as many as the box
holds above the legends). A on the row (or a click on its value) opens the setup over the menu
(play_menu.rs `change_folder` and `FolderSetup`; play_setup.rs `open_change`, `Came::Change`):

* It opens on **Where the game's files go**, the folder in use named ("The game's files are in this folder
  now:"; the one the boot found, not looked at again: #1026), with the disc chosen from that folder's import
  manifest (`import.toml`'s `source`) when that image or folder is still there; else on **Your Brute Force
  disc**, whose Back is **Back to OPTIONS**. The window waits a quarter of a second for the manifest's disc
  (`LOOK_SOON`): one that takes longer (a disk starting up, a network share that can't be reached) leaves
  the disc page up, which says "Looking for the disc they were copied from..." and fills it in when it
  answers, unless a disc was chosen meanwhile (#1026).
  When the check of the manifest's disc refuses it (the image there now isn't Brute Force, say, or the
  check met an error), the setup goes on to **Your Brute Force disc**, which says why, its Back **Back to
  OPTIONS** (`poll`, #829: the folder page stayed, and once a folder was chosen it said "Checking the
  folder..." without end, as the survey waits for a disc that checked). Use
  the usual place shows only when the usual place isn't the folder in use, doesn't hold it and isn't in it
  (`offers_usual`, #825's review: with the files in `game\Brute Force` it was offered, and always refused
  as holding them).
* Refused, with Next off (#825; `Refusal::InUse`, the survey's first look, `nesting`):
  * the folder in use: "That is the folder the game's files are in now", "Choose another folder for them.";
  * **a folder in it** (`<old>\data` picked gives `<old>\data\Brute Force`, the folder holding other
    things): "That folder is in the one the game's files are in now", "The folder they are in now is left
    as it is after the copy, and deleting it to free its space would delete the new copy with it. Choose a
    folder outside it." The last page says to delete the old folder when you like (below), which would
    have deleted the new copy with it;
  * **a folder that holds it** (a folder picked that is used as it is, holding a copy of its own, with the
    folder in use inside it; or the usual place `game` when the files are in `game\Brute Force`, which the
    page no longer offers then, above): "That folder holds the one the game's files are in now", "The new
    copy would be made around the old one, and the two would mix. Choose a folder that doesn't hold it."

  Two folders are compared name by name (`names`: made absolute, `.` and `..` worked out, `/` read as `\`,
  a trailing separator, a `\\?\` or `\\?\UNC\` prefix and the case making no difference, so
  `...\Brute Force Two` isn't in `...\Brute Force`), then, when the names find them apart, as the system
  finds them (`real`: `fs::canonicalize` of the nearest part of each that is there), so a folder reached
  through a junction, a symbolic link or a `subst` drive into the folder in use is refused too. **Not**
  one reached through a share to this PC's own folder (`\\localhost\C$\Games\Brute Force\data`, a share of
  `C:\Games`, or a drive mapped to one): `fs::canonicalize` gives a share's path as `\\?\UNC\...`, never as
  the folder it is of, so its names stay apart (#825's review). The survey runs on its thread, so the
  disk is read there, not as the page is drawn. `start_copy` asks again before it copies, whatever led to
  it (a link made since the survey, say): refused there, there is no copy, and the folder's page comes
  back and looks at the folder again, so it says why (#825's review: the press did nothing before).
  Before #825 only the folder in use was refused, by its path as the messages show it
  (`game_dir::shown`, in any case): not with a `\\?\` prefix, nor through a link.
* The copy is the first-run setup's: **from the disc**, into the new folder, with the movies and the
  launcher when ffmpeg is there. Not a move of the files in use: a move needs a copy job of its own, over
  files the running menu has open, then a delete of the old folder, which a stop half way would leave in
  two halves; the disc's copy is the machinery the setup has, checked and resumable. So it needs the disc
  (or its image) again, and without ffmpeg the new folder has no movies (the ffmpeg page says so, as for a
  first copy).
* The new folder takes over only once its copy is whole: `remember` (the install file and the run's
  lookup) on the last page, not as the copy starts, as the menu goes on reading the folder in use while the
  copy runs; a cancelled or failed copy leaves the old folder in use.
* The last page: "The new folder is ready", the folder, the copy's summary, that Reloaded reads the files
  from there from now on and that the old folder is left as it was (named, "delete it when you like, to
  free its space": safe, as the new folder can't be in it, above), and **Back to OPTIONS** (START, and Esc
  and B too: #841, they did nothing there),
  back on the GAME FILES tab with the new folder. No tick box (#770): Check for Updates is on that tab.
  The copy page's **Use it without them** (the files in, their conversion cancelled or stopped) leads here
  too, the page then saying what that leaves out as the first-run setup's does (#770's review).
* Over the paused game (SETTINGS, play_pause_settings.rs) the row shows the folder, but A plays the error
  sound, and the description says "Change the folder from the main menu's OPTIONS." (a copy under a
  running map is left out).
* Where the files can't be changed (`current_copy`): `BF_DATA_DIR` or `BF_GAME_DIR` set (a run's test
  hooks), the developers' copy (`Brute Force\data` under the working folder or the crate), none found: the
  value is "-", the description says why, and A plays the error sound.
* The strip has room for five tabs' words (from x 80 to 530, 20 apart): five show today (PROFILE, #771,
  the last), CONTROLS and LANGUAGE having no rows. Before they get some, GAME FILES' rows (Game Folder,
  and #770's Check for Updates) and PROFILE's one move to other tabs or the words shrink
  (play_settings_menu.rs `the_tab_strip_fits`).

## Where the choice is kept

In the saves' install file, `%APPDATA%\BruteForceReloaded\saves\install.toml` ([saves.md](saves.md)),
its section `[game-files]`:

```toml
[game-files]
folder = "D:\\Games\\Brute Force"
```

* Written as the copy starts (`remember`, before the first file), so a copy that stops is found and
  finished at the next start; written only when the folder isn't `game` beside the exe (choosing the
  usual place again writes the key as a comment, so the section says none). OPTIONS' Game Folder writes
  it when its copy is whole (above).
* Read as bf_play starts (play_saves.rs `start`, in `main` before anything looks for the game's files, and
  before `--import`, which then writes into that folder: #801's review, import.md "Where it writes"), and
  the lookup reads that folder before `game` beside the exe (game_dir.rs `choose`; game-files.md "The
  order"). A file the save can't read is said and left alone (saves.md "Reading").
* Beside the saves, not beside the exe: a folder beside the exe would need the exe's folder to be
  writable (it isn't under Program Files), and the install file is the place for what the PC keeps for
  every profile (the deathmatch unlocks are there). Deleting `install.toml` forgets the folder too (its
  header says so): the next start then has the setup again, unless the files are in `game` beside the
  exe.
* `BF_GAME_DIR` still stands for both the folder the setup copies into and the lookup's player folder
  (the chosen folder isn't looked in then). A test run without `BF_SAVES_DIR` has no saves folder: its
  setup's choice holds for that run only, and the Done page says so. `BF_PROMPT_SHEET`'s run is a test run
  (play_settings.rs `TEST_HOOKS`, #801's review): it reads no install file and tidies nothing.
* bf_level and bf_viewer don't read it (no saves there): they look in `game` beside their exe, as before.

## The look

Reloaded's own drawing in the front end's look (play_setup_look.rs): the game's fonts and panel pictures
are in `common.tgz`, the file the setup is there to copy. The panel has the shape of the game's OPTIONS
screen in the menus' footage (menu.md): a light blue title bar with a dark notch at its left, the title
in light letters with a dark edge, a dark blue body, a light blue strip down its right and along its
bottom, the button legend under it ("Enter or (A): choose   Esc or (B): back   Tab, the arrows or the
d-pad: move"; without "Esc or (B): back" on a page where they have nothing to press: the last page, and
the first with the files there, whose Play now stands where Quit was, `Content::back`, #833's review).
The colours are the front end's blues (the selected word's 215 236 251, the descriptions'
153 209 251), its INFO green for a good check, #763's amber for a warning, and Reloaded's own orange for a
refusal. The text is in Windows' own fonts from `%WINDIR%\Fonts`: Bahnschrift for the title (the nearest
of Windows' to the game's square title letters), Segoe UI for the rest and its semibold for the buttons;
Bevy's default font where a file isn't there. It is drawn on the front end's 640 x 480 screen
(play_menu.rs `Ui::screen`), scaled to the window, so it keeps its shape at any window size. A path is
on a line of its own, broken where the line ends (at any letter: a path has few spaces to break at), so
a sentence beside it doesn't break mid-word. Reloaded's version ("v0.1.0 (alpha)", play_release.rs
`VERSION`) is in the bottom-right corner, where the title screen has it and in its colour (play_menu.rs
`VERSION_CORNER`, #765, [release.md](release.md); play_setup_look.rs `draw`).

## Input

* **Keyboard:** Tab and Shift+Tab, or the arrows, move the focus (the arrows by rows: the body's buttons,
  then the bottom row); Enter or Space presses the button in focus; Esc or Backspace is Back (Cancel on
  the copy page, which asks, Keep copying on its question, Quit on the first, Back to OPTIONS on OPTIONS'
  Game Folder's last page (#841); nothing on a page with none of those, the first run's last, whose legend
  leaves them out: play_setup.rs `BACKS`, `backs`).
* **Pad:** the d-pad moves the focus, A presses, B is Back, START is the page's way on (Next, Use it
  anyway, Continue without, Play, Back to OPTIONS, Keep copying on the copy's question), and never Cancel
  or Cancel the copy (`way_on`: during the copy START does nothing; #801's review).
* **Mouse:** a click presses a button when it is let go of over it, as Windows' own buttons act
  (`look::heard`: Bevy's `Interaction` going from Pressed to Hovered; let go of elsewhere, nothing), and a
  hover moves the focus to it. So a Browse dialog opens on the release; when it closes, the mouse's state
  is forgotten (Bevy's left button released, every button's `Interaction` back to None:
  `look::forget_mouse`), as the dialog took the mouse while it was up and Bevy might not see the next
  click (#801's review). The focus starts on what the page asks for first (Look again when the noted
  folder has gone, Browse for a disc when none is chosen, Browse when the folder is refused, Install with
  winget when there's no ffmpeg), else the way on (on the copy page Cancel, which asks, and on its
  question Keep copying); it moves to the way on when a check goes well.
* **Drops:** a file or folder dropped on the window (winit's drop, Bevy's `FileDragAndDrop`) is the
  disc, on any page but the copy page while it copies: it goes to the disc page and is checked.

No system of its own as the game starts: play_game_files.rs `wait` runs the setup from play_menu.rs
`finish_boot` (already in `Update`'s boot chain) each frame, so every schedule's order is the one Reloaded
had without it. Over the menu, OPTIONS' Game Folder's, play_menu.rs `change_folder` runs it: an exclusive
system in the menu's chain after `input` (the one system the setup adds to the schedule), while the menu's
input and drawing wait.

## Test hooks

A test run (play_settings.rs `private_run`) never opens a dialog or runs winget, and without
`BF_TEST_SETUP` the setup goes on by itself (`auto_step`): Browse with `BF_TEST_PICK`'s picks, Next on
each page once it has checked, the copy, then Play, as #763's screen went on with a dropped image; a
refusal or a stop ends the run with 1 (after its shot, with `BF_IMPORT_SHOTS`), unless the files are there
already (an image named first: the game starts with them, #763's review).

* `BF_TEST_SETUP=<step>[;<step>...]` (`SETUP_HOOK`): the pages driven as a player would, a step at a time,
  each once the setup is idle (no check, survey, dialog or winget under way) and 6 frames after the last
  step and after a page is drawn (`STEP_GAP`). The steps: `enter`, `space`, `esc`, `backspace`, `tab`,
  `shift+tab`, `up`, `down`, `left`, `right`; `pad:a`, `pad:b`, `pad:start`, `pad:up`, `pad:down`,
  `pad:left`, `pad:right`; `click:<button>` and `hover:<button>` (the button's `Interaction` set as the
  cursor sets it: a click Pressed, then let go of, Hovered, at the next frame's start), the buttons `quit`,
  `back`, `next`, `play`, `browse-image`, `browse-folder`, `browse`, `default`, `install`, `look-again`,
  `cancel`, `again`, the last page's tick boxes `updates` (#770) and `shortcut` (#849), and the copy's question's `stop` (Cancel
  the copy) and `keep` (Keep copying); a
  click on a button the page hasn't ends the run with 1; `shot:<name>` (the window saved into
  `BF_IMPORT_SHOTS`' folder as `NN-<name>.png`, 4 frames on); `drop:<path>`; `quit` (once every shot is
  saved). `<step>@<n>` waits for the setup's frame n, and `<step>@<moment>` for a page (`welcome`, `disc`,
  `folder`, `ffmpeg`, `copy`, `done`) or an event: `checked` (the disc's check answered), `surveyed` (the
  folder's), `found` and `no-ffmpeg`, `copy-25`, `copy-50`, `copy-75`, `movies`, `movies-50`, `demos`,
  `demos-50`, `refused`, `stopped`, `failed`, `booting` (a boot started: Play or Look again; it may come
  again once that boot has come back to the setup), `still-looking` (Look again's folder hasn't answered
  for a second, #873), `missed` (Look again's boot came back without the files, #825). A step without `@` waits for the copy to end on
  the copy page; one with a moment fires while it copies (`click:cancel@copy-50;click:stop@copy`). A
  script that doesn't end in `quit` leaves the run on its last page: give it a bound (`timeout`,
  `BF_MENU_SHOT`, `BF_MENU_FRAMES`). With `BF_MENU_PRESS` driving the menu to OPTIONS' Game Folder, it and
  `BF_TEST_PICK` drive that setup (play_game_files.rs `files_read` lets them through then, though the
  files are there).
* `BF_TEST_PICK=<path>[|<path>...]` (`PICK_HOOK`): what each Browse picks in place of Windows' dialog, in
  turn; an empty one is the dialog cancelled. With the picks used up, a test run's Browse does nothing.
* `BF_TEST_DESKTOP=<folder>` (`DESKTOP_HOOK`, #849): where the setup's last-page Play puts the desktop shortcut
  (`Brute Force Reloaded.lnk`) instead of the player's desktop, so a test run makes it in a scratch folder; without
  it a test run makes no shortcut (never on the real desktop), and logs "no desktop shortcut".
* `BF_TEST_REPLACE=yes|no` (`REPLACE_HOOK`, #849): answers the "replace the existing desktop shortcut?"
  question in a test run (with `BF_TEST_DESKTOP` set), so both answers can be checked without a message box;
  without it a test run keeps an existing shortcut.
* `BF_TEST_WINGET=<program>` (`WINGET_HOOK`): run in winget's place by Install with winget, with winget's
  arguments and no window. A script that puts an ffmpeg in a scratch `%LOCALAPPDATA%`'s
  `Microsoft\WinGet\Links` (set `LOCALAPPDATA` for the run) plays winget's part. **It doesn't go through
  winget's window** (#825): the program is run itself, not through `winget_line`'s `cmd.exe /c start ...
  /wait`, whose console would open on the screen of whoever is at the PC during an agent's run (Windows
  Terminal, this PC's default terminal, opens its own window) and, when the program fails, wait there for
  a key. So the hook checks the page around winget (winget running, its exit code, the look for ffmpeg
  after it), and `the_winget_line` checks the command line's words; the window itself is seen only by
  pressing Install with winget by hand, with winget (not done yet: "Not checked", below).
* `BF_TEST_FREE=<bytes>` (import.rs `FREE_HOOK`): the free bytes every room check sees (the folder page's,
  the import's, the movies' and the launcher's), for "not enough room" without filling a drive.
* `BF_IMPORT_SHOTS=<folder>` (`SHOTS_HOOK`, #763's): the window saved as `NN-<name>.png`: at
  `BF_TEST_SETUP`'s `shot:` steps, or, when the setup goes on by itself, at each page and moment
  (`welcome` ... `done`, `refused`, `stopped`, `failed`), 4 frames after it at the soonest (`SHOTS_GAP`),
  the first not before the setup's 20th frame (play_game_files.rs `SHOT_FRAME`). A run whose setup
  copied the files quits once the boot has read them, unless `BF_MENU_SHOT` is set, whose menu shot ends
  it. A test run's marker.
* `BF_TEST_IMPORT_WAIT=<frames>` (`WAIT_HOOK`, #764's): a setup going on by itself waits that many frames
  on its last page before Play.
* `BF_TEST_DROP=<path>` (play_import.rs `DROP_HOOK`, #763's): that image or folder dropped on the window at
  the setup's 30th frame (`DROP_FRAME`), as the window's drop event.
* `BF_MISSING_SHOT=<file.png>` (play_game_files.rs `SHOT_HOOK`, #762's): the setup's first page saved at
  its 20th frame (`SHOT_FRAME`), and the run quit at its 40th unless a disc was given.
* `BF_GAME_DIR=<folder>` (#763's): the folder the setup offers first and copies into, and the lookup's
  player folder, over the one the setup chose. A test copies into a scratch folder with it (or with the
  exe copied into one, or a folder picked with `BF_TEST_PICK`), never beside a build slot's exe (refused
  anyway).
* `BF_SAVES_DIR=<folder>` (saves.md): where a test's setup notes its folder, and where its next run reads
  it. Without it a test run notes nothing.
* `BF_TEST_SETUP_FAIL=<part>[:<times>]` (`FAIL_HOOK`, #833, #829, #840): a panic on purpose, as a bug
  would make, at the start of that part's work on its thread (`fail_if_asked`): `check` the disc's check,
  `survey` the folder's, `copy` the import before it copies, `convert` the import once the files are in,
  before the movies and the launcher, `browse` a Browse's (a test run opens no dialog, so with this a
  `BF_TEST_PICK` pick goes through a thread as the dialog's does, and panics on it), `boot-look` the boot's
  thread before its look for the files answers, `boot-read` that thread after it, as it reads them (#1027: the
  page that says the start failed; with `BF_MISSING_SHOT` or a `BF_TEST_SETUP` step, as a run with no screen
  for a player exits with 1). Every time, or with `:<times>` its first that many times only
  (`survey:1`: the page after a refusal, the folder chosen again, #833's review). So a test sees the words
  the pages have for an error Reloaded didn't expect (above), in a debug build and in a release build,
  which names its log. Another part, or a `<times>` that isn't a whole number, ends the run with 1 as the
  setup comes up, saying the parts' names; empty is unset. A test run's marker.

The setup's first page is drawn by the setup's 10th frame on most runs, but not every time: #762's
screen came out black at its 10th frame now and then, and this setup's "can't read" page was black at
its 10th and 14th frames once on a busy machine (drawn at its 16th), so shots and steps wait for the 20th.

## How it was checked

### #1026 and #1027 (v0.2.3)

Against the exe of main at 7ba269b2 (v0.2.2), each run with `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`,
scratch `BF_SAVES_DIR`, `BF_MAPS_DIR`, APPDATA and LOCALAPPDATA, and the window sent an empty message every
50 ms as for #872 below, with other builds running beside the runs. Each run named its own address under
`192.0.2.x` (a test network that answers nothing), so that Windows had no failure of it kept. The longest
answers after the change are those of the window's opening, 0.3 to 0.6 s, the same as before.

* **#1026**, no copy but in the folder the install file names: Browse on the folder page picking a folder on
  another such share held the window 21.0 s; after, no answer over 0.25 s while it looked, the page saying
  "Looking at the folder you chose..." with Next off.
* With an older copy beside the exe, more than a minute after the boot's look: CREDITS held the window
  21.1 s, and after, no answer was over 0.25 s and the movie played; OPTIONS' GAME FILES tab, 21.0 s and then
  none over 0.25 s; A on its Game Folder, with an import manifest naming a disc on a share that answers
  nothing, 21.0 s and then 0.25 s (the quarter second it waits), the disc page up saying "Looking for the disc
  they were copied from..." and, once the share gave up, still with no disc chosen.
* A disc that is there but answers after that quarter second is filled into the disc page when it does, and
  a disc chosen meanwhile stays: the test `a_late_disc_is_filled_in`, and in the game with the import manifest's
  read held up for 6 s (filled in) and 9 s (the other choice stays).
* The same folder chosen again (Game Folder copying into the folder the install file names, which had none
  when the run started) is looked at again, so the run reads the new copy and not the older one: the test
  `what_is_kept_and_for_how_long`, with the rest of what is kept. In the game, the older copy renamed or its
  tutorial spoilt, the tutorial loads from the chosen folder.
* Look again, then Esc on the missing-files page: 0.6 s at most before and after, four runs each; the 4.3 s
  the ticket reports wasn't seen.
* A local folder: the window at 1.5 to 2.0 s and the title at 1.8 to 2.3 s with both exes (five runs each,
  alternating; the very first, before the files were cached, took 5 s).
* **#1027**: `BF_TEST_SETUP_FAIL=boot-look` with `BF_MISSING_SHOT`, and `boot-read` with
  `BF_TEST_SETUP=shot:page;esc`, showed the page, whose Quit (Esc) ends the run, with the panic's line and
  `startup: ... stopped without an answer` on the console; `boot-read` with no setup hook said the line and
  exited with 1.

`cargo test --lib --bin bf_play`: the library's 331 (3 ignored) and bf_play's 2088 (4 ignored).

### #840, #841, #872 and #873 (v0.2.2)

Against the exe of release/v0.2.2 at 8f0551cd (before them), each run with `BF_MUTE=1 BF_BACKGROUND=1
BF_SETTINGS=none` and scratch `BF_SAVES_DIR`, `BF_MAPS_DIR`, APPDATA and LOCALAPPDATA, by a scratch script
that runs the exe, takes pictures of its window (PrintWindow), posts key presses to it and sends it an empty
message every 50 ms (`SendMessageTimeout`), so a held window thread shows as a late answer.

* **#872**, the install file naming `\\192.0.2.1\share\game`: before, no window for 22.5 s; after, the
  window at 2.1 s, "Looking for the game's files..." with the folder at 3 s and at 18 s, the gone page at
  22.9 s, no answer later than 0.5 s. With a local game folder, the window and the title at the same times as
  before (some 1.5 to 2.5 s and 5 to 7 s, both exes, with builds running beside them), and 200 captured frames
  (`BF_CAPTURE`, `BF_NO_INTRO=1`) identical to the old exe's.
* **#873**, Look again pressed once Windows had forgotten the share's failure (some 30 s after it), so that
  it took 21 s again: before, the window didn't answer for 18.7 s; after, no later than 0.47 s: "Looking..."
  at once, "Still looking: ..." after a second with Next and Quit on, a second Enter did nothing, Right and
  Enter (Next) went to the disc page, and the answer 19 s after the press was not used ("menu: the look for
  the game's files answered after it was given up"). With a local folder whose files were gone, then put back
  (renamed within a scratch folder of hard links): the pages and their words as before, then the title.
* **#840**, a copy the old exe made of the disc's files (and one the new one made) chosen as the disc:
  before, "the US (NTSC-U)", "the movies 0.00 GB" and "They are all in this folder already"; after, "Europe
  (PAL)", "A copy Reloaded made of it.", and no movies or launcher to convert. `BF_TEST_SETUP_FAIL=browse`
  with `BF_TEST_PICK` showed "The window to choose it in didn't work".
* **#841**, ffmpeg put in place as the copy began (`BF_FFMPEG` naming a file copied there then) and the
  conversion cancelled: before, the last page asked to install ffmpeg; after, it doesn't. A saved map with a
  long name and 3 problems (`BF_TEST_MAP_FILE`, `--edit`): before, the status line was cut at "...the extra
  turret a..."; after, the name is cut and ": 3 problems (on the console)" is whole. OPTIONS' Game Folder
  (`BF_MENU_PRESS` as #801's below, `BF_TEST_PICK`): before, Esc on its last page did nothing; after, it goes
  back to OPTIONS' GAME FILES tab.

`cargo test --locked --lib --bin bf_play`: the library's 316 (2 ignored) and bf_play's 1992 (4 ignored).

### #830 (the missing folder)

The Look again page draws from the last answer of a background look. It starts at most one
look per second. A share that never answers holds its one look, and no more are started. The log
prints the answer only when it changes. Look again keeps the answer and any pending look for the
same folder. Its missed line shows as soon as the boot returns. A Files answer is cleared if the boot
found no files.

`cargo build --bins --locked` passed without warnings. Both test-profile `cargo rustc` checks passed
with `-D warnings`. `cargo test --locked --lib --bin bf_play` passed the library's 295 (2 ignored)
and bf_play's 1703 (1 ignored). `a_slow_missing_folder_does_not_block_the_page` holds a worker open
while drawing a thousand times. `the_missing_folder_is_looked_at_on_welcome` checks starting and
polling the look, including the pending and missed messages. `the_folder_gone` checks restored files.

The first round's scratch runs showed a restored key file appearing in the page and a refusal with
`BF_TEST_SETUP_FAIL=check:1`. In round two, the exe was copied into a scratch folder and the install
file named `\\192.0.2.1\missing\game`. Each run used scratch saves, APPDATA and LOCALAPPDATA,
`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none` and BF_IMPORT_SHOTS. The steps were
`shot:pending@welcome;click:next@welcome;shot:disc@disc;click:back@disc;shot:back@welcome;click:look-again;shot:missed@missed;quit`.

Timestamped stdout on the second UNC run showed welcome at 22.69 s, NoDrive at 22.97 s, Next acting in the same frame, Back in 32 ms,
and quit to process exit taking 125 ms. The matching local control
reached welcome at 1.19 s. The 21 s before welcome are not boot work: they are the dead share's
first check, made on the main thread at startup (before Bevy's first log line; it happens on main too).
Windows then answers checks on that host at once for about 30 s, so this run's page never met a slow
look. The tester's runs did: on a TEST-NET share each new check costs 21 s about every 30 s; main's
page froze the window three times in 200 s (frame 5400 at 51.85 s, frame 5700 at 74.38 s), while this
branch kept drawing about 200 frames a second through a 21 s stuck look, acted on 41 Next/Back clicks
in 8-15 ms, and quit in 0.23 s with the look still stuck. The pending shot
already showed NoDrive, even with ffmpeg lookup limited to a missing scratch file. This run did not
capture "Checking the folder..."; the slow-worker test covers that state. The missed shot showed
"Reloaded looked again: they still aren't there." Timestamp observations were polled every 20 ms.

### #834, #833, #828 and #829 (before v0.1.0)

The branch on main's af5e5bea (#770 merged), against main's exe (`bf_play_af5e5bea.exe`). Every run with
`BF_MUTE=1 BF_BACKGROUND=1`, the exes copied into scratch folders, scratch `APPDATA` and `LOCALAPPDATA`
per run and `BF_TEST_FREE=50000000000`; where a page names a path, main's exe and this one ran in turn
from one folder under one run name, so their pictures compare pixel by pixel. The PAL image
(`D:\Emulators\Xbox\ISO\Brute Force.iso`, read only) named on the command line, dropped (`drop:`) or
picked (`BF_TEST_PICK`); the game's files a scratch folder filled by `--import` of it with main's exe
(173 files), and a hard-linked copy of that without its `converted` folder where a run converts.

* `cargo build --bins`: no warnings (and `cargo build --release --bin bf_play` for the release words).
  `cargo test -q`: the library's 266 (2 ignored) and bf_play's 1636 (1 ignored) pass. New:
  `the_tick_box_is_kept_at_once`, `the_rest_said_once`, `the_brute_force_folder_there`,
  `the_folder_page_never_waits_for_nothing` and `an_error_says_where_it_is_said` (play_setup.rs),
  `a_panic_says_where_it_is_said` (play_import.rs), `where_it_is_said` (play_release.rs);
  `the_folders_refused` takes `Refusal::Failed` too. `the_folder_page_never_waits_for_nothing` fails
  without the survey's new key (its survey kept for the copy's root).
* **#834, the box kept at once.** The PAL image named, the files there (`BF_GAME_DIR`), `BF_SETTINGS` a
  scratch file with `BF_SETTINGS_LOG=1`: `click:next@checked;click:next@surveyed;click:next@no-ffmpeg;
  click:next;shot:done@done;click:updates@done;shot:cleared@done`, then the window closed as its close
  button closes it: `WM_CLOSE` posted to the window titled "Brute Force Reloaded" (PowerShell's
  `CloseMainWindow` reaches winit's hidden event window instead, and the run goes on). Main's exe: the box
  cleared, the window closed, the run ended (174 ms) and no settings file was written: the choice was
  lost. This one: "settings: t 0.59: game_files.check_updates true -> false", the file written at once
  (`[game_files]` `check_updates = false`) and "update check: off ... nothing is asked"; closed, the run
  ended in 197 ms with that file. A second start with it: "update check: off". Cleared, then ticked
  again: the second change written once the second since the first write was up (t 1.74: the file holds
  the default's comment line, `# check_updates = true`); closed straight after the tick, within that
  second, the exit's write had it (t 1.03, the same line). The pages are main's to the pixel, ticked and
  cleared.
* **#833, the log named.** `BF_TEST_SETUP_FAIL=check`, `survey`, `copy` and `convert`, the panic's message
  in the run's lines each time. The debug exe: "Reloaded can't read it", the image and "Reloaded met an
  error it didn't expect (said on the console)" on the disc page; "Reloaded couldn't look at that
  folder" with the same line on the folder page; "The import stopped on an error", "Reloaded met
  something it didn't expect, said on the console. ..." on the copy page (main's words); after Play
  without them, "The conversion stopped on an error (said on the console): ..." and "To convert the rest
  later, ..." on the last page. The release exe (copied into a scratch folder as bf_play.exe): the same
  four pages saying "said in logs\latest.log beside bf_play.exe", and that file beside the exe held each
  panic's message ("BF_TEST_SETUP_FAIL=check: a panic on purpose, for a test", after the place in
  play_setup.rs it was made).
* **#833, one drop.** The files there without `converted`, no ffmpeg: `...;click:next;
  click:cancel@demos;click:stop@demos;shot:cancelled@stopped;click:play@stopped;shot:done@done;quit`
  (the launcher's parts that need no ffmpeg cancelled). Main's last page: "The conversion was cancelled
  ...", "To convert the rest later, drop your disc image on bf_play.exe: ...", the movies' amber line,
  then "To add them later, install ffmpeg (...), then drop your disc image on bf_play.exe: ... converts
  them." This one: the cancelled line, the movies' line, and one "To add them later, ..., and converts
  what is missing." The copy page before it is main's to the pixel, and so is the last page with ffmpeg
  (`BF_FFMPEG` imageio-ffmpeg's 7.1, the movies' conversion cancelled), whose "To convert the rest later"
  stays.
* **#828.** A folder picked that holds `notes.txt` and a `Brute Force` folder: main's said "A new folder,
  Brute Force, in the one you chose, which holds other things."; this one "The Brute Force folder in the
  one you chose is there already: the game's files go into it, and the rest of what it holds is left as
  it is." (42,268 pixels differ, all in the page's lines from that one down). One that holds only
  `notes.txt`, and an empty one: main's to the pixel.
* **#829, reproduced and gone.** OPTIONS' Game Folder (`BF_MENU_PRESS` to GAME FILES, A) over files whose
  manifest names BLiNX's image (`D:\Emulators\Xbox\ISO\Blinx - The Time Sweeper.iso`, read only): main's
  opened on the folder page, the check refused the disc ("That isn't Brute Force", in the log only), and
  with a folder picked the page said "Checking the folder..." until the run ended at its 720th frame,
  Next off. This one goes to the disc page, "That isn't Brute Force" and why, with Back to OPTIONS (which
  went back to the GAME FILES tab) and Next off; the PAL image picked there, Next, a folder picked:
  "Reloaded can write here, and the drive has the room.", Next on. `BF_TEST_SETUP_FAIL=survey`: the
  folder page's refusal (above), and two panics in 600 frames, one for each folder chosen (the usual
  place, then the one picked). A copy's `data` folder dropped as the disc (the scratch copy's): main's
  exe surveyed the usual place 925 times in a 40-second run, never idle, so `BF_TEST_SETUP`'s Next never
  came; this one surveyed it once, then Next, "Reloaded can write here ...", Next on.
* **Unchanged pages**, main's to the pixel: the welcome; the disc page with the PAL image checked; the
  folder page (the usual place); the ffmpeg page (none found); the last page after a whole copy without
  ffmpeg, ticked and cleared; Game Folder's folder page and a folder picked on it; Play without them with
  ffmpeg (above). The front end (`BF_MENU_FRAMES=40`) and `BF_MAP=sdm_e34` (45 frames) against main's exe:
  0 frames differ (`tools/capture_diff.py`).
* **Not checked:** the close button pressed by hand (the posted `WM_CLOSE` is what it sends); a release
  run whose log is `latest-<pid>.log` or under `%LOCALAPPDATA%` (`where_it_is_said` only); the words with
  the release zip's exe name (`BruteForceReloaded.exe`), seen only as bf_play.exe.

### #833's review: the disc chosen again, the editor's line, the last page's words (before v0.1.0)

The branch's 2e74731b with the review's changes, against 2e74731b's own exe, every run as above
(`BF_MUTE=1 BF_BACKGROUND=1`, the exes in scratch folders, scratch `APPDATA` and `LOCALAPPDATA`,
`BF_TEST_FREE`), the PAL image named on the command line, then dropped again (`drop:`, read only).

* `cargo build --bins`: no warnings. `cargo test -q`: the library's 266 (2 ignored) and bf_play's 1640 (1
  ignored) pass. New: `the_disc_chosen_again_is_looked_at_again`, `the_fail_hook_reads` and
  `the_legend_says_esc_where_it_presses` (play_setup.rs), `the_loaded_line` (play_editor_maps.rs);
  `the_rest_said_once` takes a conversion stopped without ffmpeg before its movies' part. The first fails
  without `choose_disc`'s change ("the survey goes with the disc's choice").
* **A survey that panicked, the disc chosen again.** `click:next@checked;click:next@refused;
  shot:refused;drop:<image>;click:next@checked;shot:again@folder;quit`. With `BF_TEST_SETUP_FAIL=survey`
  2e74731b's exe panicked once: the refusal stayed on the folder page after the same image was dropped
  and checked again, and nothing looked at the folder again. This one panicked twice, the second time in
  the new look, which refused again. With `survey:1` (the first look's panic alone): one panic, and the
  new look found "173 files to copy" and "Reloaded can write here, and the drive has the room.", Next on.
* **A whole copy, the disc chosen again.** `BF_GAME_DIR` an empty scratch folder, no ffmpeg:
  `click:next@checked;click:next@surveyed;shot:before;click:next@no-ffmpeg;click:next;shot:done@done;
  drop:<image>;click:next@checked;shot:after@folder;quit`. Both exes copied the 173 files. 2e74731b's
  folder page then still said "Space needed: about 3.40 GB (the game's files 1.17 GB, the movies 1.60 GB,
  the Game Demos launcher 0.64 GB)", the survey from before the copy (no new one in the log); this one
  looked again: "All 173 files are there already: nothing to copy", and "about 2.19 GB (the game's files
  0.00 GB, the movies 1.60 GB, the Game Demos launcher 0.59 GB)". The folder page before the copy is
  2e74731b's to the pixel, and the last page differs only in the copy's time (247 pixels).
* **The editor's line.** `--edit` with `BF_TEST_MAP_FILE` a map whose sky isn't there (one problem), 40
  frames: `Loaded map "one problem": 1 problem (on the console)` on the status bar, 2e74731b's frames to
  the pixel (0 of 40 differ).
* **The last page without ffmpeg, its conversion stopped.** `BF_TEST_SETUP_FAIL=convert`, `BF_GAME_DIR` an
  empty scratch folder, no ffmpeg: `click:next@checked;click:next@surveyed;click:next@no-ffmpeg;click:next;
  shot:failed@failed;click:play;shot:done@done;quit`. The files in (173 in 16.1 s), the panic, "The copy
  stopped" with Back, Copy again and Play without them, its legend as before; then the last page: "The
  conversion stopped on an error (said on the console): ...", and "To convert the rest later, install
  ffmpeg (winget install --id Gyan.FFmpeg --exact --source winget), then drop your disc image on
  bf_play.exe: Reloaded copies nothing it has already, and converts what is missing.", where 2e74731b's
  (in the first round's run, the files there already) said "To convert the rest later, drop your disc
  image on bf_play.exe: ...". Its legend "Enter or (A): choose   Tab, the arrows or the d-pad: move",
  where 2e74731b's said "Esc or (B): back" too. The first page with the files there (that folder,
  `BF_GAME_DIR`, and the image named): Play now and Next, and the legend without Esc and B, which press
  nothing there either.
* **Not checked:** the editor's line in a release build on screen (`the_loaded_line` alone; at 1280 wide
  the bar cuts it short of the exe's name, editor.md); OPTIONS' Game Folder's last page drawn (its
  legend by `the_legend_says_esc_where_it_presses` alone).

### #770's tick box (the product owner's change)

#770's branch with main's 6b5d9d7 merged (#825, #755), against that merge's own exe (the delta), every run
with `BF_MUTE=1 BF_BACKGROUND=1`, the exe copied into a scratch folder, scratch `APPDATA` and
`LOCALAPPDATA`, `BF_GAME_DIR` a scratch folder, `BF_SETTINGS` a scratch file with `BF_SETTINGS_LOG=1`,
`BF_UPDATE_CHECK=1` (so the test run may ask GitHub at all) and the PAL image dropped (`drop:`, read only):
`BF_TEST_SETUP='drop:<image>;click:next@checked;click:next@surveyed;click:next@no-ffmpeg;shot:done@done;
...;click:play'`, then `BF_MENU_SHOT` for the title after it.

* **Ticked by default** (no settings file): the last page with the box ticked under the copy's lines, the
  note under it, Play in focus. The log: "update check: waits until the first-run setup is done: nothing
  is asked while it is up" as the setup came up, the six pages, "setup: play on page done", "... ticked: the
  settings' game_files.check_updates = true", the title, and only then "update check: asking
  https://api.github.com/...".
* **Cleared** (`click:updates`, then Play): the empty box, in focus; "settings: game_files.check_updates
  true -> false", the scratch file written with `[game_files]` `check_updates = false`, then "update check:
  off (OPTIONS' Check for Updates): nothing is asked", and no request.
* **Ticked from a file that said off** (`check_updates = false` in it): the page opened with the box
  empty (the log's "off" at the start, nothing asked during the setup), `click:updates` ticked it, Play
  wrote `false -> true` (the file then holding the default's comment line, as it writes every default),
  and after the boot "asking", then "no release out yet (0 releases listed, after 0.14 s)".
* **OPTIONS' Game Folder** (the files in `game` beside the exe, `BF_MENU_PRESS` to GAME FILES as #801's
  below, `BF_TEST_PICK` an empty scratch folder, `click:browse;click:next@surveyed;click:next@no-ffmpeg;
  shot:done@done;quit`): "The new folder is ready" with no tick box and no GitHub line. That run's check
  had asked after its boot, before the menu was driven to OPTIONS (the files were there: no setup).
* `BF_MISSING_SHOT` (the first page): the same picture as the merge's exe, to the pixel; its log "waits
  until the first-run setup is done", where the merge's said "none in this run" with the setup up.
* Front end captures against the merge's exe (`BF_MENU_PRESS` set with no key in the run,
  `BF_MENU_FRAMES=40`, with and without `BF_UPDATE_FAKE=v0.2.0`) and a map (`BF_MAP=sdm_e34`, 45
  frames): 0 frames differ; the fake's frames also the same as #770's first round's.
* **Play without them** (#770's review: it started the game from the copy page, past the box, the
  setting left on). `BF_FFMPEG` imageio-ffmpeg's 7.1, so the copy converts, and
  `...;click:next@found;click:cancel@movies;click:stop@movies;shot:cancelled@stopped;click:play@stopped;
  shot:done@done;click:updates@done;shot:cleared@done;click:play@done`: the files in (173 in 6.2 s), the
  movies' conversion cancelled under way, "The copy was cancelled" with Back, Copy again and Play without
  them in focus. Play without them led to "Ready to play": the folder, "Copied 173 files (1.17 GB) in
  6.2 s, ...", "The conversion was cancelled: what was converted so far is kept, and the game goes on
  without the rest." in amber, "To convert the rest later, drop your disc image on bf_play.exe: ...", and
  the box, ticked, Play in focus. Cleared, Play wrote `check_updates = false` (`true -> false` in the log)
  and the check said "off": nothing asked. The title after it was on black with START alone: the menu's
  movie and the launcher weren't converted.
* The usual last page (a whole copy without ffmpeg, as "Ticked by default" above), against that run's:
  only the folder's name and the copy's time differ, the lines that follow `done_page`'s change the same.
* **The heavier tick** (the product owner's, before the release: U+2713 at 12 read thin, about a 1-unit
  stroke, and a grey line at 640 x 480). The PAL image named on the command line with the game's files in
  a scratch folder already, so the copy copies nothing and the last page reads the same in every run
  (`click:next@checked;click:next@surveyed;click:next@no-ffmpeg;click:next;shot:done@done;
  click:updates@done;shot:cleared@done;quit@done`), with d4650836's exe and this one, at 1280 x 720 and
  at 640 x 480 (`BF_WINDOW_SIZE`). At 15 units, about 80% of the box, the tick's point and its long arm's
  tip ran into the box's edge, and the two read as one shape (the product owner, from the zooms), so it
  is 14. Only the box's pixels differ from d4650836's, ticked (92 pixels in x 261 to 276, y 393 to 410
  at 1280 x 720; 50 in x 67 to 78, y 261 to 273 at 640 x 480); cleared, 0 differ. The tick's pixels at
  least half its colour span 15 x 16 of the 21-pixel box at 1280 x 720 (71% x 76%; U+2713's 12 x 13,
  57% x 62%) and 10 x 11 of the 14-pixel box at 640 x 480 (71% x 79%; U+2713's 7 x 9). Between the tick
  and the edge, untouched dark: at 1280 x 720, 2 pixels at the left and 1 at the right and the top, and
  the point's pixel in the bottom row at 46% of the tick's colour; at 640 x 480, 1 pixel at either side,
  and the long arm's tip and the point in the top and bottom rows at 54% and 30%. Its long arm is about
  3 pixels across at 1280 x 720 and 2 at 640 x 480, as the label's strokes are (U+2713's about 1.6 and
  1.1).
* `cargo build --bins`: no warnings. `cargo test`: the library's 264 (2 ignored) and bf_play's 1620 (1
  ignored) pass. New: `the_tick_box` (the first-run last page's box as `updates`, the note, Play still the
  focus and START's, `keep_updates` both ways, the box off while the boot runs, none on Game Folder's last
  page), `play_without_them_reaches_the_tick_box` (a copy cancelled as it converted, Play without them in
  focus and pressed on the page drawn: the last page, its box and its lines; the box cleared and kept by
  Play, which starts the game; Game Folder's Use it without them to its last page, with no box),
  play_update.rs `it_waits_for_the_game_files` (and the review's `the_reply_is_bounded`, [menu.md](menu.md)
  "A newer release").

### #825 (the follow-ups)

The branch on main's 1a0b7c3d, against main's exe (`bf_play_107f46d.exe`: main since then changed only
`CHANGELOG.md`), every run with `BF_MUTE=1 BF_BACKGROUND=1`, the exes copied into scratch folders, scratch
`APPDATA` and `LOCALAPPDATA`, the install files scratch ones named by `BF_SAVES_DIR`. The game's files of
these runs were a scratch folder filled by `--import` of the PAL image (`D:\Emulators\Xbox\ISO\Brute
Force.iso`, read only: 173 files in 12 s).

* `cargo build --bins`: no warnings. `cargo test -q`: the library's 266 tests (2 ignored) and bf_play's
  1607 (1 ignored) pass. New: `the_names` (one folder written as `C:\x\y`, `c:/X/Y/`, `\\?\C:\x\y`,
  `C:\x\.\z\..\y`; `\\server\share` and `\\?\UNC\server\share`; a `..` above the drive; another drive
  apart), `the_folder_in_use` (the same, in, holding and apart, `Brute Force Two` beside `Brute Force`;
  a junction into the folder in use, found by `real` only; the survey's three refusals, and nothing made
  by them), `look_again_is_busy` (the buttons off, "Looking...", the line; the missed look's buttons on
  again; Play's boot still "Starting the game..."); `the_folder_gone` (the missed look's line, the files
  back), `the_folders_refused` (the three refusals' words say what to do).
* **A folder in, at or around the folder in use** (OPTIONS' Game Folder, `BF_MENU_PRESS` as #801's below,
  `BF_TEST_PICK`, `BF_TEST_SETUP` shots): `<old>\data` picked (`<old>\data\Brute Force`): main's said
  "Reloaded can write here, and the drive has the room." with Next on; the branch's "That folder is in the
  one the game's files are in now", Next off, and `click:next` did nothing. `<OLD>\` (upper case, a
  trailing separator): "That is the folder ...". A junction (`mklink /J`) to `<old>\data` picked
  (`<link>\Brute Force`): "That folder is in the one ...". A folder apart, not there yet: "Reloaded can
  write here, and the drive has the room.", Next on, and the look left no folder there. With the files in
  `game\Brute Force` beside the exe, **Use the usual place** (`game`): "That folder holds the one the
  game's files are in now"; `game` picked (holding other things, so `game\Brute Force`): "That is the
  folder ...".
* **Look again** (an install file naming the scratch folder, the copy moved out before the start, and
  back from outside once the second shot was saved; `BF_TEST_SETUP='shot:gone@welcome;
  click:look-again;shot:missed@missed;shot:back@1900;click:look-again@2000;shot:looking@booting'`): main's
  page after the missed look was the page before it, pixel for pixel; the branch's says "Reloaded looked
  again: they still aren't there." With the files back, main's went on saying "The folder is there, but
  the game's files aren't in it now"; the branch's "The game's files are back" and the green line (since
  "look to be back", the review below). During
  the second look main's said "Starting the game..." with its buttons off; the branch's "Looking for the
  game's files...", Look again "Looking...", Quit and Next off; then the title, exit 0.
* **The import's first line**: `--import` of an image that isn't there: "Brute Force Reloaded v0.1.0
  (alpha): importing the disc's files", then the refusal, exit 1, nothing made.
* **A normal start with the game's files** (`BF_DATA_DIR` the main checkout's) against main's exe: the
  front end (`BF_CAPTURE BF_MENU_PRESS=a@0.5 BF_MENU_FRAMES=60`) and a map (`BF_MAP=sdm_e34
  BF_TEST_GOTO=0,0,0,-20 BF_TEST_FIRE=1 BF_CAPTURE_FRAMES=60`): 0 of 60 and 0 of 60 frames differ.

**#825's review** (the same way, a new scratch copy imported into `game\Brute Force` beside the exe):

* `cargo build --bins`: no warnings. `cargo test -q`: the library's 266 tests (2 ignored) and bf_play's
  1609 (1 ignored) pass. New: `a_copy_refused_at_its_start` (a folder inside the folder in use that the
  survey had let through: no copy, nothing made, the folder's page with its survey dropped) and
  `the_usual_place_offered` (`offers_usual`: not the folder chosen, nor the folder in use, one holding it
  or one in it; `game2` beside `game` apart); `the_folder_gone` with "look to be".
* **Use the usual place** with the files in `game\Brute Force`: d5b416f7's folder page offered it, and
  it was refused as holding them; now it isn't there.
* **A copy refused as it starts:** `later\x` picked (not there, apart: "Reloaded can write here, and the
  drive has the room.", Next on), Next to the ffmpeg page, then a junction `later` to the folder in use's
  `data` made from outside, then Continue without: "no copy into ...\later\x ... (Inside): back to the
  folder's page" in the log, the folder's page with "That folder is in the one the game's files are in
  now" and Next off, and no `x` made in `data`.
* **A key file that doesn't read:** 64 KB of random bytes as `data\common.tgz`, moved into the noted
  folder while the page was up: "The game's files look to be back" and the green line; Look again: "The
  game's files need copying again", "invalid gzip header".

**Not checked:** a symbolic link or a `subst` drive into the folder in use (a junction only; `real` is
`fs::canonicalize` for all three), a folder on a network share (the names of `\\server\share` paths only,
in the test); winget's window (above, `BF_TEST_WINGET`). **Not caught** (`real`'s limit, not tried): a
path through a share to this PC's own folder in or around the folder in use (`\\localhost\C$\...`, a
share of it, or a drive mapped to one), whose canonical path stays a share's (`\\?\UNC\...`).

### #801's review (the second round)

The branch with main's 497a66a merged (#765, #800, #807, #562), the runs as below (`BF_MUTE=1
BF_BACKGROUND=1`, the exe copied into a scratch folder, `LOCALAPPDATA` and `APPDATA` scratch folders, the
images read only; the install files scratch ones, named by `BF_SAVES_DIR` or by the scratch `APPDATA`).

* `cargo build --bins`: no warnings. `cargo test -q`: the library's 266 tests (2 ignored) and bf_play's
  1604 (1 ignored) pass. New: import.rs `the_write_probe` (a missing chain made and taken away, a file in
  the way, no drive) and `the_manifest`'s `source`; play_setup.rs `start_never_cancels` (`way_on`),
  `a_click_is_the_release` (`look::heard`), `the_winget_line`, `the_folder_gone` (the three cases, Look
  again and Next) and `the_steps`' `click:stop@copy`, `click:keep`, `pad:start@copy-25`; play_import.rs
  `where_it_writes` (the chosen folder after BF_GAME_DIR and before `game` beside the exe, refused under a
  build's folder); play_settings_menu.rs `the_tab_strip_fits`.
* **The write probe** (the reviewer's case): a scratch folder whose ACL denies the user files but not
  folders in it (icacls `/deny <user>:(WD)` on the folder alone, as `C:\` is for a standard user), with a
  folder in it so that a pick gets a `Brute Force` of its own: picked, the page said "Reloaded can write
  here, and the drive has the room." for `...\rootlike\Brute Force`, and nothing was left in the folder.
  The copy into it then made the folder and copied (below). Before the fix that pick was refused ("Access
  is denied").
* **START during the copy** (into that folder): `pad:start@copy-25` did nothing (no press logged, the copy
  went on); Enter at 50% asked "Cancel the copy?" with Keep copying in focus; `click:keep` went on; A at
  75% asked again; START on the question pressed Keep copying; Enter asked again and `click:stop` stopped
  it ("The copy was cancelled", Back and Copy again).
* **`--import` with a chosen folder**: `bf_play.exe --import "D:\...\Brute Force.iso"` with a scratch
  `install.toml` naming a scratch folder (`BF_SAVES_DIR`): "into" that folder, 173 files in 5.0 s, the
  manifest's `source` written, nothing beside the exe. Again through `%APPDATA%` (a scratch `APPDATA`, no
  test hook, its `install.toml` naming `Q:\Sentinel`, an image that isn't there): "into Q:\Sentinel"; with
  `BF_PROMPT_SHEET` set too, "into ...\app\game", the install file unread.
* **OPTIONS' Game Folder** (`BF_MENU_PRESS='a@0.5;down@1.5;down@2.0;down@2.5;a@3.0;tab_next@4.0;
  tab_next@4.5;tab_next@5.0;a@6.0'`, `BF_CAPTURE`, `BF_SAVES_DIR` the scratch one whose folder the
  `--import` above filled): the GAME FILES tab with the folder; A opened the folder page with the folder in
  use and the disc from its manifest; Browse (`BF_TEST_PICK` an empty scratch folder), Next, Continue
  without, the copy, "The new folder is ready", START: OPTIONS' GAME FILES tab with the new folder, and
  the install file naming it. A run cut off by `BF_MENU_FRAMES` while it copied left the install file as
  it was. The folder in use picked: "That is the folder the game's files are in now", Next off; Esc to the
  disc page ("Back to OPTIONS"), Esc to OPTIONS. The description's three lines inside its box.
* **The noted folder gone**: install files naming `Q:\Games\Brute Force` (no such drive), a scratch
  folder that isn't there, and one that is there without the files: the three pages, Look again in focus.
* **winget's stand-in** (`BF_TEST_WINGET`, a script that ends with 1): "winget ended without installing
  it (exit code 1): its window says why, until a key is pressed there." The version corner on every page
  shot.
* **A normal start with the game's files** against main's exe (`bf_play_497a66a.exe`), the three runs of
  the first round below: 0 of 60, 0 of 120 and 0 of 60 frames differ; with `BF_SCHEDULE_DUMP=1` the one
  system more is `Update bf_play::menu::change_folder`.

### The first round

The branch (on main's d794e78), every run with `BF_MUTE=1 BF_BACKGROUND=1`, the exe copied into scratch
folders (or the build slot's, for the builds refusal), no `BF_DATA_DIR`, `LOCALAPPDATA` pointed at a
scratch folder (so winget's Links folder is the test's), the images in `D:\Emulators\Xbox\ISO\` read
only. No run read or wrote the
product owner's settings or saves: test runs read none, and the runs that noted a folder had
`BF_SAVES_DIR` naming a scratch folder.

* `cargo build --bins`: no warnings. `cargo test -q`: the library's 265 tests (2 ignored) and bf_play's
  1565 (1 ignored) pass. The setup's own: `the_steps` (the script's steps and their errors), `the_keys_and_the_pad` (keys and pad
  to acts), `the_focus_moves` (rows, Tab, disabled buttons), `the_pace` (the bar's share, the time left at
  the rates and fits, the launcher at the slower rate), `the_folder_picked` (a `Brute Force` folder in one
  that holds other things), `the_folders_refused` (a file in the way and a drive that isn't there
  refused by the look, a good folder looked at with nothing made, every refusal's words saying what to do), play_saves.rs `the_game_files_folder_reads_back`, game_dir.rs
  `the_setups_folder` and `choose_sets_the_run_folder`, play_import.rs `kept_with_the_builds`,
  `where_it_writes`, `the_steps`, play_game_files.rs `whose_screen`.
* **Every page** (`BF_TEST_SETUP` with `shot:` steps and `BF_TEST_PICK`): the welcome; the disc page
  empty, with BLiNX's image ("That isn't Brute Force"), the Japan/Asia image (its warning and "Use it
  anyway"), a cancelled pick, the developers' extracted folder (Browse for a folder), the PAL image, Esc
  back to the welcome and on again; the folder page with the usual place, Tab twice (the focus on Back),
  the pad's START to the ffmpeg page; no ffmpeg, Install with winget with a stand-in that ends with 1
  ("winget ended without installing it"), a hover on Look again (the focus moved), the pad's B back to
  the folder page.
* **Refusals and warnings:** the image dropped (`drop:`), then the folders: the build slot's own `game`
  (kept with the builds), `C:\Program Files\Brute Force Reloaded` (installed programs, "Access is
  denied. (os error 5)": this shell isn't elevated), a scratch folder whose ACL denies the user writes
  (icacls), `Q:\Games\Brute Force` (no such drive), a folder holding a text file (its `Brute Force`
  folder made the target), Use the usual place (the slot's again: refused); `BF_TEST_FREE=300000000`
  (no room: 1.24 GB needed, 0.30 GB free); `BF_TEST_FREE=1500000000` with `OneDrive` naming the scratch
  parent (the room and OneDrive warnings together).
* **A whole copy without ffmpeg into a picked folder, Cancel, Copy again, Play** (the PAL image, the
  folder picked by Browse, `BF_SAVES_DIR` a scratch folder): the copy at 25%, Esc half way (the
  "cancelled" page: 67 files kept, no `.part` anywhere), Copy again ("Copied 106 files (0.58 GB) in 9.7 s,
  59 MB/s; 67 were there already."), the Done page with the ffmpeg message, Enter, the title on black.
  `install.toml` then had `[game-files]` with the folder. **The second run** (the same `BF_SAVES_DIR`, no
  other hook but `BF_MENU_SHOT`): no setup, the title from that folder (its boot screen found there), the
  exe's folder still holding only the exe.
* **A whole copy with ffmpeg**, into the usual place (`game` beside a copied exe): no ffmpeg, Install with
  winget with a stand-in that copies imageio-ffmpeg's 7.1 into the scratch Links folder, "ffmpeg ...
  is ready (in winget's Links folder)", Next: the files in 5.0 s (the image in the system's cache), the
  movies in 2 min 7 s (59,432 frames, 468 a second), the launcher in 1 min 5 s (19,731 files), shots at
  copy-50, movies, movies-50, demos, demos-50 and the Done page with both summaries. The title then had
  menuBack and DEMOS (an image named on that exe, below).
* **ffmpeg installed while the page is up:** the ffmpeg page without it, then imageio-ffmpeg's copied into
  the scratch Links folder from outside 15 s in: the page said it was ready 9 s later (its 3 s look, and
  the new exe's first start).
* **Going by itself** (no `BF_TEST_SETUP`, #763's way): `BF_TEST_DROP` of BLiNX's image: the welcome at
  the setup's 20th frame, the drop at its 30th, the disc page with the refusal, exit 1; of the PAL image
  with `BF_GAME_DIR` a scratch folder, `BF_TEST_IMPORT_WAIT=30` and `BF_MENU_SHOT`: every page, the copy
  at 25, 50 and 75%, the launcher's parts that need no ffmpeg, the Done page, "Starting the game..." with
  the buttons off, then the title, exit 0.
* **The other ways in:** `BF_MISSING_SHOT` (the welcome), `BF_DATA_DIR` naming an empty folder (the
  trouble's page with Quit), `BF_GAME_DIR` naming a folder with a `common.tgz` of random bytes ("The
  game's files need copying again", "invalid gzip header"), and the PAL image named on the command line
  of the exe whose `game` was whole ("The game's files are in this folder already", Play now, then the
  title over menuBack with DEMOS).

* **A normal start with the game's files** (`BF_DATA_DIR` naming the main checkout's), against main's
  exe (`C:\Users\Kevin\.cargo\target\bf_main\bf_play_79a7b5b.exe`: main had moved on from d794e78 to
  79a7b5b, #800 merged, and d794e78's copy was gone): the front end (`BF_CAPTURE BF_MENU_PRESS=a@0.5
  BF_MENU_FRAMES=60`, the title then the main menu), the start from the app's first frame
  (`BF_SHOT_EARLY=1 BF_MENU_PRESS=a@2.0 BF_MENU_FRAMES=120`: the boot screen, the title, the menu) and a
  map (`BF_MAP=sdm_e34 BF_TEST_GOTO=0,0,0,-20 BF_TEST_FIRE=1 BF_CAPTURE_FRAMES=60`): 0 of 60, 0 of 120 and
  0 of 60 frames differ (`python tools/capture_diff.py frames`). With `BF_SCHEDULE_DUMP=1` every system
  is at main's index but main's `MatchUpdate 0 match_rules::rounds`, which #800 added and the branch
  hasn't: the setup adds none.

**Not checked:** Windows' own dialogs (no agent run opens one: the Browse buttons were driven by
`BF_TEST_PICK`; `rfd`'s `FileDialog` with the window as its parent is the code path, not seen), so neither
the click a dialog's close may swallow; a real `winget install` (nothing is installed on this PC: the
stand-in plays it, without a window; the command's id is #764's, checked with `winget show`), so winget's
own window (`winget_line`, `start /wait`) wasn't seen: this PC's default terminal is Windows' choice,
Windows Terminal, so even a console made on a hidden desktop could open on the screen, and none was
started; a fresh Windows account (`%APPDATA%` without `BruteForceReloaded`); a copy to
another physical drive (the picked folders were on C:, the room check's drive is the folder's own); a
mouse by hand (the hook sets the `Interaction` the cursor sets).
