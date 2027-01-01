*Part of [play/](README.md).*

### The in-game pause menu (#40)

`src/bin/play_pause_menu.rs`, from default.xbe and game-options' menu h_fdcd29b4 (OPTIONS), against
six takes of the original (`todo/40-pause-menu/`: take01-take06; take07 and take08 for QUIT) and the
analyst's leads (`leads.md`; the functions are in [code-map/](../code-map/README.md), "Front end,
movies and text", "Sound", "Levels and triggers"). Esc (the game's START) opens it in a match; the
game stands still behind it, with its sound, and RESUME GAME, RESTART MISSION, RESTART CHAPTER and
QUIT do what the game's do. Reloaded adds a row of its own, **SETTINGS** (#514, below), which opens
the front end's OPTIONS screen over the paused game. **Since #760 the game's AIMING row is off it**
(the product owner's decision of 2026-12-13, which reverses their decision 10 of 2026-12-06 to keep
it): aiming is set on that screen's GAMEPLAY tab. And the menu takes **the mouse** (#760, Reloaded's
own: the game's has none): hover, click, right click and the wheel.

| Key | Closed | Open |
|---|---|---|
| Esc, the pad's START | opens it (not in a cutscene; not over another menu; not in the editor's edit mode or a test session) | Esc closes it (B); START is A |
| Up / Down, W / S, the d-pad | | the next / previous row, wrapping; held on, again and again (#950, below) |
| Enter, Space, the pad's A or START | | the row's action (RESUME GAME closes it, SETTINGS opens the settings screen, the others open their box) |
| Esc, Backspace, the pad's B or BACK | | closes it; in a box, back to the menu; on the settings screen, back to the menu on SETTINGS |
| The mouse over a row (#760) | | selects it, with the move sound, in a frame the cursor moved |
| Left click (#760) | | on a row: selects it and is A there; on the A Accept legend A, on the B Back legend B; in a box its two legends only |
| Right click (#760) | | B, wherever the cursor is: closes it; in a box, back to the menu |
| The wheel (#760) | | up the previous row, down the next, a row a notch, wrapping |

On the settings screen the keys are the front end's OPTIONS ones ([../menu.md](../menu.md) "OPTIONS"):
Up / Down the rows, Left / Right the value (a held one repeats), Q / E or LB / RB the tabs, R or the
pad's X the tab's defaults, Enter / Space / the pad's A (and START) A, Esc / Backspace / the pad's B
(and BACK) Back, the mouse over the rows and the wheel.

While it's open the frame's keys, clicks and pad presses are the menu's alone (they are taken from
the game: Tab doesn't step the item box, a click doesn't fire, Backspace doesn't leave the map, I
opens no objectives menu), the mouse is free for the menu (below), and the close takes it again (never
under `BF_BACKGROUND`). The mouse release the Esc key used to be moved into it. Left and Right, X, Y and
the right stick do nothing (Left and Right were AIMING's alone); the left stick isn't read as an axis
(the d-pad is).

#### What the game does, and the demo with it

* **Opening** (the player manager's world-update step, FUN_0008c8c0): START (`VB_PAUSE`) opens the
  menu for the player who pressed it, in every mode, unless the cutscene bit (world+0xc50 bit 4:
  `script::in_cutscene`) is set; the objectives menu, a tutorial panel, the item list and the
  Squad Command menu have the game paused already, so START opens nothing over them. The panel is
  drawn in **one frame**, no slide and no sound, with RESUME GAME selected every time. The frame
  START is read in still runs its world update, and the next is the first paused one (the menu's
  open queues the app's pause and the session takes it at the next frame's pre-update, 0x100a90,
  FUN_0007a230): `input` opens the menu, `hold` takes the game's clock (`PAUSE_MENU`, play.rs) the
  frame after. So the tutorial's START gate, which reads the same press, still fires on it (checked:
  the tutorial's "[START] for game options." hint clears on the press that opens the menu, and the
  next hint comes 2.8 s of game clock after it, as the chain's recipe in [hints.md](../hints.md)
  has it).
* **What stands still**: the whole world update, which `frame_dt` has at 0 while any holder has the
  clock (characters, AI, effects, timers, doors, a grenade's fuse, the sky and the liquids, and with
  one human the match's clock, below), and the HUD's update, the squad-switch chevrons' pulse too (it runs on a clock of its own,
  `AppClock` in play_hud.rs, which stands while a menu holds the HUD and goes on from where it stood).
  The picture is the last world frame: **not dimmed, not blurred, the
  HUD drawn as it stood**; the panel's top and bottom bands (alpha 180) let the world through, its
  body is opaque.
* **The match's clock** (#881): **with one human (bots or none) the pause menu stops it, as it stops
  the world, and so do the item list (B held) and squad deathmatch's Squad Command menu**, the other
  two menus of a match that hold the game's clock (`play.rs` `MATCH_MENUS`;
  [item-box-and-item-list.md](item-box-and-item-list.md),
  [../squad/squad-command-menu.md](../squad/squad-command-menu.md)). This is Reloaded's own rule (the
  product owner's, 2026-12-20 and 2026-12-22): the game has no one-player deathmatch (its START wants
  two ready players, and two teams of them for squad deathmatch: FUN_000f2c60), so no pause of its
  own ever froze a match it was timing. With two or more humans those menus leave it running, the
  game's rule (a modal menu pauses only with one player, 0x100a90); Reloaded has one human until
  #597 / #867 (`play_match.rs` `humans`, `stopping_menu`). Nothing is kept from one open to the next,
  so a menu opened over and over adds up to no drift. Live, the clock still runs through squad
  deathmatch's banners and intermissions, and stands while the LOADING cover is up (`play_match.rs`
  `clock_step`), as since #800: the game's time limits are the wall clock's (KeTickCount: FUN_00088250
  for squad deathmatch, 0x89403 for deathmatch). Since #929 it counts the real clock (`Time<Real>`),
  a long frame whole (a freeze 5 s at most), where the world's clock takes at most 0.25 s of one ([../menu.md](../menu.md),
  "A long frame"). In a capture it stands with the world (`frame_dt`),
  so captures repeat. The log says `match: the clock stops at <s> s: <menu>` (`the pause menu`, `the
  item list`, `the Squad Command menu`) and `match: the clock goes on at <s> s: <menu> closed`; a match
  that ends under one says `<menu>, the match over` and one left under the pause menu by RESTART
  `<menu>, the match left`.
* **The controller doesn't run under a modal menu** (the player controller returns at once while the
  app is paused by a menu, 0x1332b8-0x1332cc, todo/40 leads 1.4: the pause menu, the objectives menu
  and a tutorial panel; `PAUSE_MODAL` and `modal_pause()` in play.rs). Nothing in it moves: a
  grenade's charge, the item section's lock and timers stand, and a button still held reads again on
  the first frame that runs. **Pausing mid-charge doesn't throw the grenade** (#40's review: the item
  section cleared the held button under any other holder's pause, and the throw read that as the
  release): the throw leaves at the same time, 4.67 s on e34 with `BF_TEST_ITEM_INPUT="1.0:lt:3.0"`,
  with the menu up from 1.5 to 3.5 s or not (`item_controls`, play_itembox.rs). The item list and the
  Squad Command menu aren't modal menus (the controller runs under them, and so does that section),
  but only the item list keeps the player's game input on: it takes the second input lock as well as
  the first (FUN_001e7850). The Squad Command menu takes the first alone (FUN_000c11f0 ->
  FUN_001e7820), so under it every game button reads 0, and **a charge held as it opens is thrown**:
  LT reads as released (#440, which found it the game's own behaviour; the FUN_001e7820 row of
  [code-map/hud.md](../code-map/hud.md)).
  The triggers' update (`play_triggers.rs` `run`) stands too, **from the second frame of the pause
  on**: the events they queue (a tutorial's sound triggers, a USE chain) wait and fire after the
  close, not through the pause. **Its first frame runs, at dt 0** (`stands`; #40's re-review): the
  update reads the virtual buttons the frame's presses went into and the AI events the frame before
  queued, both replaced every frame and read nowhere else, so a frame that stands loses them for
  good. The objectives menu takes its pause in the press's own frame, and the BACK press that opens
  it must still pass the tutorial's BACK gate (take04: the START hint 3 s of clock after it; without
  the first frame the gate never passed and the rest of the chain never came); a hit that landed
  just before START or BACK must still raise the Medkit hint (without it the health event was lost).
  **So does any later frame that brings such input** (`HintWorld::pending`: a button pressed or held,
  an AI event, a closed panel's press still waiting for its trigger). The pause menu's close can hand
  the clock over to the objectives menu in one frame: BACK pressed in the frame after the close, where
  `hold` lets go and the objectives menu takes its pause in the same PreUpdate, so no frame shows no
  pause and the new pause has no first frame of its own (`stood` survives it); the press must still
  reach the BACK gate, and it does because the frame is `pending` (43fdd78's first-frame rule missed it). An AI's
  first sight posted a frame late and the press of a panel closed over another panel's pause are kept
  the same way (the second is main's MENU_ACCEPT, sent at once).
  The game's world update stands under every pause, the item list's and the Squad Command menu's
  included (leads 1.4); the demo stands it under the three modal menus, which is what this ticket
  needs, and the other two still run it at dt 0.
* **All sound stands still** too (FUN_0007a360 with its argument set, which a modal menu of request
  flags 0x13 gives it: FUN_001824e0 pauses every playing voice of all four classes, sfx, speech,
  ambient and music, in place; DirectSound's pause, so a voice goes on from where it stopped): `hold`
  pauses every voice (`AudioSink`) that is playing when the clock is taken and resumes those, and
  only those, when it is given back, so the menu's own sounds, which start after the pause, play over
  the silence. A voice that **starts while the clock is held** (the first paused frame still runs the
  triggers at dt 0, and a sound they start, a USE chain's, would play through the pause: #40's review) is
  created paused and kept for the close, by an observer on
  `AudioPlayer` (`quiet`) that skips the menu's own voices (`MenuVoice`: `play` spawns them with the
  marker in the same bundle). No fade, no ducking. The objectives menu, the panels, the item list and the Squad
  Command menu pause sfx and speech only in the game (the music plays on under BACK): the demo
  pauses no sound under them, the same shared machinery in a smaller form; not done (#40 leads 11).
* **The game's pause rule** (0x100a90) is that a modal menu pauses with one player and no System
  Link, and runs over a game that goes on with two players (take06). The demo has neither: it
  always pauses, squad deathmatch too (the original starts none with one player: "One of the
  squads is empty."; the product owner's recommendation, todo/40 spec 9: the campaign's behaviour).

#### The items

The data's rows (game-options, 272 x 204 at (184, 138) on the 640 x 480 screen: the safe area's
centre, FUN_000f7420 and 0x1012e0), 25 units apart:

| Row | At y | Does |
|---|---|---|
| RESUME GAME | 35 | closes the menu |
| RESTART MISSION | 60 | the box "Are you sure you want to restart the mission and lose your progress?" in a campaign (h_fea94d0f), "... the mission?" (h_0c0ef012) in a match; accepted: a campaign's mission again from its first zone's briefing (`Go::ReplayMission`, "Saving..." and "Saving Campaign..." a second each on the status line, take02), a match's map again as the same match with the same rules and, in a deathmatch, the same bots, those left to chance too (the product owner's decision of 2026-12-22; play_menu.rs `restart_match`: black, LOADING, a 1 s fade in at the spawn, take06) |
| RESTART CHAPTER | 85 | only when the zone isn't its `<level>`'s first (see below); "Are you sure you want to restart this chapter and lose your progress?" (h_14bb3852); `Go::ReplayChapter` (take05) |
| (AIMING: STANDARD / INVERTED) | 110 in the data | not drawn since #760: aiming is the settings screen's (below) |
| SETTINGS (Reloaded's own, #514) | 110; 85 with RESTART CHAPTER hidden | the front end's OPTIONS screen in the menu's place, over the paused game; see below |
| QUIT | 135; 110 with RESTART CHAPTER hidden | "Are you sure you want to quit and lose your progess in this chapter?" (sic, h_1e86e447) in a campaign, "Are you sure you want to quit?" (h_fa796b36) in a match; accepted: in a campaign the front end's main menu on CAMPAIGN (`Go::Quit`), in a deathmatch or squad deathmatch the match's results screen ([results.md](results.md), #217) |

* **RESTART CHAPTER is hidden when the current zone is the first zone of the campaign `<level>` that
  holds it** (FUN_000f7420: the session's first-zone name against the current level's, case-blind),
  and the rows after it then move up a row each (the game's AIMING and QUIT; here SETTINGS and QUIT:
  the game's panel is always 204 tall, the legends don't move). The game has no mode test: every
  deathmatch and squad deathmatch map is a one-zone level, so it is
  hidden there too, and in the tutorial, e34 and every other one-zone mission and in m09_a. It shows in
  m09_x, m09_b, m09_c and the like (`first_zone`, checked on `BF_MAP=m09_b`: five rows, the box, B back;
  with Reloaded's SETTINGS in AIMING's place since #760, five rows still, and four where it's hidden).
  A map in no level shows it (the first-zone name is null in the game's test).
* **SETTINGS** (Reloaded's own, #514, Settings 9 of the settings epic #8: the game's pause menu has
  none) is a button before QUIT, in QUIT's style (h_0138c5f0) and size, its word "SETTINGS" Reloaded's
  own. From #514 to #760 the game's AIMING stayed beside it (the product owner's decision 10 of
  2026-12-06); #760 took AIMING off (their decision of 2026-12-13), so SETTINGS has its place.
  * **Its place** (`places`): each shown row is at 35 + 25 k, its k-th, as the data's rows are and as
    FUN_000f7420 moves the rows after a hidden RESTART CHAPTER up. So with RESTART CHAPTER hidden (four
    rows) SETTINGS is at 85 and QUIT at 110, the places the game's AIMING and QUIT have there, and with
    it shown (five rows) SETTINGS is at AIMING's data y, 110, and QUIT at its own 135: the panel and the
    legends are the game's in both. (With AIMING there too, #514's menu had five and six rows, and a
    six-row menu grew the panel by a row down from its top, Reloaded's own look; no menu has six rows
    since #760, so that growth, `GROW_AT` and play_endmenu.rs `pictures_grown`, is gone.)
  * **A on it** (the select sound h_e6b8bf54, as a row that opens a box) opens the front end's OPTIONS
    screen ([../menu.md](../menu.md) "OPTIONS", play_settings_menu.rs) **in the menu's place**, the menu
    hidden as under one of its boxes (FUN_000fe630 shows one menu a controller) and its clocks standing
    (`Menu::settings`). The screen's Back (B, Esc, Backspace, the pad's BACK, its B Back legend, a right
    click) brings the menu back as it was, **SETTINGS selected** (`Menu::settings_closed`).
  * **One screen, two hosts** (play_pause_settings.rs): the same code as the front end's, its tabs,
    rows, keys, repeat, X, mouse, colours and typed title (`options::build`, `options::input`,
    `options::Frame`, play_campaign_menus.rs `Animations`), its root over the window as the pause
    menu's is (the 640 x 480 screen 4:3 at the window's height, `endmenu::root`, at `MENU_Z`), the
    cursor read for that place (`options::Fit::Game`), and the keys read as the front end reads them
    (play_menu.rs `read_keys`) plus the pad's START as A and BACK as B. Its clock is the pause menu's
    (`PauseMenu::clock`: the real time, the capture's steps under `BF_CAPTURE`), which runs while the
    game's is held: the title types, the rows pulse and a held direction repeats over the frozen game.
    The OPTIONS panel's pieces are translucent (alpha 180), so the frozen game shows through it, as the
    front end's movie does.
  * **No system of its own in the game's schedules** (#514's review, the rule of
    [../testtools/captures.md](../testtools/captures.md) "When a build's capture moves by a frame"):
    the screen's input is a call at the start of the pause menu's `input` (`PauseSettings::input`; what
    it reads shares the settings, the mouse buttons and the window with the menu's own, so the two are a
    `ParamSet`, the screen's first), its drawing and animations run in a schedule of their own before
    `PostUpdate` (`PauseSettingsUpdate`: `draw`, `titles`, `colours`), and the map's end is a call from
    the pause menu's `end` (`PauseSettings::reset`). Every schedule main has keeps main's order.
  * **The HUD goes under the screen** (the product owner's decision of 2026-12-13, at #514's test,
    where the health bars, the weapon box, the radar, the item box and e34's title card showed through
    the panel): while the screen is up nothing of the HUD is drawn. Every HUD root (`hud::HudRoot`: the
    bars, weapon box, radar and messages, the cash display, the hint lines, the item box, the
    special-use ring, the Squad Command menu) and the test map's controls text are hidden, each kept
    with its visibility as the screen found it, and given back as it was in the frame the screen goes
    (play_pause_settings.rs `hide_hud`, `HudRoots`). What sets its own visibility every frame hides
    itself by `hud::HudHidden::settings` (set as the screen opens and cleared as it goes, in the same
    frame) and is left out of that: the title card (play_title.rs `step`), Flint's targeting marker
    (play_targeting.rs `update_marker`), a turret's HUD (play_turret_hud.rs `update`), a hummer's
    (play_vehicle_hud.rs `update`), and the scope's frame and Flint's overlay (play_scope_view.rs,
    `HudHidden::off_screen`). A hummer's root is a `HudRoot` too, kept and given back with the rest at
    first: its `update`, which runs before the screen's schedule, had hidden it in the screen's first
    frame, so Back gave it back hidden and the bar and "to get out." were missing from Back's frame
    (#514's re-review; `hide_hud` leaves that root alone now). **The pause menu itself keeps its look**, with the
    HUD under it, before the screen opens and after its Back. The status line isn't the HUD's and stays.
  * **The game stays paused** throughout: the pause menu is still open behind the screen, so its pause
    bit holds the clock and its sound pause the world's voices (`hold`, `quiet`). The screen's own
    sounds (moves, changes, the title's typing clicks) are menu voices (play_menu.rs `play` spawns them
    with `MenuVoice`), which play.
  * **Changes act at once where they can** (the modern Back rule, decision 2: each change applied and
    saved at once, play_settings.rs): a volume moves every voice's sink, the paused world's too, so they
    resume at the new level and the menu's own sounds have it at once (play_sound_classes.rs
    `revolume`); AIMING, Look and Mouse Sensitivity are read with the next look after the menu closes
    (play.rs `read_input`); the window rows ask "Keep these settings?" with their 15 s countdown, which
    runs on the real clock under the pause and puts the old window back when it ends (play_video.rs
    `countdown`); VSync, Frame Cap and Brightness come at once (the frozen 3D view darkens or lightens
    under the screen); First-Person View is taken at once and the view switches in the first frame of
    play after the close (the camera stands with the game's clock); HUD's description says its change
    comes with the next level; Help Line is the test map's controls panel, which takes it as that map
    starts, and the pause menu doesn't open in a test session, so a change here shows in a later
    `--test` session. No row needs a restart.
* **No AIMING row** (#760; the product owner's decision of 2026-12-13, which reverses their decision 10
  of 2026-12-06 to keep it): the game's AIMING: STANDARD / INVERTED, the data's `ingame-aiming`
  (h_0e610311) and its spinner h_1463ddf4, isn't drawn, and the rows after it take its place. In the
  game the spinner flipped on Left and Right with its own sound, and the choice went into the player's
  profile (`aim-invert-enabled`) only when the menu closed by anything but B, with "Updating player
  profile..." (h_1c077b30) on the status line for 1 s (FUN_000f7960; take01 51.0 and 53.567 s): #40
  drew and applied it so, with its value's text, its arrows and that rule (`apply_aim`,
  `Menu::aim_to_apply`), and all of it went with the row. **Aiming is the settings screen's**: SETTINGS,
  then the GAMEPLAY tab's AIMING row (#510, [../menu.md](../menu.md) "OPTIONS"), the same value in the
  front end's OPTIONS. It is the player profile in force's `Settings::profile.aim_invert` (#744: a made
  profile's file keeps it, DEFAULT and INVERTED are the game's, and the row on a built-in swaps the two;
  [saves.md](../saves.md) "Player profiles"; the settings file kept it from #506 to #744), which the mouse look and
  the turret gun read every frame (`AimInvert`, `pitched`: INVERTED turns the vertical look the other
  way, the same mouse push pitching the view up, take01 44.0 and 55.5 s; the turn isn't touched), so a
  change made there from this menu acts at the first look after the close. The `BF_AIM_INVERT=<0/1>` hook
  puts AIMING over the profile in force for the run, and a hook's value isn't saved; a test run (a capture,
  `BF_BACKGROUND`, any `BF_TEST_*` hook) has no saves folder unless `BF_SAVES_DIR=<folder>` names one.
* **The mouse** (#760, Reloaded's own: the game's menu has none; the settings screen's is its model,
  play_settings_menu.rs `mouse`, and the product owner's request of 2026-12-13): the menu releases the
  cursor as it opens (it always did) and now reads it, where its root lays the 640 x 480 screen out over
  the game (4:3 at the window's height, centred across: `menu::Fit::Game`, the settings screen's over the
  game, `cursor_at`).
  * **Over a row** (its button's 272 x 20 box at the row's place: `Areas`, made by `build`; nothing in
    the 5 units between two rows) it selects that row with the move sound, as a key's move onto it,
    **only in a frame the cursor moved** (a `CursorMoved`), as the settings screen and the main menu do, so
    a cursor left over a row doesn't take the selection back from the keys, and the menu still opens on
    RESUME GAME wherever a still cursor is (one still moving as the menu opens selects the row it's over
    in the next frame).
  * **A left click** on a row selects it (the move sound if it moved) and is A there: RESUME GAME closes,
    SETTINGS opens the screen, the others open their box. On the A Accept legend (the data's h_0499ce0b,
    110 x 20 at (34, 175)) it is A on the selected row, on the B Back legend (h_0e8204a4 at (148, 175)) B.
    Elsewhere it does nothing. **The right button is B** wherever the cursor is.
  * **The wheel** moves the selection as Up and Down do, up the previous row, down the next, wrapping, a
    row a notch with the move sound: whole notches only (a mouse wheel's comes as a line; a fine wheel's
    fractions and a touchpad's pixels, `itembox::WHEEL_PIXELS` a notch, are added up until they make one:
    `notches`, as the item box counts them), one stepped a frame when several come at once (`wheel_queue`,
    as the item box's). A turn made where the menu takes no move (closed, in a box, under the settings
    screen, its picture cut to black) is dropped, not kept for later.
  * **In a box** only its two legends count (the message box's, h_0ec41ef2's items of the same names at
    the same places): a left click on A Accept accepts, on B Back goes back, and the right button goes
    back, as on the settings screen's "Keep these settings?". The box has no rows to point at (none of it
    is highlighted) and the wheel does nothing there.
  * **The order in a frame** (`steps`): the hook's `row:`, the keys' Up and Down, the wheel's step, the
    row the moved cursor is over, the row a left click is on, then A (a key, else the click on a row or
    on A Accept), then B (a key, else the right button, else the click on B Back); the first that opens a
    box, closes the menu, goes back, accepts or opens the settings screen ends the frame's, as the keys'
    did. So a click acts on the row it is on, whatever a key moved in the same frame.
  * **The click that leaves the menu is the menu's until it is let go**: a left click on RESUME GAME or B
    Back, or a right click, that closes it, and a click that accepts a box, clear their button from the
    game's input at once (`ButtonInput::reset`), so the button held on into play doesn't fire the gun or
    aim in the first frame the game runs again (play.rs `read_input` reads the held buttons; the close
    captures the mouse again in the same frame). Let go and pressed again, it is the game's.
  * **While the settings screen is up** the mouse is its own (its rows, sliders, tabs and legends,
    unchanged by #760). Its Back by its B Back legend or the right button brings the menu back, and the
    cursor, which hasn't moved since, doesn't select a row until it does.
  * The keys and the pad are as they were (the table above); the mouse adds to them.
* **QUIT in a match** (a deathmatch or squad deathmatch) ends it and shows its results screen, as the
  game does (take07: "TIE GAME", the teams' scores, a table, and the buttons Replay, Change
  Map/Rules, Change Characters and Quit): the box's A closes the menu, the picture fades to black over
  0.5 s (`match_rules::END_FADE`, the world's end step a quit goes through too) and the screen comes
  ([results.md](results.md), #217; the product owner's decision of 2026-12-22). A quit counts nothing:
  no matches won. The screen's own Quit asks the question again and goes to the main menu on CAMPAIGN
  (take07 31.0 s: black 0.25 s, then the menu). A start with no rules on a multiplayer map and a
  campaign map quit to the front end as before (`results::in_match`).
* **QUIT in a campaign** (take08: the A at 15.0 s, mean luma 34.7 at 15.15, 0.0 at 15.2 and to 15.6,
  the main menu there at 15.75): the picture cuts to black the frame after the A, stays black
  `QUIT_BLACK` = 0.5 s (a full-screen black node over the frozen game, 8 frames at 15 fps), then
  `Go::Quit` opens the front end, whose own opening (a 0.25 s slide and a 0.5 s fade, play_menu.rs)
  is take08's "fades in at 15.75, settled at 16.5". No saving card and no LOADING.
* **The boxes** are the message box h_0ec41ef2 the end screen uses (`endmenu::confirm_box`), at the
  same place, replacing the menu on screen (FUN_000fe630 shows one menu a controller); A accepts
  (silent), B goes back to the menu with the row that opened it selected (silent), nothing else does
  anything, and no button is highlighted. **Its "Attention" title is lavender (180, 180, 230) with no
  shadow**, not the menus' light blue with a shadow it had on the end screen (todo/40 spec 6: 175-178
  181-182 239-241 measured in three takes): the title item has no style, so it keeps the item
  constructor's colours (FUN_000ee640: the normal colour's dword 0xffe6b4b4, which is R, G, B, A in
  memory because the style parser copies a style's four colour bytes as given, FUN_0019a780, and the
  text drawer swaps R and B, FUN_0010a420), and a static text with no shadow colour draws none. The
  end screen's two boxes changed with it (the only frames of its regression run that differ from
  main's).

#### The highlight, the layout, the sounds

* **A pulse**, not the front end's white word with an echo: the selected item goes from its style's
  `color-selected` (167 217 255) to half of it (83 108 127, each channel truncated) and back, 0.5 s
  each way, the others sit at `color-normal` (30 110 150) and the item it left snaps back at once
  (FUN_000fbdd0 sets the colour block, FUN_000b2070 steps it by the menu's frame time while the item
  is selected, FUN_000b2110 reads it; `Pulse`). **Each item keeps its own clock**: the first selection
  starts at the peak, a reselection carries on from the phase it was left at, the clocks stand while a
  box hides the menu, and a fresh menu (the next START) starts them all at 0 and its first frame is
  drawn at the peak (the menu's update runs before the world's, which opens it). (The game's AIMING
  had its label and value pulse together and two pulsing arrows while selected; #40 drew them, a fit
  for the arrows' tint, and #760 took them off with the row.)
  The style attribute is `enable-selection-pulse`, which the front end's buttons and the box's text
  turn off (`MenuStyle::no_pulse`): a selected row of such a style stays at `color-selected`
  (`row_colour`, which `animate` asks for every row; the unit test `a_style_can_turn_the_pulse_off`);
  the pause menu's own styles all pulse.
* **Layout**: every number is the data's (`bf/menus.rs` reads h_fdcd29b4: the buttons, the title, the
  picture set, the legends; the styles' fonts, colours, alignments and shadows), drawn by
  `endmenu::text_item` and `legend` in the game's font records: the title centred in (10, 2, 136 x 24),
  the rows centred in 272 x 20 boxes, the legends A Accept and B Back at (34, 175) and (148, 175). The
  data's AIMING items (its label in (10, y, 92 x 20), its spinner in (102, y, 158 x 20)) aren't drawn.
* **Sounds** (game-options' `<global-sounds>`, 2D at the library's volume, through the world's sound
  queue): a move h_ed2b5e99 (0.75), A on a row that takes it h_e6b8bf54 (0.65): a box, RESUME GAME,
  and Reloaded's SETTINGS. The open, B, a box's answer and the close make none. The mouse's are the
  keys' (#760): a move onto a row (pointed at, clicked or by the wheel) the move sound, a click's A the
  row's select sound. The settings screen's own are the front end's OPTIONS sounds.
  They are the game's menu sounds, which take no class volume (the play block 0x46d170,
  `sound.md` of the code map): here the `Menu` class, at its entry's volume times Master alone
  (#508, [sounds-and-test-hooks.md](sounds-and-test-hooks.md) "The sound classes").

#### A held direction (#950)

The game's pause menu `h_fdcd29b4` is a menu of the front end's class (vtable 0x39e3d8, built by
FUN_000ff7b0), so Up or Down held steps its rows on the front end's repeat timer (0x100510, FUN_000fff00,
FUN_000ffeb0; [../menu.md](../menu.md) "A held direction"): in the press's own frame, then after 0.25 s,
each wait 0.025 s shorter, down to 0.05 s for good, round at the ends, the move sound a step. Until #950
Reloaded's took a press at a time. The timer is `menu::HeldRows` (play_menu_repeat.rs), kept with the open
menu, so each START begins with it at zero.

* **In a box** (RESTART's and QUIT's questions) nothing steps and the timer stands, as the game's does: its
  menu under the box isn't active, and its input returns before it takes the frame's time off the timer
  (0x100536). B brings the menu back and, the direction still held, the wait goes on from there. Under the
  settings screen, Reloaded's own, the same.
* **Only a direction the open menu saw pressed is held** (Reloaded's own rule, the front end's since #882): W
  or S held from walking as Esc opens the menu doesn't step it until it is let go and pressed again. By its
  code the game's menu would step at once under a stick held as START opens it, its new timer at zero; no
  take shows it.
* **A press, a click or the mouse moved onto a row takes a repeat's frame alone** (`steps_held`), the ramp
  keeping its time, as on the front end's screens. The game gives A its frame too: the selected item is
  handed the buttons before the menu moves its focus (0x1001a0, then 0x100250).
* The end screen and a match's results screen have nothing to repeat: no direction does anything on them in
  the game either ([../menu.md](../menu.md) "A held direction", "Over a map").

#### Test hooks

* `BF_TEST_PAUSE=<button>[:<arg>]@<s>[:<held s>][;...]`: those buttons at those times, in seconds of the run's
  clock since the LOADING cover went (real time, the capture's steps under `BF_CAPTURE`; not the game's,
  which stops under the menu), once, in the first map of a run only (a restart would play them all
  again; `BF_TEST_AGAIN=<n>` has them played in each of the first n, #1058:
  [../testtools/memory.md](../testtools/memory.md)). `esc` (opens it; open, B), `start` (opens it; open, the
  pad's START: A), `back`, `a`, `b`, `up`, `down`, `left`, `right` (the settings screen's: the menu has no
  row they change since #760),
  `look:<px>` (the mouse moved that many pixels down: use it without
  `BF_TEST_GOTO`, which sets the view itself; `BF_SCRIPT=off` skips e34's opening cutscene) and
  `key:<name>` (any key). `esc`, `a`, `b`, the arrows, `key:` and `repeat:` go in as keyboard events, so the
  tutorial's gate and the mouse's release see them as a key's; `start` and `back` are the pad's, which
  has no entity under `BF_BACKGROUND`. A `b` with the menu closed is Backspace: in a test session
  two presses within 2 s leave the map for the menu; in a campaign mission or a match it does
  nothing (the product owner's call of 2026-12-16).
  **Since #514**: `row:<name>` selects that row as a move onto it would, with the move sound (`resume`,
  `restart`, `chapter`, `settings`, `quit`; `aiming` is no name since #760: a test needn't count the rows
  to SETTINGS or QUIT, whose places change with RESTART CHAPTER). It acts in its own frame only, as a
  key's press: nothing
  for a row the menu doesn't show, nor where the menu takes no press (closed, a box up, the settings
  screen up or its Back in that frame), which `BF_PAUSE_LOG` says (`row Quit: nothing (the menu isn't
  up)`); #514's review found a row given before the opening waiting for it. The settings screen's `x` (R:
  the tab's defaults), `tab_prev` (Q) and `tab_next` (E); and a time held after the time,
  `right@6:1.5`, keeps the key down that long, which the settings screen repeats as a held key (its
  sliders: 0.25 s, then 0.025 s less each step, the front end's timer) and, since #950, so does the menu
  (`down@4:1.5`, its rows); a key the hook still holds when
  the map ends (an accepted RESTART or QUIT) is let go then (`end`). On the settings screen
  `a`, `b`, `esc`, the arrows, `start` (A) and `back` (B) are its presses, as the front end's.
  **Since #835**: `repeat:<name>@<s>:<held s>` holds a key as a keyboard holds it: its press, then the OS's
  key repeat, a press event marked `repeat` every 1/30 s from 0.5 s after the press (`REPEAT_DELAY`,
  `REPEAT_EVERY`: Windows' default keyboard delay and rate) until its release, which `key:` never sends
  (`key:e@4:2` is E down 2 s with no repeat). Bevy takes a repeat for a press of a key something let go
  while it was still down, the Move To cursor's E and Escape among them, so this is how a test shows what
  a held key does after the cursor ([../squad/squad-command-menu.md](../squad/squad-command-menu.md),
  "On foot (#835)"). `BF_PAUSE_LOG` says where a key's repeats begin ("KeyE held on: the OS's key repeat
  from here").
  **The mouse (#760)**: `mouse:<x>,<y>` moves the cursor to that point of the 640 x 480 screen (the
  menu's units: the panel is at (184, 138), its row k's box 184-456 across and 173 + 25 k to 193 + 25 k
  down, the legends A Accept 218-328 and B Back 332-442 across, both 313-333 down), a move as a real
  cursor's;
  `click[:<x>,<y>]` and `rclick[:<x>,<y>]` press the left or the right button, the cursor moved there
  first when a point is given, and a time held keeps the button down that long (a tap is let go the next
  frame, and a button still down when the map ends is let go then); `wheel:<notches>` turns the wheel,
  up more than 0, in lines (`wheel:0.5` twice is one notch). The buttons and the wheel go in as the
  mouse's own events, written after `BF_BACKGROUND` has dropped the real mouse's (play_background.rs
  `drop_mouse`), so the menu reads them as a real click; the cursor is the hook's own (`PauseMenu::cursor`:
  a hook mustn't move the player's real one), the only one the menu reads under `BF_BACKGROUND`, and once
  the hook has put it somewhere it stands for the window's for the rest of the run. The settings screen
  reads no mouse under `BF_BACKGROUND` (play_settings_menu.rs `input`), so there the hook's mouse is the
  menu's and its boxes' only. A point that isn't one (`mouse:320`) skips the entry, as a bad time does.
* `BF_PAUSE_LOG=1`: the menu's events with the run's clock: open, each press and what it did, the
  box, the close, the mouse's release and capture, the clock held and let go with the voices paused and
  resumed; since #514 the hook's `row:` (`t 2.53: pause menu: row Settings, sound h_ed2b5e99 now
  Some(Settings)`), the settings screen's opening (`SETTINGS: the settings screen is up in the menu's
  place, the game still paused`), each press it takes with the page it leaves it on (`t 4.07: settings
  screen: left -> AUDIO row 0`, `... tab on -> VIDEO row 0`) and its Back (`settings screen: B -> Back:
  the pause menu again`, then `pause menu: back from the settings screen on Settings`); since #760 the
  mouse's, said as such: a row it points at (`the mouse over Quit, sound h_ed2b5e99 now Some(Quit)`), a
  row a click selects (`a left click on Quit ...`), and a press it makes (`A (a left click): Ask(Quit),
  sound h_e6b8bf54 now Some(Quit)`, `B (a right click): Back ...`, `Down (the wheel): None ...`; since #950
  a held direction's step, `Down (held): None ...`), and a
  click that leaves the menu kept from the game (`the Left button is the menu's until it is let go`);
  the hook's entries print as they go in (`pause menu hook: Click(Left, Some(Vec2(320.0, 258.0)))`).
  `BF_SETTINGS_LOG=1` prints each change it makes (`settings: t 4.07: audio.master 1.0 ->
  0.95`) and `BF_VIDEO_LOG=1` what the Video tab tries. With `BF_TEST_PAUSE`'s `look:<px>` the look line (#510): `t 1.47: look 100 px down:
  pitch -0.400, AIMING STANDARD, mouse x1 (0.00400 rad a pixel), pad look x1.00`, the pitch the push
  gave, AIMING, Mouse Sensitivity and the radians a pixel it came to (0.004 times it), and the pad's
  look factor the Look Sensitivity slider gives (its value + 0.5: x0.50 to x1.50), which nothing turns
  the view by until the pad's play, #154. **Its times are the run's clock** (real time, the capture's steps under `BF_CAPTURE`),
  which doesn't stop under the menu: `BF_HINT_LOG` and `BF_SOUND_LOG` print the **game's clock**, which
  does (a line at 2.0 s there is 2.0 s of play, with the paused seconds taken out), so line the logs
  up by the hold and the close, not by the number.
* `BF_PAUSE_PROBE=<s>[m][,<s>[m]...]`: a silent voice (a menu sound looping at volume 0, a real sink)
  starts at each time, and with `BF_PAUSE_LOG` (it prints nothing without it) its sink's pausing and
  resuming is logged: the sound pause under `BF_MUTE`, which starts none of the world's. A plain time
  is a world voice (held if it starts under the pause, resumed at the close); `<s>m` is one of the
  menu's own kind (`MenuVoice`: it plays through the pause). First map of the run only, as the
  presses (a restart's second map starts none).
* **A HUD on e34**: `BF_SCRIPT=off` skips the opening cutscene and, since #571, its letterbox, so the HUD
  and the squad chevrons show under the menu (before #571 it left the letterbox up and the recipe added
  `BF_TRIGGER_FIRE=trigger_letterbox204,12,0.05`, the letterbox trigger's STOP, signal 12, at 0.05 s,
  [camera.md](../camera.md); it is harmless now): `BF_MAP=e34 BF_SCRIPT=off BF_TRIGGER_FIRE=trigger_letterbox204,12,0.05 BF_TEST_PAUSE="esc@3;esc@5"`.

#### How it was checked

`cargo test --bin bf_play pause_menu` (since #760, 22 tests of the menu, #950's hold on top, at the
end of this section: the rows and the zone rule,
the wrap, the rows' places, SETTINGS opening the screen and coming back on its row, the pulse's
triangle in the game's bytes, each row's clock, `animate`'s row colours, a style with no pulse, the
boxes, the questions, when START opens it, the look's sign, the keys and the pad, the hook's parse with
the mouse's entries, its keys and buttons let go, the window's mouse released and captured, a voice
started under the pause; the mouse's own: what it is on, the legends' boxes from the data, the frame's
steps, the cursor's place, the wheel's notches, the click's button; and `pause_settings`' open and Back.
#40 to #760 there were AIMING's flip, its text's redraw, what it wrote, and #514's sixth row growing the
panel) and `the_chevrons_clock_stands_while_the_hud_is_held`
(play_hud.rs). In the game
(`BF_MUTE=1 BF_BACKGROUND=1`, `BF_CAPTURE` at 15 fps, the frames beside the takes'; scratch
`t40dev/`; the checks of AIMING below are #40's to #514's, before #760 took the row off, and #760's
own are at the end of this section):

* **Layout** (e34, `BF_TEST_GOTO`, `BF_TEST_PAUSE=esc@2;...`): the panel's text ink against take01's
  at its first frame, in game units: RESUME GAME 264.0-374.7 (take01 264.0-375.3), RESTART MISSION
  251.3-388.7 (250.7-388.0), AIMING: 224.0-284.7 (224.0-284.0), STANDARD 322.7-406.7 (322.7-406.7),
  QUIT 302.0-338.0 (302.0-338.0), OPTIONS 224.7-298.7 (224.0-298.7), Accept and Back within 1.4; the
  rows' y within one pixel (the film's are 0.7 units higher, a pixel), five rows on m09_b spaced 25
  (183.7, 208.3, 233.7, 258.3, 284.3 against take05's text centres 182.3 ... 282.3: the demo's are
  the whole ink rows with their shadows). The three boxes (campaign restart and quit, sdm restart and quit) set beside
  take01 27.0 and 36.5 s and take06: the same wraps, the title the same colour, "progess" and all.
* **Pulse** (take01 4.1 s on): the first frame at (167, 217, 255), then 156, 145, 134, 123, 111, 100,
  89 in red to the trough at the 8th frame and back by the 16th, 1.0 s; unselected rows (30, 110, 150);
  the arrows' brightest pixels (80, 198, 228) at selection falling to (42, 112, 131) against
  take01's (71, 181, 217) and (40, 108, 131).
* **The freeze** (e34, sdm_e34 with bots, the tutorial with its lava): the frames outside the panel
  are identical from the frame after the hold to the close (78 of 78 with an Energy grenade on its
  fuse, which then bursts 1.67 s of game time after the resume; 72 of 78 on sdm_e34 in a fight, the 6
  before the hold; 80 of 82 on the tutorial; with 14 game keys pressed meanwhile (Tab, G, Q, 1, 2, V,
  M, Z, C, I, R, E, Shift, H) 110 of 110: nothing steps the item box or opens the objectives menu); the
  HUD stands drawn; e34's "Ripe for Plunder" title card fades in after the resume, not during the pause.
  **The chevrons** (the HUD recipe above with `BF_TEST_SELECT=1,2.0` and `esc@2.1;esc@4`: the hand-over
  to Flint is in flight as the menu opens, its three chevrons lit on the radar): from the first
  paused frame (9 pixels of 1 level from the frame before it) to the close, the 28 frames are each
  identical to the one before outside the panel, the chevrons lit the same in all, where `app_clock`
  cycled them every 0.1 s before.
* **Sound** (`BF_PAUSE_PROBE=0.5`, a real silent sink, the menu up from 1.0 to 2.0 s): "the game's clock
  held, 1 voices paused" at the hold, "1 voices resumed" at the close. With the probe's voices at 1.5
  and 2.0 s and `2.5m` and the menu from 1.07 to 3.07 s: the two world voices that start under the
  pause are held as they appear ("a voice that starts under the pause is held", then "paused"), the
  menu's own kind plays ("playing"), and the close resumes the two ("2 voices resumed").
  `BF_SOUND_LOG` shows, between the hold and the close, the menu's own sounds and a sound the first
  paused frame starts (a USE chain's), which `quiet` holds at once (below); no other world sound.
* **AIMING** (#40 to #760; the row is gone and these recipes with it, their `down`, `right` and
  `row:aiming` now reaching other rows or nothing: since #760 aiming is set and checked on the settings
  screen, at the end of this section): a mouse push of 100 px down pitches the view -0.400 standard; after RIGHT and A, "AIMING
  is now INVERTED", the status line up in the frame the panel goes and for 16 frames (1.07 s at 15
  fps) at (72, 378), and a push of 50 px moves it +0.200 (the log's -0.400 and then -0.200: the
  tester's `look:100@2;esc@4;down@5;down@6;right@7;b@8;esc@10;down@11;down@12;right@13;a@14;look:50@17`);
  LEFT then B leaves it INVERTED on reopening. **With the sensitivities** (#510, a `BF_SETTINGS` file with
  `mouse_sensitivity = 2.0`, `BF_MAP=e34 BF_SCRIPT=off`, the tester's recipe above ending in `look:50@17`):
  the first push `pitch -0.800, AIMING STANDARD, mouse x2 (0.00800 rad a pixel), pad look x1.30`
  (`look_sensitivity = 0.8`), B drops the flip, A keeps it ("AIMING is now INVERTED", the file has
  `aim_invert = true` after), and the last push goes the other way by the same factor: `pitch -0.400,
  AIMING INVERTED` (+0.400 from -0.800). **The value's text** (the HUD recipe above with
  `BF_TEST_PAUSE="esc@3;down@4;down@5;right@6;left@7;esc@8"`): the RIGHT is logged at 6.07 s, frame 89
  says STANDARD and frame 90 INVERTED; the LEFT at 7.07 s, frame 104 INVERTED and 105 STANDARD: the
  frame after the key, as take01's 50.9 s (STANDARD), 51.2 and 51.5 s (INVERTED) have it, with the
  label's and the value's pulse and the arrows alike. **A change from outside under the open menu**
  (#510's review; `BF_MAP=e34 BF_SCRIPT=off BF_PAUSE_LOG=1 BF_TEST_PAUSE="look:100@1.5;esc@3;a@6;look:100@8"
  BF_TEST_SETTINGS="aim_invert=true@4.5"`): the menu opens with AIMING STANDARD, the setting goes
  INVERTED under it, A at 6 s closes it ("closed (AIMING kept)") and the next push of 100 px gives
  `pitch 0.000, AIMING INVERTED` (+0.4 from the first push's -0.4): the change stands. The menu's own flip
  (`esc@3;down@4;down@5;right@6;a@7;look:100@9`) still applies: "AIMING is now INVERTED", the same
  `pitch 0.000, AIMING INVERTED`.
* **Not during a cutscene**: e34's opening (the cutscene bit on) opens nothing, and Esc only frees the
  mouse.
* **A charge held through the pause** (the review's repro, `BF_MAP=sdm_e34 BF_TEST_ITEM_INPUT="1.0:lt:3.0"
  BF_ITEM_LOG=1 BF_GRENADE_LOG=1`, with and without `BF_TEST_PAUSE="esc@1.5;esc@3.5"`, and with the
  objectives menu instead, `BF_TEST_OBJECTIVES=1.5,2`): all three have the lock on from 1.067 s of the
  game's clock, the count 3 to 2 at 4.133 s, the Frag leaving the hand at 4.67 s and bursting at 7.60 s.
  The menu from 1.5 to 3.5 s moves none of them: the charge stands and goes on.
* **A sound started in the first paused frame** (the review's repro, `BF_MAP=tutorial
  BF_TEST_GOTO=-45.7,-11.2,-43.9,-11.2 BF_TEST_GO_AT=100 BF_TEST_USE=0.5
  BF_TEST_PAUSE="esc@1.05;esc@3" BF_SOUND_LOG=1 BF_PAUSE_LOG=1`, run unmuted with `BF_NO_MUSIC=1` for
  this one check, the voices being real): "the game's clock held, 2 voices paused" (the lava loop and the
  opening's dxud_ai line); the first paused frame, which runs the triggers (`stands`), starts the USE
  chain's terminal_03 (game time 1.07) and "a voice that starts under the pause is held" follows at once;
  the close says "3 voices resumed"; the two metal_gate_05 start at 2.07, after it. Muted, the same run
  logs those voices as "not played (BF_MUTE)" with no hold line, and the probe's voices
  (`BF_PAUSE_PROBE=1.5,2.0,2.5m`, above) stand for them.
* **The tutorial's gates and hints across a pause** (the re-review's recipes: `BF_MAP=tutorial
  BF_HINT_LOG=1 BF_FLAG_LOG=1 BF_CAPTURE_FPS=5`; "the chain" is hints.md's, with its `BF_TRIGGER_FIRE`,
  `BF_TEST_GOTO=65.0,74.4,57.6,68.3 BF_TEST_GO_AT=16 BF_TEST_PANEL="a,1"`); the game's clock is about 2.6
  s behind the run's by then, so `BF_TEST_PAUSE`'s times are that much ahead of the log's:
  * **The BACK gate on the press that opens the objectives menu**: the chain with `BF_TEST_VB="62,29;17,34"
    BF_TEST_OBJECTIVES=29,1`: "t 29.00: VB 62 held: h_1dbe671c (input) sends TRUE", the START hint at 31.80
    and "VB 17 held" at 34.00, as main's; 230 of 230 frames the same as main's (4f3ff2c). aae12c3 logged no
    "VB 62 held" and the chain stopped there.
  * **The same with the real key** (the chain with its VB list less the 62 and `BF_TEST_PAUSE="key:i@29;key:enter@31"`):
    "VB 62 held" in the opening frame (game clock 26.40), the START hint 2.8 s of clock after it (29.20), and the
    chain on through VB 6 at 44.00 (the test presses are on the game's clock); aae12c3 stopped at the key.
    With the full VB list and the literal `key:i@31;key:enter@33;key:i@35;key:enter@37` the chain goes on
    too, the START hint at 31.20: 2.8 s after the key's press at 28.40, which came before the test press
    at 29.00.
  * **The Medkit hint after a hit** (`BF_TEST_GOTO=57.5,68.22,57.5,68.22 BF_TEST_FALL=37 BF_TEST_OBJECTIVES=2.1,1`):
    the AI events (health 100% to 14%, logged at 2.00), the event-trigger hearing EVT_HEALTH_PCT_25 and the
    Medkit hint (VB 63) at 2.20, as main's; 40 of 40 frames the same as main's. aae12c3 dropped them.
  * **The same over the pause menu** (that fall with `BF_TEST_PAUSE="esc@2.2;esc@5"`): the same three lines
    in the first paused frame, after "the game's clock held"; aae12c3 logged the events and nothing after.
  * **START's gate on the pause menu's own press** (the chain with `BF_TEST_VB="62,29;5,39;6,44;12,49;12,54,2.5;7,60;10,65"`,
    no 17, and `BF_TEST_PAUSE="esc@36;esc@38"`): "VB 17 held" in the START frame (game clock 33.40) and the
    next hint 2.8 s of clock after it (36.20).
  * **BACK in the frame after the pause menu's close** (the reviewer's A/B, found after 43fdd78: the chain
    with `BF_TEST_VB="17,34;5,39"`, `BF_PAUSE_LOG=1` and `BF_TEST_PAUSE="esc@30.9;esc@32.9;key:i@33.1;key:enter@35.1"`):
    the Esc that closes the menu is run clock 33.00 and the `I` 33.20, the frame in which `hold` lets the clock
    go and the objectives menu takes its pause; "VB 62 held" follows in that frame (game clock 28.60) and the START
    hint 2.8 s of clock after it (31.40). With `key:i@33.3` (two frames after) the same at 28.80 and 31.60.
    43fdd78 logged no "VB 62 held" in the first.
* **The flows**: campaign RESTART MISSION (e34: the box, "Saving..." and "Saving Campaign..." queued,
  `ReplayMission`, the level restarting with its 1 s fade; the briefing movie isn't converted here),
  RESTART CHAPTER's box on m09_b, QUIT on e34 (frames 90-97 black, 0.53 s, then the main menu on
  CAMPAIGN), sdm_e34's RESTART (the map
  again, `BF_MATCH` kept, the fade in) and QUIT (the main menu on CAMPAIGN; SELECT MISSION with
  `BF_MATCH_QUIT=select`, before #217 took a match's QUIT to the results).
* **Regression against main's exe** with the same hooks and no menu: against ba7f7f5, e34 with a thrown
  grenade (150 frames), sdm_e34 with bots (200), the tutorial with the objectives menu's pause (200),
  Clone Squad's reload (330) and the front end's campaign path (150 menu frames): 0 frames differ
  (`tools/capture_diff.py frames`); against 4f3ff2c, after the fix round and #392's merge, sdm_e34 with
  a thrown grenade (150), sdm_e34 with `BF_MATCH=10,-,1` (200), the tutorial with the objectives menu
  (`BF_TEST_GOTO=57.5,68.22,56.8,68.22 BF_TEST_OBJECTIVES=1,2`, 200) and the hints chain with its
  panels (hints.md's recipe at `BF_CAPTURE_FPS=5`, 380 frames: the 32 lines of its `BF_HINT_LOG` the
  same too, the panels' close times among them, which is why `run` keeps `tr.clock` current under a
  pause): 0 frames differ in each. The end screen's boxes (the tutorial's SQUAD KILLED, X, B, B):
  86 of 260 frames differ, every one in the box's "Attention" and nowhere else (x 459-583,
  y 220-248 px), by design.
* **SETTINGS (#514)**: the unit tests above and `pause_settings` (the screen's open and its Back told
  to the menu once), `options` (`the_cursor_is_on_the_screen_where_its_host_lays_it_out`: the front
  end's screen and the paused game's), `endmenu` (`a_grown_panel_stretches_its_body_and_moves_its_bottom_band`,
  removed with the growth by #760).
  In the game (`BF_MUTE=1 BF_BACKGROUND=1 BF_PAUSE_LOG=1 BF_SETTINGS_LOG=1`, `BF_CAPTURE` at 15 fps;
  scratch `t514dev/`; with AIMING still on the menu, so the row counts are #514's, a row more than
  #760's, and the `row:aiming` recipes no longer run):
  * **sdm_e34** (`BF_SOUND_PROBE=1 BF_SOUND_LOG=1 BF_TEST_PAUSE="esc@2;row:settings@2.5;a@3;left@4:1.0;
    tab_next@6;tab_next@7;down@8;right@8.5;x@9;b@10;esc@11.5"`, 240 frames): five rows, "6 voices
    paused" at the hold (the probe's six); A on SETTINGS puts the screen over the frozen game (frame 46
    on, its title typing); the held Left steps Master 1.0, 0.95, 0.9, 0.85, 0.8 at 4.07, 4.33, 4.60 and
    4.87 s, and each step is in the six paused sinks in its own frame (`sound probe sfx: sink volume
    0.950` ...), which stay paused, and in the screen's next sound (`menu sound: 1dffc5a1 vol 0.85 [class
    menu: own 0.85 x master 0.95 = gain 0.81]`, then 0.90, 0.85; the tab's move at 0.80); VIDEO, GAMEPLAY,
    Look Sensitivity x1 to x1.05 and X back to x1; Back
    at 10.07 s: the menu with SETTINGS selected (frame 152); Esc: "6 voices resumed". Run twice: 240 of
    240 frames the same.
  * **e34**, a campaign level (`BF_SCRIPT=off`, `esc@2;row:settings@2.5;a@3;tab_next@4;down@4.5;down@5;
    down@5.5;down@6;down@6.5;left@7:1.0;b@9;a@10;b@11.5;esc@12.5`, 250 frames): the same over the
    campaign's HUD; Brightness 100% to 60% in four steps, and the frozen 3D view's mean luma outside the
    panel goes 59.7, 55.3, 51.1, 47.2, 43.3 with them, standing still otherwise from the hold (frame 32)
    to the close (186); a second A on SETTINGS opens it again on AUDIO, its title typed again.
  * **m09_b** (RESTART CHAPTER shown: `esc@2;row:settings@2.5;down@3;up@3.5;a@4;b@5.5;row:chapter@6.5;
    esc@7.5`): six rows 25 apart, QUIT at 160, the body a row taller, the bottom band and the legends a
    row lower (frames 38, 47, 84, 100); the screen opens and comes back. (Five rows since #760, in the
    game's panel: below.)
  * **A map started from the front end** (`BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;a@5.5;a@6.5;
    a@7.5;a@8.5;a@9.5;a@10.5" BF_MENU_FRAMES=400`: MULTIPLAYER, DEATHMATCH, its panel's local match,
    the first arena, DEATHMATCH RULES, then JOIN DEATHMATCH's Select Profile, Select Team, Select
    Character and ready line, the last four A's since #786; then
    `esc@2;row:settings@2.5;a@3;tab_next@4;b@5;esc@6`): the same screen there (the front end's data,
    `Assets2` and `CampaignMenus`, stays in the world through play; a `BF_MAP` run installs it too).
  * **The Video tab's box** (sdm_e34, `BF_VIDEO_LOG=1`, `...;tab_next@4;right@5;a@6;b@9;right@10;a@11;
    b@28;esc@29.5`, 470 frames): Window Mode BORDERLESS, A: "Keep these settings? The old ones come back
    in 15 s." in the message box in the screen's place (dry under `BF_BACKGROUND`: "not applied to the
    window"); B reverts ("the player pressed B") and the screen is back; the second box counts 15, 13, 6,
    1 s over the frozen game and reverts by itself 15.07 s after its A ("the countdown ran out"), the
    screen back on WINDOWED.
  * **AIMING and Mouse Sensitivity on the next look** (e34, `look:100@1.5;esc@3;row:settings@3.5;a@4;
    tab_next@5;tab_next@6;right@7;down@7.5;down@8;right@8.5;b@9.5;esc@11;look:100@12.5`): the first push
    `pitch -0.400, AIMING STANDARD, mouse x1`; the screen sets INVERTED and x1.2; the menu shows AIMING:
    INVERTED when it comes back (frame 150), its B keeps them (they aren't its to drop), and the push
    after the close gives `pitch 0.080, AIMING INVERTED, mouse x1.2 (0.00480 rad a pixel)`, 0.48 the
    other way. **AIMING flipped on the menu first** (until #760: `esc@2;row:aiming@2.5;right@3.5;row:settings@4;
    a@4.5;tab_prev@5.5;left@6;b@7;esc@8;look:100@9`; today GAMEPLAY is `tab_next` twice from AUDIO): A on
    SETTINGS keeps the flip ("AIMING is now INVERTED", "Updating player profile..." on the status line over the
    screen for 1 s, frames 70-80), the screen's AIMING row says INVERTED, its Left puts STANDARD back, the menu
    shows STANDARD, and the push after the close is `pitch -0.400, AIMING STANDARD`.
  * **First-Person View and Help Line** (e34, GAMEPLAY by one `tab_prev` while it was the last tab shown,
    today `tab_next` twice): both set at once (`gameplay.first_person false -> true`, `gameplay.help_line false ->
    true`); the frozen view stays as it was and is first-person in the first frame of play after the
    close (frames 140 and 155). Help Line's panel is the test map's, so e34 shows nothing of it.
  * **The pad** (`start@2;row:settings@2.5;start@3;tab_next@4;start@5;b@6;back@7` and
    `...;start@3;back@4;back@5`): START opens the screen from SETTINGS and is A on it, BACK is its Back,
    then closes the menu.
  * **Against main's exe** (4a29989, this branch's base): the front end's OPTIONS (`BF_MENU_PRESS="a@0.5;
    down@1.0;down@1.5;down@2.0;a@2.5;left@4.0:1.0;tab_next@6.0;tab_next@7.0;down@8.0;right@8.5;x@9.0;
    tab_prev@10.0;tab_prev@10.5;b@12.0" BF_MENU_FRAMES=230`): 230 of 230 frames the same, the same
    settings log; the campaign path and back (`a@0.5;a@2.0;a@4.7;a@7.3;a@12.5;a@15.7;b@18;b@19;down@20;
    a@21;b@23`, 380 menu frames, CAMPAIGN TYPE to SELECT DIFFICULTY with their typed titles, fades and
    echoes): 380 of 380; sdm_e34 with `BF_TEST_FIRE=1` and no menu: 150 of 150; e34's QUIT box
    (`esc@2;up@3;a@4;b@5.5;esc@6.5`, 130 frames): 46 differ, all inside x 582-695, y 368-440 px (the
    SETTINGS row, and QUIT a row lower) in the frames the menu shows; the box's frames and every frame
    after the close are the same.
  * **The HUD under the screen** (the product owner's decision of 2026-12-13), each run against the
    build before it (71f63002) with the same hooks, and the unit test `pause_settings`
    (`the_hud_goes_under_the_screen_and_comes_back_as_it_was`: every root hidden while it is up, one made
    meanwhile too, each given back as it was, a hidden one hidden, a gone one skipped). **sdm_e34**
    (`esc@2;row:settings@3;a@4;b@6;esc@8`, 200 frames): 30 frames differ, 60-89, the screen's (A at
    4.07 s, Back at 6.07): the bars, the weapon box, the radar and the item box gone under the panel
    (frames 61, 85); every frame before, the menu's after the Back (90-119) and every frame after the
    close the same as the build before's. The menu before A (frame 59) and after the Back (119) are the
    same picture; 90 differs from 59 only in the selected row's pulse (x 582-695, y 375-400). **e34**
    (`BF_SCRIPT=off BF_TITLE_LOG=1`, `esc@7;row:settings@8;a@9;b@11;esc@13`, 300 frames, the title card
    full from 5.07 s): 30 differ, 135-164: the HUD and "Ripe for Plunder" gone under the panel (frame 160),
    both back with the menu in the Back's frame (165); frames 134 and 194 the same picture. **A scoped
    Flint** (e34, `BF_CHARACTER=1 BF_TEST_WEAPON=L-Shot-75 BF_TEST_SCOPE=2,1.0
    BF_TEST_GOTO=-44.4,15.5,-44.4,15.5`, `esc@3;row:settings@4;a@5;b@7;esc@9`, 160 frames): her overlay
    (`HudHidden::off_screen`) and the HUD gone under the panel (frame 80), back after the Back (106); only
    the screen's 30 frames differ (75-104). **In a hummer** (sdm_e10, `BF_TEST_GOTO=47.2,-27.8,60,-27.8
    BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0`, `esc@3;row:settings@4;a@5;b@7;esc@9`, 170 frames; the
    re-review's recipe): its bar and "to get out." go under the panel with the rest (frames 75-104) and
    are back in Back's frame (105), which differs from the menu's before the screen (74) only in the
    selected row's pulse (x 584-694, y 376-399). Against the build before the fix (6be8d209) only that
    frame differs (x 445-835, y 575-656): there it had neither. The unit test keeps a hummer's root out
    of what `hide_hud` keeps (it fails with the root in). **On a turret** (m03_b, `BF_SCRIPT=off
    BF_NO_SQUAD=1 BF_TEST_HEALTH=99999 BF_TEST_TURRET_TAKE=2.0,h_17ffb9f3`, `esc@4;row:settings@5;a@6;
    b@8;esc@10`, 170 frames): its rings and "to disconnect" / "to self-destruct" go under the panel
    (frames 90-119), the body's HUD hidden by the turret's view all along, and Back's frame (120)
    differs from the menu's before the screen (89) only in the selected row's pulse (x 584-694,
    y 414-437); the same frames as 6be8d209's.
  * **The schedules are main's** (the screen's systems moved out of `Update` and `PreUpdate`, the
    `PauseInput` set dropped: the precedents in [../testtools/captures.md](../testtools/captures.md)):
    `BF_SCHEDULE_DUMP=1` on sdm_e34 against main's exe (4a29989), the lines grouped by schedule
    (`sort -s -k2,2`): all 740 the same, every schedule main has system for system (`Update` 319,
    `PreUpdate` 63 with its two sync points); the one schedule added is the screen's own,
    `PauseSettingsUpdate` (`draw`, `titles`, `colours` and their two sync points). The first build had
    moved 83 of `Update`'s 319 and 14 of `PreUpdate`'s 63. Against the build before the move (b9fd8b5e),
    with the same hooks: every recipe above (m09_b's with `BF_SCRIPT=off`, as its opening cutscene holds
    the pause menu otherwise), the HUD's three and the review's held keys and QUIT
    (`row:quit@1;esc@2;a@3;esc@4;row:settings@4.5;a@5;tab_next@6;row:quit@6.5;b@7.5;a@8.5;right@9:0.5;
    b@10;esc@11;esc@12;row:quit@12.5;a@13;a@14:5`, 300 frames) capture the same to the frame, with the
    same log lines. So does the map started from the front end, but for the length of the LOADING cover
    before it, which isn't the same from one run to the next (129 and 140 menu pictures in two runs of
    the build before, 127 here; the pictures both have are the same). Against main's exe: the front end's
    OPTIONS, 230 of 230; and **a campaign fight with no menu** (e34, `BF_TEST_GOTO=-83.39,-82.79,-60,-79,27
    BF_TEST_FIRE=1 BF_STATE_LOG=1`, 200 frames, the minigun at the raiders): 200 of 200 frames the same,
    and every `state` line but for entity ids, which differ between two of main's own runs as well (with
    one screenshot, `BF_CAPTURE_EVERY=1000`, all 223 lines are the same, ids included).
* **No AIMING, and the mouse (#760)**: the unit tests above, and in the game (`BF_MUTE=1 BF_BACKGROUND=1
  BF_PAUSE_LOG=1`, `BF_CAPTURE` at 15 fps, e34 with `BF_SCRIPT=off`, the hook's points in the 640 x 480
  screen's units; scratch `t760dev/`), against main's exe (f4ed30d) where it says so:
  * **The rows** (`BF_TEST_PAUSE="esc@2;esc@4"`, 80 frames, against main's): e34 opens on "4 rows:
    [Resume, Restart, Settings, Quit]" and m09_b on "5 rows: [Resume, Restart, Chapter, Settings, Quit]"
    (main's five and six, with Aiming). Only the menu's 31 frames differ (29-59): on e34 all inside x
    495-772, y 338-440 px (the rows from AIMING's down), on m09_b inside x 448-833, y 257-549 (main's
    panel was a row taller). Against the takes' menu (take01 at 4.5 s, e34; take05 at 3.0 s, m09_b), the
    text's ink rows in game units: e34 RESUME GAME 176.0-190.7 (take01 176.0-189.3), RESTART MISSION
    201.3-214.7 (201.3-214.0), SETTINGS 226.7-240.0 where take01's AIMING is (226.7-239.3), QUIT
    251.3-264.7 and 302.7-337.3 across (251.3-264.0, 302.7-336.7); m09_b's five rows from 176.0, 201.3,
    226.7, 251.3 (SETTINGS, in AIMING's place) and 276.7 (take05 175.3, 201.3, 226.7, 251.3, 276.0). The
    panel, its bands and the legends are the takes' in both.
  * **Over a row** (`BF_SOUND_LOG=1`, `esc@2;mouse:320,258@3;mouse:320,233@4;mouse:320,195@4.5;
    mouse:100,100@5;up@5.5;esc@6.5`, 110 frames): "the mouse over Quit" at 3.07 s and "the mouse over
    Settings" at 4.07, each with the move sound h_ed2b5e99; the point between RESUME GAME and RESTART
    MISSION (4.53) and the one off the panel (5.07) select nothing, and Up at 5.53 goes on from SETTINGS
    to RESTART MISSION as the keys do. Frames 40, 47, 62, 70, 77 and 85 pulse RESUME GAME, QUIT,
    SETTINGS, SETTINGS, SETTINGS and RESTART MISSION. After the review's fix (the hook's move is taken
    in every frame, a real cursor's moves with it or not, where the first build left it for a later
    frame when the window had moved the cursor too) the same run: 110 of 110 frames and the log the same.
  * **Clicks** (`BF_SOUND_LOG=1`, `esc@2;click:320,258@3;click:400,320@4;rclick@5;esc@6;click:320,183@7`,
    130 frames): the click on QUIT selects it and is A ("A (a left click): Ask(Quit)", the select sound
    h_e6b8bf54): its box (frame 50); the click on the box's B Back is B ("B (a left click): Back"): the
    menu on QUIT (65); the right click is B and closes the menu ("B (a right click): Close", "the Right
    button is the menu's until it is let go"; play at 80); Esc opens it again (100), and the click on
    RESUME GAME closes it ("A (a left click): Close", the Left kept; play at 110).
  * **The wheel** (`BF_SOUND_LOG=1`, `esc@2;wheel:-1@3;wheel:-1@3.5;wheel:-3@4;wheel:1@5;wheel:0.5@5.5;
    wheel:0.5@6;esc@7`, 120 frames): a notch down at 3.07 and 3.53 s ("Down (the wheel)": RESTART MISSION,
    SETTINGS); three at once at 4.07 step one a frame, 4.07, 4.13 and 4.20 (QUIT, RESUME GAME, RESTART
    MISSION: the wrap); a notch up at 5.07 (RESUME GAME); the half notch at 5.53 nothing, the second half
    at 6.07 a whole one, up and round to QUIT. Each step with the move sound.
  * **A box by the mouse** (sdm_e34, `esc@2;click:320,208@3;rclick@4;click:320,208@5;click:250,320@6`,
    150 frames): the click on RESTART MISSION asks, the right click is the box's B (back on RESTART
    MISSION), the click asks again, and the click on the box's A Accept accepts ("A (a left click):
    Accept(Restart)", "Restart accepted (a match)"); the map ends with the hook letting go of the button
    ("the hook lets go of [] [Left]") and sdm_e34 starts again. **QUIT** the same way on e34
    (`esc@2;click:320,258@3;click:250,320@4`): "Quit accepted (campaign)", frames 60-67 black (the menu's
    frames' mean luma 64.2, these 0.0), then "back in the front end", where the capture ends (68 frames).
  * **m09_b by the mouse** (`esc@2;click:320,233@3;rclick@4;mouse:320,283@5;wheel:-1@5.5;mouse:320,258@6;
    esc@7`, 125 frames): the click on RESTART CHAPTER, at 85, asks (frame 50), the right click backs out
    (65), the cursor on QUIT at 135 selects it (80), a notch down wraps to RESUME GAME (88) and the cursor
    on SETTINGS at 110 selects it (95).
  * **Aiming on the settings screen, on the next look** (a scratch `BF_SETTINGS` file, `BF_SETTINGS_LOG=1`,
    `look:100@1.5;esc@3;click:320,233@3.5;mouse:320,258@4;click:320,258@4.2;tab_prev@5;right@6;b@7;
    wheel:-1@7.5;esc@8.5;look:100@9.5`, 170 frames; today `tab_next@4.6;tab_next@5` for the `tab_prev@5`): the
    first push gives `pitch -0.400, AIMING STANDARD`;
    the click on SETTINGS opens the screen ("A (a left click): Settings", AUDIO at frame 60); the hook's
    cursor and click under it do nothing (the screen reads no mouse under `BF_BACKGROUND`, the menu none
    while it is up); Q to GAMEPLAY (80, AIMING STANDARD), Right: `gameplay.aim_invert false -> true` and
    the file written, as run before #744 gave AIMING to the profile (96: INVERTED, "Move the mouse up to look
    down."); B: the menu on SETTINGS (108), the cursor moved under the screen selecting nothing; a notch down
    to QUIT (118); Esc. The push after the close gives `pitch 0.000, AIMING INVERTED` (+0.400 from the first's
    -0.400), and the file has `aim_invert = true`.
  * **The settings screen from the menu** (#514's sdm_e34 recipe, `BF_SETTINGS_LOG=1 BF_TEST_PAUSE="esc@2;
    row:settings@2.5;a@3;left@4:1.0;tab_next@6;tab_next@7;down@8;right@8.5;x@9;b@10;esc@11.5"`, 200
    frames, against main's): the same log lines (Master 1.0 to 0.8, Look Sensitivity x1.05 and back by X,
    Back on SETTINGS); 38 frames differ, 29-44 and 150-171 (the menu's, before A and after the Back),
    all inside x 495-773, y 338-441 px; the screen's 105 (45-149) and every frame after the close are the
    same.
  * **The closing click kept from the game** (`esc@2;rclick@3:1.5`: the right click that closes the menu
    held on 1.5 s into play, against `esc@2;esc@3;rclick@3.2:1.3`: the same button pressed in play, 90
    frames each): from frame 48 (3.27 s) the second aims, the view closing in over the shoulder (frames 55,
    65, 85), and the first doesn't: the button is the menu's until it is let go. The left button's side,
    a held click firing, can't be seen under `BF_BACKGROUND`: the gun fires only with the mouse captured
    (play.rs `read_input`), which a background window never has.
  * **Main's schedules and play**: `BF_SCHEDULE_DUMP=1` on sdm_e34 against main's exe, the lines grouped
    by schedule (`sort -s -k2,2`): all 745 the same, system for system (the menu's systems are #40's
    and #514's, their parameters alone changed). With no menu, against main's: e34's fight
    (`BF_TEST_GOTO=-83.39,-82.79,-60,-79,27 BF_TEST_FIRE=1`, 200 frames) and sdm_e34 with `BF_TEST_FIRE=1`
    (150): 0 frames differ in each.

* **A held direction** (#950, 2026-12-27, against the build of the release branch it started from,
  6671b585; `BF_MAP=e34 BF_SCRIPT=off BF_PAUSE_LOG=1 BF_SOUND_LOG=1`, no `--test`: a test session never opens
  the menu; 30 frames a second):
  * **The ramp** (`BF_TEST_PAUSE="esc@2;down@3:3;up@7:2;esc@10"`, 330 frames): Down at 3.03 s and "Down
    (held)" at 3.30, 3.53, 3.77, 3.97, 4.13, 4.27, 4.37, 4.47 and then every 0.07 s until it is let go, round
    past QUIT to RESUME GAME, each with the move sound; Up the same back. The frames differ from the
    release's (which moved once) only inside the rows, and not after the close.
  * **Under a box** (`esc@2;down@3:5;a@3.1;b@5;esc@9`): A opens RESTART MISSION's box 3 frames into the
    first wait's 8, nothing steps for its 1.9 s, and the next step comes 5 frames after B.
  * **Under the settings screen** (`esc@2;row:settings@2.5;a@3;down@4:1.5;b@6.5;down@7.2:1;esc@9`): the
    screen's own hold is the release's to the frame; back on the menu, Down held steps from QUIT on.
  * **W held from play** (`key:w@1:4;esc@2;esc@6;key:w@6.5:1`, 250 frames): the menu stays on RESUME GAME; 0
    frames differ from the release's. Nor do they for single presses and a box
    (`esc@2;down@2.5;down@3;down@3.5;down@4;down@4.5;up@5;up@5.5;a@6;b@6.5;esc@7`, 115 at 15 a second)
    and the mouse (`esc@2;mouse:320,258@3;mouse:320,233@3.5;up@4;click:320,258@4.5;click:400,320@5;
    wheel:-1@5.5;wheel:-3@6;wheel:1@6.7;rclick@7.3`, 125), the logs the same too.
  * **Unit tests**: `a_held_direction_steps_the_rows_on_the_menus_ramp`,
    `a_key_held_from_play_doesnt_step_the_rows`, `the_ramp_stands_under_a_box`,
    `a_press_takes_a_repeats_frame` and `the_directions_held_are_read`. Not checked: a real key or pad.
* **The match's clock under the menu** (#881): the live runs and the captures are in
  [../menu.md](../menu.md), "The match's clock under the menus"; unit tests
  `a_match_menu_stops_the_clock_with_one_human` and
  `a_pause_of_n_seconds_ends_a_timed_match_n_seconds_later` (play_match.rs).

#### Not done, and what's a guess

* The split-screen placement and the two-player rule (the menu in the pressing player's half of the
  screen, the game running on, 0x1012e0, 0x100a90): the demo has one viewport and one player (take06).
  The match's clock already keeps the two-human side of the rule (#881, `stopping_menu`); the
  world's pause is #605's.
* The 0.58 s the campaign's restart waits before its cut to the briefing (take02: the A at 11.5 s,
  the cut at 12.083; 0.2 s in take05 and take06): the demo's restarts cut at once.
* The restored campaign state of RESTART MISSION (squad records, flags: no save state, #10, #27) and
  System Link's refusals (RESTART's items disabled for a client); the stick as a menu axis.
* **The held direction** (#950) is the game's by its code; no take holds one in this menu. A shot of Down held
  in it, and one of START pressed with the stick held, would settle the ramp and the first frame.
* The tutorial panels', the objectives menu's, the item list's and the Squad Command menu's own
  sound pause (sfx and speech only in the game).
* The pad's path (START, BACK, the d-pad) is tested as a function (`pressed`), not on a pad.
* The game's paused-frame update (0x7a140) still runs the triggers flagged +0x3d bit 0x80 (FUN_001fe2e0)
  and the join prompts under a pause (todo/40 leads 1.4). The flag is the base trigger attribute
  `h_0a82e377` (its accessor at 0x1fef77-0x1fefa8: the reviewer's static read, the analyst to confirm),
  and all 19,839 occurrences of it in `decompiled/xml` are "false" (checked: the count of the attribute
  and of `="false"` is the same), so no level trigger is flagged: the demo's `run`, which stands under a
  modal menu from the pause's second frame on, loses none of the game's. The join prompts have no part
  in the one-player demo.
* **AIMING is kept in the settings file, not in a profile** (#506): the game kept it in the player's
  profile (`aim-invert-enabled`, by switching to the other built-in profile) and the demo has no
  profiles (#27); whether the controller options move into profiles is decided with #27.
* **The settings screen (#514)**: the mouse on it over the game is untested in a run (`BF_BACKGROUND`
  has no cursor; where it lands is the unit test `the_cursor_is_on_the_screen_where_its_host_lays_it_out`).
  The selected slider's pulse is drawn in opaque colours worked out against the panel over the front
  end's movie (play_settings_menu.rs `PANEL`); over the game the translucent panel shows the game instead,
  so its trough is a few levels off a true blend there (the unselected segments are exact; the same
  follow-up the front end's note names, a material that blends them). (#514's six-row menu grew down
  from the game's top rather than being centred, Reloaded's own look; since #760 no menu has six rows.
  The HUD under the panel was the other; the product owner decided on 2026-12-13 to hide it there,
  above.) The HUD's hide under the screen is checked on sdm_e34 and e34 (the bars, the weapon
  box, the radar, the item box, the title card), with Flint's scope overlay, in a hummer and on a
  turret; a scope's frame and Flint's targeting marker under it are untested in a run (each reads
  `HudHidden::settings` where it sets its own visibility, set in the frame the screen opens and cleared
  in the frame it goes).
* **The mouse (#760) with a real mouse**: every run above drives the menu's own cursor and the mouse's
  events through `BF_TEST_PAUSE` under `BF_BACKGROUND`, which reads no real mouse. So these are untested
  in a run, for a hand check: the window's cursor read for the panel (`cursor_at`, the unit test
  `the_cursor_is_read_where_the_menu_is` for a 1280 x 720 window; a window of another shape, a full
  screen one and a display scale other than 100% not at all); a real wheel's notches and a touchpad's
  pixels (`notches`, its unit test only); a left click that closes the menu kept from firing the gun as
  it is held on into play (the right button's aim is checked above; the gun fires only with the mouse
  captured, which a background window never has). Reloaded's own choices, for the product owner to judge:
  a click acts as it goes down, not as it comes up (as the settings screen's); the cursor selects a row
  only in a frame it moved, so
  one resting on a row as the menu opens leaves RESUME GAME selected until it moves; the right button is
  B anywhere, so a right click with the menu up closes it; several notches in one frame are stepped one a
  frame.
* **Not the pad's B quirk** (the product owner's default): on the pad the B that closes the menu also
  steps the item box one item (take01 41.0 s, "Sonic 4" to "Energy 5": B is the item box's button, held,
  and the menu unpauses with it still down). The keyboard's Esc can't do it, and the demo doesn't copy it.
