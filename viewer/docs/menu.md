# Map menu

`cargo run --bin bf_play` with no `BF_MAP` opens the front end, rebuilt after the game's own (the
capture in `todo/`). It's laid out on the game's 640 × 480 screen and scaled to the window.

* **Title.** START; DEMOS opens the Xbox Game Demos launcher (below), when its converted files are
  there; without them the title shows START alone (#790, below).
* **Main menu.** CAMPAIGN, MULTIPLAYER, EDITOR, OPTIONS, CREDITS, opening on CAMPAIGN (take01 at
  2 s), with the selected word white over a faint, larger echo, and its description beside the
  logo. CAMPAIGN leads to the campaign path, MULTIPLAYER to a submenu of DEATHMATCH and SQUAD
  DEATHMATCH (below), EDITOR to the map editor's own menu (#309, below), OPTIONS to the settings
  (#507, below), CREDITS to the credits. **CAMPAIGN's description** is the game's (h_f35a957d), its
  line breaks made spaces and its Xbox words Reloaded's (#793, the product owner's D2; `play_menu.rs`
  `main_about`, `play_multiplayer_menu.rs` `reloaded_words`): "Create a campaign, start an
  instant-action campaign, resume an in-progress campaign, or host/join a session over a network,
  of up to 4 players." (the game's "over a System Link network"). CREDITS' is the game's as it is, and
  the other three are Reloaded's own (test `the_main_menu_says_reloaded_words`; shots with
  `BF_MENU_SCREEN=main BF_MENU_PICK=0..4 BF_MENU_SHOT=<png>`). **This is not the game's list.** The
  game's main menu is CAMPAIGN, DEATHMATCH, SQUAD DEATHMATCH, OPTIONS, CREDITS (game-options
  `h_f228042f`, take01), with
  DEATHMATCH and SQUAD DEATHMATCH leading to its mode panels. The demo departs from it twice, both
  the product owner's choices: it groups the two deathmatch modes under MULTIPLAYER (#310), and it
  adds EDITOR (#193). Both are the demo's own entries, below.
* **Game Demos** (`play_demos.rs`): the title's DEMOS opens Microsoft's Xbox "Game Demos" disc
  launcher (`demos.xbe`, CDX), the `d:\demos.xbe` the game's title called. Its screen is CDX's own:
  the background, the `Demos` and `Videos` lists, the selected row's bar, scroll arrows when a
  list has more than five items, the preview box (a PNG, or the video looping in it, silent, at
  15 fps), the description line and the A / B labels ("Select", "Run Demo", "Watch Movie",
  "Back"). The words, colours, font sizes and places are read at runtime from the disc's
  `cdxmedia\cdx.inx`, copied into the converted files (the menus `DemosMenu` and `VideosMenu`, their
  items' previews, actions, descriptions and volumes; read with `bf/cdx.rs`). **Demos** lists Tao Feng (`FX/FX.xbe`) and Mech Assault
  (`Mech\mech.xbe`): A shows a CDX-coloured popup saying Reloaded cannot run those separate
  games (a dim behind the semi-transparent box keeps it readable). **Videos** lists Amped 2, Fable,
  Phantasy Star, Sudeki and Halo 2: A plays the video fullscreen through the menu's movie
  player (`AppState::Intro`, like CREDITS) at its `FullScreenVolume` (Halo 2's 60 -> gain 0.6; the
  others 1.0), and when it ends or is skipped the launcher reopens on the same list and entry.
  While shown, the launcher replaces the game's menu music with the looping `ambient.wma` bed;
  leaving it brings the menu music back. Its 4:3 screen stands on black, not over the menu's
  background movie. `cdx.inx` has no `MenuX`/`MenuY`: Reloaded uses 58, 119, fitted to the
  background panel. Previews are silent (`PreviewVolume` is not implemented). `cdx.xsb`'s cues map
  to `cdx.xwb`'s waves: `MenuItemSelect` 1, `Error` and `NoScroll` 2, `PressA` and `PressB` 3,
  `singleselect` 4 or 5, `DownloadComplete` 0 (`WMAPlayback` 1, `WMAAmbient` 3); the launcher
  plays move 1, A/B press 3 and error 2. List moves play CDX's own animations (`demos.xbe`'s
  list control, `FUN_0001b2c2` / `FUN_0001b056`): the select bar slides from the old row to the
  new one (160,000,000 rdtsc ticks, 0.218 s at the 733 MHz CPU), the list scrolls one row when
  the move leaves the five-row window (300,000,000 ticks, 0.409 s; the window keeps two rows
  below the selection, `FUN_0002b003`), and a page opens or closes in two slides of 400,000,000
  ticks each (0.546 s: the old list slides up and out, then the new list slides down into
  place, `FUN_0001a95c` / `FUN_0001af1a`). Rows are clipped to the list box and fade over one
  row height at its top and bottom edges (`FUN_0001a686`); during a page slide the preview box
  shows `loading_1.png` / `loading_0.png` in turn every 30,000,000 ticks (`FUN_0001ab05`), and
  the select bar and description are hidden. The preview and description stay on the old item
  until the move ends (the old preview video keeps playing where it was), as CDX switches them
  only when its animation state is 0; input is ignored while a move runs, and Up / Down at a
  list's end plays the error sound with no move. **Without its converted files** (no `cdx.inx` in the
  first `demos` folder of converted files, or no background or font: `Demos::ready`) the title
  leaves DEMOS out, START alone, as the game's title does when the launcher isn't on the disc: its
  menu controller's item set-up asks `_access("d:\demos.xbe", 0)` for DEMOS' item (h_16f9270e) and,
  when the file isn't there, clears the item's enabled and shown bits (0xf8a6f: FUN_002ead9b, then
  FUN_00101680 and FUN_00101650; `play_menu.rs` `title_items`, #790). So DEMOS is never a dead press.
  A video item whose folder wasn't converted says so in the CDX popup, in Reloaded's words ("This
  video hasn't been converted. Drop the disc image on bf_play.exe to convert it.").
* **Layout** (`MAIN_BOXES`): the words are right-aligned in boxes ending at x 279, centred in
  them. The game's boxes are 100, 160, 220 (SQUAD DEATHMATCH, two lines, 80 tall), 320 and 380
  (OPTIONS, CREDITS) in y, a one-line entry's 40 tall and 60 from the next. The demo's five
  entries are all one line, so they take **that 60 pitch from the game's first top, evenly: 100,
  160, 220, 280, 340**. CAMPAIGN, MULTIPLAYER (where DEATHMATCH was) and EDITOR (where SQUAD
  DEATHMATCH began) are at the game's tops. OPTIONS and CREDITS are at 280 and 340, not the game's
  320 and 380: the 20-unit gap that SQUAD DEATHMATCH's two-line box left before them has no
  reason to stay, and keeping 320 and 380 would leave the five unevenly spaced (or start CAMPAIGN
  at 140, off the game's first top). CREDITS' box ends at 380, 100 above the screen's bottom edge;
  #193 had pushed it to 440-480, where its echo (1.7 times the word, centred on it) was clipped
  by the edge.
* **MULTIPLAYER** (#310, `play_menu.rs` `MULTIPLAYER`, `play_multiplayer_menu.rs`): the demo's
  own entry, not the game's (see "Main menu"). Its word and its description line ("Play a
  deathmatch in an arena, or lead your squad in a squad deathmatch.") are the demo's text
  (`Say::Demo`), drawn in the game's font, colours, outline, layout and animations as the others
  are, with their sounds (the game's own string "Multiplayer", `h_eb279513`, sits among its
  debug-config labels: Debug Camera, Look Pitch). It opens a submenu drawn as the game's own
  sub-menus are, made from **CAMPAIGN TYPE's items** (game-options `h_f9728897`, the menu the
  game's CAMPAIGN entry opens; the same helpers draw both, `play_campaign_menus.rs`):
  * the panel (`h_ff6b96da`), the typed title (484 × 38 at (90, 50), style `h_189b1ae9`), the
    group's first two buttons (200 × 20 at (80, 152) and (80, 180), style `h_ea5acf71`:
    `color-normal`, the selected one in `color-selected` with its echo), each button's
    description in the box at (314, 118), 216 × 254 (style `h_15405823`, shown with its button:
    its buddy-control), and the A SELECT and B BACK legends. Places, styles and animations are
    the data's (the buttons slide in, the texts fade in, the title types out, the selected button
    echoes: as CAMPAIGN TYPE's). The sounds are the ones CAMPAIGN TYPE's code plays: the first
    button's slide as the screen opens, the move sound as the selection moves (round at the ends,
    "Up and Down" below), select and open as a map list opens.
  * The demo's choices, all the words and what's left out: the title says MULTIPLAYER; the two
    buttons are **DEATHMATCH and SQUAD DEATHMATCH**, in the game's words: the first buttons of
    its own DEATHMATCH and SQUAD DEATHMATCH panels (`h_f4475e09`, `h_0e51acdd`, one line each as
    CAMPAIGN TYPE's buttons are: the main menu's `h_18653c47` has a line break for its two-line
    box), with the descriptions the game's main menu gives the two entries (`h_163f7c9d`,
    `h_1e9ff6eb`; their line breaks, made for the main menu's 270-unit box, are made spaces so the
    216-unit box wraps them) in Reloaded's words for the Xbox ones, the panels' (the product
    owner's call on #785, after D2; `play_multiplayer_menu.rs` `reloaded_words`): "Play
    head-to-head, up to 4 players on one PC, or up to 8 players over a network." and "Fight against
    friends, each commanding different squads.  Play up to 4 players on one PC, or up to 8 players
    over a network." ("on one Xbox console", "over System Link" in the game's). No RESUME LAST, and
    no System Link group: HOST SESSION and JOIN SESSION are on the mode's panel (#785, below).
  * **No heading band** (the product owner's choice). CAMPAIGN TYPE's two bands, SINGLE XBOX
    CONSOLE (`h_1cc9f852`, at (70, 118)) and SYSTEM LINK (`h_0e49a355`, at (70, 246)), are both
    left out of the submenu: the descriptions shown with the buttons speak of both ways of playing
    ("... up to 4 players on one PC, or up to 8 players over a network"; the game's said "Xbox
    console" and "System Link"), which a band over them would contradict. The buttons stay where CAMPAIGN TYPE's data puts them, (80, 152) and (80,
    180), not moved up into the band's place, so the panel is bare above them.
  * A goes on to **the game's panel for the mode** (#785, below) with the select sound, its title
    typing in; its local match goes on to SELECT MISSION (#420's order, the game's own: the map
    first), then the mode's rules page, then **SELECT SQUAD** and **JOIN SQUAD DEATHMATCH** (a
    deathmatch: **JOIN DEATHMATCH**), then the map. Up and down move, B (Esc, Backspace) goes back to the main menu on MULTIPLAYER, with
    no sound of its own. The panel's B comes back here **on that mode**, and SELECT MISSION's B
    goes back to the panel; X on a match's [results screen](play/results.md) comes back to its
    SELECT MISSION, so B, B, B from there walks on to the panel, the submenu and the main menu on
    MULTIPLAYER. A campaign mission's Quit (the pause menu's or the end screen's) goes to the main
    menu on CAMPAIGN (#312; a match's results screen's Quit goes there too, and so does the pause
    menu's QUIT in a match by way of that screen, #217, [play/pause-menu.md](play/pause-menu.md)).
    **Backspace does nothing in a map** (a campaign mission, a deathmatch or a squad deathmatch)
    since 2026-12-16, the product owner's call: it leaves only a test session, pressed twice
    ([play/test-map.md](play/test-map.md)). The submenu opens on
    DEATHMATCH every time it's entered from the main menu (the product owner's choice; CAMPAIGN
    TYPE too opens on its first button). Coming back from the mode's panel it's on that mode.
  * The mouse works here as on the main menu and the campaign path's screens: each button has an
    invisible target on its data box; pointing at it selects it (the move sound) and a click
    selects it and goes on. The pad's d-pad, A and B and START (which selects) are the others'.
* **The mode's panel** (#785, `play_multiplayer_menu.rs` `build_panel`, the product owner's D1):
  the submenu's DEATHMATCH opens the game's **DEATHMATCH TYPE** (game-options `h_1854a812`) and SQUAD
  DEATHMATCH its **SQUAD DEATHMATCH TYPE** (`h_ec00d7fa`), the panels the game's own main menu
  entries open, drawn from their records as CAMPAIGN TYPE is (the same helpers,
  `play_campaign_menus.rs`): the panel (`h_ff6b96da`), the typed title (the game's DEATHMATCH TYPE,
  `h_f8be0208`, and SQUAD DEATHMATCH TYPE, `h_0e4d51e2`; 484 × 38 at (90, 50)), the two bands
  (232 × 24 at (70, 118) and (70, 246), style `h_e8b4c2d6`: the word right-aligned over the style's
  100 100 160 fill at alpha 160, fading in), the three buttons (200 × 20, style `h_ea5acf71`): the
  mode's word (DEATHMATCH `h_f4475e09`, SQUAD DEATHMATCH `h_0e51acdd`) at (80, 152) under the first
  band, **HOST SESSION** at (80, 280) and **JOIN SESSION** at (80, 308) under the second, the
  selected one in `color-selected` with its echo; each button's description in the box at (314,
  118), 216 × 254, and A Select / B Back. The animations and sounds are CAMPAIGN TYPE's. Up / Down
  step from the first button over the band gap to HOST SESSION, and round at the ends; the
  panel opens on its first button (0x100d10: the game's menus open on their first selectable item);
  the mouse points and clicks its buttons as on the submenu.
  * **Reloaded's words** (the product owner's D2): the bands say **LOCAL PLAY** and **NETWORK
    PLAY** for the game's SINGLE XBOX CONSOLE (`h_ee9aa66d`) and SYSTEM LINK (`h_f30ddf1d`), and the
    host and join descriptions "over a network" for "over System Link" (`h_e217041e`, `h_f14107c8`,
    `h_ea6ce8a4`, `h_f93aeb72`: "Setup a multiplayer Deathmatch game of 2 to 8 players over a
    network."). The rest is the game's words: the local descriptions ("A split-screen match with 2
    to 4 players.  Form teams or go it alone by selecting No Allegiance.", `h_ef4e57f8`; SQUAD
    DEATHMATCH's `h_0c47358c` with its own line breaks) and the buttons. The layout is the records'.
  * The first button is the local match, the game's sequence (`h_1609e51b`: SELECT MISSION,
    DEATHMATCH RULES, JOIN, Reloaded's BOTS page opened from DEATHMATCH RULES' BOTS row, #809, #874;
    `h_eb78e16e`: SELECT MISSION, SQUAD DEATHMATCH RULES, SELECT SQUAD,
    JOIN): A goes on to SELECT MISSION with the select and open sounds (the error sound if the level
    list has none of the mode's maps). B goes back to the submenu on the mode, with no sound of its
    own.
  * **HOST SESSION** runs the host's path (#788, below: [HOST SESSION](#host-session)), with the
    select sound. **JOIN SESSION** opens the session list (#789, below: [JOIN
    SESSION](#join-session)), with the select sound. (#785 opened the game's message box for both,
    "Hosting a network session isn't available yet." and "Joining a network session isn't
    available yet.", A alone.)
* **The match's screens** (#420, #785, #786, #809, `play_multiplayer_menu.rs` `Setup`, `BotPage`,
  `Teams`, `play_match.rs`): in the order of the game's local sequences, the map's SELECT MISSION
  first, then the mode's **rules page**, then **SELECT SQUAD** (squad deathmatch), then the **join
  page**; a local deathmatch's rules page also opens Reloaded's own **BOTS page** from its BOTS row
  (#809, #874). Each but the BOTS page (Reloaded's layout of the records' pieces: the game has no
  bots) is drawn from the game's own record, as the mode's panel is: the rules pages since
  #785, SELECT SQUAD and the join page since #786 (#420 had drawn them itself in a small font with
  a keyboard line, "Left / Right change  Enter NEXT  Backspace BACK"; the product owner asked on
  #786 that the pages from the mode's panel to the match look and read alike). So each has the
  OPTIONS panel (`h_e462c760`), the typed title, the record's rows and spinners in their styles'
  fonts and colours (the selected row's between the spinner's arrows) and A Select / B Back. Left /
  Right change a spinner's value, Up / Down move between rows, A goes on and B back, and the
  choices are kept across screens.
  * **A typed title in a still** (`BF_MENU_SHOT`): the titles type a letter every 0.125 s from the
    screen's opening (style `h_189b1ae9`'s `h_f78a2264`), and the hook steps 1/60 s a frame from the
    menu's start (the screen opens at its frame 2), so the default `BF_MENU_SHOT_FRAME=40` (0.65 s)
    catches "DEAT", "SQUA" or "SELE": the reveal, not a clip. A title of n letters is whole from about
    frame 2 + 7.5 n (SELECT SQUAD 92, DEATHMATCH RULES 122, JOIN SQUAD DEATHMATCH 160); the shots
    below are taken at 240, where every title is whole and none is cut by its 484-unit box (checked
    on DEATHMATCH RULES, SQUAD DEATHMATCH RULES, SELECT SQUAD, JOIN DEATHMATCH and JOIN SQUAD
    DEATHMATCH, #786).
  * **The rules page** (`Setup`, #785): the game's **DEATHMATCH RULES** (game-options
    `h_f7b53d0d`) or **SQUAD DEATHMATCH RULES** (`h_ff959b89`), drawn from its record: the panel
    (`h_e462c760`, OPTIONS' wide one), the typed title (the game's DEATHMATCH RULES, `h_04347380`,
    and SQUAD DEATHMATCH RULES, `h_081d8bb5`; #420's page said the mode's word), the rule line at
    (70, 118), 462 × 24 (style `h_1abb17bc`, centred, in its normal colour 30 110 150: a static
    text is enabled unless its controller disables it, FUN_000ee640, and the pages' item init
    0xf49c0 doesn't; "Match ends when kill limit or time limit is reached.", `h_edd570fa`, "score
    limit" in squad deathmatch, `h_e46ff524`), then **SCORE LIMIT:** (`h_115f07ed`; `h_e0317c75` in
    squad deathmatch) at (70, 160) and **TIME LIMIT:** (`h_12587991`) at (70, 200), 210 × 30,
    right-aligned in the heading font at 24 points (style `h_14256054`: 30 110 150, the selected one
    215 236 251 with its echo, no pulse), each with its value spinner at (320, y), 210 × 30 (style
    `h_0fec4300`): the value centred with a black shadow in 26 108 133, the selected row's in 167
    217 255 between the spinner's arrows (its `texture-1`, `h_158f87c1`, 32 × 32 at the box's edges,
    the right one mirrored: a button's buddies take its selected bit, 0x1094e0), and the selected
    row's description at (74, 288), 456 × 84 (DEATHMATCH: "First player or team to reach the limit
    of kills wins!", `h_13eb63fb`, and "Set the maximum time limit.  The player or team with the
    most kills wins.", `h_117b1846`; SQUAD DEATHMATCH: "Kill all members of the enemy squad to
    score a point!", `h_f0201e83`, and "Set the maximum time limit.  The squad with the highest
    score wins.", `h_1bec7b7d`), and A Select / B Back. The labels and values slide and fade in, the
    descriptions fade in, the title types; the first label's slide sound as it opens.
    * **The values are the game's**: SCORE LIMIT is NO LIMIT (`h_0e5c5893`), then 5 to 50 in fives,
      to 15 in squad deathmatch (FUN_000efe40, the spinner's fill as the page opens); TIME LIMIT
      5:00 to 60:00 in fives, with no NO LIMIT (FUN_000eff50; #420's had NO LIMIT and stopped at
      30:00). The game stores them in the session's match rules (session+0x5a8: the score at +0, the
      minutes at +4, written by the spinners' change handlers FUN_000efcd0 / FUN_000efd40) but
      **resets them each time a rules page opens**: each fill empties its spinner and adds its
      entries, and the first one added (NO LIMIT; 5:00) is selected as it lands (FUN_0010c660) and
      goes through the change handler into the record (FUN_000efcd0 at 0xefd28, FUN_000efd40 at
      0xefd98) before the fill reads the record back to select by value. So the game's page always
      opens on NO LIMIT and 5:00 (by the code, not filmed); Reloaded keeps the player's values until
      it quits, by its own rule (below). Left / Right step the selected row's
      value and **hold at the ends** (the item init 0xf49c0 clears both rules spinners' wrap bit;
      #420's wrapped), with the change sound only when the value moved (0x10c410: an end is
      silent). A kept value is selected by value, as the game's fill would select it: a
      deathmatch's 50 shows NO LIMIT on the squad deathmatch page and plays as what's shown
      (Reloaded's choice), while the record keeps it for the deathmatch page.
    * **BOTS:** (the product owner's D4: Reloaded's own row, deathmatch only, as #420 first had;
      **BOT SQUADS:** until #852, when a value was a squad of four): under TIME LIMIT, its button at
      (70, 240) and its spinner at (320, 240), copies of TIME LIMIT's items (their styles and
      animations) a row lower, its description in theirs; **NONE**, 1 to 7 (`play_bots.rs`
      `BOTS_MOST`: the player manager's eight slots less the player's). Picking a map on SELECT
      MISSION sets it to **the map's own count**, the most players its record recommends less one
      (`play_bots.rs` `map_bots`, #852: mp1 3; mp2, mp6, mp7 and mp8 5; mp3 and mp4 7; Reloaded's own
      default, a guess: the BOTS page, #809, sets each bot, not how many) **until the player has changed
      it** (below); it starts at 1 before any map is picked
      (`BOTS_DEFAULT`, the product owner's call on #785: a deathmatch from the front end has someone to
      fight unless the row is set to NONE). Its description: "Add bots to the match.  Each one plays a
      character of its own and fights you and every other bot." It is handed to `Rules::bots`: that
      many bots, each one character in a slot of its own ([the deathmatch's characters](#dm-slots)
      below), so one player with bots may start (the game needs two players). Squad deathmatch has no
      such row: its other team is the AI squad.
    * **A goes on to the join page**, from every row and with bots too (#874, the product owner's
      call; before it, with BOTS at 1 or more A went on to the BOTS page from every row), **but on the
      BOTS row with BOTS at 1 or more it opens the BOTS page** (below; `opens_bots`). While the keys are
      on that row the A legend reads **"A Set Up Bots"** (Reloaded's word, in place of the record's
      Select) and, under the row's description, the help line **"Left / Right: how many. A: choose each
      bot's character, team and difficulty."** (Reloaded's words, the ticket's; `h_15405823` as the
      descriptions, at (74, 334), 456 x 40 (it wraps to two lines), 6 units below the description's two
      lines from (74, 288), so its second line ends clear of the panel's bottom edge, fading in with
      it); at NONE the legend says Select and there's no line, as on every other row. A **click on the
      BOTS label** (its button's box, (70, 240) 210 x 30) picks the row and, with bots, is that A
      (`click_bots_row`); the other rows have no mouse targets.
    * **Kept until Reloaded quits** (#883: Reloaded's own rule, the product owner's decisions of
      2026-12-20 and 2026-12-22; the game resets the limits as each rules page opens, above): SCORE
      LIMIT, TIME LIMIT and BOTS keep what the player set through every match (a limit's end, the
      results screen's A, X, Y and B, the pause menu's RESTART and QUIT) and every way back to the
      front end (a credits or Game Demos video, the map editor, the campaign): `open_menu` carries the
      rules page's choices (`Setup`) into each new `Menu`, as it carries the BOTS page's rows, and
      nothing writes them to disk, so a new run starts at the defaults (NO LIMIT, 5:00, one bot). One
      record serves both modes, as the game's is one (session+0x5a8). **A changed BOTS count stays the
      player's** (Reloaded's own rule, the product owner's: "if you change it then it is your
      number"): a Left or Right that moves it (one held at an end doesn't) and from then on a map pick
      keeps it, NONE included, instead of the map's own count. **It stays the player's number, up to
      7, on every arena** (their call of 2026-12-23), also on a small one like Arena (mp1), whose
      record recommends 4 players at most: the map's recommendation doesn't hold it
      (`Setup::map_picked`; 7 is what every arena has room for, its eight slots' start points). An
      unchanged count goes on following the map's. Before #883 every return from a map reset all
      three (only a results screen's and a restart's kept them, #217).
    * The page opens on SCORE LIMIT from SELECT MISSION (0x100d10: the first selectable item) and
      keeps its row coming back from SELECT SQUAD, the BOTS page or the join page. A selected label's echo runs
      from when its row was selected: a value's change doesn't start it again. Its spinners and
      legends have no mouse targets (the keys and the pad), nor do SCORE LIMIT and TIME LIMIT.
    * Not done: the game's selected spinner pulses (its style leaves the selection pulse on,
      FUN_000fbdd0, and its arrows' colour block, 0x10c600), and its arrows slide and fade in with
      it; here the selected value and its arrows stand still at their colours, the arrows at full
      from the first frame.
  * **The BOTS page** (`BotPage`, `build_bots`, `bots_input`, `bots_point`, #809), Reloaded's own: the
    game has no bots, and no record has rows of three spinners, so the page is Reloaded's layout of the
    game's pieces. It's opened on purpose (#874): A on the BOTS row of a local deathmatch's DEATHMATCH
    RULES while BOTS is 1 or more, or a click on the row's label (above; `opens_bots`; a host's page has
    no BOTS row), with the select and open sounds, on BOT 1's character each time. Its A goes on to the
    join page (the first quadrant the pressing device's, as the rules page's A opens it) with the select
    and open sounds, its B back to the rules page on its row with no sound of its own; the join page's B
    (no quadrant awake) goes back to the rules page, not here. A match set up without visiting the page
    plays every bot as a row starts, below.
    * **Its pieces**: DEATHMATCH RULES' panel (`h_e462c760` at (66, 50), 518 × 366) and legends (A
      Select, B Back at (86, 410) and (242, 410)) from its record; the title **BOTS** (Reloaded's word:
      the string table has none) in the record's title's place and style (`h_189b1ae9`, (90, 50), 484
      × 38), drawn whole, not typed; the column heads **Character**, **Team** and **Difficulty** (the
      string table's `h_fd27288e`, `h_103bc1dc`, `h_ed4278d9`) at y 106 in the rule line's style
      (`h_1abb17bc`: the body font at 14 points, centred, its normal 30 110 150, a black edge); a row
      for each bot BOTS shows, at y 132 + 24k, 20 high: its label **BOT 1** to **BOT 7** (Reloaded's
      words; the string table's "PLAYER %d" is for players) right-aligned in (72, y), 46 × 20, in
      SELECT SQUAD's row-label style (`h_f0430e46`: 14 points, 30 110 150, the selected bot's 167 217
      255, no echo), and its three values in spinners of the join page's quadrant style
      (`h_e6eafcd9`: SELECT SQUAD's `h_f6c52bd1` at 12 points, the style the game shows a seat's team
      and character in, Select Team's `h_17e9b6bd` and Select Character's `h_f39f1075`): the character
      at (120, y), 158 × 20, the team at (278, y), 138 × 20, the difficulty at (416, y), 120 × 20, each
      value centred in 30 110 150 with a black shadow, the selected one 167 217 255 between the arrows
      `h_158f87c1` at its box's edges. A box is its column's longest word at 12 points (Edward Kingman
      110, No Allegiance 90, STANDARD 72) and 24 for each arrow (the texture's ink is 3 to 23 in from
      the edge), so a selected value never runs under an arrow; at 14 points the three wouldn't fit
      inside the panel (its picture's inside runs from x 68 to 536.7 beside the rows, where its right
      band starts; the record's items from 70 to 532). Under the
      rows, Reloaded's line of help **"Q / E (LB / RB): switch columns"** (the lead's suggestion on
      #809, kept by the product owner) at (74, 308), 456 × 64 (PROFILE OPTIONS' description box) in the
      descriptions' style (`h_15405823`: 12 points, 153 209 251). Nothing slides, fades or echoes;
      the page has no description of its own.
    * **The mouse** (#874, Reloaded's own, as OPTIONS' rows and the join page do; none under
      `BF_BACKGROUND`, so a run's is `BF_MENU_PRESS`'s `point=` and `click=`): each value's box is a
      target, split at the room of its left arrow (24 units, `ARROW_ROOM`). Pointing at a value (in a
      frame the cursor moved, so a still cursor doesn't fight the keys) picks its bot and column, with
      the move sound; a click picks it and steps it, **back** from the left arrow's room, **on** from the
      rest of the box (the value itself and the right arrow), with the change sound; a click on the A
      legend is A and on the B legend B. The labels and heads aren't targets.
    * **The values**: the character **RANDOM** (Reloaded's word: one drawn as the match starts from
      the characters no one else plays, never the player's own), then the join page's list in its
      order (game-options' twenty, Tex first, then Reloaded's fourteen; `play_bots.rs`
      `bot_characters`, no padlock), the player's own among them (a bot may play it when picked: the
      product owner's decision of 2026-12-20); the team **Blue**, **Red**, **Green**, **Yellow** or
      **No Allegiance** (the join page's Select Team words, `h_17e9b6bd`'s entries); the difficulty
      **STANDARD**, **HARD** or **BRUTAL** (SELECT DIFFICULTY's words, `h_f7567dbb`, `h_eafe233e`,
      `h_efa9ae88`), the levels game-options' `<difficulty-settings>` gives as easy -4, normal 0 and
      hard 4 (each bot's accuracy at its level: [brain/bots.md](brain/bots.md)). A row starts RANDOM,
      No Allegiance, **STANDARD** (the product owner's choice on #874; HARD before), so bots nobody set
      up aim worse than the match's own n 0.
    * **The keys**: Up / Down the bot (round at the ends, with the move sound), Q / E (the pad's
      LB / RB) the column, round at the ends, with the move sound (as OPTIONS' Q / E step its tabs),
      Left / Right the value, **round the list**, with the change sound (Reloaded's own wrap, as
      SELECT SQUAD's and the join page's spinners go round; the rules page's hold at their ends).
    * **Kept**: the seven rows are kept until changed or Reloaded quits, through each match and the
      way back to the front end (the product owner's decision of 2026-12-20: `open_menu` carries them
      into each new `Menu`, as it does the rules page's choices, #883); a map pick's BOTS count shows
      more or fewer of them, the others kept as they were. `Menu::rules` hands the rows BOTS shows to
      the match (`Rules::bot_list`), a row never given a difficulty playing the STANDARD it shows, n -4
      (#874), even with `BF_DIFFICULTY` set (only `BF_MATCH` and `BF_BOTS` bots play the match's n);
      `play_bots.rs` puts each bot up with its character, team and level ([the deathmatch's
      characters](#dm-slots)).
    * **START** counts the bots: one player whose bots all wear the player's colour gets "All players
      may not be on the same team!" (`h_f0aa3e49`, the error sound, the status line, `join: p1
      Refused(h_f0aa3e49) on quadrant 1` under `BF_JOIN_LOG`), as two players on one team do
      (`start_check`; the join page below).
    * `BF_MENU_SCREEN=bots` shows the page with `BF_MENU_PICK` bots (1 to 7, 7 by default), its rows
      as they start.
  * **SELECT SQUAD** (`Teams`, `build_teams`), the game's page, shown in squad deathmatch only,
    drawn from its record since #786 (game-options `h_e13a3df2`, the third page of the sequence
    `h_eb78e16e`): the panel (`h_e462c760`), the typed title SELECT SQUAD (`h_e8fd0364`), **Team 1**
    and **Team 2** (`h_f79a74f8`, `h_ec932542`: buttons at (70, 190) and (70, 270), 92 × 20, style
    `h_f0430e46`: the body font at 14 points, right-aligned, 30 110 150 and the selected one 167 217
    255 with its echo, sliding and fading in), each with its squad's spinner beside it (`h_141bc930`
    and `h_0f12988a` at (170, 190) and (170, 270), 222 × 20, style `h_f6c52bd1`: the body font at 14
    points, the name centred, the selected row's between the arrows `h_158f87c1`), **VS**
    (`h_109ca2fd`, at (160, 226), 322 × 30, style `h_fbb04fb2`: the heading font at 24 points,
    centred, in its normal colour 30 110 150: a static text its controller leaves enabled,
    FUN_000ee640), each team's squad's picture (`h_e6e5e3ad` at (398, 102) and `h_fdecb217` at
    (398, 244), 128 × 128 at their own size) and A Select / B Back. The game's rows are the body font
    at 14 points, smaller than the rules pages' 24-point labels: that is the record's (no take shows
    the game's page). Each team is assigned one of eighteen squads: game-options' `<squad>` list, the
    game's five squad deathmatch squads (Brute Force, Feral Hunting Pack, Shrike Raiders, Seer Coven,
    Ferguson Platoon; the game's spinners list these, FUN_000f1e60), then Reloaded's thirteen (#795,
    `character_class::RELOADED_SQUADS`: the class squads Terrorist Cell, Kingman Posse, Mutant Horde,
    V-Squad, then the presets McTavish Clan, The Red Hand, Ferguson Militias, Ghent's Crew, Feral
    Outcast Pack, Feral Colonist Pack, Hunter Lodge, Shrike Assault Team, Seer Zealots; play_menu.rs `gather`; a squad the string table has no name for
    is `squad h_<id>`). The longest name, Feral Colonist Pack, fits between the spinner's arrows, and
    "Feral Colonist Pack (1)" between the join page's Team spinner's. Team 1 opens on Brute
    Force and Team 2 on Feral Hunting Pack, Reloaded's own start (#420; a team whose squad is locked
    opens on Brute Force: the padlocks, below). The game's first visit is Brute Force vs Brute Force
    whatever is unlocked: its front-end controller, the static object at 0x401060, starts with no
    squad for either team (the initialiser 0x30b540 zeroes its +4 and +8, the squads FUN_000f1e60 is
    given), so both spinners stay on the list's first until a squad is changed (FUN_000f4320 keeps
    it). Up / Down move between the rows (round at the
    ends), Left / Right walk the selected row round the list (the spinners keep their wrap: only the
    rules pages' are cleared, 0xf49c0) with the change sound, A goes on to the join page with the
    select and open sounds, B back to the rules page. A team's picture is its squad's `<squad image>`
    (FUN_000f0270, which the spinners' change FUN_000f4320 calls), the Kingman Posse's the cut squad's
    group picture (h_19f9d1f0 of the front end's `splash_screen` library, fitted into the box), and
    the other twelve of Reloaded's their own (#795: the data has no picture for them; before, the
    Terrorist Cell, the Mutant Horde and the V-Squad had none): its four members' select pictures stood
    in a row on a 128 x 128 square, as the game's group pictures stand theirs (`group_picture`,
    [character-types.md](character-types.md) "Reloaded's own squads").
    **The padlocks** (#740; `h_0f75ee82`, `h_e87d25e0`, texture `h_eb0422cc`, 64 × 64 at (430, 134)
    and (430, 276), over the pictures): a squad with a member whose character is still locked
    (FUN_000f2d50, each of its four through the session's vtable +0x154: play_unlocks.rs
    `Unlocks::locked`; `usable`) has its picture disabled, in the items' default disabled colour, 100
    100 100 at 200 (take14 of todo/27-saving-progress/: darkened, its colours faintly there, not grey),
    under its team's padlock (FUN_000f0270; both teams' at once; take14's at x 880-968, y 270-393 and
    555-678 of the 1280 × 960 frame, the texture's drawn part). By the unlocks' defaults Brute Force is
    the only one of the game's five open (its four start unlocked): the Feral Hunting Pack needs the
    Feral Colonist, Feral Shaman, Feral Outcast and Outcast Shaman, the Shrike Raiders the Hunter Lord,
    Shrike Heavy, Shrike Soldier and Shrike Hound, the Seer Coven the Fire Hound, Seer Priest, Seer
    Follower and Shadoon, the Ferguson Platoon the Confed Marine, McTavish, Militia and Gunthar Ghent
    (take17: one, then three of the four unlocked, still refused). Reloaded's squads follow the same
    rule over the game characters they seat (the product owner's decision of 2026-12-19;
    `own_seat_characters`): a preset's McTavish, Militia, Gunthar Ghent, Feral Outcast, Outcast Shaman,
    Feral Colonist, Hunter Lord, Shrike Hound, Shrike Heavy, Shrike Soldier, Seer Priest and Seer
    Follower (each by its select picture, the game-options character with that picture: no names, so
    any language's file gives the same) and the V-Squad's Confed Marine (the game's, #843: own_types.rs
    `GAME_DM_TWINS`); Reloaded's own characters count as unlocked until
    they have canisters of their own (#848). So by the defaults the Terrorist Cell, the Kingman Posse,
    the Mutant Horde and The Red Hand are open and the other nine locked. With the character cheat on
    (SELECT PROFILE's GARNER: the join page's "The locks", below) every squad is open, FUN_000f2d50's
    first test (todo/27-saving-progress/ take24: the Ferguson Platoon in colour with no padlock, and A
    straight on to JOIN SQUAD DEATHMATCH with team 2 on the Seer Coven). **As the page opens**
    (FUN_000f1e60, each spinner's fill: its first add selects the list's first squad, and the team's
    kept squad is selected after only if there is one and it is open), a team whose squad is locked
    opens on Brute Force: Reloaded's start, Brute Force vs the Feral Hunting Pack, opens as Brute Force
    vs Brute Force by the defaults, as take14 does, and stays as it is with the Feral Hunting Pack open
    (`Teams::open_squads`, at the rules page's A; the BF_MENU_SCREEN and BF_MENU_GO jumps keep the
    squads they set). **A** with either team's squad locked (FUN_000f4380)
    queues **"Unlock all members to use squad."** (`h_1a12957e`) for 4 s on the status line and plays
    the error sound once (take14: the line 0.11-0.13 s after the press, 4.0 s, where the character page's
    is; for team 2's squad too, at 46.51 s); the page stays. The game sets a team's picture and padlock
    as its squad changes (FUN_000f4320 calls FUN_000f0270), so an unlock while the page is up shows at
    the next change (take17, take21), while A checks at the press; Reloaded's unlocks can't change on
    the front end, and it draws them whenever it lays the page out, which comes to the same. The rows
    have no mouse targets (nor do the rules pages', but DEATHMATCH RULES' BOTS label).
  * **JOIN DEATHMATCH** and **JOIN SQUAD DEATHMATCH** (`Members`, `build_join`, `join_input`; #786,
    #787), the game's join page, a quadrant for each device: JOIN CAMPAIGN's record (`h_0130d4e8`: the
    panel `h_e462c760`, A Select and B Back) with its title by the session's mode (0xf2450: JOIN
    DEATHMATCH `h_189babe2`, JOIN SQUAD DEATHMATCH `h_ee68f808`, else JOIN CAMPAIGN) and its four
    quadrants (232 × 129, as JOIN CAMPAIGN's), top left, top right, bottom left, bottom right
    (`Teams::seats`, `Seat`). Each runs the matches' sequence `h_1bafae47` (game-options line 5951):
    "Press START to Join" (`h_1ca7cb7b`), **Select Profile** (`h_eff8bf10`), **Select Team**
    (`h_fa2e32b7`), **Select Character** (`h_ebad668d`) and the ready line (`h_e3cb03c9`).
    * **Devices** (#787, `play_menu_devices.rs`): every press carries its device, the keyboard and the
      mouse one, each pad another (`Device`). The pages before JOIN take any device's as one; on JOIN
      each device's press goes to its own quadrant (`device_press`). The game keeps a player slot for
      each controller joined (0xa8 bytes at S.vt+0x130) and gives quadrant n to pad n (FUN_000efa30);
      Reloaded keeps the slot in the quadrant the device woke, so a keyboard or a second pad fills the
      quadrants in order.
    * **Waking**: the device that came through the menus is joined as the page opens (FUN_000f44c0),
      so the first quadrant opens on **Select Profile** with the player's choices (`Teams::lead`). The
      others say "Press START to Join" over a pad; a free quadrant is lit (its styles' own colours)
      for each device there without a quadrant, the first free ones, else dim, in its styles' disabled
      colours (FUN_000f37d0 enables a free quadrant's items only for a pad that is there, every frame
      from the controller's 0xf6560 as Reloaded's `join_refresh` does: the lit look is that code's
      reading, no take shows it). A, START or the keyboard's Enter from a device without a
      quadrant wakes the first free one (FUN_000f3be0, the game's buttons taking A or START, 0x1096f0),
      with the select sound, on Select Profile as the game's fresh slot (0x7cd20): DEFAULT, no
      character, and the team 0x7cc60 gives (a deathmatch's first of Blue, Red, Green and Yellow nobody
      has, else Blue; a squad deathmatch's team 2 when team 1 has more players, else team 1). A pad
      unplugged puts its quadrant to sleep (Reloaded's own; the game's quadrant is its pad's).
    * **Select Profile**: the spinner (`h_017c025b`, style `h_e6eafcd9`) lists DEFAULT, INVERTED and
      the made profiles, no New Profile (FUN_00101a30 called at 0xf4ab1), the first quadrant's on the
      profile in force and the others' on DEFAULT. Each quadrant keeps the profile its A took
      (`Seat::profile`; the game's FUN_000f2870 makes it the player slot's); a made profile another
      quadrant awake holds is refused with **"Custom profile already selected."** (`h_e5aaad1d`,
      FUN_000f27f0; DEFAULT and INVERTED are anyone's). Nothing is put in force on the page: one player
      starting puts theirs in force (`ProfileParams::choose`, as SELECT PROFILE's A), so a second
      quadrant's choice never changes the first player's options.
    * **Select Team**: deathmatch's five teams, **Blue, Red, Green, Yellow, No Allegiance** (the
      spinner `h_17e9b6bd`'s text entries; game-options' `<team-color>` records, `GameTeamColor`),
      each with its flag (`h_13f4d0d5`, 128 × 128 at (52, -10) under the character: FUN_000f00a0);
      squad deathmatch's two teams, each named by its squad from SELECT SQUAD, with " (1)" and " (2)"
      after them when both teams have the same squad (FUN_000f4890), the flag the squad's picture. The
      team joined is the one whose start points the player's squad takes (#798, "Where the squads start"
      below).
      A squad deathmatch team with four other players past Select Team is full, **"Can't join a full
      team."** (`h_0eee8a51`, FUN_000f2960 through 0x7cc00), which four quadrants never reach (the
      game's network sessions of eight do). The deathmatch team is kept (`Teams::color`) but a
      one-player match doesn't play by it yet.
    * **Select Character**: deathmatch's **20** game-options characters in game-options' order
      (FUN_000f1fb0 lists every `<character>`): **Tex, Flint, Brutus, Hawk, Confed Marine, Militia,
      Gunthar Ghent, McTavish, Feral Colonist, Feral Shaman, Feral Outcast, Outcast Shaman, Seer
      Follower, Seer Priest, Shadoon, Fire Hound, Shrike Hound, Shrike Soldier, Shrike Heavy, Hunter
      Lord**, then Reloaded's own fourteen deathmatch characters (own_types.rs `DEATHMATCH`, #832):
      the classes (`character_class::CLASSES`) but the V-Squad's Confed Marine, whose deathmatch
      character is the game's Confed Marine of the twenty (#843, the product owner's decision of
      2026-12-19: the list had two Confed Marines; own_types.rs `GAME_DM_TWINS`), **Edward Kingman,
      Subversive, Red Hand, Terrorist, Supermutant, Molotov Mutant, Ugly Mutant, Filthy Mutant, Sgt.
      Gonzales, Corporal Stout, Private Cogburn**, then **Feral Meancast, Lesser Priest, Seer
      Slave**, 34 in all (without the game-options data, Reloaded's four and then its own), each with its
      portrait (`h_1b561f3f`; Reloaded's own their select pictures of splash_screen, the three after
      the classes the cut roster's `feral_meancast.tga`, `lesserpriest.tga` and `slave.tga`, the Red
      Hand's Reloaded's own) over the team's flag. **The locks** (#740; S.vt+0x158 in deathmatch
      asks S.vt+0x154, 0x7faf0: the character's flag `unlocked/characters/<type>` as a bool,
      play_unlocks.rs `Unlocks::locked`; `lock_characters`): a game character still locked has its
      portrait disabled, 100 100 100 at 200 (take16's Confed Marine, open and locked: luminance p90 207
      against 81, about 0.4, its colours faintly there), under the padlock (`h_139b76d9`, texture
      `h_eb0422cc`, 64 × 64 at (117, 32) of the quadrant: take13 at 42.8 s, x 390-478, y 295-418 of the
      1280 × 960 frame, the texture's drawn part), the last of the quadrant's pictures, so the texts
      come over it (take13 at 42.8 s and 45.0 s: "Select Character" whole over the padlock; the take's
      notes say the words are under it, which the frames, zoomed, don't bear out); the name and the
      arrows keep their colours. By the
      unlocks' defaults the sixteen past Tex, Flint, Brutus and Hawk are locked until their canisters
      are found (#739, [pickups/dna-canisters.md](pickups/dna-canisters.md)); Reloaded's own fourteen are
      open until they have canisters of their own (#848). **A** on a locked one (FUN_000f2e40) queues
      **"This character is locked."** (`h_f04087f4`, its reason 2) for 4 s and plays the error sound
      (take13, take15: the line 0.11-0.16 s after the press, 4.0 s, bottom left at the status line's
      place in its pale blue); the page and the pick stay. A second A while the line is up shows a new
      one at once: the line shown is cut to 1 s once another waits (FUN_000fdfa0), so it goes at the
      next step and the new one comes up a step later for its own 4 s (take15: off at 17.50 s, on again
      at 17.53). The game redraws the locks every frame (FUN_000f2560), so an unlock shows at once
      (take16); Reloaded lays the page out again when its unlocks change, which nothing does on the
      front end yet. **The character cheat** (#740, play_unlocks.rs `CharacterCheat`; S+0x5bc bit 5,
      which 0x7faf0 tests first): A on a made profile named GARNER on SELECT PROFILE (the campaign
      path's, and HOST SESSION's, the same page and the same A: FUN_000f55b0 runs FUN_000f5510 at
      0xf55f3) sets it and puts "Character cheat enabled!" (`h_e0f733fd`) on the status line for 4 s,
      bottom left where the refusals' lines are, not in a box, while the page goes on to SELECT CAMPAIGN
      as on any profile (todo/27-saving-progress/ take22, take23: the line 0.08-0.14 s after the press,
      4.00 s; Reloaded's a frame after it, as the page changes). With it every game character here is
      open, in colour with no padlock, and A takes it (take23: Tex to the Hunter Lord, A on him ready);
      A on any other profile, DEFAULT or INVERTED or another made one, or on New Profile (Y too), clears
      it and the padlocks come back (take25). It lasts through the menus, B to the main menu and the
      versus pages (take23, take24), and only in memory: no save or setting holds it, so the next start
      has it off, as the game's reset does (take25). A profile made as GARNER sets it when its PROFILE
      OPTIONS is left with A (Accept): Y on SELECT PROFILE is A on New Profile's row, which has no
      profile, and sets New Profile's flag [0x469a04]; Accept leaves the flag, so SELECT PROFILE's
      return handler (0xf6700) checks the new profile at 0xf6732, the line after "Saving..." (the code's
      reading, not filmed), while B (0x1060d0) clears it and the return skips the check: take18 and
      take19 typed GARNER, left with B and saw nothing. The game's OPTIONS path list has no check, and
      Reloaded's OPTIONS has no SELECT PROFILE. `BF_TEST_UNLOCK=all` opens every character for a run
      without it, as the cheat's bit does when set by hand (take20, take21). Squad
      deathmatch's list is the joined team's squad's four in the squad's order (Brute Force: Tex, Brutus,
      Hawk, Flint), with their game-options portraits, and a Reloaded squad's four (its leader first)
      with their select pictures (#795: `SquadRow::portraits`, by `Teams::portrait` for the joined
      team's squad; none before). In squad
      deathmatch a member a teammate on the ready line has is refused, **"This character has been
      taken."** (`h_ed02be53`, S.vt+0x158 = FUN_0007fdb0 through FUN_0007fa90), its portrait drawn
      disabled while the spinner is on it (FUN_000f0480, each frame through FUN_000f2560: the picture is
      enabled only for a character +0x158 accepts, and the padlock shows only for a lock, its reason 2;
      the portrait has no style, so it takes the items' default disabled colour, 100 100 100 at 200,
      FUN_000ee640), and the page opens on the quadrant's own member if it is free, else on the first
      free one (FUN_000f2130; deathmatch's the same with the locks: the first open one). Squad
      deathmatch's characters have no lock (its S.vt+0x158 asks only for a teammate's: FUN_0007fdb0).
    * **The ready line**: "Controller %d is ready! Press START to begin!" (`h_138445b2`) or
      "Controller %d ready! Press START to begin!" (`h_f6d05a7b`), the quadrant's number in it, over the
      portrait and the flag. FUN_000f2700 works it out every frame (a menu's update, 0x1006f0, calls its
      controller's +0x34 each frame; the front-end controller's 0xf6560 calls FUN_000f2610 on the ready
      page, and that FUN_000f2700, with no guard): "ready!" while every quadrant awake is ready and the
      match isn't a versus match of one controller, else "is ready!" (`ready_now`). So two players ready
      both say "Controller 1 ready!" and "Controller 2 ready!", and a third device waking turns them
      back to "is ready!". A network client's "Waiting on Host." (`h_e74aac22`) is #612's.
    * **START**: A or START on a ready line runs the game's checks (FUN_000f2c60, `start_check`), in
      its order: **"Still waiting on players."** (`h_e41e3614`) while a quadrant awake isn't on its
      ready line (the joined slots, FUN_000f22f0, against the ready ones, FUN_000f22b0); in a
      deathmatch **"Need at least two players to start."** (`h_16f8a761`) and **"All players may not be
      on the same team!"** (`h_f0aa3e49`: FUN_000f23a0 counts the ready players' teams, each No
      Allegiance player a team of their own); in a squad deathmatch **"One of the squads is empty."**
      (`h_1f9546c0`). A refusal plays the error sound and queues its line on the status line for 4 s
      (FUN_000ff280: game-options' `<system-data>` `h_e572609b`, "4", line 202, through FUN_0019f960),
      every refusal its own line, the same line again too (0xff2c0 makes a new record with no check),
      each after those waiting, the line shown cut to 1 s once another waits (FUN_000fdfa0, #740:
      [mission.md](mission.md) "The status line"). **Reloaded's rule** (the product owner's D4): one player ready
      starts a deathmatch with bots and a squad deathmatch, against the other team's AI squad,
      as #786's did, with the quadrant's choices and its profile put in force; a deathmatch with BOTS
      NONE needs two, as the game's. Since #809 the one player's bots count in the team check, by
      the BOTS page's teams (`start_check`, FUN_000f23a0's count with the bots as players): one player
      whose bots all wear the player's colour gets "All players may not be on the same team!" (#852's
      bots were each No Allegiance, so one player with bots was never one team). Two players or more
      are checked as the game checks them, the bots aside. **Two to four ready** open Reloaded's box
      (`MembersBox`): the game's message box `h_0ec41ef2` alone over the background, "Attention",
      **"Play with 2 to 4 players on one PC isn't available yet."** (Reloaded's words, for review), A
      Accept alone, back to the page as it was with the select sound; the players (quadrant, device,
      profile, team, character: `Player`) are kept in the `Menu` (`Menu::roster`) for play on one PC
      (#597, #607) and printed (`join: <n> players ready, which Reloaded can't start yet (#597): ...`).
    * **Keys**: Left / Right step the quadrant's spinner, wrapping (silent with fewer than two
      entries, 0x10c479), with the change sound; A (or START) goes on a page with the select sound;
      B goes back a page (the front-end controller's B, 0xf5d60: the ready line to Select Character,
      then Select Team, Select Profile) and B on Select Profile puts the quadrant to sleep, "Press
      START to Join" again (the device unjoined, FUN_000f3830, FUN_001021a0). B from a device without
      a quadrant leaves the page for SELECT SQUAD (squad deathmatch) or the rules page (a deathmatch,
      with bots too since #874: the BOTS page isn't on the way any more) only when every quadrant is
      asleep, as the game's (FUN_000f3960); with one awake it does nothing. The mouse is the keyboard's device (`click_press`): a click on its own quadrant or the
      A legend is A, on a free quadrant while it has none wakes that one, on its own quadrant's spinner
      arrows Left / Right, on the B legend B; a click on another device's quadrant does nothing.
    * Not drawn or not done: play with two to four (#597); the game's
      checks each frame that pass a quadrant back a page (FUN_000f2560: Select Character's
      team full in a squad deathmatch; FUN_000f2610: a ready character +0x158 now refuses), which one
      PC's four quadrants never meet.
      Only #740's takes show the game's match join pages (todo/27-saving-progress/ take13, take15,
      take16, take20: JOIN DEATHMATCH's Select Character for one pad, its layout as Reloaded draws it
      but for the lit second quadrant, a second pad plugged in; the multiplayer shot list's
      M1 / M2 were never filmed), so the layout is JOIN CAMPAIGN's (#28 take01) and the flow and the
      lines the code's.
    * **How the locks were checked** (#740; `BF_MUTE=1 BF_BACKGROUND=1`, the recipes in the examples
      below, the frames looked at against todo/27-saving-progress/'s takes scaled to their 1280 × 960):
      * JOIN DEATHMATCH by the unlocks' defaults: the Confed Marine greyed under the padlock (menu
        frame 165 against take13 at 42.8 s; the padlock's drawn part x 396-477, y 295-411, take16's
        396-477, 295-410 by the same measure; the portrait over his head 0.41 of the open one's
        luminance, take16's 0.42), "Select Character" whole over the padlock (take13 at 45.0 s), A's
        "This character is locked." where take13's is, with the error sound, and the second A's line
        cut and shown again ([mission.md](mission.md) "The status line"); `join: p1 Refused(h_f04087f4)` twice in
        the log, then Tex taken. With `BF_TEST_UNLOCK=all` the Confed Marine in colour with no
        padlock (take16 at 12.0 s, unlocked by hand), A on him ready and a second A starting mp1.
      * SELECT SQUAD by the defaults: Brute Force vs Brute Force as it opens (take14 at 11.5 s), the
        Seer Coven greyed under team 1's padlock (take14 at 8.0 s), A refused with "Unlock all members
        to use squad." (take14 at 20.0 s), and refused again with team 2 on the Shrike Raiders and
        team 1 on Brute Force (take14 at 47.5 s); the padlocks' blue x 884-967, y 271-386 and x
        885-967, y 555-671 (take17's right and bottom edges 967 and 386 by the same measure; the notes'
        x 880-968, y 270-393 and 555-678 take the padlock's dark edge in); the Ferguson Platoon's
        picture 0.45 of the open one's luminance (take17 against take21: 0.43).
        Reloaded's squads: the Terrorist Cell and The Red Hand in colour, the V-Squad and the McTavish
        Clan locked; A on The Red Hand vs Brute Force opens the join page. With `BF_TEST_UNLOCK=all`
        no padlock, the Ferguson Platoon in colour (take21 at 16.0 s, the cheat bit set by hand).
      * The character cheat (the four GARNER recipes below, one scratch `BF_SAVES_DIR` for the first
        three, made empty by the first): Y on SELECT PROFILE, G, A, R, N, E, R typed on ENTER NAME's keys
        with the d-pad and A, DONE ("Saving...", the log's `profiles: made "GARNER"`), PROFILE OPTIONS' B
        back to SELECT PROFILE on GARNER, as take22 opens (DEFAULT, INVERTED, GARNER, New Profile, the
        stats panel's zeros); A on it: SELECT CAMPAIGN at once and "Character cheat enabled!" where take22
        has it, from the frame after the press for 61 frames (4 s at the capture's 15 a second; the log's
        `status line: "Character cheat enabled!" for 4.00 s`), with no "Saving..." behind it to cut it. B,
        B, B to the main menu and DEATHMATCH's Select Character: the Confed Marine in colour with no
        padlock and A on him ready (take23 at 48.3 s). The second run, the profile kept: A on GARNER, B
        back to the main menu, SQUAD DEATHMATCH's SELECT SQUAD, team 1 Right four times to the Ferguson
        Platoon in colour with no padlock (take24 at 28.4 s; the Feral Hunting Pack and the Shrike Raiders
        on the way in colour too, the Seer Coven's frames not looked at) and A straight on to the join
        page (take24 at 42.3 s). The third: A on GARNER, B, Up to DEFAULT, A (no line; the log's
        `chose "DEFAULT"`), back to Select Character: the Confed Marine greyed under the padlock and A
        refused with "This character is locked." (take25 at 72.5 and 76.0 s). The saves folder after holds
        GARNER's file and the last profile, nothing of the cheat. The fourth, a fresh folder, leaves the
        new GARNER's PROFILE OPTIONS with A instead (the code's path: no take shows it): SELECT CAMPAIGN
        with "Saving..." for 15 frames, a frame with no line, then "Character cheat enabled!" for 61, and
        the Confed Marine open with A on him ready. Where Reloaded differs: the join page's first quadrant
        opens on the profile in force, GARNER (#786's choice), where takes 23 and 24 read DEFAULT; and
        SELECT SQUAD keeps Reloaded's start, Brute Force vs the Feral Hunting Pack, which the cheat opens,
        where take24's page opens on Brute Force vs Brute Force (the game keeps no squad before the first
        change: `Teams::open_squads`).
      * With `BF_TEST_UNLOCK=all`, #420's deathmatch and squad deathmatch walks (the examples below,
        `BF_TEST_BACK=70 BF_CAPTURE_FRAMES=100`) against main 0417746c's build: 0 of 370 and 0 of 390
        pictures differ (`capture_diff.py frames`). Two runs compare only when their LOADING covers
        before the map are the same length: the cover stays until the level has loaded, which takes
        the machine's own time ([testtools/captures.md](testtools/captures.md), play_warmup.rs), and
        with other builds and xemu running, main's exe alone gave covers
        of 10, 55 and 61 frames for the deathmatch and 59 to 113 for the squad deathmatch, every
        frame after the cover shifted by the difference; the pairs compared had 61 and 82. A worktree
        build is incremental unless `CARGO_INCREMENTAL=0` (the main checkout's
        `.cargo/config.toml` has `incremental = false`), and its slower exe made longer covers.
      * `cargo test`: the locks' tests in play_multiplayer_menu.rs (`deathmatch_locks_the_game_characters`,
        `a_locked_character_is_refused`, `a_squad_with_a_locked_member_is_locked`,
        `reloaded_squads_need_their_game_characters`), play_unlocks.rs's `the_locks` and
        play_mission.rs's `the_status_line_cuts_a_line_while_others_wait`.
      * Not checked: the sounds heard (`BF_MUTE`; the log has the error sound once a refusal), real
        keys and pads, and an unlock while a page is up (nothing unlocks on the front end).
    The team and the member picked go to the match (a deathmatch's `Rules` name no squad): in a
    deathmatch the member is the character picked, its game-options `<character>` `archetype`
    (`mp_*`, the `dm` library's key) going to `Rules::character_type`
    (`play_multiplayer_menu.rs` `deathmatch_character`, `play_menu.rs` `Menu::rules`): the player
    plays that type (`play.rs` `load_match_squads` loads it from mp_common's `dm` library with its
    model, and `seat_deathmatch_type` seats the player as the type's own, `own_type = true`, at the
    HUD slot h_072ab4af's place: its hit points, weapons, skill block, camera, chatter, footsteps
    and portrait are the `dm` type's; `Rules::character` stays the slot `member % 4` for the
    campaign fallback, and `BF_CHARACTER` still wins and keeps the campaign type). The four squad
    slots are the spinner's values 0-3 in `CHARACTERS` order (0 Brutus `mp_brutus`, 1 Flint
    `mp_flint`, 2 Hawk `mp_hawk`, 3 Tex `mp_tex`, the default), the other sixteen their
    game-options index 4-19; so Tex, Flint, Brutus and Hawk in a deathmatch now play their `dm`
    types (Tex 70 hp, Berserker 6.5 / 1.2; Flint 55 hp, Advanced Targeting; Brutus 75 hp, Spirit of
    Vengar; Hawk 50 hp, Stealth) rather than the campaign types they had. The deathmatch `dm`
    skills that are built run through `own_type_skill` (the four slots' own, the Orbital Beam, the
    Air Strike, the Cloak, Tracking, the ferals' Spirit of Vengar and Spirit of Garner, and Wrath);
    the Seers' skill-set 10 and the Shrikes'/hounds' set 0 have no special skill yet. From value 20
    on the spinner is Reloaded's own (`CLASS_CHOICE_FIRST + k` for own_types.rs `DEATHMATCH[k]`,
    20-33: the classes 20-30, Edward Kingman 20 ... Filthy Mutant 27, Sgt. Gonzales 28, Corporal
    Stout 29, Private Cogburn 30, then the Feral Meancast 31, the Lesser Priest 32, the Seer Slave
    33; #832, #843: until #843 the V-Squad's Confed Marine was 28 and the rest one value higher),
    which `deathmatch_character` resolves to its type key in "reloaded/dm" (`DmCharacter::type_key`:
    a class's own, `Class::type_key`; `mp_feral_meancast`, `mp_lesser_priest`, `mp_seer_slave`):
    `load_match_squads` loads its base's archive (a class's base is a campaign type; the Feral
    Meancast's e06, the two Seers' m02_a) and runs
    `Game::add_classes`, so the type is made and any gun of its the map lacks comes from
    `GUN_ARCHIVES`; for the tuned three, whose bases carry the campaign enemies' camera, it loads
    the `dm` types of their bodies too, which give them a player's camera (`load_camera_donors`:
    the dm Feral Colonist's, Seer Priest's and Seer Follower's, character-types.md "Reloaded's own
    types"). `seat_deathmatch_type` plays it as the player's own type at its HUD place (a class's
    slot; the Feral Meancast's 3, the Lesser Priest's 2, the Seer Slave's 4), with its hit points,
    guns, skill (Berserker, the Orbital Beam, the Cloak, the Supermutant's Ground Pound, the
    Molotov Mutant's Self-Destruct, Corpse Eater for the Ugly and Filthy Mutants, the V-Squad's
    Orbital Beam; the Feral Meancast's Tracking, the Seers' Phase), camera and portrait. The Feral
    Meancast carries the Confed LZR-50 (the product owner's choice; the Feral Outcast Pack's keeps
    its Sweeper V), the Lesser Priest and the Seer Slave their own Psionic Blasts, with the Seer
    Zealots' 70 and 65 hit points. `Rules::character` stays `member % 4` for the fallback; `BF_CHARACTER` still wins
    and keeps the campaign type. The log under BF_COMBAT_LOG has `squads: ... (N of Reloaded's own
    types made)` (`Game::add_classes`: each of own_types.rs `own_types` whose base loaded; "squads: 0
    libraries (), 0 types, 1 archives (6 of Reloaded's own types made)" for the Feral Meancast on
    mp1, the one archive its base's, e06) and, for a picked character of Reloaded's own (a class or one of the three
    tuned ones), `character type h_<key>: <name> (model)` beside the game characters' `squad type`
    lines. For a tuned one it also names each `dm` type loaded to give it a camera,
    `camera donor h_<key>: <name> of mp_common's dm (load_camera_donors)`: the Feral Colonist
    h_086bd9cc, the Feral Shaman h_f9170e8a, the Feral Outcast h_e3a313c1 and the Outcast Shaman
    h_e973af9e for the Feral Meancast (the four of its body: its motion set, `camera_donor`), the Seer Priest h_1a552c2a for the
    Lesser Priest, the Seer Follower h_ec4569c4 for the Seer Slave; a class has its own camera and
    no such line. A squad deathmatch's member is the squad slot the player controls
    (`Rules::character`; `BF_CHARACTER` still wins) and the other three their squadmates: the four
    take the squad's types on the map (play_bots.rs
    `team_squad`: the type each member's game-options character names in the squad's library,
    #339, or a Reloaded squad's member's, a class's seat or a preset's type, with a preset's loadout
    in place of its type's guns, #795). Those types load with the map (`play.rs`
    `load_match_squads`: a game squad's four out of mp_common's `sdm_*` library with their
    models, a class squad's classes out of the campaign archives their bases come from, and for
    the V-Squad's Confed Marine, whose base is the Ferguson Platoon's sdm_ferg type, that library
    and its four types as for the Ferguson Platoon squad; a preset's sdm types' libraries as theirs,
    the Feral Meancast's e06, and a loadout gun the map's data lacks from an archive that has it), so
    the squad SELECT SQUAD picked is the one played, its four seated round the radar by their types'
    HUD slots (h_072ab4af; FUN_000c84e0: `play.rs` `seat_squad`, as the test map's predefined
    squads are seated), not by the squad page's member order; a Reloaded squad's at the places the
    squad menu gives them, the leader at the top (`character_class::OWN_PLACES`, `play.rs`
    `take_team`). A Reloaded squad's member names on the page are its classes' or its preset's own
    (`SquadMember::name`), since the menu's data hasn't its campaign types. The other team's squad
    carries its loadouts too, and a squad deathmatch's next round gives every member its loadout
    again (play_match.rs `next_round`).
  * What they do (`play_match.rs` `Rules`, `Match`; `start_loading` hands them to the match): the
    clock runs on the real clock while a multiplayer map plays, every frame counted whole (a freeze
    5 s at most, #929), through squad deathmatch's banners (#800: the game's time limit is the wall clock's,
    FUN_00088250), but not while the
    LOADING cover is up, **nor, with one human, while the pause menu, the item list or squad
    deathmatch's Squad Command menu is up** (#881, Reloaded's own rule: the game has no one-player
    deathmatch, its START wants two ready players, FUN_000f2c60; with two or more humans, none until
    #597, it runs on as the game's does: [play/pause-menu.md](play/pause-menu.md)); under
    `BF_CAPTURE` it counts the simulation's steps instead (it stands while a menu holds the game's
    clock), so that captures repeat (#240). A **kill** is a character not
    of the player's side (`damage::same_side`: another team, `Player::team`, or in a deathmatch
    another player on No Allegiance, whose side 7 the team table makes hostile to itself, #852) that
    was alive at the last frame and isn't now, the player's own death never (Reloaded keeps no kill
    record on these maps, so it counts for the player's side whoever fired: a stand-in, a guess); in a
    deathmatch, at either limit the match ends on its [results screen](play/results.md) (#217),
    with the line `match over: <kills> kill(s) in <s> s (the <time limit|score limit>): the results
    screen`
    (A multiplayer match with a limit starts with the log line `match: rules: score limit <n|none>,
    time limit <s|none>, <n> bot(s)`: what the rules page or `BF_MATCH` gave it, #883.)
    (squad deathmatch's score is its rounds and its end has a banner first: [the rounds](#sdm-rounds)
    below; a deathmatch of slots, its players one character each, credits each death to its slots
    by the game's rules, reads the score limit off its top score and ends after a 0.5 s fade, its
    line naming that score: [the respawn and the score](#dm-score) below, #853). Under `BF_CAPTURE`
    without `BF_MENU_PRESS`
    the capture ends 3 s after the screen is up (#432, `testtools/captures.md`). (Older records and
    recipes on this page that walk back from a match's end need `BF_RESULTS_PRESS=x@1` since #217:
    the screen stays until a button, and its X goes back to SELECT MISSION.)
    The other team's squad (`play_bots.rs` `spawn_enemy`) is four `Player`s of the squad TEAM 2
    picked, on the team table's TEAM1 (3), set to fight: they start on team 1's start points (below),
    walk in on an enemy they see and fire. In a squad deathmatch they come looking for you too,
    as the deathmatch's bots do (#936, Reloaded's own rule and **temporary until #856**: [brain/bots.md](brain/bots.md#the-other-team-hunts-in-squad-deathmatch-936-temporary-until-856)). The game's table makes TEAM1-TEAM3
    hostile to each other but not to the squad's 0, so a match with squads adds that hostile
    (`damage::set_bot_match`, the demo's rule) while its map plays, which the crosshair, the radar,
    the AI's targets and damage all follow; their deaths are the player's side's kills. In squad
    deathmatch a **round** ends when a team has nobody left, and its banner, its 4 s and the next
    round follow ([the rounds](#sdm-rounds) below; a deathmatch has no round). A map
    started any other way (`BF_MAP`, the test tools, the map editor) has no rules, and a mission's
    map never sees them (`damage::multiplayer_map`). The rules page's BOTS (deathmatch) and
    `BF_MATCH`'s third value or `BF_BOTS` (a match started without the front end) add bots: in a
    deathmatch on an arena, one character in each slot after the player's, on the side its team
    gives it, the team table alone saying who fights whom ([the deathmatch's characters](#dm-slots)
    below, #852: no added hostility there); on any other multiplayer map (`BF_MATCH`'s bot squads in
    a squad deathmatch, an arena played without the deathmatch flag) one to three squads of four
    (`play_bots.rs` `spawn`), on TEAM1-TEAM3, with the hostility above.
  * The [live score board](play/score-board.md) shows the teams' rounds won while playing.
  * <a id="sdm-rounds"></a>**Squad deathmatch's rounds** (#800; `play_match.rs` `update` in its own
    schedule, `MatchUpdate`, before `PostUpdate`; `play_round_banner.rs`; `play_round_hummers.rs`;
    the game's squad deathmatch update 0x88320; the takes and the spec in todo/800-sdm-round):
    * **The score is the rounds won** (`Match::rounds`), as the game counts it (FUN_00088ac0 adds
      one to the winning team's count, and FUN_00088b40 ends the match when a team's count reaches
      the score limit); the kills are still counted (`Match::kills`) and end nothing. A round ends
      at the frame of the last death of a team (FUN_00088a20: a team with nobody alive): the other
      team is credited, and both teams wiped in the same frame credit both (0x883df-0x883f0), so a
      tie can end the match. Before #800 the next round started at once, with no banner, and the
      score was the kills.
    * **The banner** (FUN_00088840 a round's, FUN_00088770 the match's; its text FUN_000fa6f0):
      game-options' menu h_0ae93fa4, item h_e47cca70, a band the window's width at y 200, 70 high,
      of the 640 x 480 screen, in its style h_057f15c7's fill (153 209 251 at alpha 100), the
      lines centred over it in the heading font, color-normal (215 236 251) with the style's black
      (1, 1) edge (`endmenu::text_item`), over the HUD and under the fades. The words: `<SQUAD> WINS
      THE ROUND` or `<SQUAD> WINS THE GAME` on two lines (the team's squad's name in capitals, a-z
      only as the game's towupper does them, FUN_00088e90 -> FUN_002eaddd; ` [1]` or ` [2]` after
      it only when both teams play the same squad), `TIE GAME` (a tie that doesn't reach the score
      limit) or `TIE ROUND` (one that does: the code's labels are that way round, take07 and
      take08), and `TIME IS UP` at the time limit, one line. It goes up at the frame of the last
      death and stays 4.0 s of the world's time (FUN_000888f0's countdown from 4.0; the frame that
      opened it doesn't count), nothing darkening before the cut. The band's colour over the world
      is Reloaded's fit of the game's blend to Bevy's linear one (`round_banner::band_colour`: the
      alpha taken to the power 1.4, the colour matched over a grey of 64), measured on the takes'
      band over sdm_e34.
    * **During the banner** the cutscene bit is set (0x88880; `script::set_cutscene`): nobody takes
      damage and nobody fires (every character's fire, the AI's and the turrets' too: FUN_0022efe0
      runs no shot and clears its cooldown and burst under the bit, 0x22efe6, while the weapon's
      update FUN_0022ee30 around it still pays the owed casings and regains the accuracy,
      FUN_0022eee0 and FUN_00222b30: play.rs `step_player` and play_turret_gun.rs `fire_frames` run
      the fire loop with the trigger let go), the player's controls do nothing
      (`script::blocks_input`), the pause menu, the item list and the Squad Command menu are closed
      (0x88899: `PauseMenu::shut`, `SquadMenu::shut`; the item list closes itself) and don't open,
      and the death camera's countdown stands (FUN_000c9170 holds it under the bit, 0xc91ac:
      play_deathcam.rs) as does a dead player's hand-over (play.rs `squad_control`; a living
      player's, BF_TEST_SELECT's or the autopilot's, isn't held), so the bodies lie where they fell
      until the cut.
    * **The next round** (FUN_00088980, when the countdown runs out): a cut to black and a linear
      1.0 s fade from it (FUN_00069780 from 0x88320, `mission::Fade::start_now`), control back from
      that frame (the cutscene bit cleared, 0x88a11). Every character is taken away and made again
      at full health (its type's hit points at once, before its body is loaded, so the radar's
      portraits flash nothing, #796: play_match.rs `fresh_hit_points`,
      [play/radar.md](play/radar.md)) with its loadout and nothing more (FUN_00088b70 empties the
      squad's store: the grenades, medkits and items picked up go, and the ammo reserve is stocked
      again from the loadout, `ammo::Reserve::restock`), on swapped sides (below); each player keeps
      the member it controlled. The world is swept as FUN_00088cf0 sweeps it (each module's `round_sweep`, from
      play_match.rs `restart_world`): the bodies, the dropped guns still counting down (`Vanish`),
      the grenades thrown, every mine placed or live (an inventory grenade with +0x1bc bit 1: a
      disarmed Sentry stays), every bolt and missile, and the blasts and gas clouds still going (the
      world's blast pool, world+0x1fc, whose entries FUN_00088cf0 erases with the list erase
      FUN_00089f40: in Reloaded the effects' areas with no holder, the gas clouds, the Energy and
      Sonic grenades' bolts and rings, the bodies' effects). **The map is left as it was** (the
      product owner's decision, as the game does): the pickups keep their timers, what broke stays
      broken, gates and panels stay as they are. The match clock runs on.
    * **The hummer** (sdm_e10, sdm_m03; Reloaded's own, the product owner's call: the game's is
      a breakable object that isn't driven): at each new round it goes back to where it was placed,
      repaired. The ride ends with nobody put out; a wreck is taken away with its collision and its
      fire and the hummer's own model drawn again; its collision, model, car (its wheels at rest,
      what it carries back with it) and hit points are put back, its damage cues stop and its
      flood is forgotten (`play_round_hummers.rs`; `Arena::put_back`, `Arena::mend`,
      `Scenery::mend`, `Driving::put_back`).
    * **The match's end**: a credit that takes a team to the score limit shows `WINS THE GAME`
      (FUN_00088730 names the winner: the team at the limit, a tie when both are: `TIE ROUND`), and
      the time limit `TIME IS UP` (FUN_00088250, first in the update, over a round's banner too,
      whose 4 s it starts again, counting from its own first frame). 4.0 s later, a 0.5 s fade to
      black (FUN_000e0410's, 0xe0494), then the game's results screen ([play/results.md](play/results.md),
      #217), with the line `match over: rounds <a>-<b> in <s> s (<the banner's words>; the <score|time>
      limit): the results screen`.
    * **Blocked**: two human players on a split screen (#606, #609: the game's banner is one across
      the whole screen).
    * The log: `match: round <n>: team <t> wins (<banner>): <a>-<b>[: the score limit, the match's
      banner]`, `match: round <n>: a tie, both teams credited (...)`, `match: round <n>: the time
      limit at <s> s (TIME IS UP): <a>-<b>, <team 0 ahead|team 1 ahead|level>`, `match: round <n>:
      the next round: <a>-<b>`, `match: the banner goes: a 0.5 s fade to black, then the match's
      end`, at each new round `match: the sweep: <n> grenades, <n> mines, <n> missiles, <n> bolts,
      <n> lying guns, <n> gas clouds, <n> Energy bolts, <n> Sonic rings and hits, <n> damage areas, <n>
      body effects` and, on a hummer map, `match: <hummer> (object <n>) is put back where it was
      placed, ...`.
  * <a id="dm-slots"></a>**The deathmatch's characters** (#852, `play_bots.rs` `slot_bots`,
    `spawn_slots`, `start_slots`; `play_damage.rs` `deathmatch_side`, `same_squad`, `same_side`;
    todo/dm-bots leads §1.2, §1.4, §1.7): a deathmatch on an arena (mp1-mp8, `testworld::arena`)
    played with a match's rules (the front end's DEATHMATCH, or `BF_DEATHMATCH=1` with bots from
    `BF_MATCH` or `BF_BOTS`, or a team from `BF_TEAM`) has its players as the game makes them, one
    character to a slot, and no squads (`BF_MATCH`'s fourth and fifth values are left out, with a
    line):
    * **Sides.** The game's set-up (0x89080, the deathmatch mode's vtable 0x3a219c +0xc) walks the
      player manager's eight slots: each player's side is its join page team + 3 (0x8913a: Blue 3,
      Red 4, Green 5, Yellow 6, No Allegiance 7), and the team table (0x3ffd80) says who fights whom:
      3-6 each hostile to the others and to 7, 7 hostile to every side, its own too, no colour to
      itself. So two Blue bots don't fight each other, and a No Allegiance bot fights everyone. The
      bot squads' added hostility (`damage::set_bot_match`, `bots_hostile`) is off in such a match.
    * **Squads.** Each player is a squad of its own, whatever its colour. The set-up first sets the
      player manager's +0x44 bit 1 (its vtable +0x80, 0x8da70, called with 1 at 0x890aa before any
      slot is made); the player maker (FUN_0008cbc0) then asks for the squad of a slot with the new
      slot's team key (0x8ccd0 through FUN_0008b010; the key is the team, and a No Allegiance
      player's is its slot + 7, 0x89142), which with the bit set answers none, so every slot gets a
      new squad (FUN_0005d220). Two players of one colour are of one side, not of one squad: a
      stray hit of one on the other takes the whole roll, and only a player's own blast takes the
      squad's share (`damage::same_squad`, FUN_0004b9c0). Read in the code, and resting on it:
      todo/dm-bots D5 can't tell, its P2 made Blue by a memory edit after the slots were made, so
      the two were of separate squads under either reading. (#852's first build gave each colour one
      squad, as 0x8ccd0 would without the bit; its review found the call at 0x890aa, which a search
      for the bit's `or` had missed.)
    * **The player** is slot 0, on its join page's team (`Rules::color`, `BF_TEAM`; Blue where bots
      are asked for and nothing names a team, the join page's first), its character the join page's.
    * **Bot k** is slot k (the game's slot k + 1), one character of the join page's Select
      Character (`play_bots.rs` `bot_characters`): game-options' twenty dm characters
      (`Game::option_characters`, Tex first), each its `mp_*` type of `dm` with that type's guns, or
      Reloaded's own fourteen (own_types.rs `DEATHMATCH`, Select Character's 20 - 33: the classes, the
      Feral Meancast, the Lesser Priest and the Seer Slave), each its type in reloaded/dm with its own
      guns, loaded from its base's archive as when the player picks it. The BOTS page's (#809) or
      `BF_BOTS`'s (a picked character may be the player's own: the product owner's decision of
      2026-12-20), else (RANDOM) **drawn at random from all 34** (`pick_bots`; the product owner's
      decisions of 2026-12-19, the BOTS page's default): never the player's character, nor one
      picked or named, nor one drawn already. The draw ignores #740's character locks: a bot may play
      a character Select Character shows the player under a padlock, the game's or Reloaded's (the
      product owner's decision on #852, until #848's canisters). On the team the BOTS page or
      `BF_BOTS` gives it, No Allegiance by default; at the difficulty the BOTS page gives it
      (STANDARD, HARD or BRUTAL: its accuracy at that level, [brain/bots.md](brain/bots.md)) or
      `BF_BOTS`' third field, else the match's (a `BF_MATCH` bot). 1 to 7 of them (`BOTS_MOST`: the
      eight slots less the player's), each fighting with a level
      character's brain since #854 (in FREEWILL, with no home: [brain/bots.md](brain/bots.md),
      where it was checked; a test map NPC's fight before), and with no one in sight hunting the nearest
      enemy, or roaming to a start point, since #810 (the same page). A character not in the list, or whose type didn't
      load with a model, is left out with a line (`bots: bot <k>: ...`).
    * **The draw's seed** (`draw_seed`, the log's `bots: the draw's seed <n> (...)` line): a real
      match draws with a seed of its own (the clock's nanoseconds and the matches before it in the
      run), so its bots differ each match (but for a [results screen](play/results.md)'s A Replay and
      the pause menu's RESTART, which draw with the last match's seed, `replay_draw`, #217). A test run (a capture, or
      `BF_BACKGROUND`, `BF_DETERMINISTIC`, `BF_STATE_LOG` or any `BF_TEST_*`, `BF_MENU_*`,
      `BF_END_*` or `BF_RESULTS_*` hook:
      play_settings.rs `test_run`) always draws with `TEST_SEED`, 852, so its bots are the same every
      run and its captures repeat (#240): with the player on Tex (a `BF_MAP` run's and the join page's
      first), three bots are the Feral Shaman, Brutus and the Seer Slave, five add Shadoon and the
      Molotov Mutant, seven Edward Kingman and the Hunter Lord. `BF_BOTS_SEED=<n>` draws with seed n
      (a real match's log gives its seed, to draw its bots again), `BF_BOTS_SEED=fresh` as a real
      match does. Reloaded has no seed of a match to take it from: its other random streams are seeded
      with fixed numbers or from the simulation ([testtools/captures.md](testtools/captures.md)).
    * **Where they start.** The player on start_point0 and bot k on start_point<k>, the table at
      0x3f7ef0 that the set-up 0x89230 walks beside the slots, each found by its name and stood on
      the floor under it (`put`): no formation places, as the game never stands a deathmatch
      character anywhere but on a start point (before #852 three of a bot squad's four stood on
      formation places 1.7 to 5.8 m round its first point on every arena but mp3, checked against the
      floor only by `push_out` and `stand_y`: the likely cause of the bad starts, leads §4.2). A point the
      map lacks, or one someone already stands on (the player put there by `BF_START` or
      `BF_TEST_GOTO`, which keep the player where they put it), gives way to the free point farthest
      from everyone placed (0x8d530's respawn rule, Reloaded's own use of it here). Every arena has
      start_point0-7.
    * **One team.** A match whose players, two or more, are all on one team is refused, as the game's
      START check refuses it (FUN_000f2c60, FUN_000f23a0: h_f0aa3e49 "All players may not be on the
      same team!"): no bot is put up, with the line `bots: refused: "All players may not be on the
      same team!" (...)`. Only `BF_BOTS` with `BF_TEAM` gets here with one: the join page's START
      refuses such a match from the BOTS page (#809, `start_check`).
    * The log: `starts: you (Blue): side 3, start_point0 (0), its slot's point; feet at y 19.88, the
      point's 20.88 (-1.00)`, `starts: bot 1 (Feral Shaman, No Allegiance): side 7, start_point1 (1),
      its slot's point; feet at y ..., the point's ... (...); 53.3 m from you (Blue)` for each bot, and
      `starts: the characters <d> m apart at the least (<a> and <b>)`. A start point stands about
      1 m over its floor: a feet height more than 1 m under the point is a lower floor there. Since
      #809 a line for each bot's level, as it gets its brain: `bots: bot 1 (Feral Shaman, No
      Allegiance): HARD, n 0 (game-options difficulty-settings normal), accuracy 0.50 (its type's 50%,
      FUN_00024ae0)`, or `the match's difficulty, n <n> (<its name>)` for a bot with no level of its
      own ([brain/bots.md](brain/bots.md)). A character more than one bot plays is numbered in these
      labels, `bot 3 (Feral Shaman (2), Red)` ([brain/bots.md](brain/bots.md#a-bots-name-887)).
    * Not yet: split screen (#606). The BOTS page is #809's (above).
  * The [live score board](play/score-board.md) shows each slot's score and deaths during play.
  * <a id="dm-score"></a>**The respawn and the score** (#853, `play_slots.rs`; `play_bots.rs`
    `respawn_on`; todo/dm-bots leads §1.4-1.5 and the takes D2a-D6, the issue's comments for the
    score): a deathmatch of slots ([the deathmatch's characters](#dm-slots) above) keeps a record
    for each slot (score, kills, deaths: the player's slot 0, bot k's slot k) and makes its
    characters again, as the game's player manager does:
    * **The respawn** (FUN_0008a2b0, each slot's update, `RESPAWN_WAIT`): a slot's character that
      has lain dead over 6.0 s (the float at 0x414d9c, written once by the start-up code at 0x1ea469
      and read at 0x8a3a0 alone) is made again (FUN_0008acb0 -> FUN_0008ada0). The player's: a fresh
      character of its type at full health, its store emptied, so its type's Medkit and the start's
      reserve come back as its body is made (`inventory::stock`, `ammo::Reserve::restock`), its clips
      full, and a new follow camera cut behind it; a bot's as the match made it (`play_bots.rs`
      `slot_bot`), with a fresh brain once it stands on its point (`give_brain`, #854, no home
      either: [brain/bots.md](brain/bots.md)). No effect on the way in (the teleport-in, FUN_0008a000,
      names none on an mp map). The slots go in order at each frame's start (`SlotsRespawn`, before
      `Update`), so the frame that shows the new character runs it: in a capture the 91st frame after
      the death's (6.07 s at 15 frames a second, 6.02 s at 60). The takes' ten respawns took
      5.86-6.05 s on the game's clock from the dead bit to the new character (D2a's first 5.97 s,
      D2b's 6.05 and 5.89, D3's 5.96 and 5.87: notes.md and D3's events).
    * **Where** (the player manager's 0x8d530, FUN_0008d690): the start point whose nearest other
      slot's character is the farthest, in 3D, a dead one's body counted and the respawning slot's
      own left out; a later point in the map's list only when strictly farther; none left out for
      someone standing on it. The takes' ten respawns land where it says (mp1: start_point14 with
      the other player on start_point1, start_point3 with it on start_point0, start_point1 with it on
      start_point14: D2a, D2b, D3).
    * **The old body** stays where it fell for 2.0 s after the respawn, then goes (`BODY_STAYS`:
      FUN_0008ada0 caps its vanish timer at 2.0, and FUN_0011bd00 fades a dead character out over 2.0 s
      in a match); its slide's dust goes at once. Reloaded draws no fade: the body is whole until it
      goes. D2a's third kill: the old body still on the ledge 0.5-0.9 s after the respawn.
    * **The view**: the player's death camera (play_deathcam.rs) until the respawn, no countdown or
      prompt, then the cut to the new character with its HUD and control back (D2a, D2b).
    * **The credit** (FUN_00125f40, from the death's CBT_DEAD handler: `stats::death_counts`, the
      rules the player's profile record keeps, for every slot): a hostile's kill +1 kill and +1 score
      to the killer's slot (D2a; two No Allegiance players are hostile to each other, D4); a kill of
      one's own colour's teammate -1 and no kill (D5); one's own hand -1 (D3's rocket); a death with
      no attacker -1 (a fall, a liquid, `BF_TEST_DIE`: D3's fall); the victim's slot +1 death each
      time. The killer's slot is its character's (a bot is the same NPC after its respawn), else the
      player's where the record carries his slot and names no character (his turret's).
      **Reloaded's own** (#884, #885, the Molotov Mutant's [Self-Destruct](skills/molotov-mutant.md#what-a-match-credits)):
      his own Self-Destruct takes no point off (it still counts on his Deaths), and where one hostile
      mutant's bursts while another is still in his lunge within 7 m, each one's is the other's kill.
    * **The score** (FUN_00089770, FUN_00089830): a colour's team adds its players' scores up, a No
      Allegiance player scores alone; the top score is the best of them, never under 0.
    * **The end** (the deathmatch mode's update 0x893d0, then the world's end step FUN_000e0410): the
      top score at the score limit, else the match's clock at the time limit, puts the match over in
      the frame of the kill; every menu shuts, the cutscene bit is set, the picture fades to black
      over 0.5 s, and once it's black the match ends as any deathmatch does (play_match.rs
      `end_match`). D6 (the score limit 1): the darkening from 0.2 s after the kill, black by 0.5 s,
      BLUE WINS's results at 0.6 s with the match going on behind them (its respawns too). The
      results screen is [play/results.md](play/results.md) (#217). The
      [live score board](play/score-board.md) is #808's.
    * **Its schedules**: the respawns in `SlotsRespawn` (at the frame's start, before `Update`), the
      credit and the end in `SlotsUpdate` (after `MatchUpdate`, in the frame of the death), each a
      schedule of its own so that no other schedule's order moves (`BF_SCHEDULE_DUMP`); the match's
      clock stays play_match.rs's, which leaves a deathmatch of slots' score and end alone
      (`damage::slots`).
    * The log: `match: t <s>: <killer> killed <victim>[, one of its own side]: <each count, its new
      total> (FUN_00125f40); scores: <each colour's sum (its players' own), each No Allegiance
      player's>` (`<victim> died by its own hand`, `died of a fall, no killer`, `died with no
      killer`, and the Molotov Mutant's `died by its own hand (Self-Destruct: no point off)` and
      `<a> killed <b> (Self-Destructs together)`), `match: t <s>: <who> respawns <s> s after its death, on start_point<n> (<list
      number>), <d> m from <who>, the nearest other character`, and at the end `match: t <s>: the top
      score <n>, <whose> (<scores>) (the score limit|the time limit): a 0.5 s fade to black, then the
      match's end` before play_match.rs's `match over: the top score ... in <s> s (...): the results
      screen` ([play/results.md](play/results.md), #217). The clock counts the map's frames
      (`Slots::clock`).
    * **The kill message** (#886, [play/kill-message.md](play/kill-message.md)): "%s killed %s." on
      the dead player's HUD, and the victim's name rising for the killer (green). The line is not in
      the cash display's container (it is the HUD's first hint line, reused), and the green name of
      D2a is the killer's half (P1's view), not a marker over the victim.
    * Not yet: the old body's fade.
  * **Where the squads start** (#792, `play_bots.rs` `start_match`): each squad together, and the
    squads as far apart as the map's start points allow, by the game's two rules for placing its
    players. Before #792 the bots and the other team's squad stood on the map's points in list
    order right after the player's: the squads 2 to 4 m apart on an sdm map (three of the other
    team's four on team 0's points) and 8 to 49 m on an mp map, in sight of each other from the
    start in most of the set-ups checked (the table in the checks below).
    * **A squad deathmatch's teams** (`TEAM_POINTS`): the game puts member M of team T on the start
      point named `start_point<T><M>` (the mode's set-up FUN_00088490 makes each member's record
      with FUN_000884b0, which writes the team's and the member's digits over "start_point00", and
      FUN_0008b300 makes the member there). Every sdm map has team 0's four (start_point00-03),
      within 10.1 m of each other, and team 1's (start_point10-13) together somewhere else, so the
      player's squad starts on the points of the team it joined (#798: `Rules::team`, the join page's
      Select Team, `BF_MATCH`'s sixth value), team 0's for Team 1 and team 1's for Team 2, each
      member on the point of its number on the squad page (the player on its member's: member 3, the one
      a map started with `BF_MAP` gives it, on start_point03 or start_point13), and the other team's squad
      on the other team's. That the squad page's member M is the mode's entry M (FUN_00088610 walks the
      team's four) is an inference: what fills the mode's entries isn't traced. The join page's team
      puts its squad first in the match, whichever it was, and `Rules::team` says which side it joined; a
      team's points with someone within 12 m of them are left for the rule below.
    * **A squad with no team points** (a bot squad, and the other team's squad on an mp map, whose
      start_point10-13 are a deathmatch's, tens of metres apart) starts where the game respawns a
      deathmatch player (the player manager's 0x8d530: the start point whose nearest other
      player's character is the farthest, FUN_0008d690's 3D distance; the earlier point on a tie):
      its first on the free point farthest from everyone placed before it, the others on the free
      points within 12 m of that one (in 3D: mp1's start_point14 and start_point15 are 10.0 m
      apart, 6.6 m of it height, so a squad there starts on two levels), nearest first, and past
      them in formation round it, as the player's squad stands round the player (Reloaded's own
      grouping: the game places single players). A point is one character's; a map with fewer free
      points than squads starts the rest on the farthest point again, in formation round it.
    * **The player** otherwise starts where it always has, on the map's first point (on an mp map
      start_point0, where the game's deathmatch puts its player 1: 0x89230's table at 0x3f7ef0),
      its squad in formation round it: alone in a deathmatch without a match's rules, with its squad
      on an mp map (no team points), and where `BF_START`, `BF_TEST_GOTO` or a squad spawn-trigger
      puts it; the other squads spread from there. A deathmatch with a match's rules starts its
      characters on their slots' points instead ([the deathmatch's characters](#dm-slots) above).
    * **The rounds** (`next_round`, `play_bots.rs` `start_round`): a squad deathmatch's next round
      starts the squads it makes again by the same plan, the sides swapped every other round where
      the player's squad took its team's points, as the game's next round swaps them (FUN_00088980
      flips the mode's side bit before both teams are made again, and FUN_000884b0 then gives team
      T team 1 - T's points): for a player on Team 1, round 2 puts the player's squad on start_point10-13
      (member M on start_point1M) and the other team's on start_point00-03, round 3 puts them back
      (on Team 2 the reverse: round 1 on 10-13, round 2 on 00-03). Each
      character of the player's side goes by its own member number, whoever control was handed to
      (`MatchStart`). A side with no team points starts each round where it started the match,
      each character where it stood. Before, a round put everyone on the map's points in list
      order: the player on start_point00 instead of its member's point, and on an mp map its squad
      split over the map (mp1: start_point1, 10, 11).
    * The log has a line per squad and the least distance between two (3D, nearest characters):
      `starts: <squad>: <its points by name and list number>, <team T's points | the farthest point
      from those before it>; <d> m from <the nearest squad placed before it>` and `starts: the
      squads <d> m apart at the least (<a> and <b>)`; the player's side off team points as
      `<the player's point or place>, <n> round <the point its squad stands round>, its own start`;
      at a round, `starts: round <n>: ...` (`where it started the match` for a side off team
      points).
  * Test hooks: `BF_MENU_SCREEN=dm_type` or `sdm_type` (#785: the mode's panel, `BF_MENU_PICK=0|1|2`
    the button it's on: the local match, HOST SESSION, JOIN SESSION; HOST SESSION's pages are
    `host_name` and `peers`, #788, and JOIN SESSION's `sessions`, `join_code` and `join_peers`, #789,
    below), `setup`, `bots`, `teams` or `members`
    (`BF_MENU_PICK=0|1` for DEATHMATCH's or SQUAD DEATHMATCH's, and on `teams` and `members` the
    member, `Teams::member`; `members` opens the join page on Select Profile, #786; `BF_MENU_SQUAD=<n>`:
    Team 1's squad; `bots` the BOTS page of a local deathmatch with `BF_MENU_PICK` bots, 1 to 7, 7 by
    default, #809), with
    `BF_MENU_GO` playing that mode's first map through the screens, `BF_MENU_PRESS` to drive them
    (its `p2:` to `p4:` presses a simulated pad's each, #787: `p2:start@9.5` wakes a quadrant; with
    the hook the devices there are those it names, device 1 and each `p<n>` in it, not the machine's
    keyboard or pads), `BF_JOIN_LOG=1` printing each join page press (`join: p2 Woke on quadrant 2`,
    `join: p1 Refused(h_e41e3614) on quadrant 1`, a refusal's line by its id) and the roster of
    two to four ready, `BF_CAPTURE` for their frames; `BF_TEST_UNLOCK=all` (#739,
    [pickups/dna-canisters.md](pickups/dna-canisters.md)) opens every character and squad for the run
    (#740: no padlock, no refusal) and `BF_TEST_UNLOCK=<type>,...` the ones named; `BF_MATCH="<minutes>,<kills>,<squads>,<your squad>,<other squad>,<your team>"`
    (the sixth value `1` puts the player's squad on Team 2 in a squad deathmatch, on team 1's start points;
    anything else, and none, is Team 1, #798;
    e.g. `0.05,-,1` for three seconds and a bot squad, `0.5,-,0,1,2` for the Feral Hunting
    Pack's squad against the Shrike Raiders', the squad page's rows from 0: `0.5,-,0,0,1` is Brute
    Force's against the Feral Hunting Pack's) gives a map started with `BF_MAP` those limits, bot squads
    and squads, `-` for none, so a match can be run without the front end (in a deathmatch on an
    arena, `BF_DEATHMATCH=1`, the third value is that many bots, one character each: [the
    deathmatch's characters](#dm-slots), #852); `BF_BOTS="<character>:<team>[:<difficulty>];..."`
    (#852, #809) lists a
    deathmatch's bots instead, slot by slot, at most seven: the character a place in the list a bot
    plays from (0 Tex .. 19 Hunter Lord, then Reloaded's own, 20 Edward Kingman .. 33 Seer Slave), a
    name (`Shrike Heavy`, `shrike_heavy`, `Edward Kingman`), a type key (`mp_tex`, `mp_lesser_priest`)
    or `-` for one drawn at random, the team `blue`, `red`, `green`, `yellow`, `none` (No Allegiance)
    or 0 to 4, No Allegiance where it is left out (`"tex:blue;flint:blue;-:none"`), and since #809 its
    difficulty, the BOTS page's words `standard`, `hard` or `brutal` or the levels' n `-4`, `0` or `4`
    (`"tex:blue:brutal;flint:red:-4"`), the match's where it is left out (a word it doesn't know gives
    a line and the match's); `BF_TEAM=<team>`
    is the player's team in such a match (Blue where there are bots and it isn't set);
    `BF_DIFFICULTY=<standard|hard|brutal|n>` sets the match's n, which a bot with no level of its own
    plays (a `BF_MATCH` bot, a `BF_BOTS` entry with no third field): a front-end deathmatch's bots each
    have the BOTS page's level, STANDARD (n -4) unless changed (#874; HARD, n 0, before), whatever
    `BF_DIFFICULTY` says (#809; before, they played the match's n);
    `BF_BOTS_SEED=<n>` seeds the draw of its bots' characters (`fresh` for a real match's own: [the
    draw's seed](#dm-slots));
    `BF_MATCH_KILLS=<kills>`
    credits the match that many at its start (in a deathmatch of slots the player's slot that many
    kills and that score, #853); `BF_BOTS_START=<n>` (#792) starts the bot squads and
    the other team's squad as before #792, on the map's points in list order from point n on (the
    bot squads first, the other team's after them), and the player's side where it started then,
    for the recipes written before #792 that put the player beside the bots (`BF_BOTS_START=1`;
    a squad deathmatch's rounds then start as before #792 too; a deathmatch's bots, #852: bot k on
    the map's point n + k - 1 in list order); `BF_MATCH_ROUND=<s>[@0|@1|@tie][,...]`
    (#792, #800) ends round n at the n-th time of the match's clock with nobody dead, through the
    banner, its 4 s and the next round as a wipe does, credited to team 1 (the default: the game's
    debug byte 0x469b28 credits team 1 with everyone alive, take11 and take12), team 0 (`@0`) or
    both (`@tie`) (the line `match: round <n>: team 1 wins (BF_MATCH_ROUND) (...)`).
* <a id="host-session"></a>**HOST SESSION** (#788, `play_host_menu.rs`, `play_text_entry.rs`; the
  product owner's D2, D4 and D5 on epic #784): the host's path from the mode's panel or CAMPAIGN
  TYPE, up to **WAITING FOR PEERS**, where it stops: the network is a stub (no sockets; #612 wires
  it), so nobody joins. The game's sequences: DEATHMATCH TYPE's HOST SESSION runs `h_f3343d22`
  (SELECT PROFILE, SELECT MISSION, DEATHMATCH RULES, WAITING FOR PEERS, JOIN), SQUAD DEATHMATCH
  TYPE's `h_ef2b9292` (the same with SQUAD DEATHMATCH RULES and SELECT SQUAD), CAMPAIGN TYPE's
  `h_e9d283fc` (SELECT PROFILE, SELECT CAMPAIGN, SELECT DIFFICULTY, SELECT MISSION, WAITING FOR
  PEERS, JOIN). Reloaded runs them on its own pages for those, with SESSION NAME after SELECT
  PROFILE:
  * **SELECT PROFILE** is the campaign path's page and list (#744), opening on the profile in force
    with the select sound; A takes the profile (in force, as on the campaign path) and opens
    SESSION NAME; Y and X are New Profile and Delete Profile as there, and New Profile's PROFILE
    OPTIONS' Accept opens SESSION NAME on the new profile (the game names the session there too:
    back on SELECT PROFILE with New Profile's flag [0x469a04] set, its return handler 0xf6700 calls
    FUN_000f50f0 at 0xf6737). B goes back where HOST SESSION was chosen (the mode's panel on HOST
    SESSION, or CAMPAIGN TYPE), the session dropped.
  * **SESSION NAME** (Reloaded's own page: the game names the session as SELECT PROFILE's A takes
    the profile, FUN_000f50f0, "%s's Game " (`h_15165525`) with the profile's name, and has no page
    to type one): ENTER NAME's record (`h_e37b5c35`: its panel, its keyboard `h_f1eabb1b`, A Enter and
    B Back) with Reloaded's title **SESSION NAME** and line "Enter a name for your session" in the
    places and styles of the data's ENTER NAME and "Enter a name for your campaign". It opens on the
    game's name, "<profile>'s Game" (its trailing space left off), standing selected over the field's
    box with DONE lit, so DONE takes it at once and the first key typed replaces it. The keyboard is
    ENTER NAME's: the d-pad moves over the keys (round at the edges, the move sound), A types the key
    (BACK takes a character, the whole name while it stands selected; EXTRA ALPHA switches the set;
    SPACE adds a space), the select sound for each and the error sound with nothing to take or no
    room; the PC's keys type too, as the map editor menu's rename takes them: letters, Backspace,
    Enter (DONE, the pad's START too) and Esc (B). A key held with Ctrl types nothing, on every page
    that takes typing (a shortcut, not a name; AltGr's characters type: `play_editor_menu.rs`
    `typed_text`). The longest is **19** characters (Reloaded's:
    enough for a 12-letter profile's default; the game's buffer holds 64). **It takes the characters
    the field can draw** (Reloaded's own rule, `play_text_entry.rs` `field_char`, and since #794 the one
    rule of every name field: this one, both ENTER NAMEs and the map editor's rename): the field draws in
    the heading font (the keyboard's style `h_0000fa26`, the 24-point record's characters 46-223),
    whose atlas `h_e0afcd52` has ink for `.` to `~` and Latin-1's `¡` to `ß` (EXTRA ALPHA's capitals
    among them), and a space; anything else (the dash, the comma, `!`, `&`, lower-case accented
    letters) would be drawn as the font's missing-character box (0x82), so it's refused with the
    error sound, and `^` too (with a `c` after it, the text renderer's colour change). **The
    apostrophe**, which the font lacks and the default name has, is taken and drawn in the field as
    the font's acute accent `´` (0xB4, a tick at the glyphs' top), Reloaded's own choice; the name
    keeps its apostrophe, and WAITING FOR PEERS draws it in the body font, which has one. **DONE
    with an empty name puts the default back**, standing selected, with the error sound [G] (the game's keyboard refuses
    an empty name with its box about saved files, 0x10d870, which isn't this page's). DONE with a name
    goes on to SELECT MISSION (matches, with the select and open sounds, as the local match does) or
    SELECT CAMPAIGN (the campaign, its list read as the campaign path's SELECT PROFILE opens it); B
    goes back to SELECT PROFILE. The module that draws and types it, `play_text_entry.rs`, is #789's
    for its join code too (letters and digits there, D3).
  * Then the mode's own pages: SELECT MISSION, the rules page and, in squad deathmatch, SELECT SQUAD;
    the campaign's SELECT CAMPAIGN (New Campaign's ENTER NAME), SELECT DIFFICULTY and SELECT MISSION
    when its campaign has the list. **A host's DEATHMATCH RULES has no BOTS row** (BOT SQUADS before
    #852; D4 adds bots to a local match only): SCORE LIMIT and TIME LIMIT, the game's page, and its
    rules carry no bots whatever a local match left the row at (`Setup::rules`). The last page's A
    (DEATHMATCH RULES', SELECT SQUAD's, SELECT DIFFICULTY's or SELECT MISSION's, and the replay
    question's) opens WAITING FOR PEERS in the join page's place.
  * **WAITING FOR PEERS** (`h_e3366b5d`) from its record, as the code fills it on the host
    (FUN_000f3520 as the page opens): the panel (`h_e462c760`), the typed title, this PC's console
    picture (`h_13e1ac63`: `h_ecc13de0` stretched to 128 × 64 at (72, 200)), **pulsing** from black
    to its own colours and back, half a second each way, from black the first time the page opens
    and on from its phase when it opens again (the code's reading: FUN_000f3240 selects it on the
    host, FUN_000ef210 with CL 1 at 0xf328e-0xf329d; the menu's update steps a selected item's colour
    block by its frame time and never rewinds it, 0x10071e, and FUN_000ef3a0 draws a selected item
    with the pulse bit in the block's colour, FUN_000b2110; the block is FUN_000ee640's, opaque black
    to opaque white with a 0.5 s period, back and forth; the picture's draw, 0x103530, takes that
    colour; `play_host_menu.rs` `CONSOLE_PULSE` and `animate`, the pause menu's `Pulse`), with **"PC 1
    (Host) / Your PC"** under it (`h_f8f5f38a`, "Xbox 1 (Host) / Your Xbox Console", FUN_000f3240:
    the host is index 0; at (104, 242) in style `h_f57d9843`, 153 209 251), the faint ring between
    the consoles (`h_143d194f` at (120, 166)), the
    three rows at the row buttons' places ((218, 122), (278, 200), (218, 278)), each the sub-menu
    their `h_e854b791` names (`h_12ba26a5`, 300 × 60: a console picture stretched to 128 × 64, the
    status at (130, 2), the name at (64, 32)) with **"PC 2"** to **"PC 4"** (`h_0aa82cee`, "Xbox %d")
    and **"Not Joined"** (`h_f5066a57`; FUN_000f32e0: nobody joined), and the session's name on the
    "%s" line at (200, 352), 330 × 20, right-aligned (`h_eb15d5be`, style `h_f28ce4f1`; FUN_000f31e0).
    A row nobody joined is disabled (FUN_000f32e0 clears its button's enabled bit, which the button
    hands to the row's items, 0x109a40 / FUN_000ffd60): its texts in their styles' disabled colour,
    100 100 100 at 200, and its picture in an item's default disabled colour, the same (FUN_000ee640,
    0xc8646464; a picture draws in its item's colour, 0x103530). The host's line and the session's
    name are enabled, in their styles' 153 209 251. The words are Reloaded's for the Xbox ones (D2,
    `play_multiplayer_menu.rs` `reloaded_words`); the console picture is the data's, an Xbox. A
    **join code** has its place under the session's name, at (200, 374) in the name's box and style,
    "Join code: <code>" (Reloaded's own place: the data has none), empty until #682 fills it
    (`BF_HOST_CODE=<code>` shows one there). A Select, B Back.
  * **Its keys**: A (START, a click on Select) opens the message box with Reloaded's "Network play
    isn't available yet: no one can join this session.", A alone, whose A brings the page back (a
    step back), with the select sound; the game's A goes on to JOIN with the peers that joined. **B
    steps back a page**, the session kept (DEATHMATCH RULES, SELECT SQUAD, or the campaign's SELECT
    MISSION, SELECT DIFFICULTY when its path passed the list): the game's B handler (0xf5d60) asks
    the host nothing there (it asks a client, "Leave System Link game?", whose A goes to the session
    list), and the menu steps back. **The session is up** from WAITING FOR PEERS' first opening (the
    game hosts as the page opens, 0xf51b0); from then **SELECT MISSION's B** (a match's) and **SELECT
    CAMPAIGN's B** (the campaign's) ask **"Leave the network game?"** (`h_e76f4da1`, "Leave System
    Link game?", in D2's words; 0xf5d60 for a host with the network on), A Accept and B Back: A ends the
    session and opens the main menu (0xf6050's answer 0xe3cedbb7: FUN_000f3f70, then FUN_000f3e30 with
    `h_f228042f`), here on MULTIPLAYER or CAMPAIGN, the entry the path began from, with the select
    sound (that entry is Reloaded's choice: the game opens `h_f228042f` on its first item, 0x100d10,
    and its main menu lists DEATHMATCH and SQUAD DEATHMATCH where Reloaded's has MULTIPLAYER); B
    leaves the page as it was.
    Before the session is up, those B's step back to SESSION NAME. **This differs from the ticket's
    text** (#788 said B on WAITING FOR PEERS asks to leave and A leaves to the panel): the code was
    followed. The game's status lines aren't shown, "Started session '%s'" (`h_f6daa12f`,
    FUN_000f50f0) and "Created and joined session: %s" (`h_e596a1f4`, 0xf51b0): no session is made; the
    log says `host: WAITING FOR PEERS for "<name>" (<mode>): no network yet, nobody can join (#612)`
    the first time and `host: left the session "<name>" (<mode>)` on leaving.
  * The mouse: SESSION NAME's keys (pointing selects, a click types), the legends (A, B) and the
    boxes' legends are targets.
  * Not footage-checked: no take shows a System Link screen (the epic's shot M3 wasn't filmed), so
    the pages are the records' and the code's; the disabled rows' colours and the host's console
    picture's pulse (its colours, its 1 s cycle, starting black) are the code's reading. Its block
    steps only while the page is shown: Reloaded draws WAITING FOR PEERS' box alone, so the block
    stands while the box is up, where the game's page, under its box, may go on stepping it (not
    traced).
  * **How it was checked** (#788, `BF_MUTE=1 BF_BACKGROUND=1`, a scratch `BF_SAVES_DIR` each run, the
    frames looked at): `BF_MENU_SCREEN=host_name` and `peers` shots with `BF_MENU_PICK=0|1|2` (the three
    modes' WAITING FOR PEERS are the same picture; `BF_HOST_CODE=K7Q2M9XA` adds only the code's line),
    and three walks with `BF_CAPTURE`, from the title back to the main menu:
    * deathmatch, `BF_MENU_FRAMES=420`:
      `a@0.5;down@1.5;a@2.5;a@3.5;down@4.5;a@5.5;a@6.5;type=LAN Party@8.0;erase@9.0;type=y@9.5;done@10.5;a@11.5;down@12.5;down@13.0;a@14.0;a@16.0;a@17.5;b@19.0;b@20.0;b@21.0;b@22.5;b@23.5;a@25.0`:
      SESSION NAME on "DEFAULT´s Game", typed over ("LAN Party", one character rubbed out and typed
      again), the rules page's two rows, WAITING FOR PEERS with "LAN Party", its box, B to the rules
      page and SELECT MISSION, the leave question (B, then again and A), the main menu on MULTIPLAYER;
    * squad deathmatch, `BF_MENU_FRAMES=360`:
      `a@0.5;down@1.5;a@2.5;down@3.5;a@4.5;down@5.5;a@6.5;a@7.5;done@9.0;a@10.5;a@12.0;a@13.5;b@16.0;b@17.0;b@18.0;b@19.5;a@21.0`:
      the default name taken, SELECT MISSION, the rules page, SELECT SQUAD, WAITING FOR PEERS, B back
      through them, the leave question's A;
    * the campaign, `BF_MENU_FRAMES=450`:
      `a@0.5;a@2.0;down@3.5;down@4.0;down@4.5;a@5.5;a@7.5;done@9.5;a@11.5;a@14.0;a@17.0;b@19.5;b@21.0;b@22.5;b@24.0;b@25.5;a@27.0`:
      CAMPAIGN TYPE's HOST SESSION, a new campaign (CAMP001) at STANDARD, WAITING FOR PEERS, B to
      SELECT DIFFICULTY and SELECT CAMPAIGN, the leave question (B, then A), the main menu on CAMPAIGN.

    Against main's build before it (379b727), the same presses gave the same frames
    (`capture_diff.py frames`) for a local deathmatch to its join page and back (with BOT SQUADS), a
    local squad deathmatch to its join page and back, the panel's JOIN SESSION box, the editor menu's
    CREATE LEVEL name typed, and the campaign path to its first mission, but for CAMPAIGN TYPE's
    frames, which differ by its words (D2: LOCAL PLAY, NETWORK PLAY, "one PC").

    After the review: `peers` shots at `BF_MENU_SHOT_FRAME=3, 17, 32, 47, 62` (1/60 s a frame) show
    the console picture black, half lit, at its own colours, half lit and black again; the
    deathmatch walk again differs from the first round's only in that picture's box on WAITING FOR
    PEERS' frames (the pulse, 15 frames each way at 15 fps), the local deathmatch walk and the editor
    walk not at all; and a walk typing 19 W's
    (`a@0.5;down@1.5;a@2.5;a@3.5;down@4.5;a@5.5;a@6.5;type=WWWWWWWWWWWWWWWWWWW@8.0;done@9.0;b@10.5`,
    190 frames) shows the name drawn smaller to fit the field and, standing selected after B from
    SELECT MISSION, its box with it, inside the panel.
  * Not checked: real keys, pad and mouse (`BF_MENU_PRESS` fills the same `Asked` they do), and the
    sounds heard (`BF_MUTE`; `BF_SOUND_LOG` lists them).
  * Test hooks: `BF_MENU_SCREEN=host_name` (SESSION NAME) and `peers` (WAITING FOR PEERS, the
    session up), `BF_MENU_PICK=0|1|2` hosting a deathmatch, a squad deathmatch or the campaign, under
    the profile in force's default name; `BF_MENU_PRESS`'s `type=`, `erase` and `done` drive SESSION
    NAME; `BF_HOST_CODE=<code>` shows a join code on WAITING FOR PEERS.
* <a id="join-session"></a>**JOIN SESSION** (#789, `play_join_menu.rs`, with `play_host_menu.rs`'s
  WAITING FOR PEERS and `play_text_entry.rs`'s keyboard; the product owner's D2, D3 and D5 on epic
  #784): the client's path from the mode's panel or CAMPAIGN TYPE, up to **WAITING FOR PEERS**, where
  it stops: the network is a stub (no sockets; #612 wires it), so nothing finds a session and no host
  answers. The game's sequences: DEATHMATCH TYPE's JOIN SESSION runs `h_fa89ed70`, SQUAD DEATHMATCH
  TYPE's `h_1e0bfe6b` and CAMPAIGN TYPE's `h_17106743` (D5), each the session list, WAITING FOR PEERS
  and JOIN.
  * **The session list** (`h_e5a73e1d`) from its record, as the code fills it every frame (the
    controller's update 0xf6560 runs the list's open again; its items' init 0xf49c0 calls FUN_000f0870
    for the title and FUN_000f1990 for the rows): the panel (`h_e462c760`), the typed title by the
    mode (FUN_000f0870: **DEATHMATCH SESSIONS** `h_174e6f92`, **SQUAD DM SESSIONS** `h_ebc8dad3`,
    **CAMPAIGN SESSIONS** `h_05707e91`), **"Searching for network sessions ..."** at (72, 100)
    (`h_e9a26c73`, "Searching for System Link Sessions ...": no code touches it, so it always shows)
    and, with no sessions, **"No network games currently available."** at (120, 200) (`h_17781b28`;
    FUN_000f1990 hides it when there are rows). The two lines have no style: the body font at 14
    points (the static text's constructor, FUN_00109f80) in an item's default normal colour, 180 180
    230, with no shadow (FUN_000ee640). Their words are Reloaded's for the System Link ones (D2,
    `play_join_menu.rs` `session_words`). The legends: **A Select** with rows only (FUN_000f1990),
    **B Back**, and Reloaded's **Y Enter Code** (D3) in the place and style of SELECT PROFILE's New
    Profile (`h_0955f252`, (312, 410), the icon font's D).
  * **The rows**: the list box (`h_0cf1c4b9`, (72, 134), 460 × 234) shows three, each the sub-menu
    `h_01ccac63` (460 × 60) centred in its 78-unit slot (0x102e60: rows at y 143, 221 and 299): the
    console picture (`h_ecc13de0`, 96 × 48), the session's name at (98, 2), the bar (`h_f3bb8e61`,
    stretched to 352 × 28 at (104, 30)) and the map's name at (110, 34) (FUN_000f17a0: the level's
    name from its record; Reloaded names a level list map by its title, `mp1` "Arena", `sdm_e40` "SDM
    Level 1 Estuary Showdown", and shows any other text as it is), the texts unstyled too, 180 180 230. **The picked row pulses**: its
    items are drawn in their colour block's colour, opaque black to opaque white and back, half a
    second each way, from black as the rows are made (the code's reading: 0x102e60 picks the row,
    which hands the selection to its template's items, FUN_000ff970; the row's update steps each
    selected item's block, 0x10071e; FUN_000ef3a0 draws a selected item in it; `animate`).
  * **Its keys** (the listbox's input, 0x102820): Up / Down step the row, held at the ends (the
    window moves only when the pick is pushed past one of its edges), with the move sound when the
    row changed and none at the ends (the press is taken, so no error sound either); A (START) on a
    row asks to join it (FUN_000f52f0) and opens WAITING FOR PEERS as a client, with the select sound;
    A with no rows gives the error sound; Y opens ENTER CODE with the select sound; B goes back to the
    panel on JOIN SESSION, or to CAMPAIGN TYPE on it, with no sound of its own (0xf5d60 has no case
    for the list). **Coming back to the list** (B from ENTER CODE, A on the client's box or on its
    leave question) is a step back, as B is: its title shows whole, with no clicks (FUN_000f0870 sets
    it only when its text differs). The box's and the question's A name the list to FUN_000f3e30
    (FUN_000f39c0 at 0xf3a49, 0xf6050's answer 0xf974b529 at 0xf6137-0xf613f), which finds it still
    open under WAITING FOR PEERS (the menu system's +0x30, 0xff420: the list's A opened the page over
    it, closing nothing) and closes the menus over it (+0x24, 0xff130) rather than opening it anew.
    Made the newest again, the list is re-activated (FUN_000fe6a0 runs its vtable +0x24, FUN_00101080:
    the sound bit set, the animations restarted) and its controller's +0x14 (0xf6700) **starts the
    search again** (FUN_001ef8f0, which clears the sessions found): the rows are made again, the first
    picked, its pulse from black. The mouse: each row's slot is a target (pointing picks it with the
    move sound, a click joins it), and so are the legends.
  * **ENTER CODE** (Reloaded's own page, D3; the game joins only from the list): ENTER NAME's record
    and keyboard as HOST SESSION's SESSION NAME draws them (`play_text_entry.rs`), with Reloaded's
    title **ENTER CODE** and line "Enter the session's join code". It takes **letters and digits
    only**, in capitals (`code_char`: no space, no dash, none of EXTRA ALPHA's accented capitals),
    **8 at most** (the ticket's proposal; #682 sets the codes' length); anything else, or a character
    past the eighth, gets the error sound. Its **SPACE and EXTRA ALPHA are off**, as nothing they type
    is taken (`play_text_entry.rs` `key_on`; Reloaded's own, the game's keyboard has every key on):
    their words in the keyboard style's disabled colour (`h_0000fa26`'s 100 100 100 200), the d-pad
    passing over them (down the column it starts from, along the row key by key: DONE, alone on its
    row, goes nowhere left or right) and no mouse target. It opens empty on the keyboard's first key,
    or with the code typed so far as B left it, its key too, so typing goes on from it (it doesn't
    stand selected: the first key adds to it). **DONE** with a code opens the message box with
    Reloaded's "Joining by code isn't available yet." and A alone, whose A brings the page back (the
    select sound; #682 sends the code and words its "wrong or expired code"); DONE with no code gives
    the error sound; **B** goes back to the list with the code kept.
  * **WAITING FOR PEERS as a client** (`h_e3366b5d`, `play_host_menu.rs` `draw_peers` with
    `Seat::Client`), as FUN_000f3520 fills it on a console the host hasn't admitted: **"PC 1
    (Host)"** (`h_0f2e162a`, "Xbox 1 (Host)", FUN_000f3240) under the host's console picture, which
    stands in its own colours (only the host's own picture is selected and pulses), the three rows
    "Not Joined" and disabled, the session's name on the "%s" line, the **A legend disabled**
    (FUN_000f3520 on a client, 0xf3757-0xf37a5: the legend `h_0499ce0b` found among the menu's items
    at 0xf376c, its enabled bit, +0x28 bit 1, cleared at 0xf379d and its vtable +0x24 run at 0xf37a2;
    only the host goes on), and **"Awaiting join notification from host."**
    (`h_15adf98f`, which FUN_000f32e0 puts on the status line) drawn with the page in the status
    line's place and look ((72, 378), style `h_f57d9843`: 153 209 251, a black shadow, the body font
    at 12 points). **The page makes no sound**: FUN_000f3520 clears the menu's sound bit (+0x66 bit
    0, at 0xf37a5) as the page opens (0xf4751) and every frame (0xf65a8), so its **title types in
    silently** (the typing text's click wants the bit, 0x10aa85: `play_campaign_menus.rs` `Quiet`),
    and its A does nothing (FUN_000f53a0 goes on only on the host). **B asks "Leave the network
    game?"** (`h_e76f4da1`, "Leave System Link game?", D2's words; 0xf5d60 on a client), A Accept and
    B Back: A goes back to the session list (0xf6050's answer 0xf974b529) with the select sound, B
    back to the page. **No host answers** a stub's request: after **3 s** on the page (Reloaded's own
    wait, `OWN_WAIT`; the game's client waits for the host's word with no limit found) the message box
    opens by itself, with no sound, with Reloaded's "Joining a network session isn't available yet."
    and A alone, whose A goes back to the list with the select sound, as a client the host turns away
    goes back to it, with a box over it (FUN_000f39c0: "The host has cancelled the session."). The
    log says `join: asked to join "<name>" (<mode>): no network yet, no host answers (#612)` and
    `join: no answer from "<name>" (<mode>): joining isn't available yet (#612)`; ENTER CODE's DONE
    `join: code <code> (<mode>): joining by code isn't available yet (#682)`.
  * Not footage-checked: no take shows a System Link screen (the epic's shots M4 and M5 weren't
    filmed), so the pages are the records' and the code's; the rows' pulse, its colours and its
    1 s cycle, is the code's reading.
  * **How it was checked** (#789, `BF_MUTE=1 BF_BACKGROUND=1`, a scratch `BF_SAVES_DIR` each run, the
    frames looked at): `BF_MENU_SCREEN=sessions` shots, empty (`BF_MENU_PICK=0`: B Back and Y Enter
    Code alone, the two lines in lavender) and with four sessions (`BF_MENU_PICK=1`,
    `BF_TEST_SESSIONS="Tex's Game,mp1;LAN Party,sdm_e40;Kev, the host,mp2;Fourth Game,Ice Palace"`:
    three rows, the first picked, its console picture, bar and texts black at `BF_MENU_SHOT_FRAME=3`,
    half lit at 17, white at 32, half at 47 and black again at 120, 1/60 s a frame), `join_code` and
    `join_peers` (`BF_MENU_PICK=2`) shots, and three walks with `BF_CAPTURE` and `BF_SOUND_LOG=1`:
    * deathmatch, no sessions, `BF_MENU_FRAMES=300`:
      `a@0.5;down@1.5;a@2.5;a@3.5;down@4.5;down@5.0;a@6.0;a@7.5;y@8.5;type=7k2q-9xhp42@10.0;erase@10.5;type=p@11.0;done@12.0;a@13.5;b@14.5;b@16.0;b@17.0;b@18.0`:
      the panel's JOIN SESSION, DEATHMATCH SESSIONS typing in, A refused (the error sound), ENTER
      CODE, "7K2Q9XHP" typed (the dash and the last two refused, the error sound), one rubbed out and
      typed again, DONE's box, its A back to the code, B to the list (its title whole), the panel on
      JOIN SESSION, the submenu and the main menu on MULTIPLAYER;
    * squad deathmatch with the four sessions, `BF_MENU_FRAMES=400`:
      `a@0.5;down@1.5;a@2.5;down@3.5;a@4.5;down@5.5;down@6.0;a@7.0;down@8.0;down@8.5;down@9.0;down@9.5;up@10.0;a@11.0;a@15.5;down@16.5;a@17.5;b@18.5;b@19.5;b@20.5;a@21.5;b@23.0;b@24.0;b@25.0`:
      Down to the fourth row (the window moves one row when the pick passes its foot), a fourth Down
      held there with no sound, Up inside the window, A on "Kev, the host": WAITING FOR PEERS as a
      client, its title typing in (frames 165-200), its box 3 s later, A: back on the list's first row
      (frame 223: the title whole, the row's pulse from black), "LAN Party" joined, B's question (B,
      then again and A), back on the list again (frame 313, its title whole), then B up to the main
      menu;
    * the campaign with one session ("Tex's Game,Ice Palace"), `BF_MENU_FRAMES=270`:
      `a@0.5;a@2.0;down@3.5;down@4.0;down@4.5;down@5.0;a@6.0;a@8.0;a@12.5;b@14.0;b@15.5`: CAMPAIGN
      TYPE's JOIN SESSION, CAMPAIGN SESSIONS, WAITING FOR PEERS, its box, back to the list (frame
      178, its title whole), CAMPAIGN TYPE on JOIN SESSION and the main menu on CAMPAIGN;
    * ENTER CODE's keys (after the review), deathmatch, no sessions, `BF_MENU_FRAMES=360`:
      `a@0.5;down@1.5;a@2.5;a@3.5;down@4.5;down@5.0;a@6.0;a@7.5;y@8.5;type=7k2q-9x@10.0;b@11.0;y@12.0;type=h@13.0;up@13.5;a@14.0;down@14.5;down@15.0;right@15.5;done@16.5;a@18.0;b@19.0;b@20.5;b@21.5;b@22.5`:
      "7K2Q9X" typed (the dash refused), B to the list and Y back, the code as it was (frame 182, no
      box under it), "h" typed on to "7K2Q9XH" (frame 192), Up from 1 over EXTRA ALPHA to U (frame
      200), A: "7K2Q9XHU", Down over EXTRA ALPHA round to 1 (frame 212), Down to A, Right to B (frame
      226), DONE's box, its A back to the code, then B up to the main menu. EXTRA and SPACE stand in
      grey throughout (`BF_MENU_SCREEN=join_code` too).

    The logs' sounds: the select sound on JOIN SESSION, A on a row, Y, DONE and the boxes' A; the
    move sound on each row or key changed and none at the ends; the error sound on A with no rows and
    on the refused characters; **no typing click on the client's WAITING FOR PEERS** (the squad
    deathmatch walk's log has the select sound after each join and nothing more until the box) and
    none as its box opens; **no typing click as the list comes back** from the box's A or the leave
    question's A (the squad deathmatch and campaign walks' logs: the list's line and the select sound,
    then the next press's sounds; its title whole). Against main's build before it (99ee79d,
    `capture_diff.py frames`), the same presses gave the same frames for SELECT SQUAD's walk (#786's
    recipe above, 290 frames), HOST SESSION's deathmatch walk (#788's, 420 frames) and the campaign
    path to JOIN CAMPAIGN (470 frames); after the review, on main f15043e's merge, HOST SESSION's
    deathmatch walk again gave the same 420 frames as main's build (f15043e), its SESSION NAME's keys
    all on; after the second (on main 7ac89e3's merge), the same 420 frames as main's build (7ac89e3),
    and #787's JOIN DEATHMATCH walk with a second pad (its recipe below, 390 frames) the same frames
    and `BF_JOIN_LOG` lines.
  * Not checked: real keys, pad and mouse (`BF_MENU_PRESS` fills the same `Asked` they do; the rows',
    keys' and legends' mouse targets weren't clicked), and the sounds heard (`BF_MUTE`).
  * Test hooks: `BF_MENU_SCREEN=sessions` (the list), `join_code` (ENTER CODE) and `join_peers`
    (WAITING FOR PEERS as a client of the list's first session), `BF_MENU_PICK=0|1|2` for a
    deathmatch, a squad deathmatch or the campaign, the selections behind them as JOIN SESSION
    leaves them (B walks back up); `BF_TEST_SESSIONS="<name>,<map>;..."` fills the list (none
    without it, as nothing finds a session until #612; a name may hold a comma, the map is after the
    last one; a level list file, `mp1` or `sdm_e40`, is shown by its title); `BF_MENU_PRESS`'s `y`
    opens ENTER CODE from the list and `type=`, `erase` and `done` drive it.
* **EDITOR** (#193, `play_menu.rs` `EDITOR`): the demo's own entry, not the game's. Its word
  and its description line ("Build your own maps: start a new one, open one you saved, or build
  on one of the game's levels, then play it with your squad.", since #309; #193's spoke of the test
  level alone) are the demo's text, drawn in the game's font, colours, outline, layout and
  animations as the others are, with their sounds (moving onto it, selecting it). It's the third
  entry, at 220 (see Layout). Choosing it opens **the map editor's menu** (#309,
  `play_editor_menu.rs`; #193's EDITOR went straight to the test map, which is now TEST LEVEL), the
  demo's own too, drawn as the MULTIPLAYER submenu is, from CAMPAIGN TYPE's items (the panel, the
  typed title, here EDITOR, the buttons with their descriptions beside them, the A and B legends;
  no heading bands), with four buttons: **CREATE LEVEL**, **LOAD LEVEL**, **IMPORT LEVEL** and
  **TEST LEVEL**. The first three are at CAMPAIGN TYPE's (80, 152), (80, 180) and (80, 208); its
  fourth, at (80, 280) under the SYSTEM LINK band, is moved up to (80, 236), the same 28 under the
  third. Their words and descriptions are the demo's ("Start an empty map: choose the size of its
  ground and the texture it's laid with, then build on it.", "Open a map you saved in
  the editor, to build on or to play. Saved maps can be renamed and deleted here too.", "Start from
  one of the game's levels, with its buildings, enemies, triggers and scripts, and build on top of
  it.", "The flat test floor with every weapon and pickup, to try things out and build on."). It
  opens on CREATE LEVEL; up and down move (round at the ends), A chooses, B goes back to
  the main menu on EDITOR. Each choice shows the LOADING screen while its map loads on a thread with
  the test map's data (`testmap::load_weapon_data`, as `--test` loads it), then opens the map editor
  on it in edit mode, as `--edit` does ([editor.md](editor.md), "From the front end"). Leaving the
  editor (Backspace twice, in edit mode or in play) comes back to this menu on the entry it was
  opened by, each screen's choices as they were (the size and ground, the saved map, the level).
  * **CREATE LEVEL**: SELECT CAMPAIGN's panel (game-options `h_e61ae053`) and its A and B legends,
    the typed title, the line "An empty map, with a ground of this size and texture in its
    middle." and three rows drawn as OPTIONS' rows are (PROFILE OPTIONS' grid and styles: the label
    right-aligned in its box, the value between the spinner's arrows on the selected row): **Map
    size**, the ground tool's sizes (16, 32, 64, 128, 192, 256, 384, 512, 768 and 1024 m a side, 64
    first; past 192 m since #693: [editor.md](editor.md), "The ground", "Big grounds"; the longest value,
    "1024 x 1024 m", fits between the spinner's arrows), and **Ground**, the test floor's checker or one of the ground tool's 139 ground
    textures of 50 levels ("Painting the ground"; listed in the front end the first time the screen
    opens, in about a second: meanwhile the row says "Listing...", A and a step of the ground are
    refused (the error sound) with the Select legend grey, and the ground chosen is kept for when
    the list is in: #309's review found a key pressed then put it back on the checker), each named
    `<level>:<n>` as `BF_EDITOR_GROUND`'s `paint` names it, and (#690, the product owner's ask)
    **Name**, the map's name, optional: "(optional)" with none, no spinner arrows, and while it's
    selected the keys line says "Optional. A: type the map's name; with none, Ctrl+S names it". Under
    the rows, the texture's picture beside four lines (the size and spacing, the level's title, its
    layer and repeat, the texture's hash; since #690 a row's pitch, 30, lower than #309's, under the
    Name row). Left and right step the size's and the ground's value round its choices (the change
    sound; on the Name row the error sound), LB / RB (Q / E) a level's textures at a time. A (or a
    click) on the Name row opens LOAD LEVEL's rename screen for it (ENTER NAME's keyboard, below,
    the same keys, characters and 40-character limit, the line "A name for the new map, or none: its
    first save names it then." over it, the name given so far to edit): DONE (Enter, START) takes it
    back to CREATE LEVEL on the Name row, B or Esc goes back with the name as it was. A name a save
    of the new map would ask about is refused in red over the keyboard, with the error sound, as the
    rename refuses one: another saved map's ("Another saved map is called "Fort"", any case), or one
    whose file holds another map or isn't a map file ("notes.json is there, and isn't a map file").
    Refusing it on the menu is the simpler of the ticket's two ways (the other, a Y/N at the first
    save, has a question wait in the session), and it leaves the first Ctrl+S nothing to ask. The
    name is checked again as A makes the map, so one taken since DONE (CREATE LEVEL "Fort2", B, LOAD
    LEVEL renames Fort to Fort2, back to CREATE LEVEL, A) is refused too: the keyboard opens on it with
    the refusal in red and the error sound, and no map is made. A run
    with no maps folder takes any name (its save will say there's no folder). Emptied, the map has
    no name, as before #690. Back from the editor, the Name row is empty again: the name was that
    map's. A on the other rows makes an empty map (the product owner's call in #309's review): the flat test
    floor bare, without TEST LEVEL's pillars, weapon rack, pickups and music (play.rs `bare_floor`;
    the log says "test map: a bare floor (#309): no rack, no pickups, no pillars, no music"), with a
    flat ground of that size in its middle, its points 0.5 m apart (1 m at 192 and 256 m, 2 m at 384 and
    512 m, 4 m at 768 and 1024 m: the finest spacing within the ground's 256 cells a side, #693; the
    line under the rows says it, "1024 m a side, its points 4 m apart"), laid whole with the texture
    (nothing with the checker), as the ground tool's New
    ground and a paint over all of it would make it; the status bar says "A new map: a 128 m ground
    of sdm_e10 ground". The map ends at the ground's edge, a drop with nothing round it (#674,
    [editor.md](editor.md) "The edge of a created map"; #309 had kept the floor's 200 m checker plane
    round it), and the start is the test map's: the map's middle, on the ground
    (Shift+F5 plays from there; the editor has no start point of its own to move). On a ground past
    192 m the map's own fog ends past the ground's far corners, so the whole map can be seen (#693,
    the product owner's decision: 1024 m, 400 to 1500 m; [editor.md](editor.md) "A big ground's
    fog"); up to 192 m it's the test map's 25 to 90 m as before. The music menu
    can still pick music for it. It's a map like the test map's otherwise: Ctrl+S saves it as
    `test map <n>`, the file saying `"bare": true` ([editor.md](editor.md), "The file"), so LOAD
    LEVEL, `BF_TEST_MAP_FILE` and the level tool's Load open it bare again. Named (#690), the name is
    the map's own from its first frame: the status bar says "A new map, "Castle": a 64 m ground of
    sdm_e40 ground", the level tool "now: flat (the map "Castle")" and "Save as "Castle" (Ctrl+S)",
    and Ctrl+S writes `Castle.json` without a question ([editor.md](editor.md), "From the front
    end").
  * **LOAD LEVEL**: the maps folder's saved maps (#188, [editor.md](editor.md) "Saving and loading a
    map": the level tool's list, by name in any case: a file's top-level `name`, else its file name,
    never a `name` within it, a light's or a placed thing's, which #188's listing had taken when the
    top level had none) in SELECT CAMPAIGN's listbox (six rows, the
    picked one selected with its echo; scrolling, its arrows dim with nothing more that way; the
    wheel scrolls it too; Up / Down stop at its ends and do nothing with no rows, with no sound, as
    SELECT CAMPAIGN's, #797), the folder on the line over the list, the map picked's level and file
    under it ("On SDM Level 5 Battle of Bulgar (sdm_e34); file Dunes.json"). A loads it: its level
    behind LOADING, then the file on it, as `BF_TEST_MAP_FILE` loads one. A file that can't be read,
    or whose level the level list hasn't, is refused on the line over the list in red (game-options'
    error text, style `h_f5821895`) with the error sound ("Lost level" not loaded: no level
    zz_nowhere), on one line (cut with "..." where it's longer: a longer one had wrapped onto the
    list's up arrow); the line goes back to the map picked's when the pick moves. With no saved
    map the Select, Delete and Rename legends are grey. **X** (the pad's X, the Delete key on the
    keyboard; not R, which #309 had taken too: the product owner's call; the legend is SELECT
    CAMPAIGN's Delete Campaign's, saying Delete, with the pad's X glyph: the front end's legends
    show the pad's buttons alone, and a keyboard's DEL waits for #461's legends that follow the
    device) asks **"Delete the saved map "<name>"? Y/N"** in the game's message box
    (`h_0ec41ef2`: its frame, "Attention", the string table's Yes and No on its A and B legends),
    alone on the screen as the Video tab's "Keep these settings?" is; A or Y deletes the file
    ("Deleted the saved map "Castle"" over the list), B or N leaves it. **Y** (the demo's Rename
    legend beside Delete) renames it: ENTER NAME's screen (`h_e37b5c35`: its typed title, keyboard
    and legends, the keys as on the campaign's name: the d-pad and A, EXTRA ALPHA, SPACE, BACK, DONE)
    with "A new name for the saved map "Dunes"" over the map's name to edit, DONE selected; the
    keyboard's letters type, Backspace takes one off, Enter or DONE (or the pad's START) takes the
    name, B or Esc goes back with the map as it was. The rename, and CREATE LEVEL's Name row, which
    opens it, take the characters the field can draw and no others (#794, [HOST SESSION](#host-session)'s
    rule, `field_char`), from the PC's keys as from the on-screen ones: a dash, a comma, `!`, `&` or a
    lower-case accented letter adds nothing and gives the error sound, and the apostrophe is taken and
    drawn as `´`, the name keeping it. (A map that already has such a character in its name, from its file
    name or the level tool's Save as, still shows the missing-character box there until it is erased.)
    A name is refused in red on the line over it,
    with the error sound: none ("A saved map needs a name"), one another saved map has in any case
    ("Another saved map is called "Fort""), or one whose file holds another map or isn't a map
    file (#188's Save as rule: "notes.json is there, and isn't a map file"). Else the file is
    written again under the new name's file name, its top-level `name` value changed and every
    other byte as it was (its layout, its members' order, what the demo doesn't read), then the old
    file taken away. A file with no top-level name (listed by its file name) is moved as it is when
    the new name's file name says it ("plain" renamed "Field": `Field.json`); a name its file name
    wouldn't say is refused, saying so ("Its file has no name in it: "Fort #2" would be listed as
    "Fort _2"": `file_name` makes `#` a `_`), where #309 had moved it to a file the list showed
    under another name (and, for a file whose only `name` was a light's, reported a rename the
    list didn't show). A file that can't be read is refused by its file name ("broken.json isn't
    JSON at line 1, ..."). 40 characters at most. Both act only on a file of the maps folder that
    is still one of its saved maps: `BF_MAPS_DIR`'s in a test run, and a run without it lists none
    ("No maps folder in this run: BF_MAPS_DIR names one.").
  * **IMPORT LEVEL**: the game's levels (the level tool's list but the test map: the squad
    deathmatch maps, the deathmatch arenas, the missions' zones, each by its title, with its zone
    in brackets after it where two levels share the title, as a mission's zones do), in the
    same listbox (with the same silent ends, #797), the level's kind and zone under it
    ("A mission's zone: m05_x"). A opens the
    editor on that level with everything of it (its ground, buildings, enemies, triggers and
    scripts), as the level tool's switch opens one: an arena alone, as the switch plays it. Built
    on, it saves as a map on that level (#188).
  * **TEST LEVEL**: the flat test map, as #193's EDITOR opened it.
  * Keys and the pad as on the other screens (arrows / WASD / d-pad, Enter / Space / A, Esc /
    Backspace / B, START selecting), LOAD LEVEL's X and Y as above. The mouse points at and clicks
    the entries, the list's rows and arrows, CREATE LEVEL's rows and spinner arrows, the rename's
    keys and every legend (the question's Yes and No too): pointing selects (the move sound), a
    click selects and chooses. LOAD LEVEL's rows go by clicks alone (#309's review: its row targets
    fill the list right over the legends, so the pointer crossing them on its way to Delete or
    Rename moved the pick, and those acted on another map than the one chosen): pointing at a row
    does nothing, a click on another row picks it (the move sound), a click on the picked row (or
    the Select legend) loads it. IMPORT LEVEL's rows, with no legend that acts on the pick but
    Select, still pick as the pointer moves. On the rename a key held down types once (the
    keyboard's repeats aren't read: Backspace takes one letter a press too; a Y held from opening
    it had typed a "y"). The sounds are the other screens': move, select, change, error, the
    title's typing clicks, the slide as the menu opens.
  * A session opened from it has no match's rules (`Rules::default()`: no limits, no bots, no
    squads of SELECT SQUAD's). #193's session was handed the MULTIPLAYER screens' rules, which the
    test map never reads but a multiplayer level imported would have played by.
* **The campaign path** (#226, `play_campaign_menus.rs`): CAMPAIGN TYPE, SELECT PROFILE, SELECT
  CAMPAIGN, ENTER NAME, SELECT DIFFICULTY and JOIN CAMPAIGN, drawn from their game-options menus
  in the game's font records with their own animations; START on JOIN CAMPAIGN starts the campaign
  taken at the difficulty chosen (its zone's movies, LOADING, the zone): a new one on the tutorial, a
  saved one at the mission and zone SELECT MISSION took (#742), or where it resumes at when the list is
  passed. JOIN CAMPAIGN's character spinner lists the zone's available squad members (the
  session's +0xf4: FUN_00080f20); the extra marines that fill its missing members' places
  (FUN_00080ff0, the V-squad) are reserved for co-op players 2-4, not this single-player choice
  (Reloaded's own; co-op's character selection isn't offered yet); Left / Right, the wheel or a
  click on the spinner's arrows scroll them, and
  START begins as the selected one
  (`Campaign::start`'s `last_character`). Since #741 SELECT CAMPAIGN lists the saved campaigns, opens on
  the last one played and deletes with X (its question in #744's message box `h_0ec41ef2`), and ENTER
  NAME's DONE makes the campaign's file (a refusal in the same box, a name a profile has among them, #774),
  and both ENTER NAMEs take the PC's keys ([ENTER NAME takes the PC's keyboard](#enter-name-keys), #878):
  [campaign.md](campaign.md) "Saved campaigns", [saves.md](saves.md). **The two lists stop at their ends with no sound**, as the game's
  listbox does (its input 0x102820, #797, `step_listbox`): Up / Down step the row with the move sound,
  and at the top or the bottom, or with a list of one row, the press is taken and nothing moves or
  plays (0x102e60 holds the index, as only the listbox's constructor, 0x102747, writes its wrap byte, so
  it stays 0; the move sound is sent only when the index changed, 0x10296c). Before #797 they played the
  error sound there, as the buttons and rows of the other screens did until #950. Checked with `BF_SOUND_LOG` on
  a walk past both ends of the lists (the error sound 8 times before, never after; 6 move sounds both
  times) and of the editor's LOAD LEVEL and IMPORT LEVEL (4 before, none after; 6 both times), and by the
  test `a_listbox_is_silent_at_its_ends`. Each screen and what it
  draws; SELECT MISSION is #742,
  QUICK CAMPAIGN and RESUME LAST are #743 (tests when CAMPAIGN TYPE opens, disabled style and error
  sound; A creates a quick campaign or resumes the last one directly): [mission.md](mission.md),
  [campaign.md](campaign.md) "Saved campaigns". SELECT PROFILE's own (#744): the made
  profiles in its list, New Profile (A on its row, or Y) through ENTER NAME (h_105c24bb) and PROFILE
  OPTIONS (h_edfe1721, drawn as a page of the OPTIONS screen below, `play_settings_menu.rs`
  `PROFILE_TAB`), Delete Profile (X) and the refusals in the message box: the table in
  [mission.md](mission.md), the profiles themselves in [saves.md](saves.md) "Player profiles". X reaches
  the path on SELECT PROFILE and SELECT CAMPAIGN, Y on SELECT PROFILE (play_menu.rs `input`;
  `BF_MENU_PRESS`'s `x` and `y`). The keyboard's DEL does the same as X there
  (`play_menu.rs` `delete_as_x`: Delete Profile / Delete Campaign on SELECT PROFILE and SELECT
  CAMPAIGN; the editor menus keep their own delete; `BF_MENU_PRESS`'s `delete`). The mouse works on every screen of the path (Reloaded's
  own; the game has none): pointing at a button, a list row or a keyboard key picks it (the move
  sound), and a click picks it and acts as A there (a button, a row, SELECT MISSION's middle
  picture, JOIN CAMPAIGN's first quadrant); a click on a list's arrow steps it, on SELECT MISSION's
  side pictures or arrows scrolls the carousel, on JOIN CAMPAIGN's spinner arrows scrolls the
  character spinner (the rest of the first quadrant joins), on the message box's Accept or Back
  answers it, and on a legend does its button (A Select, B Back, X Delete when the legend is lit,
  Y New Profile). The wheel scrolls SELECT MISSION's carousel and JOIN CAMPAIGN's character spinner too (up
  previous, down next, wrapping, with the scroll sound). The targets and the pointer's handler are `play_campaign_menus.rs`
  `Target` and `point` (play_menu.rs `Item::Campaign`).
* <a id="enter-name-keys"></a>**ENTER NAME takes the PC's keyboard** (#878; New Profile's and New
  Campaign's, `play_campaign_menus.rs` `keys_input`), beside the on-screen one, the d-pad and the mouse,
  which work as before:
  * The keys type what their caps give on the player's layout, upper-cased, as the on-screen keys give
    capitals alone (`play_text_entry.rs` `capital_char`), and held to the characters the field draws
    (#794, `field_char`). Space types a space (it doesn't press the selected key), but not as the first
    character; W, A, S and D type their letters, and the arrows still move the selection. Backspace takes
    a character off, the whole name while the default stands selected; Enter is DONE and Esc is B. The
    pad's START presses the selected key, as before (DONE, as the page opens).
  * **No name starts with a space**, as the game's SPACE adds one only after a character (FUN_0010d9d0,
    0x10dab5-0x10db2d; the error sound, menu_error). On a default standing selected the on-screen SPACE
    clears it first, as A on any key but DONE and EXTRA ALPHA does, and adds nothing; the PC's leading
    spaces are dropped (`type= a` types `A`), and a Space alone leaves the default as it was.
  * The first key typed replaces the selected default. The longest is 12, and the sounds are the on-screen
    keys': the select sound for a character or a Backspace, the error sound for a character the field can't
    draw, for a first space or with no room left. DONE refuses the same names, a name the other kind has
    among them (#774: a profile's for a new campaign, a campaign's for a new profile, in any case;
    [saves.md](saves.md)).
  * A key held down types once (the keyboard's repeats aren't read), one held with Ctrl types nothing, the
    key that opened the page doesn't type, and what is typed while the page isn't up never reaches the name.
  * Test hooks: `BF_MENU_PRESS`'s `type=`, `erase` and `done` drive ENTER NAME too (with `BF_MENU_SHOT`,
    `BF_MENU_SCREEN=name` is the campaign's, and `y` on `BF_MENU_SCREEN=profile` New Profile's). A recipe
    for a capture is below.
* **SELECT PROFILE from OPTIONS** (#771). The game's OPTIONS menu (`h_fdbbd519`) has a PROFILE OPTIONS
  button (`h_10905353`) whose script runs the sequence `h_f337967a`: SELECT PROFILE, then PROFILE OPTIONS.
  Reloaded's OPTIONS has it as the PROFILE tab's one row ("Profiles:", the game's words `h_f9d3643f` as its
  value and `h_faf7819e` under it), which opens SELECT PROFILE (`open_profile_list`, `Path::options`):
  * **The list has no built-ins**: the made profiles and "New Profile" (the OPTIONS controller fills it
    with FUN_00101a30's second argument 0, at 0x105e90; `todo/settings-epic/` take01b, on a disk with no
    profile: "New Profile" alone). It opens on the row last acted on there (A, Y, X, or a new profile's
    DONE), else on the profile in force's where it has a row, else the first: the game keeps that row's id
    in its OPTIONS controller for the run (read from the code, not filmed). The stats panel, the legends A
    Select, B Back, Y New Profile, X Delete Profile and the delete question are the campaign path's.
  * **A edits the row's profile** in PROFILE OPTIONS (FUN_001050a0) and takes none: the profile in force,
    the last profile and the character cheat stay as they are. New Profile (A on it, or Y) goes through
    ENTER NAME to the new profile's page, again without taking it.
  * **PROFILE OPTIONS' A saves** that profile's five options ("Saving..."; its file alone) and its **B drops**
    the changes; both come back to the list on that profile (FUN_00105110 closes the page only when the save
    succeeds, a failed one says why in the box; `todo/settings-epic/` take03 105 s and 123 s).
  * The list and its pages are inside OPTIONS: what the Video tab's rows staged and A never tried (Window Mode,
    Resolution, Monitor) stays until OPTIONS itself is left.
  * **B** goes back to OPTIONS on the PROFILE tab, its title whole. Over the paused game the row is there with
    "Profiles are edited from the main menu's OPTIONS." (Reloaded's own words) and A gives the error sound.
    The tab's X legend is grey: there is nothing on it to reset.
* **OPTIONS** (#507, Settings 2 of the settings epic #8: `play_settings_menu.rs`). The main
  menu's OPTIONS (the game's word, `h_1eb07ca1`) opens the demo's settings screen, with the select
  sound alone. Its rows read and write `Settings` ([settings.md](settings.md)): a change applies
  and is saved at once, and Back only leaves, to the main menu on OPTIONS. The research and the
  measurements are `todo/settings-epic/507-spec.md` (takes 01-03 of the game's OPTIONS, AUDIO
  PREFERENCES and PROFILE OPTIONS pages) and the code's rules the analyst's `507-code-answers.md`,
  which wins where the two differ.
  * **Two hosts, one screen** (#514): the pause menu's SETTINGS row opens this same screen over the
    paused game ([play/pause-menu.md](play/pause-menu.md) "The items", `play_pause_settings.rs`). So
    the screen's code is the host's to place and clock: `options::open` gives a page (tab, row, first
    row shown), `options::input` takes one frame's presses for a page and says when Back left it,
    `options::build` lays it out in any 640 x 480 node, `options::Frame` keeps its colours and clocks,
    and play_campaign_menus.rs `Animations` types its title. The front end hosts it in its screen on
    the menu clock (`Menu::options` is its page); the paused game in the pause menu's root over the
    window (4:3 at the window's height, the cursor read for that by `options::Fit::Game`) on the pause
    menu's clock. Both read the keys with `read_keys` (play_menu.rs: the front end's key and pad
    mapping, one function for the two), and every menu sound is a `MenuVoice`, which plays through
    the pause menu's sound pause. The front end's frames are the same as before (#514's regression
    run: 230 of 230 against main's).
  * **The game's**: OPTIONS' (`h_fdbbd519`) panel `h_e462c760`, its typed title "OPTIONS"
    (`h_08e79db2` at (90, 50), style `h_189b1ae9`) and its legends A Select (86, 410) and B Back
    (242, 410); PROFILE OPTIONS' (`h_edfe1721`) row grid: a label right-aligned in (80, y) 200 × 20
    (style `h_f0430e46`, body 14), its control in (300, y) 180 × 20 (style `h_f6c52bd1`),
    y = 130 + 30 k, six rows above the description line (74, 308) 456 × 64 (style `h_15405823`, body
    12, 153 209 251), and the X legend "Reset to defaults" (400, 410).
    * **The slider** (FUN_00109bd0): twenty segments (180 − 76) × 0.05 = 5.2 wide, 4 apart, the
      box's height; segment i lit while i × 0.05 is under the value by more than 1e-6 (0x109d68,
      0x3a4fb8). Lit 140 140 180 255, unlit 60 60 80 255; on the selected row both run to 200 200
      220 100 and 90 90 110 160 and back, 0.5 s a way (FUN_000b2070's colour blocks, restarted
      when the row is selected: 0x109ec0). The Xbox blends those alphas in the stored (sRGB)
      values, so the segments are drawn whole in the colour that blend gives over the panel
      (21 68 114, measured between take02's segments, 14.0-18.0 s): the lit bar dims to 91 120 156
      at the trough (take02 16.53: 95 119 153) and the unlit to 64 82 111 (17.6, near its trough:
      64 81 111). Bevy's own blend, in linear light, had the lit trough at 134 147 184, hardly
      below the peak (#507's review). The limits of one fixed panel colour (#507's third review):
      the movie behind the panel moves it ±5-15 levels under the bar (and it is about 10 levels
      brighter at the bar's left end), which the game's segments show through at their alpha;
      the demo's are opaque, so they don't shimmer with it. **The panel darkens down the page**:
      take02's second slider (Music) has 15 57 107 under it, the first (Sound FX) 21 68 114, so
      with one colour for the four AUDIO rows of #508 the fourth's lit trough was 19 levels too
      bright in green. The colour is by the row's slot on the screen now (`PANEL`, one for each of
      the six rows a tab shows: the slots 0 and 1 are take02's, 2 to 5 a fit from the steps
      between the slots of the demo's own panel, the same texture over the same movie, labelled so
      in its comment). Blending the segments over the panel in the stored (sRGB) values as they are
      drawn (a material of their own) would settle the rest: a possible follow-up.
      Left / Right step 0.05 within 0-1,
      the change sound `h_1dffc5a1` each step; at an end nothing happens and nothing plays
      (0x109e20 doesn't take the press). take02: 20 lit at 1.0, 10 at 0.5, 1 at 0.05, none at 0.
    * **The text-spinner** (0x10c410): the value centred in the box, on the selected row the
      style's arrow `h_158f87c1` at its own 32 × 32 at the box's left end and mirrored at its right
      (their colour block restarted on selection: 0x10c600). Left / Right step round the values
      both ways (FUN_0010c7d0), the change sound when the value changed. A toggle is an ON / OFF
      spinner (the game has no checkbox).
    * **The rows' colours**: the selected row's label and value pulse between color-selected and
      half of it, a cycle a second (FUN_000b2110), the others stand in color-normal (FUN_000ef3a0);
      a row's pulse carries on when it's selected again (0x10071e). The screen opens with every
      pulse at its peak and the first row selected (0x100d10).
    * **Up / Down** wrap round the rows with the move sound `h_ed2b5e99` (0x100250 through
      FUN_000ffca0 / FUN_000ffc40: every menu's list wraps). **A held direction repeats** on the
      menu's one timer (FUN_000ffeb0 from the input 0x100510): a step in the press's frame, then
      waits of 0.25, 0.225, 0.2 … 0.075 and 0.05 s from then on (0.25 − 0.025 n, at least 0.05),
      the timer set to the wait, not added to; nothing held resets it, and a direction changing
      keeps the pace. A tab's opening resets it too, as each of the game's pages is a menu of its
      own whose constructor (FUN_000ff7b0) zeroes the timer (the front end's other screens run it
      too since #882: "A held direction" below). A full sweep of the slider takes
      2.135 s in the game, 2.27 s at a capture's 15 frames a second (each wait ends on a whole
      frame).
    * **X** resets every row of the tab at once, with no question and no sound, the selection
      kept and nothing sliding (0x1063b0; take03 93.7-94.1).
    * **The description line** follows the selected row (and a spinner's value: FUN_00104fd0) and
      swaps at once; it fades in only as the screen (or a tab) opens, its colour run up from black
      with its alpha over 0.5 s (the color-anim `h_17494bb2`, below).
    * **The title** types at 0.125 s a letter, its first at +0.125 s, and each letter clicks
      (FUN_0010a880 sends `h_f97ceaf0`: the sound `h_f3a5b12b`; seven clicks for "OPTIONS").
    * **B** has no sound of its own: the main menu's opening sounds play as it comes back
      (take02 91.4).
  * **The demo's own** (the product owner's decisions D1-D8 in the spec, 2026-12-06):
    * **The tabs** (D2, D6, D8). The game goes a page deeper (its OPTIONS page lists PROFILE
      OPTIONS, AUDIO PREFERENCES ...); the demo has one screen with a strip of tabs at (80, 100),
      20 units apart, in OPTIONS' button style `h_ea5acf71` (body 14, normal 30 110 150, selected
      215 236 251, a black shadow), the open tab selected with the select-anim's echo, the strip
      fading in with the screen; the echo carries on from where it was when the screen is made
      again for a change of row or value. The words are the demo's: AUDIO, VIDEO, GAMEPLAY, CONTROLS,
      LANGUAGE, and Reloaded's GAME FILES (#801) and PROFILE (#771). A tab without rows isn't shown, nor the
      strip with fewer than two: today AUDIO (four volumes), VIDEO (six rows, #509), GAMEPLAY (six rows, #510),
      GAME FILES (two rows: Game Folder, the folder the game's files are read from, and A to copy them from the
      disc into another through the first-run setup's pages, over the menu, [setup.md](setup.md) "OPTIONS'
      Game Folder"; and Check for Updates, ON / OFF, #770: "A newer release" below) and PROFILE (#771, last so
      the others keep their places: the game's PROFILE OPTIONS, "SELECT PROFILE from OPTIONS" above). The strip
      has room for five tabs' words, so GAME FILES' two rows and PROFILE's one move to other tabs (or the
      words shrink) before CONTROLS and LANGUAGE get rows. Q / E (the pad's LB / RB) open the tab before or
      after,
      round, with the move sound: the rows swap at once, the first row selected with its pulse at
      the peak, the description fading in again, the title not typing again.
    * **The value beside a slider** (D3): "50%", left-aligned at x 488 on the row, in the control's
      style and the row's colours (the game shows no number). The sensitivity sliders' (#510) is the
      factor, "x1", "x1.2", "x0.12": two decimals at most, the longest words ending inside the panel
      (its dark inside ends at about 537; "x0.125" ran onto the frame in a capture, which is why the
      mouse's steps are 1, 1.2, 1.5 ... and not the preferred numbers 1.25, 3.15 ...).
    * **A step always lands on the grid** (#510's tester; `slider_step`): from a value on a twentieth the
      next one (13 / 20, so the file says 0.65 and not the sum 0.65000004); from a value between two,
      which a hand-edited file can hold (`look_sensitivity = 0.33`), the next twentieth that way, 0.35
      up and 0.30 down. The game adds 0.05 to the float as it is (0.33 would go to 0.38, written as
      0.38000003); the snap is the demo's own. Mouse Sensitivity's slider does the same through its
      table: a file's factor between two steps (x1.05) stands between its neighbours by ratio
      (`mouse_position`), shows as itself, and a step goes to the table's next step that way (x1.2 up,
      x1 down), `mouse_factor` giving the factor of a place back.
    * **A** (D1): on a spinner it steps on (round, the change sound), on a slider it gives the
      error sound `h_e47668bc`. The game has neither: its A is Accept on every row (the label
      button's FUN_00109660, the controller's FUN_00106020: the page's changes kept and the page
      closed, the select sound `h_e6b8bf54` once), and its options pages never play the error sound.
    * **One Back** (the PO's rule): every change is kept and saved at once. The game's A keeps a
      page's changes ("Saving..."), its B throws them away (0x1060d0; take02 91.38). **The one question is
      the Video tab's** (#509): Window Mode, Resolution and Monitor only stage their choice on Left and Right
      (the window doesn't move, nothing is saved), and A on any of them applies the three and asks "Keep these
      settings?" in the message box `h_0ec41ef2` (the pause menu's confirm box, `play_endmenu.rs` `confirm_box`:
      frame, "Attention" title, legends A Accept / B Back, redrawn by `keep_box` in this screen) with a 15 s
      countdown shown by the second: A keeps (the three go into `Settings`, saved), B or the countdown's end
      puts the old window back. While the box is up it takes the input and draws alone. VSync, Frame Cap and
      Brightness apply and are saved at once, with no box. Details and what the window does: [settings.md](settings.md)
      "The Video tab".
    * **R** for X on the keys (D5), and the right mouse button for Back.
    * **AIMING's descriptions** (D4): "Move the mouse up to look up." / "Move the mouse up to look
      down.", while AIMING turns the mouse's look; the game's, `h_145ef4b6` / `h_f6d84412`, speak of
      the right thumbstick (#154).
    * **The main menu's OPTIONS line**: "Change audio, video, gameplay and control settings." The
      game's, `h_fb1175b6` "Create and edit profiles, view profile stats, or download new
      content.", is about its profile pages.
    * **A tab of more than six rows** scrolls a row at a time past an edge (the other end at once
      after a wrap), marked by the game's listbox arrow `h_1cc0d333` at half its size at the rows'
      left edge (not centred above and below as the listbox has it: the tab strip and the
      description are in the way). **No tab has seven rows yet**: Gameplay's are exactly six (#510;
      its Subtitles row waits for #382), so the scrolling and the marks were checked with two rows
      added for the capture and taken out again (the section below).
    * **The mouse** (none under `BF_BACKGROUND`): pointing at a row selects it (in a frame the
      cursor moved, so a still cursor doesn't fight the keys), a click on a spinner's arrow steps it
      back or on (on its value: on), a click or a drag on a slider sets it (the segment under the
      cursor, or the gap after it, lit with those before it: `slider_at`), hovering a tab shows it in
      the selected colour and a click opens it, a click on a legend does its button's action, the
      right button goes back, the wheel scrolls a tab with more rows than fit. The hit boxes are the
      data's (a row x 80-480, the legends their items' boxes).
  * **The rows** are `TABS` in `play_settings_menu.rs`: a `Row` is a label (`Say`, the game's
    string or the demo's words), a control (`Control::Slider { get, set, show }` or
    `Control::Spinner { choices, get, set }`, the getter and setter on `Settings`) and its
    descriptions (one, or one per spinner value). Settings 4-8 (#509-#513) add their rows there.
    Today, AUDIO (#508: the volumes are live, [settings.md](settings.md)): **Master Volume** (the
    demo's own: "Master Volume:" / "Increase or decrease the volume of everything."; the game has
    no master), **Sound FX Volume** (AUDIO PREFERENCES' first row: label `h_f8ae19b4`, description
    `h_18af5380` "Increase or decrease sound effect volume."; `Settings::sound_effects`), **Music
    Volume** (label `h_1c102f8f`, description `h_1dab957f`; `Settings::music`) and **Speech
    Volume** (the demo's own: "Speech Volume:" / "Increase or decrease the volume of voices."; the
    game's Sound FX slider sets speech too); VIDEO (#509, six rows, all the demo's own words; the game
    has no video option: its picture was a TV's), a row's `Control::Video(Field)` for the three that
    come from the window and the monitors and a plain spinner or slider for the others: **Window Mode:**
    (WINDOWED, BORDERLESS, FULLSCREEN), **Resolution:** (a window's sizes that fit its monitor, the
    monitor's video modes in fullscreen, the monitor's own size in borderless: "1280 x 720"), **Monitor:**
    (AUTO, the default, then "1: DISPLAY2" and so on, cut with "..." to stay between the arrows; AUTO can be picked
    again after a monitor), **VSync:** (the ON / OFF spinner with a
    description for each word; `Settings::vsync`), **Frame Cap:** (OFF, "30 FPS" ... "240 FPS";
    `Settings::frame_cap`, stepped through `video::cap_step`, which also lists a file's odd number) and
    **Brightness:** (a slider of twenty steps shown as 0% to 200%, 100% in the middle with ten segments
    lit, `Settings::brightness` 0 to 2; the 3D view only). The first three's description has a second
    line that says what A does (try the choices; or keep the one choice that moves nothing, AUTO for the monitor the
    window is on, with no box). X puts VSync, Frame Cap and Brightness back and stages the window's three
    at the defaults, asking as A does if they differ from the window; Back drops a choice that was staged and
    never tried (`Video::forget_staged`), so the rows show the window when the screen opens again, and the rows
    follow a window the player drags to another monitor or pulls to another size while nothing is staged
    ([settings.md](settings.md) "The Video tab"); and GAMEPLAY (#510, six rows; [settings.md](settings.md)):
    **AIMING** (PROFILE OPTIONS' first row: label `h_046fc94b`, STANDARD `h_19b09350` / INVERTED
    `h_fb3623f4`; the profile in force's `Settings::profile.aim_invert` since #744, changed here at once
    under the profile's rule: saved into a made profile with "Saving...", DEFAULT and INVERTED swapped on a
    built-in, [settings.md](settings.md) "The profile's options"; the pause menu's own AIMING row, the same
    value written when that menu closed, went with #760, so this row and PROFILE OPTIONS are where it is set,
    from the pause menu by its SETTINGS), **Look Sensitivity** (PROFILE OPTIONS' fourth row: label
    `h_f4ca164e`, its slider `h_ee20d49a`, description `h_127d0b7f` "Increase or decrease look
    sensitivity."; the profile in force's `Settings::profile.look_sensitivity` 0 to 1, default 0.5 (refused
    with the error sound on DEFAULT and INVERTED, #744), the number beside it the pad's look
    factor, the value + 0.5 (FUN_001e7a40): x0.5 to x1.5; **it is the pad's: nothing turns the view by it
    until the pad's play lands (#154), so moving it changes nothing in play today**), **Mouse Sensitivity** (the demo's own: "Mouse Sensitivity:" / "Increase or decrease
    mouse sensitivity."; `Settings::mouse_sensitivity`, a slider of twenty-one steps through
    x0.1 0.12 0.15 0.2 0.25 0.3 0.4 0.5 0.6 0.8 **1** 1.2 1.5 2 2.5 3 4 5 6 8 10, x1 (today's feel, 0.004 rad
    a pixel) in the middle with ten segments lit: a fit, each step a fifth to a third more than the one
    before; a file's value between steps (x1.05) stands between its neighbours by ratio, shows as itself,
    is kept until the slider moves and then steps to the table's step next that way; read every frame by
    the mouse look and the turret gun), and three ON / OFF spinners (the game's
    ON `h_fd00984f` and OFF `h_e064fd71`, in the order of its Controller Vibration spinner) with the
    demo's own words and a description for each value: **First-Person View** (`Settings::first_person`:
    the view the demo starts in, at once when it changes; P still switches it in play,
    [play/first-person.md](play/first-person.md)), **HUD** (`Settings::hud`: the HUD is on or off for a
    level as it starts, so a change comes with the next level; `BF_NO_HUD` still wins; its description
    names what OFF hides, the radar, bars, weapon and item boxes, messages, cash, turret rings and title
    card, and says that **the Squad Command menu, the item list and a turret's controls still show**:
    the first two pause the game, so they are made with the setting off and the item box shows with
    its list; the turret's "[A] to disconnect" row is a hint line, which stays, #478) and **Help Line**
    (`Settings::help_line`: the controls panel's start state, which H toggles; the panel is the test
    map's, `--test`, [play/test-map.md](play/test-map.md), and the description says so). X resets the
    tab's six to the defaults. **Subtitles** (`Settings::subtitles`) has no row: it waits until #382
    has subtitles to show. A
    slider moved changes the voices that are playing within the frame, the menu's own music (the
    Music class) and its sounds and movies (Master only) included
    ([play/sounds-and-test-hooks.md](play/sounds-and-test-hooks.md) "The sound classes").
* **SELECT MISSION.** A carousel of the mode's maps (previous, current outlined, next) with the
  map's name, planet and description. Left / Right scroll it (wrapping); the mouse wheel does the
  same (up previous, down next; one step a frame), and a click on the side pictures or arrows
  scrolls it too. The level list (`common/campaign-bf.xmb`) gives each map
  its kind (`Type`): `h_120785ef` deathmatch (the 7 arenas, mp*), `h_efb18d28` squad deathmatch
  (the 7 sdm_* maps); missions are `h_17506391`.
* **Playing.** One window throughout. bf_play's app has three states: `Menu`, `Loading` and
  `Playing`. Choosing a map shows the LOADING screen while a thread loads the game data, the
  level and its collision; the map then plays in the same window. Deathmatch plays alone, without
  music and without the radar (the squad's portraits, blips and health channels), as in a capture. In the
  map, leaving for the front end tears down everything the map spawned (whatever wasn't there
  when it began), and X on a match's results screen brings the menu back on SELECT MISSION with that
  map selected. Each map installs its own
  collision (`arena::Arena::install`, replacing the last one).
* **A map that doesn't load** (#1062, #1063). `finish_loading` takes the loading thread's answer once
  `Loading` is the state and, for an error, leaves LOADING for the mode's menu: SELECT MISSION on that
  map (chosen on the match's screens, or a match's restart or replay), CAMPAIGN TYPE on its first
  button (a campaign's zone: QUICK CAMPAIGN, RESUME LAST, a new campaign's briefing, between two zones,
  a restart, a Clone Squad), or the map editor's menu; B goes back from there as it does elsewhere. Why
  is in the log (`menu: couldn't load <map>: <why>`), not on screen. Two ways LOADING stayed up for good
  before: with the game's folder gone (renamed, moved, its drive unplugged) the error was there in the
  frame the load was asked for, which then asked for the menu from the menu, and a Menu to Menu
  transition is an identity one, which Bevy 0.16 runs no `OnEnter` for, so the menu was never drawn again
  (#1063); and a thread that stopped without an answer (a panic) was taken for one still at work
  (#1062), where it now answers with the error's words (`answering_thread`, as the start's boot thread
  does, #1027). A run with nobody at its menus ends with 1 instead: no BF_MENU_PRESS, and a test run,
  BF_SETTINGS=none or a BF_EDITOR_ hook (`unattended`). A BF_SETTINGS file is none of these: a player's
  shortcut sets one too, and comes back to the menu. (`main` passes an `AppExit::error` on as the
  process's exit code, which `run` alone dropped.) Test hook: `BF_TEST_LEVEL_FAIL=<level>[:<times>]`
  panics that map's loading thread ([testtools/test-hooks.md](testtools/test-hooks.md)).
  * **How it was checked** (#1062, #1063; `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, a scratch
    `BF_SAVES_DIR`, `BF_MENU_PRESS`): SQUAD DEATHMATCH's and DEATHMATCH's SELECT MISSION, the editor's
    TEST LEVEL, between m01_a and m01_b, a campaign's restart and a match's restart, once with
    `BF_DATA_DIR` on a scratch copy of the files renamed away (as the title, the zone or the pause menu
    showed) and named back after the failure, once with `BF_TEST_LEVEL_FAIL`; QUICK CAMPAIGN with the
    rename. Each came back to its menu with the keys working, and then another map loaded and played.
    A run with nobody at its menus ended with 1. One with BF_SETTINGS naming a scratch file, no test
    hook and no BF_MENU_PRESS (a visible window, Enter and the arrows sent to it as window messages)
    came back to CAMPAIGN TYPE after the rename, kept running, and loaded the tutorial. The sky's and
    the music's lists said they couldn't be read (the test tools and the map editor) and were listed on
    the next map; a load that works drew the same frames as the build without the change
    (`tools/capture_diff.py`, SQUAD DEATHMATCH). Not checked: real keys, pad and mouse; an unplugged
    drive (the rename stands for it); a new campaign's briefing and RESUME LAST (they load as a zone's
    end does).
* **The level's start behind LOADING** (#311, `play_warmup.rs`). The front end's LOADING ends as
  the map's data arrives, but Bevy draws a mesh only once the render pipeline for its material has
  compiled (on a worker thread, the first time a mesh of that kind is queued), so the first level
  of a session used to show Tex and the HUD over the sky's flat clear colour (38, 116, 162) for
  ~0.7-1 s before the terrain came (4 frames on the tutorial after an EDITOR visit, ~75 on mp1; a
  second level reuses the compiled pipelines and never showed it). Now a cover goes up as `Playing`
  is entered: black over everything (`COVER_Z` 1000) with the LOADING ring and word drawn as the
  menu draws them (`play_menu.rs` `spawn_loading_art`, laid out on the 640 x 480 screen fitted to the
  window; a map started with `BF_MAP` has it too, `play.rs` installs the menu's data before the map), and the game's clock held
  (`PAUSE_LOADING`: the level's script and the AI start when the screen goes). It comes down once the
  render world (`probe`, in `RenderSet::Cleanup`) has had no pipeline waiting to compile
  (`PipelineCache::waiting_pipelines`) and no new one for `STABLE_FRAMES` (4) frames, at least
  `MIN_FRAMES` (6) frames after the start. Whatever the render world says, it also comes down after 15 s
  (`GIVE_UP`) in which that got no further (sent no full frame of images, finished or queued no pipeline)
  and after 120 s in all (`HARD_END`), where no frame counts for more than a second. Until #1058 it was
  15 s from the start of the frame the map loads in. A busy PC can need that for the one frame (17.6 s on
  sdm_e34), and the level could then show before its images were there. Checked on sdm_e34 with the game
  held to two processors it shared with 14 busy loops: its start of 22 s and its restart of 49 s were waited
  for, where the build before gave up at 15 s with 19 pipelines still compiling and after one frame of
  31 s. The game hides its load behind LOADING the same way; its own timing past the first screen isn't
  measured, so the numbers are guesses. A capture (`BF_CAPTURE`) starts once the cover is down, so the recipes'
  warm-up and frame counts are unchanged, and a capture's first frames equal the ones with no cover
  (`read_input` isn't stopped by the cover's hold: a tutorial `BF_TEST_GOTO` capture with and without
  the cover differs by 0.00 mean luma in all 14 frames; with the input stopped it was 10.9, 9.9, 7.1,
  1.7 ... down to 0 by frame 7: the character's first turn happening after the capture began).
  `BF_TEST_BACK=<n>` doesn't count the cover's frames (its number varies with the load): the docs'
  DM recipe of the time (`BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;b@12;b@13;b@14" BF_TEST_BACK=70
  BF_MENU_FRAMES=260 BF_CAPTURE_FRAMES=100`, before #420 put MATCH SETUP and JOIN between SELECT
  MISSION and the map: today's is below) captured 11 map frames (main: 10), `BF_TEST_BACK=130`
  71 (main: 70), the same on every run: the one frame over is the frame main spends waiting for the
  character to load, which now falls behind the cover.
  The cover is UI, and bevy_ui's own pipeline (`ui_pipeline`) compiles on the first UI node drawn:
  from the front end it is there already (its LOADING screen compiled it), but on a start with no
  front end before it (`BF_MAP`, `--test`, so the captures) it compiled while the level was
  already drawn, so the cover was missing for 0-14 frames (a failing run's render-world log shows
  `ui_pipeline: creating` for its first three frames; this replaces the first review round's guess
  that the heat camera was the cause). The render world reports it, and until it has compiled the
  main camera is held inactive and the clear colour is black (the map's own put back when the
  cover goes): the first frames are black, then the ring, never the level or the sky's blue. Three
  runs each of `--test` and `BF_MAP=tutorial` with `BF_CAPTURE_EARLY=1` (30 frames, B black, R ring,
  L level): `--test` RRRRRRRRRLLL..., RRRRRRRRRRRRRLLL..., RRRRRRRRRRRRRRRRRLLL... (before: `LLLL RRRRRR
  L`, `BBBLLLLLLRRRRRRL`); the tutorial BBBBRRRR..RLLL, BRRRRRRRRRRRLLL, BBBBBBBRRRR... (up to 7 black
  frames before the ring, none at all in other runs, 0 to about 14 depending on load).
  Not fixed: on m01_a the first frame after the cover shows the HUD before the opening letterbox
  (one frame: the cutscene script starts a frame late, as the clock is let go), and a capture with the
  cover isn't pixel-repeatable from run to run on e34 (99% of the differing pixels by 1/255): the
  cover's length varies with the load and the time-driven effects (the ALE effects' own clocks,
  foliage) run on the app's time, not the held game clock, so the first captured frame is at a
  different phase each run (a guess: not isolated). **#240 isolated it**: the differing pixels were
  bevy's indirect drawing (see-through quads blended in another order, each blend rounding to 8
  bits), not the cover. A capture taken after the cover now repeats ([testtools/captures.md](testtools/captures.md));
  one from the map's first frame (`BF_CAPTURE_EARLY=1`) still can't, the cover's length, and so the
  frame the level comes out of black at, being the machine's (3 runs of the tutorial's first 60
  frames: 54 and 51 of 60 differ from the first). `BF_WARMUP_LOG=1` prints the wait (frames, seconds,
  pipelines, and "gave up" where the time ran out); `BF_CAPTURE_EARLY=1` captures from the map's first frame, no warm-up and no wait for
  the character, to see the cover and the start.
  Since #266 the level comes out of black as the cover goes: the game's level start ends with a
  1 s fade from black on its clock ([mission.md](mission.md) "A level's start"), so the first
  frame after the cover is at one frame's share of it and the level is whole a second later (the
  recipes above: "the whole level" is the fade's end; `BF_NO_FADE=1` brings back the level at
  once). The black node is opaque from the map's first frame, so no unfaded frame shows between
  the cover and the ramp (`BF_CAPTURE_EARLY=1` at 30 a second: the ring in frames 0-23, the
  ramp 2.1 to 47.1 in frames 24-53), and the one frame of the HUD before the letterbox on m01_a
  is dim under it.
  Since #1058 the map's images go to the graphics card behind the cover 4 MB a frame (`UPLOAD`, bevy's
  `RenderAssetBytesPerFrame`; no limit once it is down, or under `BF_CAPTURE`, whose runs didn't repeat
  with one), and a frame that sent all it may counts as one still waiting. Sent in one frame, they left
  the graphics driver holding a little more memory after nearly every start
  ([testtools/memory.md](testtools/memory.md)). The meshes' bytes are all copied in the first frame, which
  bevy doesn't limit; only their records wait behind the images, counted as if they were sent then. A
  restarted mp1's cover stays up 15 frames in place of 6: 0.83 s in place of 0.73, the medians of 41
  restarts each on a busy PC. sdm_e34's stays 27 and the campaign's e34's 32 to 33, in place of 6 too.
* **Up and Down** (#950, `play_campaign_menus.rs` `step_pick`). Every list of buttons or rows goes
  round: Down on the last goes to the first and Up on the first to the last, with the move sound
  `h_ed2b5e99`. It is the game's rule, read from its code: a menu's own input 0x100250 takes Up and
  Down to the previous and the next selectable item (FUN_000ffc40, FUN_000ffca0), past an end to the
  other, in every menu whose +0x64 bit 5 is set. The constructor FUN_000ff7b0 sets that bit for
  every menu, and the one write in the image that clears it is the end screen's opening (0x106f04,
  for the menu `h_e8e14fcf` alone). The takes show it on OPTIONS (take01 18.4 and 20.4 s) and the
  pause menu (#40's take01 8.5-24.5 s); on the other lists nobody has filmed Up on the first row.
  Where there is no other item nothing moves and nothing plays (the BOTS page with one bot, the
  title without DEMOS). So it is on the title, the main menu, CAMPAIGN TYPE, SELECT DIFFICULTY, the
  MULTIPLAYER submenu, the mode panels, the rules pages, the BOTS page, SELECT SQUAD, the editor's
  menu and CREATE LEVEL's rows, as on OPTIONS (#507) and the pause menu (#40) before; until #950 they
  stopped at an end with the error sound. **A listbox stops at its ends** in silence, as the game's
  does (0x102820, #797): SELECT PROFILE, SELECT CAMPAIGN, JOIN SESSION's list and the editor's LOAD
  and IMPORT lists (the editor's by the wheel too). The DEMOS launcher (demos.xbe, not one of these
  menus) stops too, with its error sound.
* **A held direction** (#882, `play_menu_repeat.rs`). An arrow, a WASD key or a d-pad direction
  held on a front-end screen steps in the press's own frame, then after 0.25 s, each wait 0.025 s
  shorter than the one before, down to 0.05 s for good. It is the game's ramp on the game's screens:
  every front-end page is a menu of one class (vtable 0x39e3d8, built by FUN_000ff7b0), whose input
  0x100510 (its vtable +0x40, called by its update 0x1006f0, +0x3c; in no other vtable) runs the
  repeat timer (FUN_000fff00, FUN_000ffeb0; the constants 0x3a5028, 0x3a502c, 0x3a4f94) and hands
  the buttons to the selected item. So the rules pages' text spinners (0x10c410: one step a
  delivered button), SELECT MISSION's carousel (0x1038e0 through FUN_00103a70: one step a button,
  each map put in its place at once, no faster motion of its own), the lists and the rows repeat as
  OPTIONS does. The rules marked the game's below are read from its code: no footage shows a held
  key on these screens. Reloaded's timer is OPTIONS' own (`play_settings_menu.rs` `step_timer`,
  `repeat_wait`, `StepTimer`); play_menu.rs `input` applies it to what each screen takes.
  * **OPTIONS' holds** (#882): OPTIONS and PROFILE OPTIONS keep their own timer but read the same armed
    holds, so a key left down from before the menu saw it pressed (W held from a credits skip) no longer
    steps them until it is pressed again; main stepped at once. A direction pressed as one and held into
    OPTIONS steps as before.
  * **Where**: every front-end screen but OPTIONS and PROFILE OPTIONS, which step their own timer:
    DEATHMATCH RULES' and SQUAD DEATHMATCH RULES' SCORE LIMIT, TIME LIMIT and BOTS (Left / Right) and
    their rows; the BOTS page's values and bots; SELECT MISSION's carousel; the campaign path's lists
    and JOIN CAMPAIGN's character spinner; the title and the main menu; SELECT SQUAD; the editor's
    lists, CREATE LEVEL's rows and their values; the keyboards (ENTER NAME, SESSION NAME, ENTER
    CODE); HOST and JOIN SESSION's lists; the join page's quadrants; the DEMOS launcher (Reloaded's
    own: demos.xbe is another program, and its list still drops presses while one of its animations
    runs).
  * **A step is what a press does on that screen** (the game's rule): its move or change sound, and
    its wrap, so Up or Down held goes round and round a list (#950). The listbox lists (SELECT
    PROFILE, SELECT CAMPAIGN, the editor's two) stop at their ends and play nothing there, on a press
    or a repeat, as the game's (#797). Where a press gives an error sound a repeat gives none
    (`Asked::repeat`, Reloaded's own rule): SELECT MISSION with no maps, CREATE LEVEL's Name row, the
    DEMOS launcher's ends. A repeat that changes nothing (a listbox's end, TIME LIMIT at
    60:00, SCORE LIMIT at its most) leaves the screen as it is, the selected item's echo running
    on: the screen's state is compared with itself after a repeat (`Menu`'s `PartialEq`), and the
    screen is laid out again only if it changed. A press is taken as before (one that changes nothing
    lays the screen out again).
  * **Held into another screen** (the game's rule, from the code, not filmed): a page is a new
    menu, built with its timer at zero (FUN_000ff7b0 zeroes its +0x84 and +0x88), so a direction
    pressed as one on a screen and held into the next steps there at once, then after 0.25 s and
    on down the ramp, as into OPTIONS' tabs: Right held through A on SELECT MISSION opens DEATHMATCH
    RULES with SCORE LIMIT a step on already (NO LIMIT to 5). On the join page each device's
    quadrant is a menu of its own (FUN_000efa30 gives each its pad), and so is each of a quadrant's
    pages (Select Profile `h_eff8bf10`, Select Team `h_fa2e32b7`, Select Character `h_ebad668d`, the
    ready line `h_e3cb03c9`): a device's timer starts again when its quadrant changes page.
  * **A menu that doesn't read the pad keeps its timer** (#950; the game's rule, from the code).
    0x100510 begins with two ways out, both before it takes the frame's time off the timer: when
    another menu has taken this frame's input (0x100527: a flag of the menu system's, its +0x20, read
    by its +0x6c at 0x2e3eb0, set by a menu's update whose input took a press, 0x1007ae, and by a
    menu's opening, 0x100d9b, and cleared as the system's next update begins, 0xfe0c2), and when the
    menu isn't active (0x100536, its +0x28 bit 1: under a box, or under a page opened after it, which
    FUN_000fe6a0 and FUN_000fe7d0 see to). So one press never works two menus, and the timer of a menu
    under another stands and goes on from there. The pause menu's does so under its boxes
    ([play/pause-menu.md](play/pause-menu.md)). **Two differences left as they are**: the game's pages
    stay open under the later ones and B closes those (FUN_000ff130), so a direction held through B
    waits out what was left of its wait there, where Reloaded's page starts its timer again and steps
    at once, a quarter of a second sooner at most; and on the join page the game's quadrants skip the
    frame another one's input took, where each device's timer here runs on.
  * **Only a direction pressed as one is held** (Reloaded's own rule, `Repeats::arm`): a direction
    counts as held once the menu has seen its press as a direction, a device at a time, and until
    it is let go. A key already down when the menu had no say doesn't repeat until it is let go and
    pressed again: the D of a SESSION NAME still down as Enter takes it (SELECT MISSION's carousel
    stays), the S that ended an editor rename (LOAD LEVEL's pick stays), the W or S that skipped the
    credits or a movie (the main menu stays on CREDITS, the title on its first entry), a key held
    through a map. The game's menus read the pad alone and type no letters with it. A frame the
    menu's input didn't run in (a movie, the credits, a map: the frame's time less its step isn't
    the time the input last ran) leaves nothing armed. While a name is typed only the arrows and the
    d-pad are directions, the letters being the name's.
  * **A press starts the ramp again** and is passed as it is, so single presses are as they were. A
    second direction pressed while one is held passes at once and starts the ramp again too
    (Reloaded's own rule): the game's menu has one timer for the four directions (FUN_000fff00),
    which keeps its time and takes the two as a diagonal, as OPTIONS' does.
  * **A press or a click on a repeat's frame takes it alone**, the repeat dropped (the ramp keeps its
    time; Reloaded's own rule): most of Reloaded's screens take a direction before A or B, so a
    repeat (every 2 frames once the ramp is done) would swallow one that fell on its frame. The game
    gives that frame to the direction on a spinner (a button tries its buddies before A, 0x1096f0 at
    0x109710-0x109733) and on the carousel (0x1038e0 steps and returns before it looks at A), and to
    A on a list (0x100510 gives the selected item the buttons before its own 0x100250 moves the
    focus). The keys a screen doesn't take (R, Q / E, Y, N, Delete off their pages) are dropped
    before that, so they don't take a repeat's frame; on the editor's pages, which take their own
    keys, any key does.
  * **One timer a screen**, taking every device's directions together: the keys, the pads and
    `BF_MENU_PRESS`'s holds. The match's join page has one a device, where Left / Right repeat; a
    click there is the keyboard's press and takes its repeat's frame alone.
  * As on OPTIONS (#507), two directions held at once step neither. The game gives none only
    where its two axes are equal (FUN_000fff00): up with right steps up and down with left steps
    down there, which neither timer of Reloaded's does.
  * **Over a map** (#950): the pause menu's rows repeat too, on a timer kept with the open menu
    (`HeldRows`, [play/pause-menu.md](play/pause-menu.md)). The end screen and the match's results
    screen are menus of the same class in the game, but no direction does anything on them: the end
    screen `h_e8e14fcf` takes no Up or Down (its +0x64 bit 5 is cleared, and Y turns its pages), and
    the results screens `h_f4fe7eb7` and `h_f2b3b861` have one item, an empty button, as the message
    box has. So there is nothing to repeat there, and Reloaded's take none (`play_endmenu.rs`,
    `play_results.rs`).
* **Controls.** Arrows / WASD / d-pad move, Enter / Space / A select, Esc / Backspace / B back
  (Esc at the title quits); the pad's START selects too, but on JOIN CAMPAIGN, where it begins
  (Enter or Space a second time does on the keyboard). Up and Down go round at a list's ends, but a
  listbox's (above), and a held direction repeats on every screen
  (above). On OPTIONS also R / the pad's X (reset the tab) and Q / E / LB / RB (the tabs) (the same
  over the paused game, from the pause menu's SETTINGS, #514, with the pad's START as A and BACK as
  B). On the map editor's menu
  (#309) also Delete / the pad's X (delete the saved map picked; not R) and Y (rename it) on LOAD
  LEVEL, Y / A and N / B answering its question, Q / E / LB / RB on CREATE LEVEL (a level's ground
  textures at a time), and on its rename the keyboard's letters (Backspace a letter off, Enter the
  name, Esc back). On a deathmatch's BOTS page (#809) also Q / E / LB / RB (its columns, character,
  team and difficulty, round at the ends). The mouse points and clicks (on the main menu, the
  MULTIPLAYER submenu, SELECT MISSION's carousel, the campaign path's screens, OPTIONS, the map
  editor's menu, and, #874, the BOTS page's values and A / B legends and DEATHMATCH RULES' BOTS
  label); its wheel
  scrolls SELECT MISSION's carousel (up previous, down next), OPTIONS' tabs with more rows than
  fit, and the editor's lists. No menu reads the left stick (the game's do: found in #507).

All of it is the game's but the demo's own entries (MULTIPLAYER, EDITOR), their words, OPTIONS'
own parts and the map editor's menu (above). The
front end itself is defined by `common/game-options-en.xmb`: its
menus, item positions, menu-style colours and fonts, music player and `global-sounds` (menu
event -> sound). The menu code in default.xbe sends the events: 0x1038e0, a control
stepping its own value by one (the map carousel scrolling), sends `h_ebf26601` (-> `h_1dffc5a1`),
`h_f06bc0ab` (A selected) or `menu_error`; 0x100250, the focus moving to the previous / next item
(through 0xffb60's neighbours), sends `h_e29fd995` (-> `h_ed2b5e99`); a typing text sends
`h_f97ceaf0` with each letter (FUN_0010a880: the typing click; read as "a menu opening" before
#507). (`media/Sound.xsb` +
`Wave.xwb`, with cues like DownloadComplete and CardPut, belong to the content-download UI.)

| What | From |
|---|---|
| Words and descriptions | the string table (`SELECT MISSION` h_e7b4fd5a, `Planet: %s` h_fa5634c8, …) |
| Heading font | atlas h_e0afcd52 (the styles' `heading` font; rows in ASCII order) |
| Body font | atlas h_e4e4d2f4 (glyphs from `!` on in reading order, two sizes; the first is used): `!` to `~`, boxes for the codes without a glyph, then Latin-1's `¡` to `ÿ` (counted back from the last) |
| Copyright | the title's static text `h_e3603ae4` at (50, 418), 542 × 20, centred, style h_e76e1577: 153 209 251 at alpha 200, black outline, body font 12 pt |
| Version | Reloaded's own, not the game's (#765, [release.md](release.md)): "v0.1.0 (alpha)" (`play_release.rs` `VERSION`, from the crate's version) on the title alone, its line right-aligned at 600 with its top at 444, under the copyright line's box (`VERSION_CORNER`), drawn as the copyright line is (the body font at its cap, 153 209 251 at alpha 200, outlined); the first-run setup's pages have it in the same corner, in their own font (play_setup_look.rs `draw`, [setup.md](setup.md) "The look") |
| A newer release | Reloaded's own (#770, below): "v0.2.0 (alpha) is out: github.com/kduong-dev/brute-force-2003-reloaded/releases" on the title alone, the line under the version's, right-aligned at 600, drawn as it is (`play_menu.rs` `update_notice`), when GitHub lists a newer release and Check for Updates is on |
| Button icons | atlas h_0b630034 (A, B, X, Y, L, R row) |
| Colours | game-options' menu-style: words normal 30 110 150, selected 215 236 251; descriptions 153 209 251; every style's outline (`h_ed70ff4f`) black, drawn as a 1-unit outline plus drop shadow |
| SELECT MISSION | the panel h_e462c760 (7 splash_screen textures at alpha 180, at (66, 50)); the carousel's arrow h_158f87c1 stretched to 20 × 128 (the right one mirrored); title 153 209 251 in the heading font, no outline, typed; map name 153 209 251 (body font 16 pt); recommended players (dm-data `h_0398b8bf` min/max, `Recommended for %d - %d players.`; none on the squad deathmatch maps), planet and description 148 198 149 (14 pt) |
| Loading screen | game-options' LOADING menu (`h_f6551df5`): a 256 × 256 ring at (192, 112) on black, four mirrored quarters of `h_06477be9` or `h_1ec0f086` (the ring with its big blocks on the diagonals / on the axes), shown in turn every 0.1 s (a capture), "LOADING" (`h_0f28682d`) in the heading font, no movie or music. Shown while the map loads, and (#311) on past it as the cover until the level's render pipelines have compiled |
| Layout | game-options' item positions: words right-aligned in boxes ending at x 279 (main menu tops 100, 160, 220 (80 tall), then 320, 380 in the game; the demo's five one-line entries at 100, 160, 220, 280, 340: see Layout above); logo at its own 512 × 256 (title (194, 106), main (194, 18)); description box (312, 240) |
| OPTIONS | OPTIONS (`h_fdbbd519`: panel, typed title, A / B legends, its buttons' style `h_ea5acf71` for the tabs) and PROFILE OPTIONS (`h_edfe1721`: the rows' grid and styles `h_f0430e46` / `h_f6c52bd1`, the description line `h_ff94ee41`, the X legend `h_e60f5016`); the slider's and the spinner's look from the code (FUN_00109bd0, 0x10c410: above); the rows' words from the string table (`h_f8ae19b4` Sound FX Volume:, `h_18af5380`, `h_1c102f8f` Music Volume:, `h_1dab957f`, `h_046fc94b` AIMING:, `h_19b09350`, `h_fb3623f4`; Master's and Speech's are the demo's) |
| MULTIPLAYER submenu | CAMPAIGN TYPE's items (game-options `h_f9728897`: panel `h_ff6b96da`, typed title, the first two buttons and their descriptions, A / B legends; not its two heading bands), their places, styles, animations and sounds; the demo's own words for the title and the main menu's entry (`Say::Demo`), the game's for DEATHMATCH (`h_f4475e09`), SQUAD DEATHMATCH (`h_0e51acdd`) and their descriptions (`h_163f7c9d`, `h_1e9ff6eb`) |
| Map editor's menu (#309) | the demo's own screens out of the game's menus: CAMPAIGN TYPE's items for the menu (as the MULTIPLAYER submenu's, its first four buttons, the fourth moved up to (80, 236)); SELECT CAMPAIGN (`h_e61ae053`: panel, typed title, listbox of six rows with its arrows `h_158f87c1`, A / B legends, the Delete Campaign legend `h_1b0d073a` saying Delete) for CREATE LEVEL, LOAD LEVEL and IMPORT LEVEL, with PROFILE OPTIONS' row styles (`h_f0430e46` / `h_f6c52bd1`) for CREATE LEVEL's rows; ENTER NAME (`h_e37b5c35`: its keyboard, description line `h_e26302bd`'s place and style `h_15405823`) for the rename; the message box `h_0ec41ef2` with the string table's "Attention" (`h_0cc05846`), "Yes" (`h_eea3719b`) and "No" (`h_09629998`) for the delete question; the Y button's icon the string table's "D" (`h_1e53a4e5`); a refusal in style `h_f5821895`'s red (232 47 47). The words, the lines and the Rename legend's place (480, 410) are the demo's |
| Animations | translation-anim: items slide in from y 240 (0.25 s); color-anim `h_17494bb2`: fade in (0.5 s), its colour run from 0 0 0 0 up to the item's, red, green, blue and alpha together (so a text darkens as well as clears: #507's D7, `fade_level`); select-anim: the selected word's echo grows (from the word's middle) to 1.7× and fades from alpha 150 in 50 185 250 (0.5 s), then pulsing every 0.3 s while the word stays selected or hovered; the logo slides up from the title's place into the main menu; panel titles type out (0.125 s a letter, the first at +0.125 s, each letter clicking: #507); their sounds `h_e8ace091` / `h_e1abd007` (splash_screen) |
| Logo, title bar | splash_screen textures h_f1e0ac39, h_190a4ea7 |
| Previews | the level list's `texture-name` (splash_screen) |
| Music | `menu_dub1` in `ml-sounds/en/splash_screen-en.tgz` (the music player's sound `h_fa71a2f8`; `sounds/splash_screen.xwb` is an empty stub), looping at the sound entry's own `volume` 0.5 (`MUSIC_OWN_VOLUME`) times the `music` setting (default 1.0; #506, [settings.md](settings.md)): 0.5 at the default, as before |
| Menu sounds | game-options' `global-sounds` (sounds-common): moving between words `h_ed2b5e99` (heard at both moves in a capture), carousel scrolling `h_1dffc5a1` (the code's value-stepping event, above), select `h_e6b8bf54`, can't `h_e47668bc`, the typing click `h_f3a5b12b` (each letter of a typed title on the campaign path, the MULTIPLAYER submenu and OPTIONS, `play_campaign_menus.rs` `animate`; the title, main menu, SELECT MISSION and match screens still play it once as they open, their titles' typing not done). Going back has no sound of its own: as in a capture, the menu it returns to plays its opening sounds (item slide `h_e8ace091`; the main menu also its logo slide `h_e1abd007`, the logo sliding down from the title's place each time). Each plays at its library entry's volume (`h_eff0deab`, as the game's event player and the pause menu play them): the move 0.75, the change 0.85, the select 0.65, the error 1, the typing click 0.55, the item slide 0.75, the logo slide 0.8 (#507's review; every one played at 1 before) |
| Background | `data/movies/menuBack.bik` |

Bink can't be decoded here, so the background plays from JPEG frames made once with ffmpeg:

```
ffmpeg -i "Brute Force/data/movies/menuBack.bik" -vf fps=15 -q:v 4 decompiled/movies/menuBack/%04d.jpg
```

(571 frames, 8.6 MB; without them the menu shows on black: a black pixel in their place, `no_movie`,
#764, where Bevy's default image had shown it on white. A player's copy gets them from the import,
which converts the disc's movies with the player's ffmpeg into `game\converted\movies\`:
[import.md](import.md) "The movies", #764.)

**A newer release** (#770, `play_update.rs`; Reloaded's own, the game had nothing like it). Once a run
Reloaded asks GitHub whether a newer release is out, and the title says so under its version: "v0.2.0
(alpha) is out: github.com/kduong-dev/brute-force-2003-reloaded/releases". It only tells: the player
downloads the new release themselves.

* **The request**: `GET https://api.github.com/repos/kduong-dev/brute-force-2003-reloaded/releases?per_page=20`,
  the releases list, not `/releases/latest`, which skips pre-releases (the 0.x alphas are pre-releases,
  #766). Its User-Agent is `BruteForceReloaded/<version>` (GitHub's API refuses a request without one),
  with the API's `Accept` and `X-GitHub-Api-Version` headers, and nothing about the player: no id, no
  cookie, no telemetry. It goes through **Windows' own HTTP client, WinHTTP** (`winhttp.dll`): the
  system's TLS, certificate store and proxy settings, its nine calls declared in the module as
  `play_release.rs` declares its kernel32 ones, so the check brings no crate and no licence into the
  build (the reply's JSON is read with the crate's own reader, `bf_viewer::json`, #188's). Each step
  (finding the server, connecting, sending, each read) may take 15 s (`TIMEOUT_MS`), and no read of the
  reply's body starts more than 60 s after the request began (`REQUEST_LIMIT`, #770's review), so a
  server trickling its reply a few bytes inside each read's limit is given up after a minute and one more
  read (the reply's headers have WinHTTP's own limit for them all, 90 s by its documentation). A reply is
  at most 4 MiB. Off Windows there is no client, and the log says so.
* **The answer**: the listed releases that aren't drafts, each tag read as a semver version (a leading
  `v` aside, a build's `+...` ignored, a tag that isn't one passed over: `Version`), the highest of them.
  Newer than this build (viewer/Cargo.toml's version, `CARGO_PKG_VERSION`) gives the notice; the same,
  older or none gives nothing. 0.1.0 < 0.1.1 < 0.2.0-rc.1 < 0.2.0 < 0.10.0. The notice's words give a 0.x
  version "(alpha)", as the title's own version does.
* **When**: in `PreUpdate`, the first frame OPTIONS' Check for Updates (`check_updates`, GAME FILES tab,
  on by default: [settings.md](settings.md)) is on **once Reloaded has its game's files** (`ready`): past
  the boot (`AppState::Boot`, whose screen, or the first-run setup in its place, is up until the boot has
  read them) with no setup up. So as Reloaded starts, just after its boot screen, or later in the run
  when the player turns it on. Once a run. **Nothing is asked while the first-run setup is up** (the
  product owner's of 2026-12-19): its last page's tick box, Check for new releases when Reloaded starts,
  sets the setting at each press (#834: before, as the setup finished; [setup.md](setup.md) "The pages",
  6), and the check follows the setting once the setup is done; the log says once that it waits (and,
  when the box is cleared, at once that it is off). **On a thread of its own that nothing waits for**: the title
  comes in at once, with or without a network, and quitting doesn't wait for it. Turning the setting
  off takes the title's line away.
* **Never in a run that leaves the player's folders alone** (`play_settings.rs` `private_run`: a test run,
  `BF_SETTINGS` set, a `BF_EDITOR_*` hook), unless `BF_UPDATE_CHECK=1`.
* **On any failure** (no network, a refusal, GitHub's rate limit: unauthenticated, 60 requests an hour
  from an address; a reply that doesn't read) one log line and nothing on screen.
* **The notice** (`play_menu.rs` `update_notice`, after the screen's `build`, which takes it with the
  title's other nodes when it lays the title out again): on the title alone, right-aligned at 600 under
  the version's line, drawn as it is; it fades in with the title's words, or shows at once if the answer
  comes later.
* **Its log lines** (every run, on the console or the release's log file): "asking" when the request
  goes, then one for the outcome (the counts and times vary; the last two are real runs' failures):

  ```
  update check: none in this run (BF_CAPTURE: a run that leaves the player's folders alone; BF_UPDATE_CHECK=1 asks all the same)
  update check: off (OPTIONS' Check for Updates): nothing is asked
  update check: waits until the first-run setup is done: nothing is asked while it is up
  update check: asking https://api.github.com/repos/kduong-dev/brute-force-2003-reloaded/releases?per_page=20
  update check: v0.2.0 (alpha) is out, this is v0.1.0 (alpha) (3 releases listed, after 0.41 s): the title says so
  update check: nothing newer than v0.1.0 (alpha) (the newest is v0.1.0 (alpha); 1 release listed, after 0.38 s)
  update check: no release out yet (0 releases listed, after 0.41 s)
  update check: no release's tag is a version (2 releases listed, after 0.40 s)
  update check: v0.2.0 (alpha) is out, this is v0.1.0 (alpha) (BF_UPDATE_FAKE, no request): the title says so
  update check: failed after 0.03 s (sending the request: the server's name wasn't found: no network? (error 12007)): nothing is shown
  update check: failed after 16.03 s (sending the request: no answer in time (error 12002)): nothing is shown
  ```

  A refusal reads "failed after ... (the server answered HTTP 403)" (GitHub's rate limit is a 403 or a
  429), a reply that isn't a list of releases "(the reply isn't a list of releases)".
* **Test hooks**: `BF_UPDATE_FAKE=<tag>` is the reply's newest tag, with no request, in any run (a capture
  of the notice with `v0.2.0`, of none with `v0.1.0`); Check for Updates off still shows nothing.
  `BF_UPDATE_CHECK=1` asks GitHub in a run that otherwise wouldn't (a test run, `BF_SETTINGS=none`), to
  try the request end to end; the setting off still says no. `BF_UPDATE_HOST=<host>` asks that server
  on the same path instead of api.github.com, for a failure on purpose (`nowhere.invalid` is found
  nowhere; an address that doesn't answer, `10.255.255.1`, times out).
* **How it was checked** (#770, `BF_MUTE=1 BF_BACKGROUND=1`, front end captures with `BF_CAPTURE` and
  `BF_MENU_FRAMES`, the frames looked at, and compared with main's build before it, 107f46d, by
  `capture_diff.py frames`):
  * `BF_UPDATE_FAKE=v0.2.0`, `BF_MENU_PRESS=down@30`, 40 frames: the line under the version's,
    right-aligned at 600, from y 464 to 475 (the version's 447 to 458, the copyright's 422 to 433; 5
    units above the screen's bottom edge), x from 159; the frames differ from main's in that box alone.
    `v0.1.0`, `0.0.9` (the same release, an older one) and no fake at all: 0 frames differ from main's.
  * `BF_UPDATE_FAKE=v0.2.0`, `BF_MENU_PRESS=a@1.0;b@2.5;down@3.5`, 75 frames: the line leaves with the
    title for the main menu and fades back in with the version's on the way back; the title laid out
    again doesn't make it flicker.
  * OPTIONS driven to GAME FILES' Check for Updates and Right (a scratch `BF_SETTINGS` file,
    `BF_SETTINGS_LOG=1`, `BF_UPDATE_FAKE=v0.2.0`): the row ON with its description, then OFF; the log's
    `game_files.check_updates true -> false`, the file's `[game_files]` `check_updates = false`, and
    the title after it without the line. A run started with that file logs "off" and asks nothing, even
    with `BF_UPDATE_CHECK=1`: its frames as main's.
  * The real request, `BF_UPDATE_CHECK=1` (in captures, and with `BF_SETTINGS=none` and no capture):
    "no release out yet (0 releases listed, after 0.38 s)" (0.32 to 0.41 s in four runs), the project
    having no release yet. A real reply of a project with releases (bevyengine/bevy's, saved to a
    scratch folder) read by `newest`, in a test not kept: 20 releases, the newest v0.20.1.
  * Failures, `BF_UPDATE_HOST=nowhere.invalid` (error 12007 after 0.04 s) and `10.255.255.1` (error
    12002 after 16 s, in a 40 s run; a shorter run quits before it, without waiting): the front end's
    frames as main's in both, as with the setting off and with the real request. The time from the start
    to the first menu frame was the same with the check asking GitHub, waiting on a server that doesn't
    answer, and off: 4.1 to 4.6 s each (on a machine busy with other builds).
  * A map straight away (`BF_MAP=sdm_e34`, 45 frames, the check's "none in this run"): 0 frames differ
    from main's.
  * **The first-run setup** (the product owner's change, after main's 6b5d9d7 was merged): the check waits
    for it and its last page's tick box decides, in setup runs with `BF_UPDATE_CHECK=1` and a scratch
    settings file: "waits until the first-run setup is done" as the setup came up, and "asking" only
    after its Play and the boot, ticked; cleared, `check_updates = false` written and "off", nothing
    asked ([setup.md](setup.md) "How it was checked", #770's tick box). The front end's captures and the
    map's above, again against that merge's exe: 0 frames differ. play_update.rs's seventh test,
    `it_waits_for_the_game_files`, holds the wait.
  * **The reply's time limit** (#770's review, `REQUEST_LIMIT`): `the_reply_is_bounded` gives `read_body`
    a reader and a clock of its own: a reply in two parts read whole; a byte every 14 s given up with "no
    whole reply in 60 s" after the fifth read (70 s), no sixth begun; no read at all when the limit had
    passed before the first; a reply past 4 MiB stopped; a read's error passed on. With it in, the real
    request still read GitHub's reply ("no release out yet (0 releases listed, after 0.15 s)"), and the
    front end's captures (with and without `BF_UPDATE_FAKE=v0.2.0`) and the map's: 0 frames differ from
    the tick box's. `cargo test`: lib 264, bf_play 1620 (the setup's "Play without them" test among them,
    [setup.md](setup.md) "How it was checked"), all passing.
  * `tools/package.ps1` (the GNU toolchain's release build): its imports check passes, the exe's 23 DLLs
    now with `WINHTTP.dll` and still none of the C runtime's or MinGW's. The packed exe, unzipped to a
    scratch folder: `BF_UPDATE_CHECK=1` wrote "asking" and "no release out yet (0 releases listed, after
    0.40 s)" to its `logs\latest.log`, and `BF_UPDATE_FAKE=v0.2.0` the notice, its 40 frames the same
    as the debug build's. The MSVC target (the release workflow's, #766) wasn't built here: this machine
    has no Windows SDK, whose `winhttp.lib` it links.
  * `cargo test` (lib 264, bf_play 1610, all passing): play_update.rs's 6 (tags read as versions,
    semver's order, the notice's words, the newest of a GitHub-shaped reply with drafts, odd tags and
    escapes, only a newer release named, the User-Agent), and the settings' and OPTIONS' tests for the
    new key and row (`game_files_has_check_for_updates`).

Starting up, as the game does it (#381): the window opens at once on the boot screen while the game
data is read on a thread (from the data folder [game-files.md](game-files.md) finds: `BF_DATA_DIR`,
`game\data` beside the exe, then the developers' `Brute Force\data`; without one, or with one that
doesn't read, the boot screen gives way to the message that says what is missing, #762). The thread looks
for the files too (#872): a network folder that can't be reached answers after some 21 s, on a window that
shows and takes input meanwhile, its boot screen saying "Looking for the game's files..." and the folder
after a second ([setup.md](setup.md) "A folder that can't be reached"). A folder on a disk answers in
milliseconds: `start_boot` waits up to 250 ms for it, and the screen is as before. If the thread stops with
an error instead of answering, the boot screen gives way to a page that says so, with Quit (#1027,
[setup.md](setup.md) "An error Reloaded didn't expect").

* **The pictures are default.xbe's own**, read from the `default.xbe` beside the data folder (as on
  the disc; #763's import copies it), so nothing of the boot screen is shipped or converted. They are
  three 24-bit TGA files compiled into its `.data` (`bf/boot_screen.rs`, the sections read by
  `bf/xbe.rs`; `tools/xbe_tga.py boot` writes them out): the squad emblem's top half (0x3f7f30,
  64 x 32, light blue on black), the word (64 x 20, white on black: the console's language picks it
  from the table at 0x3ffc18; Reloaded takes English's "Loading", 0x3faf90, until its language
  setting reaches the boot screen, #512) and the emblem's bottom half (0x3f9760). They are drawn
  1:1 on the 640 x 480 screen at (48, 366), (48, 398) and (48, 418), one 64 x 84 block, every
  pixel opaque, black included (FUN_00068170, the blitter, with its colour key off). The addresses
  are the PAL disc's build; another build's pictures are found by their TGA headers (the
  Japan/Asia disc keeps them elsewhere, todo/44-release/leads.md §1.2). The region-free copy's
  `default.xbe` and the disc's own `default.xbe_orig` have the same `.data`.
* **The pulse is FUN_00068290's rule**: the engine init's progress callback adds up the ms since its
  last call and, at more than 150, steps a frame counter (`(frame + 1) mod 8`, from 0, so the first
  picture is frame 1) and draws the three again with the emblem's 8-bit channels shifted right by
  the frame (255, 127, 63, 31, 15, 7, 3, 1 at the top's brightest blue), the word never dimmed. The
  game's loader calls it every 50 ms while it waits on a file read (FUN_001e4df0's Sleep(50)), so a
  step lands every 200 ms: 200 ms of black, then the emblem at 1/2, 1/4 ... 1/128, full, 1/2 again,
  1.6 s a cycle. Reloaded's thread calls nothing back, so the front end makes those calls itself,
  every 50 ms of the app's time (`pulse_emblem`). The console's stalls, a step held while its
  loader didn't call back (a 0.9 s hold at full in the capture the old fit came from), aren't made:
  they are its loading's pace, not a rule.
* **No fade.** When the data is in, the next frame is the first movie's (or the menu's): the game
  clears the callback after the engine init and the game session's init (FUN_00068340, 0x684c5)
  and the screen keeps the last picture until the movie's first. Without default.xbe (or with a file that isn't one) the boot
  screen is black, with a line on the console.
* **Verified (#381)** in a front end capture from the first frame (the hook below, a 640 x 480
  window, 20 frames a second): frames 0-3 black, then the 64 x 84 block at (48, 366) equal pixel
  for pixel to default.xbe's three pictures with the emblem shifted by 1, 2 ... 7, 0, 1 ..., four
  frames (200 ms) a step, alpha 255, the rest of the screen black, for the ~700 frames the loading
  took; the frame after the last boot frame was the MGS logo movie's first (black), then its
  second; with `BF_NO_INTRO=1` the title followed. The title and the main menu (80 frames of
  `BF_MENU_PRESS="a@1.5;down@2.5;down@3.0"`) were identical to e49d7e6's. With `BF_DATA_DIR` at an
  empty folder the boot drew nothing and the missing files' screen came up. There is no xemu
  footage of the boot screen: the rule is the code's (todo/drafts/done/boot-loading.md).

Then the opening movies play: the Microsoft Game Studios
logo, the Digital Anvil logo and the intro (`data/movies/MGS_Logo_Final.bik`, `DA_Logo_Final1.bik`,
`Intro_Montage.bik`). Any key, click or pad button skips the one playing; after the last, the
title. The movies are converted once. Their sound is in several tracks (as Bink on the Xbox
plays them in surround): 0 front left / right, 1 a mono low channel, 2 the rear pair, and from 3
on the centre, one track per language (the narration with the centre's share of the music: five
on the intro, nearly alike but for the voice; 3 is English: the only one Windows' English speech
recogniser follows, and the Xbox's language order). default.xbe's movie player opens tracks 0, 1,
2 and the language's (FUN_001781c0; FUN_00178090: English 3) and sends them to the front pair, the
low channel, the rear pair and the centre. They are mixed down to stereo, the centre and
rears at -3 dB, the low channel at -6 dB, under a limiter (track 0 alone left out the intro's
narration and most of the MGS logo's sound). The credits movie has one stereo track. The tracks
are taken by their Bink track id (`0:i:N`): these movies list them in that order, but some of the
campaign's don't (briefing.md, which converts the campaign's briefing movies the same way).

```
mix='[0:i:0]aresample=44100,aformat=channel_layouts=stereo[f];[0:i:3]aresample=44100,aformat=channel_layouts=stereo,volume=0.707[c];[0:i:1]aresample=44100,aformat=channel_layouts=stereo,volume=0.5[e];[0:i:2]aresample=44100,aformat=channel_layouts=stereo,volume=0.707[s];[f][c][e][s]amix=inputs=4:normalize=0,alimiter=limit=0.95:level=0[out]'
for m in MGS_Logo_Final DA_Logo_Final1 Intro_Montage credits; do
  ffmpeg -i "Brute Force/data/movies/$m.bik" -vf fps=30 -q:v 5 decompiled/movies/$m/%04d.jpg
done
for m in MGS_Logo_Final DA_Logo_Final1 Intro_Montage; do
  ffmpeg -i "Brute Force/data/movies/$m.bik" -filter_complex "$mix" -map "[out]" -ac 2 -ar 44100 decompiled/movies/$m/audio.wav
done
ffmpeg -i "Brute Force/data/movies/credits.bik" -map 0:a:0 -ac 2 -ar 44100 decompiled/movies/credits/audio.wav
```

(`python tools/convert_movies.py` does these and every other movie: all 40, with the campaign's
names, in one run. The commands above are the recipe it follows. A player's import runs the same
conversion itself, into `game\converted\movies\`: [import.md](import.md) "The movies", #764.)
(10 s, 15.7 s, 67 s and the credits 150 s, 163 MB; a movie without frames is left out. Each
movie's folder is looked for as [game-files.md](game-files.md) says (#762): beside `BF_DATA_DIR`'s
folder (`..\converted`, then the `decompiled\` beside its `Brute Force` folder, as a git worktree has
it), in `game\converted\` beside the exe (a player's copy), then in `decompiled\` beside `viewer\` and
under the working folder.) The main
menu's CREDITS plays the credits straight away, their frames read from disk as they're shown (any
key, click or button stops them) and comes back to the main menu on CREDITS. Movies played on their own fit
inside the window, whole (the menu's background covers it). `BF_MENU_SCREEN=credits` picks CREDITS. `BF_NO_INTRO=1` skips the movies;
the menu screenshot hooks skip them too and count frames from the menu, unless `BF_SHOT_EARLY=1`
(frames then count from the start: the boot screen, the movies). A front end capture
(`BF_CAPTURE` with `BF_MENU_PRESS`, below) with `BF_SHOT_EARLY=1` saves from the app's first frame
too, with no warm-up: the boot screen's and the movies' frames as `menu_NNN.png` (#381).
`BF_CAPTURE_FPS=20` makes a frame the loader's 50 ms, so the pulse steps every fourth frame:

```sh
# the boot screen frame by frame, then the first movie (BF_MENU_PRESS's press never comes; the data
# is read in real time while the capture steps 50 ms a frame, so the boot took about 700 frames)
BF_CAPTURE=boot BF_MENU_PRESS="x@999" BF_SHOT_EARLY=1 BF_CAPTURE_FPS=20 BF_MENU_FRAMES=1000 \
  BF_WINDOW_SIZE=640x480 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
```

The Game Demos launcher's files are converted once too. A player's import makes them (#790,
[import.md](import.md) "The Game Demos launcher": `src/demos.rs`, into `game\converted\demos\` beside
the exe, with the player's ffmpeg); a developer runs the script (git-ignored, in `decompiled/demos/`).
Both make the same folder, and `play_demos.rs` reads the first that has `cdx.inx` (game-files.md
"The order"), the rest from beside it:

```
python tools/convert_demos.py          # all of it
python tools/convert_demos.py halo2    # just these videos (the UI assets too)
python tools/convert_demos.py --force  # convert again
```

The script extracts `cdx.xpr`'s pictures (the 1024 x 512 background, Xbox logo, arrows, bars and
loading cards) from `Brute Force/cdxmedia/`, copies `cdx.inx` and `ArialUni.Ttf`, converts `cdx.xwb`'s
six sounds and `ambient/ambient.wma` to `ui/sound_0.wav ... sound_5.wav` and `ui/ambient.wav`,
and copies the preview pictures to `media/` in lower-case paths (`media/fx/fx.png`,
`media/mech/mechassault.png`). The five videos the config names (`Brute Force/videos/*.{bik,xmv}`)
become 30 fps JPEG frames and `audio.wav` under `videos/<lower-case stem>/` (`amped2`, `fable`,
`halo2`, `pso`, `sudeki`); a complete folder has a `.done` marker (its frame count and the trim
it was cut by) and is skipped unless `--force` or the trim changed.
`Amped2.xmv` starts with 163 black 30 fps frames (two black keyframes, at 0 and 5.005 s) and 6 s
of silent sound before its first picture at 5.438 s; the script cuts that lead-in from picture and
sound together (`VIDEO_TRIM`: 163 / 30 = 5.433 s, by time for the picture and by 48000 Hz sample
count for the sound, since XMV's audio timestamps don't follow the samples), so Amped 2 starts on
its picture in the preview box and fullscreen, 3886 frames and 129.5 s of sound.
It needs ffmpeg, numpy and PIL (as `convert_movies.py` does). Without the converted files the title
leaves DEMOS out (above), and the console says what makes them (the import; from source, the script
too); `BF_MENU_SCREEN=demos` shows an empty launcher where B returns to the title, on START.

When the menu is skipped: whenever `BF_MAP` or a test hook (`BF_CAPTURE`, `BF_TEST_GOTO`, …) is
set, or with `BF_NO_MENU=1` (`BF_MENU_PRESS` without `BF_MAP` shows it, with `BF_CAPTURE` too).
Test hooks: `BF_MENU_SHOT=<file.png>` saves the menu and quits;
`BF_MENU_SCREEN=title|main|multiplayer|dm_type|sdm_type|setup|bots|teams|members|dm|sdm|loading|editor|options|demos|demos_menu|demos_videos` (or the
campaign path's `campaign|profile|slot|name|difficulty|join`, or the map editor's menu's
`editor_menu|editor_create|editor_name|editor_load|editor_delete|editor_rename|editor_import`, or HOST
SESSION's `host_name|peers`, #788, or JOIN SESSION's `sessions|join_code|join_peers`, #789) with
`BF_MENU_PICK=<n>` picks the screen and entry:
`main`, the main menu: 0 CAMPAIGN, 1 MULTIPLAYER, 2 EDITOR, 3 OPTIONS, 4 CREDITS (**#310 moved
these**: it was 1 DEATHMATCH, 2 SQUAD DEATHMATCH, 3 EDITOR, 4 OPTIONS, 5 CREDITS); `multiplayer`,
the MULTIPLAYER submenu: 0 DEATHMATCH, 1 SQUAD DEATHMATCH; `dm_type` and `sdm_type`, the mode's
panel (#785, DEATHMATCH TYPE / SQUAD DEATHMATCH TYPE): 0 the local match, 1 HOST SESSION, 2 JOIN
SESSION; `setup`, `teams` and `members`, the
match's screens (#420: its rules page, 0 DEATHMATCH RULES, 1 SQUAD DEATHMATCH RULES, its two teams'
squads, its member; `BF_MENU_SQUAD=<n>` picks TEAM 1's squad); `bots`, a local deathmatch's BOTS
page (#809) with n bots, 1 to 7 (7 without a pick), on BOT 1's character, its rows as they start
(RANDOM, No Allegiance, STANDARD); `dm` and `sdm`, SELECT MISSION of the
deathmatch arenas / the squad deathmatch maps (as before #310), the pick being the map;
`editor` is the main menu on EDITOR; `options`, the OPTIONS screen (#507) on the tab n (0 AUDIO
.. 4 LANGUAGE, 5 GAME FILES, 6 PROFILE; a tab without rows gives the first with); the map editor's menu (#309):
`editor_menu` on its entry n (0 CREATE LEVEL, 1 LOAD LEVEL, 2 IMPORT LEVEL, 3 TEST LEVEL),
`editor_create` CREATE LEVEL on ground n (0 the checker, n the list's n-th texture, 1 without a
pick; the list is in about a second after the screen opens: a shot at `BF_MENU_SHOT_FRAME=600`
shows it), `editor_name` the same with its Name row's keyboard open (#690), `editor_load` LOAD LEVEL on the maps folder's map n (`BF_MAPS_DIR`'s), `editor_delete`
the same with its delete question up and `editor_rename` with the map's rename open, `editor_import`
IMPORT LEVEL on level n; each with the main menu's selection on EDITOR for the way back;
`host_name` and `peers`, HOST SESSION's SESSION NAME and WAITING FOR PEERS (#788), hosting 0 a
deathmatch, 1 a squad deathmatch, 2 the campaign (`BF_HOST_CODE=<code>`: a join code shown there);
`sessions`, `join_code` and `join_peers`, JOIN SESSION's list, ENTER CODE and WAITING FOR PEERS as a
client (#789), for 0 a deathmatch, 1 a squad deathmatch, 2 the campaign
(`BF_TEST_SESSIONS="<name>,<map>;..."`: the list's sessions);
`demos`, `demos_menu` and `demos_videos` are the Xbox Game Demos launcher's main list
(`BF_MENU_PICK` 0 Demos, 1 Videos), its Demos submenu (0 Tao Feng, 1 Mech Assault) and its Videos
submenu (0 Amped 2, 1 Fable, 2 Phantasy Star, 3 Sudeki, 4 Halo 2) — a press during an animation
is ignored, as CDX ignores input while its list moves;
`BF_MENU_SHOT_FRAME=<n>` takes the shot at frame n (screenshots step a fixed 1/60 s a frame, to
catch the animations); `BF_MENU_GO=1` plays the picked map (on `multiplayer`, `dm_type`,
`sdm_type`, `setup` or `bots`: the picked mode's first map), or on EDITOR opens the map editor
on the test map, the editor's menu's TEST LEVEL (the screenshot hook runs on into it); it does so once a
run, or with `BF_TEST_AGAIN=<n>` each time the front end is back, for n maps (#1058:
[testtools/memory.md](testtools/memory.md));
`BF_MUTE=1` keeps the front end silent (#447: the menu music, the menu sounds and the opening
and credits movies' sound start nothing; it was read only by the map's sound, so a muted run that
reached the menus played the music on the PC), and `BF_SOUND_LOG=1` prints each front-end sound as
`menu sound: menu music (BF_MUTE: not played)` (a menu sound as its id and volume,
`menu sound: f3a5b12b vol 0.55`; the movies' as `opening movie sound` and `credits
movie sound`). Checked on a bounded run
(`BF_MENU_PRESS="a@0.5;a@2.0" BF_MENU_FRAMES=80 BF_SOUND_LOG=1 BF_MUTE=1 BF_BACKGROUND=1`): the
same binary with the mute check forced off logged the music and the sounds as spawned, with it
none is. That run skips the opening movies (`BF_MENU_PRESS` starts at the menu), so the movies'
path, the opening's and the credits', is checked by reading the code only, not run.
`BF_TEST_BACK=<n>` goes back to the menu after n frames of a map
(of the map editor too; under `BF_CAPTURE` the first 60 frames of a run are its warm-up, uncaptured).
`BF_MENU_PRESS=<key>@<s>[:<held s>][;...]` presses keys (`a`, `b`, `x`, `up`, `down`, `left`,
`right`, `start`, since #507 `tab_prev`, `tab_next`, and since #309 the map editor's menu's `y`
(listed before but never read: now LOAD LEVEL's rename and the question's yes), `n`, `delete`,
`erase` (Backspace on the rename), `done` (Enter there) and `type=<text>`, the text typed there
as the keyboard types it, its case kept: no `;`, `,` or `@` in it, which the hook reads itself)
that many seconds after the menu first opens, one a frame (the opening movies are skipped); a
direction given a held time stays down that long, and repeats on the menu's timer as a held key
does (`right@9.0:3.0`; #882, "A held direction" above); `erase`, `done` and `type=` drive HOST SESSION's SESSION NAME too (#788), both
ENTER NAMEs (#878), and JOIN SESSION's ENTER CODE, which `y` opens from the session list (#789); a press
with `p<n>:` before it (n from 1 to 4, any case: `p2:start@9.5`, `P3:right@10:0.5`) is simulated
device n's, a pad of its own, and one without is device 1's, the menus' (#787: the match join pages
give each device its quadrant; with the hook the devices there are those it names, so a run sees the
same on any machine; `p5:` and the like aren't prefixes, read as a key name); since #874
`point=<x>:<y>` moves the mouse to pixel (x, y) of the window, as of a captured 1280 × 720 frame, and
`click=<x>:<y>` clicks it there: the press goes to the mouse target drawn on top at the pixel, found
from each target's computed box as the UI finds the real mouse's (`BF_BACKGROUND` drops the mouse's
events, and the hook doesn't move the window's cursor), so it reaches the targets `input` reads (the
main menu and the MULTIPLAYER screens, the campaign path, SELECT MISSION's carousel, the editor's menu,
HOST and JOIN SESSION, DEMOS, the join page, DEATHMATCH RULES' BOTS label and the BOTS page; OPTIONS
reads its mouse itself and isn't reached: play_menu.rs `target_under`); one with no target under it
prints `menu: BF_MENU_PRESS: no target under click=<x>:<y>`, or `point=`; either counts as the
keyboard-and-mouse device whatever its prefix, not as a simulated pad, so an A from a click that opens
the join page (the BOTS page's A legend) gives its first quadrant to the keyboard, which the hook's
keys don't drive, and a click on the join page acts as the keyboard's;
with `BF_CAPTURE=<dir>` each menu frame is saved as `menu_NNN.png`, a fixed 1/15 s a
frame, and the run goes on through a briefing (`brief_NNN.png`) into the map (`frame_NNN.png`,
`BF_CAPTURE_FRAMES` of them, then it quits); `BF_MENU_FRAMES=<n>` quits after n menu frames.
Since #740 the versus pages lock what the DNA unlocks lock, and a run with a test hook has no saves,
so it has the unlocks' defaults: Select Character's sixteen game characters past Tex, Flint, Brutus
and Hawk, and every squad that seats one of them (Brute Force vs the Feral Hunting Pack opens as Brute
Force vs Brute Force). A versus recipe older than #740 needs `BF_TEST_UNLOCK=all` to run as it was
recorded (#420's squad deathmatch walk and #786's SELECT SQUAD keys below have it).

```sh
# the campaign path to JOIN CAMPAIGN on take01's timeline, 470 menu frames
BF_MENU_PRESS="a@0.5;a@2.0;a@4.7;a@7.3;a@12.5;a@15.7;a@18.3;a@27.8" BF_MENU_FRAMES=470 BF_CAPTURE=cap \
  BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# EDITOR (two downs) > TEST LEVEL (three downs, #309), the map editor, back to the editor's menu
# on TEST LEVEL after 130 frames, B to the main menu, then MULTIPLAYER > DEATHMATCH's first arena
# through DEATHMATCH TYPE, DEATHMATCH RULES and JOIN DEATHMATCH (#785 added the panel's A, and the
# match has BOTS' default, since #852 the map's own count, three bots on mp1, left as they start: the
# rules page's A goes on to the join page, #874; #786's join page takes four A's; the presses'
# clock runs in the menu and LOADING only, and the editor's LOADING takes about 11 s of it: the
# second set waits it out)
BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;a@2.5;down@3.5;down@4.0;down@4.5;a@5.5;b@25;up@26;a@27;a@28;a@29;a@30;a@31;a@32;a@33;a@34;a@35" \
  BF_TEST_BACK=130 BF_CAPTURE=cap BF_CAPTURE_FRAMES=140 BF_MENU_FRAMES=800 BF_TOOLS_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 \
  BF_MAPS_DIR=<a scratch folder> cargo run --bin bf_play
# a screenshot in the editor, opened from the menu's EDITOR (TEST LEVEL's map)
BF_MENU_SCREEN=editor BF_MENU_GO=1 BF_MENU_SHOT=editor.png BF_MENU_SHOT_FRAME=900 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the map editor's menu (#309): CREATE LEVEL at 128 m on the list's second texture, the map made
# (a capture's ground list comes in at once), back to the editor's menu after 130 frames
BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;a@2.5;a@3.5;right@4.5;down@5.0;right@5.5;a@6.5" BF_TEST_BACK=130 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=100 BF_MENU_FRAMES=600 BF_MUTE=1 BF_BACKGROUND=1 BF_MAPS_DIR=<a scratch folder> cargo run --bin bf_play
# LOAD LEVEL: delete the first saved map (X, then N: kept; Delete, then B: kept; X, then Y:
# deleted), then rename the next: Y, its name rubbed out, "Desert" typed, DONE
BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;a@2.5;down@3.5;a@4.5;x@5.5;n@7.0;delete@8.0;b@9.0;x@10.0;y@11.5;y@13.0;erase@14.0;erase@14.3;erase@14.6;erase@14.9;erase@15.2;erase@15.5;type=Desert@16.0;done@17.0;b@19;b@20" \
  BF_MENU_FRAMES=330 BF_CAPTURE=cap BF_MUTE=1 BF_BACKGROUND=1 BF_MAPS_DIR=<a scratch folder> cargo run --bin bf_play
# screenshots of the editor's menu's screens (BF_MENU_PICK: the entry, the ground, the saved map, the level)
BF_MENU_SCREEN=editor_delete BF_MENU_PICK=3 BF_MENU_SHOT=delete.png BF_MAPS_DIR=<a scratch folder> BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# MULTIPLAYER > DEATHMATCH > DEATHMATCH TYPE's local match > the first arena (mp1) through
# DEATHMATCH RULES and JOIN DEATHMATCH (#420; #785 added the panel's A and B, and the match has BOTS'
# default: since #852 the map's own count, three bots on mp1, drawn with the test seed: the log's
# `starts: bot 1 (Feral Shaman, No Allegiance): side 7, start_point1 (1), its slot's point; ...` to
# `bot 3 (Seer Slave, ...)`; #786's join page takes four A's: Select Profile, Select Team, Select
# Character, the ready line), back to its SELECT MISSION after 70 map frames (10 captured, after the
# warm-up), then B back through the panel, the submenu and the main menu to the title. The rules page's
# A goes on to the join page, bots or not (#874; from #809 to #874 it opened the BOTS page first)
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;a@5.5;a@6.5;a@7.5;a@8.5;a@9.5;a@10.5;b@18;b@19;b@20;b@21" BF_TEST_BACK=70 \
  BF_MENU_FRAMES=360 BF_CAPTURE=cap BF_CAPTURE_FRAMES=100 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the BOTS page's keys (#809; #874): BOTS 3 to 7 on the rules page, A on the BOTS row; BOT 1's character
# Right (Tex), Left twice (RANDOM, then round to the list's last, the Seer Slave); E, Right (No
# Allegiance round to Blue); E, Left (STANDARD round to BRUTAL); E (round to the character), Q (back to
# the difficulty); Down, Left (BOT 2 BRUTAL); Up, Up (BOT 1, then round to BOT 7: #950); B to the rules page,
# A back on the BOTS row (BOT 1's character, the rows kept); A to the join page, B (asleep), B (back to
# the rules page, `join: p1 Leave`); A (the BOTS page again), A and the join page's four A's into mp1
# with the match at BRUTAL: `bots: bot 1 (Seer Slave, Blue): BRUTAL, n 4 (...)`, bot 2 BRUTAL, bots 3-7
# STANDARD, n -4 (their rows', not the match's)
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;a@5.5;down@6.5;down@7.0;right@7.5;right@7.8;right@8.1;right@8.4;a@9.0;right@10.0;left@10.5;left@11.0;tab_next@12.0;right@12.5;tab_next@13.5;left@14.0;tab_next@15.5;tab_prev@16.0;down@16.5;left@17.0;up@17.5;up@18.0;b@19.0;a@20.0;a@21.0;b@22.0;b@22.5;a@23.5;a@24.5;a@25.5;a@26.0;a@26.5;a@27.0" \
  BF_DIFFICULTY=brutal BF_MENU_FRAMES=600 BF_CAPTURE=cap BF_CAPTURE_FRAMES=15 BF_SOUND_LOG=1 BF_JOIN_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the rules page's BOTS row (#874): down to it (the A legend "A Set Up Bots", the help line under the
# description), Left to NONE ("A Select", no line), A to the join page
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;a@5.5;down@6.5;down@7.0;left@8.0;left@8.5;left@9.0;a@10.0" \
  BF_MENU_FRAMES=170 BF_CAPTURE=cap BF_SOUND_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the BOTS page's mouse (#874), by point= and click= (window pixels): A on the BOTS row; BOT 2's
# character pointed at (selected), clicked (on, to Tex) and its left arrow clicked (back to RANDOM);
# BOT 1's team (Blue); BOT 3's difficulty (HARD) and its left arrow twice (STANDARD, round to BRUTAL);
# B's legend (the rules page), the BOTS label (the page again, its rows kept), A's legend (the join page)
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;a@5.5;down@6.5;down@7.0;a@8.0;point=470:249@9.0;click=470:249@10.0;click=358:249@11.0;click=690:213@12.0;click=890:285@13.0;click=800:285@14.0;click=800:285@15.0;click=628:630@16.0;click=422:382@17.0;click=394:630@18.0" \
  BF_MENU_FRAMES=300 BF_CAPTURE=cap BF_SOUND_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# START with one player and every bot on the player's team (#809): BOTS 3 to 1, A; E, Right (bot 1
# Blue), A; the join page's four A's, the player on Blue: `join: p1 Refused(h_f0aa3e49) on quadrant
# 1`, "All players may not be on the same team!" and the error sound; B twice to Select Team, Right
# (Red), A, A, A: the match, `bots: bot 1 (Feral Shaman, Blue): STANDARD, n -4 (...)`
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;a@5.5;down@6.5;down@7.0;left@7.5;left@7.8;a@8.5;tab_next@9.5;right@10.0;a@11.0;a@12.0;a@12.5;a@13.0;a@13.5;b@16.0;b@16.5;right@17.0;a@17.5;a@18.0;a@18.5" \
  BF_MENU_FRAMES=450 BF_CAPTURE=cap BF_CAPTURE_FRAMES=15 BF_SOUND_LOG=1 BF_JOIN_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# a screenshot of the BOTS page with seven bots (#809)
BF_MENU_SCREEN=bots BF_MENU_PICK=7 BF_MENU_SHOT=bots.png BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the same through SQUAD DEATHMATCH (one more down in the submenu, and SELECT SQUAD after SQUAD
# DEATHMATCH RULES; its first map is sdm_e40; BF_TEST_UNLOCK=all keeps Team 2's Feral Hunting Pack, #740)
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;down@3.5;a@4.5;a@5.5;a@6.5;a@7.5;a@8.5;a@9.5;a@10.5;a@11.5;a@12.5;b@20;b@21;b@22;b@23" BF_TEST_BACK=70 \
  BF_TEST_UNLOCK=all BF_MENU_FRAMES=380 BF_CAPTURE=cap BF_CAPTURE_FRAMES=100 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the join page's quadrant (#786), deathmatch: INVERTED and back to DEFAULT, A; Blue, Red, Green, A;
# Tex to Flint, A to the ready line; then B back page by page to "Press START to Join", A to join
# again, A through the pages to the ready line and START into mp1 as Flint (the frames: #786's
# checks below)
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;a@5.5;a@6.5;right@7.5;left@8.0;a@8.5;right@9.5;right@10.0;a@10.5;right@11.5;a@12.5;b@13.5;b@14.0;b@14.5;b@15.0;a@16.0;a@17.0;a@17.5;a@18.0;start@19.0" \
  BF_MENU_FRAMES=400 BF_CAPTURE=cap BF_CAPTURE_FRAMES=20 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# SELECT SQUAD's keys (#786): Team 2's row, its squad right and left round to Brute Force, Team 1's
# row, left round to the list's last (the Seer Zealots) and right back, A to the join page, B, B back
# to SELECT SQUAD, B to the rules page (BF_TEST_UNLOCK=all since #740: the squads open, as recorded)
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;down@3.5;a@4.5;a@5.5;a@6.5;a@7.5;down@8.5;right@9.5;left@10.5;left@11.0;up@12.0;left@13.0;right@14.0;a@15.0;b@16.0;b@17.0;b@18.0" \
  BF_TEST_UNLOCK=all BF_MENU_FRAMES=290 BF_CAPTURE=cap BF_SOUND_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# two devices on JOIN DEATHMATCH (#787): device 2 wakes the second quadrant (START) and takes
# INVERTED; the first player ready while the second isn't ("Still waiting on players."); both on Blue
# ("All players may not be on the same team!"); the second back two pages to Red and ready: two
# players ready, Reloaded's box, A back to the page
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;a@5.5;a@6.5;p2:start@7.5;p2:right@8.0;a@8.5;p2:a@9.0;a@9.5;start@10.0;start@10.5;p2:left@11.0;p2:a@11.5;p2:a@12.0;start@15.0;p2:b@19.5;p2:b@20.0;p2:right@20.5;p2:a@21.0;p2:a@21.5;p2:start@22.0;a@24.0" \
  BF_MENU_FRAMES=390 BF_CAPTURE=cap BF_JOIN_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# four devices on JOIN SQUAD DEATHMATCH (#787): devices 2-4 wake the other three (teams 2, 1, 2:
# 0x7cc60's); all through their pages; device 3 Right onto Flint, the first player's, refused ("This
# character has been taken."), Left to Hawk; START with four ready: the box, A back
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;down@3.5;a@4.5;a@5.5;a@6.5;a@7.5;a@8.5;p2:start@9.5;p3:start@10.0;p4:start@10.5;a@11.0;a@11.5;a@12.0;p2:a@12.5;p2:a@13.0;p2:a@13.5;p3:a@14.0;p3:a@14.5;p3:right@15.0;p3:right@15.4;p3:right@15.8;p3:a@16.3;p3:left@16.8;p3:a@17.3;p4:a@17.8;p4:a@18.3;p4:a@18.8;start@20.5;a@23.0" \
  BF_MENU_FRAMES=375 BF_CAPTURE=cap BF_JOIN_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# squad deathmatch's refusals (#787): device 2 on team 1 too and ready, its START while the first
# player is on Select Profile ("Still waiting on players."), the first player ready, START ("One of
# the squads is empty.")
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;down@3.5;a@4.5;a@5.5;a@6.5;a@7.5;a@8.5;p2:start@9.5;p2:a@10.0;p2:left@10.5;p2:a@11.0;p2:a@11.5;p2:start@12.0;a@13.0;a@13.5;a@14.0;start@16.5" \
  BF_MENU_FRAMES=310 BF_CAPTURE=cap BF_JOIN_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# a made profile held and one player with no bots (#787; a scratch saves folder with
# profiles/SARGE.toml, `version = 1`, `[player-profile]`, `name = "SARGE"`, and no install.toml, which a
# match started with SARGE writes): BOTS to NONE (three Lefts since #852: picking mp1 sets it to 3), the
# first player takes SARGE; device 2 wakes, Right twice to SARGE, A ("Custom profile already
# selected."), B to sleep; the first player ready, START ("Need at least two players to start.")
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;a@5.5;down@6.5;down@7.0;left@7.5;left@7.8;left@8.1;a@8.5;right@9.5;right@10.0;a@10.5;p2:start@11.0;p2:right@11.5;p2:right@12.0;p2:a@12.5;p2:b@13.5;a@14.0;a@14.5;start@17.0" \
  BF_MENU_FRAMES=330 BF_CAPTURE=cap BF_JOIN_LOG=1 BF_SAVES_DIR=<the scratch folder> BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# JOIN DEATHMATCH's locks (#740), by the unlocks' defaults: Select Character Right four times to the
# Confed Marine (greyed under the padlock, menu frame 165), A ("This character is locked." and the
# error sound), A again 2.4 s later (the line cut: off a frame, then up for its own 4 s), Left back
# to Tex and A (the ready line); with BF_TEST_UNLOCK=all the Confed Marine is in colour, no padlock
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;a@5.5;a@6.5;a@7.5;a@8.5;right@9.5;right@10.0;right@10.5;right@11.0;a@12.0;a@14.4;left@19.0;left@19.5;left@20.0;left@20.5;a@21.5" \
  BF_MENU_FRAMES=345 BF_CAPTURE=cap BF_JOIN_LOG=1 BF_MISSION_LOG=1 BF_SOUND_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# SELECT SQUAD's locks (#740), by the defaults: the page opens on Brute Force vs Brute Force (Reloaded's
# start has the Feral Hunting Pack for team 2, locked); team 1 Right to the Seer Coven (greyed under
# its padlock), A ("Unlock all members to use squad."); team 2 to the Shrike Raiders and team 1 back to
# Brute Force, A (refused for team 2's); team 2 back to Brute Force, team 1 Right through the Ferguson
# Platoon (locked), the Terrorist Cell (open), the Kingman Posse, the Mutant Horde, the V-Squad and the
# McTavish Clan (locked) to The Red Hand (open), A: the join page
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;down@3.5;a@4.5;a@5.5;a@6.5;a@7.5;right@9.0;right@9.5;right@10.0;a@11.0;down@15.5;right@16.0;right@16.5;up@17.0;left@17.5;left@18.0;left@18.5;a@19.5;down@24.0;left@24.5;left@25.0;up@25.5;right@26.0;right@26.5;right@27.0;right@27.5;right@28.0;right@28.5;right@29.0;right@29.5;right@30.0;right@30.5;a@31.5" \
  BF_MENU_FRAMES=500 BF_CAPTURE=cap BF_MISSION_LOG=1 BF_SOUND_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the character cheat (#740), three runs with one scratch saves folder, empty for the first: CAMPAIGN,
# its CAMPAIGN TYPE, SELECT PROFILE's Y; on ENTER NAME (DONE lit) Up x3 to G, A; Right x4 to A, A; Down,
# Left x3 to R, A; Left x4 to N, A; Up, Right to E, A; Down, Right x3 to R, A; Up x3 to DONE, A; PROFILE
# OPTIONS' B; A on GARNER (the line, SELECT CAMPAIGN); B x3 to the main menu; DEATHMATCH through to
# Select Character, Right x4 to the Confed Marine (open), A (ready)
BF_MENU_PRESS="a@0.5;a@2.0;a@4.0;y@6.0;up@7.5;up@7.9;up@8.3;a@8.7;right@9.1;right@9.5;right@9.9;right@10.3;a@10.7;down@11.1;left@11.5;left@11.9;left@12.3;a@12.7;left@13.1;left@13.5;left@13.9;left@14.3;a@14.7;up@15.1;right@15.5;a@15.9;down@16.3;right@16.7;right@17.1;right@17.5;a@17.9;up@18.3;up@18.7;up@19.1;a@19.5;b@22.0;a@24.0;b@30.0;b@31.5;b@33.0;down@34.5;a@35.5;a@36.5;a@37.5;a@38.5;a@39.5;a@40.5;a@41.5;right@43.0;right@43.5;right@44.0;right@44.5;a@45.5" \
  BF_SAVES_DIR=<a scratch folder> BF_PROFILE_LOG=1 BF_MISSION_LOG=1 BF_JOIN_LOG=1 BF_MENU_FRAMES=720 BF_CAPTURE=cap BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# then, the same folder: SELECT PROFILE opens on GARNER, A (the line); B x3; SQUAD DEATHMATCH to SELECT
# SQUAD, team 1 Right x4 to the Ferguson Platoon (open), A (the join page)
BF_MENU_PRESS="a@0.5;a@2.0;a@4.0;a@6.0;b@8.0;b@9.5;b@11.0;down@12.5;a@13.5;down@14.5;a@15.5;a@16.5;a@17.5;a@18.5;right@20.0;right@20.5;right@21.0;right@21.5;a@23.0" \
  BF_SAVES_DIR=<the same folder> BF_PROFILE_LOG=1 BF_MISSION_LOG=1 BF_MENU_FRAMES=390 BF_CAPTURE=cap BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# then: A on GARNER (the line); B, Up x2 to DEFAULT, A (the cheat off, no line); B x3; DEATHMATCH to
# Select Character, Right x4 to the Confed Marine (locked), A ("This character is locked.")
BF_MENU_PRESS="a@0.5;a@2.0;a@4.0;a@6.0;b@8.0;up@9.5;up@10.0;a@11.0;b@13.0;b@14.5;b@16.0;down@17.5;a@18.5;a@19.5;a@20.5;a@21.5;a@22.5;a@23.5;a@24.5;right@26.0;right@26.5;right@27.0;right@27.5;a@28.5" \
  BF_SAVES_DIR=<the same folder> BF_PROFILE_LOG=1 BF_MISSION_LOG=1 BF_JOIN_LOG=1 BF_MENU_FRAMES=510 BF_CAPTURE=cap BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the first's keys in a fresh folder, but PROFILE OPTIONS left with A (Accept): "Saving...", then the line on
# SELECT CAMPAIGN (the check on the profile made, 0xf6732); B x3; DEATHMATCH to the Confed Marine (open), A
BF_MENU_PRESS="a@0.5;a@2.0;a@4.0;y@6.0;up@7.5;up@7.9;up@8.3;a@8.7;right@9.1;right@9.5;right@9.9;right@10.3;a@10.7;down@11.1;left@11.5;left@11.9;left@12.3;a@12.7;left@13.1;left@13.5;left@13.9;left@14.3;a@14.7;up@15.1;right@15.5;a@15.9;down@16.3;right@16.7;right@17.1;right@17.5;a@17.9;up@18.3;up@18.7;up@19.1;a@19.5;a@22.0;b@29.0;b@30.5;b@32.0;down@33.5;a@34.5;a@35.5;a@36.5;a@37.5;a@38.5;a@39.5;a@40.5;right@42.0;right@42.5;right@43.0;right@43.5;a@44.5" \
  BF_SAVES_DIR=<another scratch folder> BF_PROFILE_LOG=1 BF_MISSION_LOG=1 BF_JOIN_LOG=1 BF_MENU_FRAMES=720 BF_CAPTURE=cap BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the panels and the rules pages (#785): DEATHMATCH TYPE's HOST SESSION box (B does nothing, A
# closes it), JOIN SESSION's, back to the local match, B to the submenu; SQUAD DEATHMATCH TYPE,
# SELECT MISSION, SQUAD DEATHMATCH RULES: SCORE LIMIT to 15 and held there, TIME LIMIT held at 5:00
# then 10:00, down past the last row (the error sound; since #950 the first row, with the move sound); B back through SELECT MISSION, the panel and
# the submenu to the main menu (#785's record: since #788 and #789 HOST SESSION and JOIN SESSION
# open their pages, so the presses after the panel's land elsewhere)
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;down@4.5;a@5.5;b@6.5;a@7.5;down@8.5;a@9.5;a@10.5;up@11.5;up@12.0;b@13.0;down@14.0;a@15.0;a@16.0;a@17.0;right@18.0;right@18.5;right@19.0;right@19.5;down@20.0;left@20.5;right@21.0;down@21.5;b@22.5;b@23.5;b@24.5;b@25.5" \
  BF_MENU_FRAMES=400 BF_CAPTURE=cap BF_SOUND_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# a deathmatch on mp1 with bots (#785): SCORE LIMIT 5, BOTS at its default (since #852 mp1's
# three; one squad of four before); four kills credited, the player put beside start_point12, where
# bot 1 starts (the test seed's Feral Shaman), firing at the nearest hostile: the slots' lines (#853),
# `match: t 5.93: you (Blue) killed bot 1 (Feral Shaman, No Allegiance): ...`, `match: t 5.93: the top
# score 5, Blue's (...) (the score limit): a 0.5 s fade to black`, `match over: the top score 5,
# Blue's (...) in 6.5 s (the score limit): the results screen` (#217's). These are the figures since
# #874, the bots untouched and so STANDARD; BOT 1 to 3 set to HARD on the BOTS page give main's
# 5.40 and 5.9 s. BF_BOTS_START=4, since #852: bot k on the map's point 3 + k in list order, bot 1 on
# start_point12; BF_BOTS_START=1 before, the squad's fourth there; without it the bots start on their
# slots' points, start_point1-3, none in his sight)
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;a@5.5;right@6.5;a@7.5;a@8.5;a@9.5;a@10.5;a@11.5" BF_BOTS_START=4 \
  BF_MATCH_KILLS=4 BF_TEST_WARP="2,me,10,-18,-125,22" BF_TEST_AIM_HOSTILE=3 BF_TEST_HEALTH=5000 BF_MENU_FRAMES=330 \
  BF_CAPTURE=cap BF_CAPTURE_EVERY=5 BF_CAPTURE_FRAMES=900 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# where the squads start (#792): the log's `starts:` lines and the least distance between two squads,
# on any multiplayer map: a deathmatch with three bots (since #852 one character each on
# start_point1-3; three bot squads of four before), then a squad deathmatch (the Feral
# Hunting Pack's squad against the Shrike Raiders': the squad page's rows 1 and 2, Brute Force's
# row 0); BF_SIGHT_LOG=1 shows who sees whom from the start
BF_MAP=mp1 BF_DEATHMATCH=1 BF_MATCH=0.5,-,3 BF_SIGHT_LOG=1 BF_CAPTURE=cap BF_CAPTURE_FRAMES=45 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
BF_MAP=sdm_e34 BF_MATCH=0.5,-,0,1,2 BF_SIGHT_LOG=1 BF_CAPTURE=cap BF_CAPTURE_FRAMES=45 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the deathmatch's characters (#852): seven bots, each on its slot's point, the watch's places each
# second (the same on mp2, mp4, mp7 and mp8); BF_VIEW_AT=<x>,<y+10>,<z+15>,0,-27 looks down on a point.
# BF_BOTS names the seven the record below has (bots in turn before the draw); BF_MATCH=0.5,-,7 in its
# place draws seven with the test seed
BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="flint;brutus;hawk;confed marine;militia;gunthar ghent;mctavish" BF_GOAL_WATCH=1 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=60 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# their teams (#852; the seven named as above, the watch every 0.5 s): bots 4 and 7, the Confed
# Marine and McTavish. On No Allegiance (the recipe above with BF_GOAL_WATCH=0.5) the Confed Marine
# takes McTavish from 0.53 s, and McTavish takes bot 6, Gunthar Ghent; both Blue, the Confed Marine
# takes no one (McTavish still takes Gunthar Ghent); Blue and Red, it takes McTavish again. Then the
# player 5 m in front of bot 1, Flint, he on Red and it on No Allegiance: it takes him at once and
# hits him from 2.73 s, and the same with BF_TEAM=none; with `flint:red` first in BF_BOTS, bot 1 on
# Red, it takes no one
BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="flint;brutus;hawk;confed marine:blue;militia;gunthar ghent;mctavish:blue" BF_TEAM=red \
  BF_GOAL_WATCH=0.5 BF_CAPTURE=cap BF_CAPTURE_FRAMES=90 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="flint;brutus;hawk;confed marine:blue;militia;gunthar ghent;mctavish:red" BF_TEAM=green \
  BF_GOAL_WATCH=0.5 BF_CAPTURE=cap BF_CAPTURE_FRAMES=90 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="flint;brutus;hawk;confed marine;militia;gunthar ghent;mctavish" BF_TEAM=red BF_TEST_GOTO=9.8,24.5,9.8,24.5,21 \
  BF_TEST_HEALTH=5000 BF_GOAL_WATCH=0.5 BF_CAPTURE=cap BF_CAPTURE_FRAMES=60 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# everyone on one team (#852): `bots: refused: "All players may not be on the same team!" (...)`, no bot
BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="flint:blue;hawk:blue" BF_TEAM=blue BF_CAPTURE=cap BF_CAPTURE_FRAMES=20 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# Reloaded's own characters as bots (#852, the product owner's decision of 2026-12-19): seven, by name,
# by type key and by place, each its type of reloaded/dm (`bot type h_<key>: ... (model)` under
# BF_COMBAT_LOG) on its slot's point
BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="edward kingman;mp_lesser_priest;33;supermutant;sgt. gonzales;feral meancast;red hand" \
  BF_COMBAT_LOG=1 BF_GOAL_WATCH=1 BF_CAPTURE=cap BF_CAPTURE_FRAMES=60 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the respawn and the score (#853): the player killed by bot 1 at 3 s and 12 s (`by=npc1`), the death
# camera to frame 135 and the cut to start_point14 at frame 136, the second respawn at 18.07 s
BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="flint;brutus;hawk" BF_TEST_HURT="tex,1000:by=npc1,3,12" \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=300 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the respawn's kit (#853): through the front end as the game's Tex, his clips at 20 (BF_TEST_CLIP), killed
# at 3 s: the Medkit and the reserve again at the respawn (the inventory's and the reserve's lines), the
# clip 80 at frame 136
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;a@5.5;right@6.5;a@7.5;a@8.5;a@9.5;a@10.5;a@11.5" BF_MENU_FRAMES=330 \
  BF_TEST_HURT="tex,1000:by=npc1,3" BF_TEST_CLIP=20 BF_INVENTORY_LOG=1 BF_AMMO_LOG=1 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=160 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the credit (#853): the player's own hand at 2 s and a fall at 10 s (-1 each); a Blue bot killing the Blue
# player (-1, no kill); the No Allegiance player shooting a No Allegiance bot (+1 and +1 at 6.60 s), its
# respawn at 12.67 s and its old body gone 2.0 s after (frame 219)
BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="flint;brutus;hawk" BF_TEST_HURT="tex,1000:by=tex,2;tex,1000:fall,10" \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=250 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="flint:blue;hawk:red" BF_TEAM=blue BF_TEST_HURT="tex,1000:by=npc1,3" \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=150 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="flint;brutus;hawk" BF_TEAM=none BF_TEST_WARP="0.5,me,9.8,24.5,90,21" \
  BF_TEST_AIM_HOSTILE=1 BF_TEST_HEALTH=5000 BF_CAPTURE=cap BF_CAPTURE_FRAMES=240 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the end (#853): the score limit 2 with one kill credited, the kill at 6.60 s, black at frame 106, the end at
# 7.1 s; the time limit (6 s) with bot 1 at 1
BF_MAP=mp1 BF_DEATHMATCH=1 BF_MATCH="5,2" BF_MATCH_KILLS=1 BF_BOTS="flint;brutus;hawk" BF_TEAM=red \
  BF_TEST_WARP="0.5,me,9.8,24.5,90,21" BF_TEST_AIM_HOSTILE=1 BF_TEST_HEALTH=5000 BF_CAPTURE=cap BF_CAPTURE_FRAMES=200 \
  BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
BF_MAP=mp1 BF_DEATHMATCH=1 BF_MATCH="0.1" BF_BOTS="flint" BF_TEST_HURT="tex,1000:by=npc1,2" BF_CAPTURE=cap \
  BF_CAPTURE_FRAMES=150 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# where (#853): one bot, the Shrike Heavy as in D2a, the player killed at 2 s: the bot on start_point1 (its
# own), on start_point14 (BF_BOTS_START=6) and on start_point0 (BF_BOTS_START=0, the player put on
# start_point14 by BF_TEST_GOTO): the player respawns on start_point14, start_point1 and start_point3
BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="shrike heavy" BF_TEST_HURT="tex,1000:by=npc1,2" BF_CAPTURE=cap BF_CAPTURE_EVERY=10 \
  BF_CAPTURE_FRAMES=150 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="shrike heavy" BF_BOTS_START=6 BF_TEST_HURT="tex,1000:by=npc1,2" BF_CAPTURE=cap \
  BF_CAPTURE_EVERY=10 BF_CAPTURE_FRAMES=150 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="shrike heavy" BF_BOTS_START=0 BF_TEST_GOTO=-51.25,-46.49,-51.25,-46.49,36 \
  BF_TEST_HURT="tex,1000:by=npc1,2" BF_CAPTURE=cap BF_CAPTURE_EVERY=10 BF_CAPTURE_FRAMES=150 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# a squad deathmatch's rounds (#792; since #800 a round's end has its banner's 4 s before the next
# round, so rounds 1 and 2 end at 1 s and 6 s, frames 14 and 90, and rounds 2 and 3 start at 5 s and
# 10 s, frames 74 and 150; #792's record below has 1,2 and 45 frames): the log's `starts: round <n>:
# ...` lines (round 2 the sides swapped, round 3 back); BF_VIEW_AT looks down on team 1's points from
# the south, the other team's squad there, then the player's
BF_MAP=sdm_e34 BF_MATCH=0.5,-,0,1,2 BF_MATCH_ROUND=1,6 BF_CAPTURE=cap BF_CAPTURE_FRAMES=165 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
BF_MAP=sdm_e34 BF_MATCH=0.5,-,0,1,2 BF_MATCH_ROUND=1,6 BF_VIEW_AT=-79,36,14,0,-27 BF_CAPTURE=cap BF_CAPTURE_FRAMES=165 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# squad deathmatch's round end (#800): a wipe (the player's side killed at 2 s, so the Feral Hunting
# Pack wins the round), a round won by team 0 at 10 s, a tie at 16 s (TIE GAME, 2-2), the time limit
# at 24 s (TIME IS UP), then the fade and the match's end; the banners at frames 29, 150, 240 and 359
BF_MAP=sdm_e34 BF_MATCH=0.4,3,0,0,1 BF_TEST_HURT="0,1000,2;1,1000,2;2,1000,2;3,1000,2" BF_MATCH_ROUND="100,10@0,16@tie" \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=430 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the score limit with both teams Brute Force's squad (BRUTE FORCE [2] / WINS THE ROUND at 1 s, then
# WINS THE GAME at 8 s, its 0.5 s fade and the end); a tie at the limit (TIE ROUND); the time limit
# over a round's banner (the round's at 4 s, TIME IS UP at 6 s in its place)
BF_MAP=sdm_e34 BF_MATCH=5,2,0,0,0 BF_MATCH_ROUND=1,8 BF_CAPTURE=cap BF_CAPTURE_FRAMES=200 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
BF_MAP=sdm_e34 BF_MATCH=5,1,0,0,1 BF_MATCH_ROUND=2@tie BF_CAPTURE=cap BF_CAPTURE_FRAMES=110 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
BF_MAP=sdm_e34 BF_MATCH=0.1,5,0,0,1 BF_MATCH_ROUND=4 BF_CAPTURE=cap BF_CAPTURE_FRAMES=200 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the map across a new round (#800): Flint takes four Medkits at 2.9-3.0 s, the radiation barrel
# broken at 2.5 s, Brutus killed at 3 s (his two guns dropped); the round ends at 5 s, the view
# fixed over team 0's points; after the cut the barrel is still gone, the body and the guns gone, and
# BF_TEST_MEDKIT at 11 s finds "No Medkits" (the squad's store emptied)
BF_MAP=sdm_e34 BF_MATCH=5,5,0,0,1 BF_TEST_GOTO=10,33,14.6,30.9 BF_TEST_HIT=2.5 BF_TEST_HIT_NEAR=2.96,34.24 \
  BF_TEST_HURT="brutus,1000,3" BF_MATCH_ROUND=5 BF_TEST_MEDKIT=11 BF_VIEW_AT=5.3,46,48,0,-35 BF_SCENERY_LOG=1 BF_PICKUP_LOG=1 \
  BF_ITEM_LOG=1 BF_CAPTURE=cap BF_CAPTURE_FRAMES=190 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# no fire through a round's banner (#800): the trigger held from 1 s (BF_SHOT_LOG's shots at 1.1
# and 2.8 s, none in the banner's 3-7 s, then 7.1 s on); the bots' fight with a round ended at 1 s
BF_MAP=sdm_e34 BF_MATCH=5,5,0,0,1 BF_TEST_GOTO=5.3,38.5,5.3,38.5 BF_TEST_FIRE=1 BF_MATCH_ROUND=3 BF_SHOT_LOG=1 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=150 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
BF_MAP=sdm_e34 BF_MATCH=5,5,0,0,1 BF_BOTS_START=1 BF_TEST_AIM_HOSTILE=0.5 BF_MATCH_ROUND=1 BF_SHOT_LOG=1 \
  BF_CAPTURE=cap BF_CAPTURE_FRAMES=150 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# screenshots: DEATHMATCH TYPE on HOST SESSION; DEATHMATCH RULES (BF_MENU_PICK=1: SQUAD DEATHMATCH's);
# SELECT SQUAD; JOIN DEATHMATCH (BF_MENU_PICK=1: JOIN SQUAD DEATHMATCH), each title whole at 240
BF_MENU_SCREEN=dm_type BF_MENU_PICK=1 BF_MENU_SHOT=panel.png BF_MENU_SHOT_FRAME=200 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
BF_MENU_SCREEN=setup BF_MENU_PICK=0 BF_MENU_SHOT=rules.png BF_MENU_SHOT_FRAME=240 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
BF_MENU_SCREEN=teams BF_MENU_PICK=1 BF_MENU_SHOT=squad.png BF_MENU_SHOT_FRAME=240 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
BF_MENU_SCREEN=members BF_MENU_PICK=0 BF_MENU_SHOT=join.png BF_MENU_SHOT_FRAME=240 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# screenshots: the submenu on SQUAD DEATHMATCH; its first map straight away (BF_MENU_GO)
BF_MENU_SCREEN=multiplayer BF_MENU_PICK=1 BF_MENU_SHOT=sub.png BF_MENU_SHOT_FRAME=120 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
BF_MENU_SCREEN=multiplayer BF_MENU_PICK=1 BF_MENU_GO=1 BF_MENU_SHOT=map.png BF_MENU_SHOT_FRAME=700 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# the Game Demos launcher: DEMOS > Videos > Fable (plays fullscreen; returns on Videos with Fable
# picked), B to the main list, B to the title (the presses wait out each animation: the bar
# slide 0.22 s, a page slide 1.09 s)
BF_MENU_PRESS="down@0.3;a@0.8;down@1.3;a@1.8;down@3.2;a@3.8;b@4.8;b@5.3;b@6.8" BF_MENU_FRAMES=130 \
  BF_CAPTURE=cap BF_MUTE=1 BF_BACKGROUND=1 BF_SOUND_LOG=1 cargo run --bin bf_play
# the rules kept until quit (#883), walk 1: SCORE LIMIT 25, TIME LIMIT 15:00 and BOTS 2 set, a match
# left by the pause menu's QUIT (then the results' B, A: the main menu), the rules page again, a match
# ended at the score limit (24 kills credited, bot 1 killed at 15 s; B, A), the rules page and SQUAD
# DEATHMATCH's. Menu frames 84 (the defaults), 170 (as set), 672 (after QUIT), 1122 (after the limit)
# and 1242 (SQUAD DEATHMATCH's: NO LIMIT, 25 not one of its values, and 15:00; the last three can
# shift with the LOADING cover's length, which is the machine's); the log's
# `match: rules: score limit 25, time limit 900 s, 2 bot(s)`, once a match. The first match's A on the
# rules page is on the BOTS row, so it goes by the BOTS page (#874); SELECT MISSION's A puts the page
# back on SCORE LIMIT for the second, whose A goes straight to the join page
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;a@5.5;right@6.5;right@7.0;right@7.5;right@8.0;right@8.5;down@9.0;right@9.5;right@10.0;down@10.5;left@11.0;a@12.5;a@13.5;a@14.5;a@15.5;a@16.5;a@17.5;down@40;a@41;a@42;a@43;a@44;a@46.5;a@47.5;a@48.5;a@49.5;a@50.5;down@70;a@71;a@72;a@73;a@74;b@76;b@77;b@78;down@79;a@80;a@81;a@82" \
  BF_TEST_PAUSE="esc@1.5;row:quit@2;a@2.5;a@3" BF_RESULTS_PRESS="b@1;a@2.5" BF_MATCH_KILLS=24 \
  BF_TEST_HURT="npc1,1000:by=tex,15" BF_MENU_FRAMES=1270 BF_CAPTURE=cap BF_CAPTURE_EVERY=1000 \
  BF_CAPTURE_FRAMES=100000 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# walk 2, the map pick's BOTS (the front end alone): mp1, mp2 and mp3 set 3, 5 and 7 (frames 92, 140,
# 185); mp2's 5 made 4, then mp3 and mp1 show 4 (290, 342); made NONE, mp2 shows NONE (440), and again
# after SQUAD DEATHMATCH's pages (582)
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;a@5.5;b@7.5;right@8.0;a@8.5;b@10.5;right@11.0;a@11.5;b@13.5;left@14.0;a@14.5;down@15.0;down@15.5;left@16.0;b@17.5;right@18.0;a@18.5;b@20.5;left@21.0;left@21.5;a@22.0;down@24.0;down@24.5;left@25.0;left@25.5;left@26.0;left@26.5;b@27.5;right@28.0;a@28.5;b@30.5;b@31.0;b@31.5;down@32.0;a@32.5;a@33.0;a@33.5;b@35.0;b@35.5;b@36.0;up@36.5;a@37.0;a@37.5;a@38.0" \
  BF_MENU_FRAMES=610 BF_CAPTURE=cap BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# a held direction's ramp (#882), DEATHMATCH RULES on mp1: TIME LIMIT's Right held 3 s (5:00 to 60:00,
# then silent) and Left back; BOTS' Right and Left to its ends; SCORE LIMIT both ways; three single
# Rights; and Up and Down held, round and round the rows (#950). At 30 frames a second the steps come in the press's
# frame, then 8, 7, 7, 6, 5, 4, 3, 3 and every 2 frames (0.2 s is 6 frames, and f32's rounding makes
# it 7)
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;a@5.5;down@6.5;right@7.5:3.0;left@11.0:3.0;down@14.5;right@15.0:2.0;left@17.5:2.5;up@20.5;up@21.0;right@21.5:4.0;left@26.0:4.0;right@30.5;right@31.2;right@31.9;up@32.5:1.5;down@34.5:1.5" \
  BF_MENU_FRAMES=1095 BF_CAPTURE_FPS=30 BF_CAPTURE=cap BF_SOUND_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# SELECT MISSION's carousel, Right and Left held 3 s each (round the seven arenas), one single Right
# and A on to the rules (#882)
BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;right@5.5:3.0;left@9.0:3.0;right@12.5;a@13.5" \
  BF_MENU_FRAMES=420 BF_CAPTURE_FPS=30 BF_CAPTURE=cap BF_SOUND_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# ENTER NAME takes the PC's keys (#878; an empty scratch saves folder): New Profile's by Y; 16 letters
# cut to 12 (the error sound); Esc; Y, Backspace on the default name and Enter (refused: empty); Y,
# "rook-x" (the dash refused) and Backspace, Enter: the profile ROOK; its options accepted, New
# Campaign's ENTER NAME, "rook" refused as the profile's name (#774), then "camp5" taken
BF_MENU_PRESS="a@0.5;a@2.0;a@4.7;y@7.3;type=abcdefghijklmnop@9.0;b@11.0;y@13.0;erase@15.0;done@16.0;a@19.0;y@21.0;type=rook-x@23.0;erase@24.0;done@26.0;a@30.0;a@33.0;type=rook@35.0;done@37.0;a@40.0;a@42.0;type=camp5@44.0;done@45.0" \
  BF_MENU_FRAMES=720 BF_CAPTURE=cap BF_SOUND_LOG=1 BF_SAVES_DIR=<the scratch folder> BF_SETTINGS=none BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
```

EDITOR was checked that way (#193): the main menu with EDITOR selected (its echo and
description) and moved through; LOADING (menu frames 28-206 of the second recipe), the
editor in edit mode (the help panel, F5's ring, no squad: "edit mode from the start: the edit
camera at [0.00, 3.95, 9.00]", as on `--edit`), back on the main menu with EDITOR selected
(menu frame 207 on), its items sliding in, then MULTIPLAYER, DEATHMATCH, SELECT MISSION and the
arena (mp1) loading with no test map line in the log and no controls panel (#193 ran it through
DEATHMATCH on the main menu; #310 put it under MULTIPLAYER). #193 also ran the campaign path after
it: a new campaign on the tutorial, the mission flow in the campaign mode.

The Game Demos launcher was checked the same way (`python tools/convert_demos.py` made its assets;
screenshots with `BF_MENU_SCREEN` and `BF_MENU_SHOT`, the flow with the recipe above):
* **Screens**: `title` on DEMOS; `demos` 0 and 1 (the main list's two entries, preview, description,
  A / B labels beside the background's baked icons, black beside its 4:3 screen); `demos_menu` 0 and
  1 (Tao Feng, Mech Assault); `demos_videos` 0 .. 4 (Amped 2, Fable, Phantasy Star, Sudeki,
  Halo 2, with a video's preview looping in the box).
* **Popup**: A on Tao Feng showed the blue CDX popup over a dim ("Tao Feng is an interactive Xbox
  demo (FX\FX.xbe). Reloaded cannot run it. Press A or B to close.") and logged the error sound.
* **Amped 2**: `demos_videos` 0 (the Videos list's first entry) held a black preview box and A
  played 5.4 s of black before the picture, because `Amped2.xmv` itself starts black and silent;
  after the `VIDEO_TRIM` cut the preview at `BF_MENU_SHOT_FRAME=40` shows the glow and A fullscreen
  at frame 60 shows the picture (the converted folder: 3886 frames, 129.5 s of `audio.wav`,
  sound starting 0.6 s in as before the cut).
* **The flow** (the recipe above): title DEMOS -> main list -> Videos -> Videos list -> Fable playing
  fullscreen (Intro; `demo video sound` at gain 1.00 in the log) -> back on Videos with Fable still
  picked -> B to the main list -> B to the title on DEMOS. The log has the move (wave 1), A/B
  press (wave 3) and error (wave 2) cues, one menu music start at the title and its restart after
  leaving the launcher;
  `BF_MENU_SCREEN=demos_videos BF_MENU_PICK=4 BF_MENU_PRESS="a@0.2" BF_MENU_SHOT=<png>
  BF_MENU_SHOT_FRAME=200 BF_MUTE=1 BF_BACKGROUND=1 BF_SOUND_LOG=1` showed Halo 2 fullscreen and its
  sound at gain 0.60 (its `FullScreenVolume` 60).
* **Animations**: the recipe's frames show the bar slide (a mid-slide frame with the bar between
  rows, the preview and description still on the old item until the slide ends), the page slide
  (old rows sliding up and fading at the list's top edge, then the new rows sliding down; no
  select bar; the LOADING card in the preview box flipping between `loading_1` and `loading_0`;
  no description), the preview and description switching after the slide ends, and a press
  during a slide ignored. With a temporary 8-item `VideosMenu` in the git-ignored
  `decompiled/demos/cdx.inx` (restored after), the list scrolled one row down and up: the rows
  moved a row's height with the edge fade, the bar stayed on the new pick's row, the arrows
  showed, and the preview switched at the scroll's end.
* **Unit tests** (`cargo test --bin bf_play menu::`): `menu::demos::tests` (the `cdx.inx` parser:
  layout values, colours, `[MainMenu]` order, entries and volumes; preview keys and video stems;
  each menu's pick in the state; the scroll window, the move plans (bar slide, scroll, the page
  slide's two parts), the preview timing, the row fade, the offsets, the bar's whole pixels and
  the CDX times and LOADING card parity).
* **Not checked**: real keys, pad and mouse; the sounds heard (`BF_MUTE`; the log lists them,
  including the ambient bed as `cdx ambient [...]`); a missing-assets run (#790 checked it: below).
* **#790** (the launcher from the import, DEMOS left out without it): checked in
  [import.md](import.md) "How it was checked", its "The Game Demos launcher (#790)" part.

**The kept rules** (#883) were checked with the two #883 recipes above (with `BF_SETTINGS=none` and a
scratch `BF_SAVES_DIR`), on this build and on main 6cf0e02e:
* Walk 1: the rules page shows NO LIMIT, 5:00, 3 bots before anything is set, 25, 15:00, 2 as set,
  and the same after a match left by QUIT and after one ended at the limit (main: NO LIMIT, 5:00, 3
  after the QUIT); SQUAD DEATHMATCH's shows NO LIMIT and 15:00. Both matches' log lines say score
  limit 25, 900 s, 2 bots.
* Walk 2 showed the counts and the pages given above.
* #217's Y and X walks ([play/results.md](play/results.md)) gave the same 393 pictures as main
  each (`tools/capture_diff.py`: 0 differ), and A replayed at the same limits four matches running.
  That holds when the two runs' LOADING covers last as many menu frames: the cover's length is the
  machine's ([testtools/captures.md](testtools/captures.md)) and ran 27 to 61 menu frames from run
  to run, shifting everything after it. Walk 1's later frame numbers (672, 1122, 1242) can shift for
  the same reason: each is taken well inside a page's stay.
* `BF_SCHEDULE_DUMP=1` (an mp1 deathmatch): the 781 lines are main's.
* Unit tests: play_multiplayer_menu.rs `a_map_pick_keeps_a_changed_bots_count`; play_menu.rs
  `a_map_pick_takes_the_maps_bots_until_they_are_changed` (SELECT MISSION's A),
  `the_rules_are_kept_from_menu_to_menu` (`open_menu` through eight ways back) and
  `the_rules_are_kept_through_a_load` (its two `LoadNext` paths: a restart and a load with no
  rules).

The map editor's menu was checked that way (#309), every run with `BF_MAPS_DIR` on a scratch folder
of nine files (eight saved maps, one of them on a level the list hasn't, `zz_nowhere`, and a
`notes.json` that isn't a map file), the frames looked at:
* **The menu**: the panel, EDITOR typed a letter at a time, the four buttons at 152, 180, 208 and
  236 with each description beside its button, the selection down and up, B to the main menu on
  EDITOR (its new description).
* **CREATE LEVEL** (the recipe above): the list in at once under the capture ("editor menu: ground
  textures of 50 levels, 139 textures, listed in 0.8 s", the ground tool's own count), the rows, the
  arrows on the selected one, `sdm_e40:0` then `sdm_e40:1` with their pictures and lines; the map
  in edit mode with the 128 m ground laid with sdm_e40's layer 1 to its edges and "A new map: a 128 m
  ground of sdm_e40 layer 1" on the status bar; after `BF_TEST_BACK`, the editor's menu on CREATE
  LEVEL.
* **LOAD LEVEL**: the folder line, the list, the map's line; A on "Lost level" refused in red
  ("not loaded: no level zz_nowhere") with the menu kept; A on "flat test" loaded it ("8 of 8 placed
  things made"), and back on LOAD LEVEL.
* **Delete and rename** (the recipe above and a longer run): X then N, Delete then B kept the file;
  X then Y, and X then A, deleted it ("Deleted the saved map ..." over the list, the file gone);
  the question alone on the screen (a first build drew it over the list, whose picked row showed
  through its title). The rename's refusals, each in red with the name left to edit: no
  name, "fort" (the saved map Fort), "notes" (notes.json, not a map file); its keyboard by the
  d-pad (up from DONE onto BACK, A there taking a letter off); "Dunes" renamed "Desert Sto" and
  "Bridge" "Desert": `diff` of the old and new files shows the name line alone changed, and the
  other files are byte for byte as they were.
* **IMPORT LEVEL** on mp1: the arena alone ("squad 0"), in edit mode, back on IMPORT LEVEL.
  **TEST LEVEL**: the test map as #193's, back on TEST LEVEL, then B to the main menu on EDITOR.
* **Screenshots** of the six `editor_*` screens (`BF_MENU_SCREEN`, `BF_MENU_PICK` 2, 5, 7, 3, 3,
  30).
* **The mouse** can't be captured (`BF_BACKGROUND` drops its events), so its path was run with a
  temporary probe (removed again) that set the targets' `Interaction` from the menu on, a hover with
  a cursor move or a click: a hover on IMPORT LEVEL moved the selection (the move sound), a click on
  LOAD LEVEL opened it, a hover on a row picked it, a click on the list's down arrow stepped it, the
  Delete legend asked, No answered, the Rename legend opened the rename, a hover and a click on a
  key typed it ("flat test6"), the Back legends went back to LOAD LEVEL and the menu; a click on
  CREATE LEVEL opened it, its size's right arrow stepped 64 to 128 m (the change sound), a hover on
  the Ground row selected it, its right arrow stepped the texture; Back twice to the main menu.
* **After the review** (#309's first round), the same way:
  * CREATE LEVEL at 16 m on sdm_e40's first texture (`BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;a@2.5;
    a@3.5;left@4.5;left@5.0;a@6.5"`, saved with `BF_EDITOR_SAVE="3,Bare sixteen"`): the ground on the
    checker plane alone, no rack, pickups or pillars (TEST LEVEL's map, beside it, has them), "test
    map: a bare floor (#309): ..." in the log and no music loaded, the file saying `"bare": true`;
    loaded again, at the start and by the level tool's Load, bare again ([editor.md](editor.md),
    "From the front end").
  * The mouse on LOAD LEVEL, with the probe again (a scratch folder with that map and "A broken map",
    a file with a trailing comma, first): a hover over two rows left the pick; the Delete legend
    asked about the picked map, No kept it; a click on the picked row loaded it, here refused in red
    on one line, cut with "..." ("A broken map" not loaded: it isn't JSON at line 1, column 84:
    an...), with the error sound; a click on another row picked it (the move sound) and the line
    went back to the map's; a hover over a third row then changed nothing; a click on the picked
    row loaded "Bare sixteen", bare.
  * Screenshots: an empty folder ("No saved maps yet": Select, Delete and Rename grey); CREATE
    LEVEL while its list is coming (frame 20: "Listing...", Select grey); a down and a right pressed
    while it's coming, the shot after it's in: the Ground row on sdm_e40:0 still, not the checker.
    A folder of Fort and a file `plain.json` with no top-level name and a light's `name`: listed as
    "plain" (not "h_128f3de2"); its rename to "Fort #2" refused in red on one line ("Its file has
    no name in it: "Fort #2" would be listed as "Fort _2""), both files as they were.
  * Unit tests (`cargo test --bin bf_play`): `load_levels_rows_go_by_clicks`,
    `a_rename_in_place_and_of_a_nameless_file` (a nameless file with a light's name listed by its
    file, "Fort #2" refused, "Field" moved byte for byte, a case change, a broken file's refusal
    naming it), `the_rename_changes_the_top_levels_name` (play_editor_menu.rs);
    `the_listing_reads_the_top_level`, `a_bare_floor_is_kept_in_the_file` (play_editor_maps.rs).
  * Not run: R not deleting and a held key's repeats not typing (`BF_MENU_PRESS` presses neither the
    keyboard's R nor its repeats: read in the code only).
* **Unchanged**, against main's build (dddb517) with the same hooks, `capture_diff.py frames`: the
  front end through MULTIPLAYER, OPTIONS and CAMPAIGN TYPE (260 frames; the 30 that differ, all
  within (626-1028, 362-438), are the main menu's EDITOR description, the change); `--edit` and
  `--test BF_TEST_GOTO=0,0,0,-10`, 120 frames each, identical; MULTIPLAYER > DEATHMATCH > mp1 from the
  menu (175 menu and 200 map frames), identical. After the review, against main's 94e906a (#635's
  hummer and #189's lights in): the same front-end run (the same 30 frames differ, in the same box),
  `--edit` and `--test` identical, DEATHMATCH > mp1 (173 menu and 200 map frames) and the campaign
  path there and back (400 menu frames) identical.
* **Not checked**: real keys, pad and mouse (`BF_MENU_PRESS` fills the same `Asked` they do; the
  product owner tries them by hand); the sounds heard (`BF_MUTE`; `BF_SOUND_LOG` lists them).

CREATE LEVEL's Name (#690) was checked that way, `BF_MAPS_DIR` on scratch folders, the frames looked at.
`BF_MENU_PRESS`'s `type=`, `erase` and `done` type the name as they type the rename's:

```sh
# CREATE LEVEL named: down twice to Name, A, "fort" refused (the folder has Fort.json), rubbed out,
# "Castle" taken, up to Map size, A; in the editor the level tool (L) at 3 s, Ctrl+S at 7 s
BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;a@2.5;a@3.5;down@4.5;down@5.0;a@5.5;type=fort@6.5;done@7.0;erase@8.0;erase@8.3;erase@8.6;erase@8.9;type=Castle@9.5;done@10.5;up@11.5;up@12.0;a@13.0" \
  BF_TEST_KEYS="3,l;7,ctrl;7,s" BF_CAPTURE=cap BF_CAPTURE_FRAMES=150 BF_MENU_FRAMES=700 BF_MUTE=1 BF_BACKGROUND=1 \
  BF_MAPS_DIR=<a scratch folder> cargo run --bin bf_play
```

* **The menu**: the Name row under Ground with "(optional)", no arrows, the Name row's keys line;
  A on it opened ENTER NAME with "A name for the new map, or none: its first save names it then.",
  DONE selected; "fort" refused in red ("Another saved map is called "Fort"", the error sound), the
  name left to edit; "Castle" taken back to CREATE LEVEL on the Name row ("Castle" in its value).
  `b` on the keyboard with "abc" typed went back with "(optional)" still there; the d-pad (`up`
  twice from DONE) and A typed "QQ" from the keyboard's keys. The name checked again as A makes the
  map (`BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;a@2.5;a@3.5;down@4.5;down@5.0;a@5.5;type=Fort2@6.5;
  done@7.5;b@8.5;down@9.5;a@10.5;y@11.5;type=2@12.5;done@13.5;b@14.5;up@15.5;a@16.5;a@17.5"`, a folder
  of Fort.json): "Fort2" taken, Fort renamed "Fort2" on LOAD LEVEL, then A on CREATE LEVEL opened the
  keyboard on "Fort2" with "Another saved map is called "Fort2"" in red, and no map was made.
* **The map**: "A new map, "Castle": a 64 m ground of sdm_e40 ground" on the status bar, the level
  tool's "now: flat (the map "Castle")" and "Save as "Castle" (Ctrl+S)"; Ctrl+S logged `map file:
  saved "Castle" ...` and wrote `Castle.json` (its `name` "Castle", `bare` true) with no question.
* **No name, as before**: the recipe "CREATE LEVEL at 128 m" above with `BF_TEST_KEYS="5,ctrl;5,s"`
  on this build and main's (6c4e296): every map frame identical (`capture_diff.py frames`), both saved
  `test map 1.json`, byte for byte the same; the menu frames that differ are CREATE LEVEL's (the
  third row, the picture and lines a row lower), apart from LOADING's length, which varies run to run.
* **The other screens unchanged** against main's: `BF_MENU_SCREEN` shots of `editor_menu` 0,
  `editor_load` 1, `editor_delete` 1 and `editor_rename` 1 identical; `editor_menu` 2, `editor_load`
  0 and `editor_import` 3 differ only in the picked row's echo, as two of main's own shots do; LOAD
  LEVEL's rename typed through `BF_MENU_PRESS` (Y, two erases, "Keep", DONE, Y, "x", B) gave the same
  frames but the folder line (the scratch folders' names) and the same renamed file.
* Unit tests: `a_new_maps_name_is_refused_where_its_save_would_ask`, `b_goes_up_the_editor_menu`,
  `the_lines_fit_their_boxes` (the Name row's words, the rows clear of the lines and picture).
* Not run: the mouse (a click on the Name row opens it, as A: `BF_BACKGROUND` drops its events), a
  real keyboard and pad, and START as DONE there.

The LOADING cover (#311), checked on the first level of a session with `BF_CAPTURE_EARLY=1`
(captures from the map's first frame): `BF_MAP=mp1 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=90` before
the cover shows flat blue (38, 116, 162) under Tex and the HUD in frames 0-5, the terrain coming
at 6-8 (every frame after is the level); after it frames 0-20 are the LOADING screen (the ring and
word at the menu's place and size) and frame 21 is the whole level, with `BF_WARMUP_LOG=1`
printing "cover down after 22 frames, 1.21 s (65 pipelines, 0 waiting)". Through the menu
(`BF_MENU_SCREEN=dm BF_MENU_GO=1`, a different arena): 21 frames, 1.12 s, then the level whole. The
tutorial (`BF_MAP=tutorial BF_TEST_GOTO=44,91,34.4,94.3 BF_CAPTURE_FRAMES=30`, no early flag): a
capture's frame 0 is the level, the wait having been 12 frames, 0.77 s, before it. The map editor
from the menu (`BF_MENU_SCREEN=editor BF_MENU_GO=1`): 10 frames, 0.17 s. A run through the menu
that went into the first arena and back out twice (`BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;a@16;a@22"
BF_TEST_BACK=70`): 12 frames, 0.45 s the first time (the machine's driver had its shader cache
warm from the runs above), 6 frames, 0.17 s the second and third, the pipelines all there already.
The cover costs a later level 0.17 s of LOADING, and the first one what its pipelines take to
compile. The editor's black top band in its screenshots is the sky (the test map's), not the cover:
the same shot with the cover disabled for the check has it. Not checked: a level started by the
test tools' switch (`AppState::Switching`, it ends in `Playing` and so is covered the same way),
and a window resized during the wait (the ring is laid out once).

MULTIPLAYER was checked that way (#310), in captures and screenshots of the recipes above
(1280 × 720): the main menu with the five entries evenly spaced and each selected in turn
(`BF_MENU_SCREEN=main`, `BF_MENU_PICK=0` to `4`: CREDITS well clear of the bottom edge, its echo
whole, its description "See the roster of the 23rd Special Forces."); the submenu with
DEATHMATCH and with SQUAD DEATHMATCH selected, set beside the game's CAMPAIGN TYPE (take01 at
7.5 s and the demo's `BF_MENU_SCREEN=campaign`: same panel, title, button and description
places, fonts, colours and echo; the heading bands are the one thing left out, and the two
buttons are at the same places with and without them); the full runs through DEATHMATCH to mp1
and through SQUAD DEATHMATCH to sdm_e40 (SELECT MISSION, LOADING, the map with the squad and the
radar); B at every step (map -> SELECT MISSION on that map -> the submenu on that mode -> the
main menu on MULTIPLAYER -> the title); EDITOR and CAMPAIGN (CAMPAIGN TYPE, B back to the main
menu on CAMPAIGN) reached as before; `BF_MENU_SCREEN=dm|sdm` with `BF_MENU_GO` landing on the
same maps. Unit tests (`cargo test --bin bf_play`): the submenu's derived menu (CAMPAIGN TYPE's
first two buttons in their places, no heading, the other buttons gone), its modes and Back
mapping, the main menu's order and even spacing, and that a map's `Return` is spent once the menu
has opened on it (a second `open_menu` opens on the title: a stale one would reopen that map's
SELECT MISSION after a later way into the menu that leaves nothing, a campaign's last briefing).
The mouse can't be captured (`BF_BACKGROUND` drops the mouse's events), so its path was run with a
temporary probe (removed again): the hit boxes were at the buttons' data boxes in screen units
((80, 152) and (80, 180), 200 × 20), and a simulated hover on SQUAD DEATHMATCH moved the
selection to it and a simulated click on it opened its SELECT MISSION. Not tried: real key,
pad and mouse input (`BF_BACKGROUND` takes the pad and the mouse out; `BF_MENU_PRESS` fills the
same `Asked` the keys and the pad do, which the submenu reads as the other screens do), and not
heard: the sounds (`BF_MUTE`); they're the calls CAMPAIGN's path makes.

The modes' panels and rules pages were checked that way (#785; `BF_MUTE=1 BF_BACKGROUND=1`, a
scratch `BF_SAVES_DIR`, 1280 × 720 frames). No footage of these pages exists, so their layout is
the records', set beside CAMPAIGN TYPE's in #28's take01 (8.0 s and 10.0 s), which has the same panel:
* **Screenshots** (`BF_MENU_SCREEN=dm_type|sdm_type`, `BF_MENU_PICK=0|1`, frame 200): the panel,
  the typed title, the two bands with their lavender fill and right-aligned words (LOCAL PLAY,
  NETWORK PLAY), the buttons, the description box and the legends at take01's places; SQUAD
  DEATHMATCH TYPE fits the title's box. `BF_MENU_SCREEN=setup`, `BF_MENU_PICK=0|1` (frame 240):
  DEATHMATCH RULES with SCORE LIMIT NO LIMIT, TIME LIMIT 5:00 and BOT SQUADS 1 (NONE in the first
  round, before the product owner's call), SQUAD DEATHMATCH RULES with its two rows; the rule line,
  the arrows and the description on the selected row. `BF_MENU_SCREEN=multiplayer`,
  `BF_MENU_PICK=0|1` (frame 120): the submenu's descriptions in Reloaded's words ("... up to 4
  players on one PC, or up to 8 players over a network."), wrapped in their box as before. "BOT SQUADS:" is wider than its 210-unit box: right-aligned, its first letter's ink
  starts a few units left of the panel's inner edge (about x 63 against 66).
* **The walk** (the panels' recipe above, 400 menu frames): the panel typing in (menu frame 66),
  HOST SESSION's box (81 and 95: "Attention", the line, A Accept alone; B left it up), A back on
  the panel on HOST SESSION with its title whole (105), JOIN SESSION (125 to 155), the submenu on
  SQUAD DEATHMATCH (207), its SELECT MISSION (238), SQUAD DEATHMATCH RULES with the score stepped
  to 15 and held (268 to 297), the time held at 5:00 then 10:00 (320), and B back through SELECT
  MISSION (338), the panel with its title whole (353) and the submenu (368) to the main menu on
  MULTIPLAYER (383). Its sound log: the select sound on each A and on the box's open and close,
  the slide and the typing clicks as a screen opens, the move sound on Up / Down, the change sound
  on each value moved and none at a held end, the error sound past the last row (since #950 it goes round to the first).
* **The bot match** (the recipe above): `bots: squad 1 of 1: 4 characters on team 3`, the player
  firing at the bot beside him, `match over: 5 kills in 16.7 s (the score limit): back to the
  menu` (four credited, one made), back on mp1's SELECT MISSION; the rules page's frames before
  JOIN show SCORE LIMIT 5, TIME LIMIT 5:00, BOT SQUADS 1 (the first round set it with a Right; the
  second left it at its default: the same lines).
* **Against main** (e49d7e6, `python tools/capture_diff.py frames`): the DM and SDM recipes above,
  main's run with the same presses less the panel's A and B, so the screens line up. Before the
  map only the panel's 15 frames and the rules page's 15 differ (DM: menu frames 43-57 and 73-87;
  SDM: 58-72 and 88-102), and since the submenu's rewording its frames too (DM: 29-42); the 10 map
  frames are the same, also with the DM's default bot squad (out of sight in them); after the map
  the frames are the same 1 to 3 frames apart (the return's LOADING took longer in one run or the
  other, both ways: the load's own time; the LOADING ring's last frames differ in phase) up to the
  panel's B, and then the same screens. The campaign path's recipe (470 menu frames): 0 differ.
  A walk through OPTIONS, the editor's menu and the submenu (320 frames): 0 differ before the
  rewording; after it only the submenu's 36 frames, inside its description box (x 630-955, y
  206-327 of the 1280 × 720 frame).
* Unit tests (`cargo test --bin bf_play`): the rules' values (the game's), stepping and holding at
  the ends, BOT SQUADS on deathmatch's page only (copies a row below TIME LIMIT's), 1 by default
  and NONE below it, the panel's words and the submenu's, A on the submenu opening the panel and A
  on HOST SESSION its box, the walks with the panel and the box in them.
* Not tried: the mouse on the panel (`BF_BACKGROUND` drops it), real keys and pad; not heard: the
  sounds (`BF_MUTE`).

Where the squads start was checked that way (#792; the recipe above on each multiplayer map, 45
frames, `BF_SIGHT_LOG=1`): a deathmatch with one bot squad (`BF_DEATHMATCH=1 BF_MATCH=0.5,-,1`, the
front end's default) and with three (`0.5,-,3`), a squad deathmatch (`0.5,-,0,1,2`) and one with two
bot squads besides (`0.5,-,2,1,2`, which only `BF_MATCH` gives). The least distance between two
squads (m, the log's last `starts:` line), before #792 (the same build with `BF_BOTS_START=1`, which
gives main's frames: below) → after; a star where a character made a contact in the first 3 s (the
sight log's `a contact:`, `sees unit` or `identifies`):

| map | points | deathmatch, 1 bot squad | deathmatch, 3 bot squads | squad deathmatch | squad deathmatch + 2 bot squads |
|---|---|---|---|---|---|
| mp1 | 16 | 19.7 → 59.4 | 7.8* → 28.3* | 15.0* → 57.4 | 7.8* → 28.3* |
| mp2 | 15 | 29.8 → 89.8 | 7.6* → 50.4 | 29.8 → 89.8 | 7.6* → 50.4 |
| mp3 | 16 | 25.9 → 67.9 | 9.8 → 33.8* | 25.9 → 66.4* | 9.8 → 29.7* |
| mp4 | 16 | 49.4 → 143.3 | 18.3* → 89.5 | 49.4 → 143.3 | 18.3* → 89.5 |
| mp6 | 16 | 46.9 → 106.8 | 11.7* → 52.7 | 45.1 → 106.8 | 11.7* → 52.7* |
| mp7 | 16 | 37.0 → 92.8 | 16.7* → 63.0* | 37.0 → 92.8 | 16.7* → 63.0 |
| mp8 | 16 | 28.8 → 137.7 | 11.5* → 97.1 | 27.6 → 137.7 | 11.5* → 97.1 |
| sdm_e01 | 15 | 4.1 → 129.0 | 3.5* → 67.7 | 2.4* → 67.6 | 2.4* → 67.6 |
| sdm_e10 | 17 | 4.3 → 210.9 | 4.3* → 114.1 | 2.5* → 108.8 | 2.5* → 108.8 |
| sdm_e13 | 16 | 6.0 → 212.0 | 4.4* → 93.6 | 4.1* → 206.6 | 4.1* → 93.6 |
| sdm_e34 | 15 | 2.9 → 89.5 | 2.8* → 47.3 | 2.3* → 85.7 | 2.3* → 46.0 |
| sdm_e40 | 26 | 4.7* → 455.5 | 2.3* → 182.0 | 3.3* → 423.2 | 2.3* → 192.0 |
| sdm_m03 | 16 | 3.4 → 308.8 | 3.3* → 101.6 | 2.3* → 306.6 | 2.3* → 101.6 |
| sdm_m07 | 19 | 4.0 → 278.9 | 2.6* → 127.1 | 2.1* → 265.2 | 2.1* → 115.3 |

* **Together and apart**: every squad deathmatch on an sdm map puts the player's squad on
  start_point00-03 (the player, member 3, on start_point03) and the other team's on
  start_point10-13, 68 to 423 m apart, nobody in sight in the first 3 s; before, three of the
  other team's four stood on team 0's points, 2 to 4 m from the player's squad, in contact from
  the first frame. On the mp maps the other team's squad, and every bot squad, starts on the point
  farthest from those before it, with the free points within 12 m of it (mp1's start_point14 and
  start_point15, mp3's start_point6, 8 and 10) or in formation round it.
* **Still in sight from the start**: mp1 and mp3 with four squads (the bots 28 to 34 m apart) and
  mp3's squad deathmatch (66 m), maps whose 16 points all lie within 91 m of each other, and mp6
  and mp7 in one of their two four-squad set-ups each (53 and 63 m; their widest pairs 123 and
  117 m): the bots' sight is 80 m (x1.15 a contact), so distance alone can't keep four squads out
  of sight there; that would take the sight lines between the points. Picking the points one
  squad at a time (the game's rule) isn't always the widest spread either: on mp1 three bot squads'
  first points can stand 51 m apart where this rule gives 38 (the same on 9 of the 14 maps; sdm_e13
  110 against 98, sdm_e40 198 against 182).
* **The frames**: sdm_e40's squad deathmatch (60 frames): the player on start_point03 on the beach,
  no one else in view, the radar empty, the other team 423 m off (main's, the same hooks: the
  Shrike Raiders round the player in frame 10, a red dot on the radar, the fight on by frame 59,
  his health down). sdm_e34's: the player's four
  together in the start pit (`BF_VIEW_AT=3.5,44,50,0,-27`, frame 19) and the Shrike Raiders' four
  on start_point10-13 in the base (`BF_VIEW_AT=-79.2,37,9,0,-55`, frame 19), 85.7 m apart. mp1's
  deathmatch with the default bot squad: the four on start_point3 and round it, on the walk among
  the palms (`BF_VIEW_AT=-14.75,33,44,0,-27`, frame 19), 59.4 m from the player; no contact in 4 s.
* **Repeatable** (#240): sdm_e40's squad deathmatch run twice, `capture_diff.py frames`: 0 of 60
  differ.
* **Against main** (379b727, `capture_diff.py frames`): with `BF_BOTS_START=1`, sdm_e34's squad
  deathmatch (60 frames) 0 differ, and #558's hummer recipe on sdm_e10 (120 frames, play/vehicles.md)
  0 differ with the same hit lines; sdm_e34 with no match (40 frames) 0 differ. The same two again
  once the rounds below were in: 0 of 60 and 0 of 40 differ.
* **The rounds** (the rounds recipe above, `BF_MATCH_ROUND=1,2`: round 2 at frame 11, round 3 at
  frame 25): on sdm_e34 round 2 puts the player's squad on start_point13, 10, 11 and 12 (`team 1's
  points`) and the Shrike Raiders on start_point00-03, 85.7 m apart, and round 3 puts them back on
  start_point03, 00, 01, 02 and start_point10-13. The player's view is the start pit in frame 5,
  the base in frame 18 (a Feral Hunting Pack member beside him), the pit again in frame 35; the view
  over team 1's points (`BF_VIEW_AT=-79,36,14,0,-27`) shows a Shrike Hound there in frames 5 and
  35 and the Feral Hunting Pack in frame 18. On mp1 (`BF_MATCH_ROUND=1`, 30 frames) round 2 starts
  the player on start_point0 and its three in formation round it, where they started (before #792:
  the three on start_point1, 10 and 11, across the map), the Shrike Raiders on start_point3 and round
  it, 57.4 m off, as at the start. With `BF_BOTS_START=1` the round starts in list order, as
  before (`starts: round 2: the player on the map's point 0 and the 7 made again on the points after
  it`). Run twice: 0 of 45 frames differ. Under `BF_TEST_GOTO` (the player on start_point17) the
  log reads `start_point17 (11), 3 round start_point00 (0)`, where the squad stands. The radar's
  portraits show red for about a second after each round starts, with `BF_BOTS_START=1` too: the
  round's fresh characters (#420's `next_round`), not where they start.
* **Unit tests** (`play_bots.rs`): the sides swap every other round; each character of the
  player's side keeps its own member's point after a hand-over, the radar's seats numbering the
  slots otherwise than the squad page; a side without team points starts each round where it
  started, each character where it stood; a side that joined Team 2 starts on team 1's points and the
  rounds swap (#798).
* **The joined team** (#798, sdm_e34 as Team 2, `BF_MUTE=1 BF_BACKGROUND=1`): by the front end's join
  page (`BF_TEST_UNLOCK=all`, `BF_JOIN_LOG=1`, the presses `a@0.5;down@1.5;a@2.5;down@3.5;a@4.5;a@5.5;`,
  four Rights 0.3 s apart from 5.9, then `a@7.5;a@8.3;a@9.3;a@10.8;right@11.3;a@11.8;a@12.3;start@13.8`,
  `BF_MATCH_ROUND=2,10`) round 1 puts the player's squad on start_point13, 10, 11 and 12 (`team 1's points`) and the
  other squad on start_point00-03 (`team 0's points`), 85.7 m apart; round 2 swaps them and
  round 3 puts them back. With `BF_MATCH=0.5,-,0,0,2,1` the same round 1. The build before put a Team 2
  player's squad on team 0's points.
* **After the merge with main's 99ee79d** (#786's join page, #788's HOST SESSION; against main's
  build, `capture_diff.py frames`): sdm_e34's squad deathmatch (45 frames) has the same `starts:`
  lines (85.7 m) and frames 0-10 as before the merge, the same twice; with `BF_BOTS_START=1`, 0 of
  45 differ from main's; without a match, 0 of 40. The bot match through the front end (its recipe
  above: #786's presses and `BF_BOTS_START=1`) starts the bots on start_point1, 10, 11 and 12,
  19.7 m from the player as before #792, and ends `match over: 5 kills in 16.7 s (the score
  limit)`: its 51 map frames and the menu frames before the map are main's, the menu frames after
  it main's two frames later (the return's LOADING, which ends on the machine's time). The
  deathmatch walk through the front end (the DM recipe above) starts BOT SQUADS' default squad on
  start_point3 and round it, 59.4 m off (`starts: bot squad 1: start_point3 (9), 3 round it`): its
  10 map frames are main's (the bots out of sight in both), and after the map the same screens
  follow, its return's LOADING shorter on this run. The rounds recipe gives the same round lines.
* Unit tests (`cargo test --bin bf_play play_bots`): the teams on their own points whatever the
  member order, bot squads far apart and each together, an mp map's start_point10-13 no team's, a
  map with fewer points than squads, `BF_BOTS_START`'s numbering, the log's point names.

Squad deathmatch's round end was checked that way (#800; `BF_MUTE=1 BF_BACKGROUND=1`, 1280 × 720
frames at 15 fps, looked at beside the takes in todo/800-sdm-round; the recipes above):
* **The banner** (the score-limit recipe, both teams Brute Force's): `BRUTE FORCE [2]` / `WINS THE
  ROUND` from frame 14 to 73 (60 frames, 4.0 s), the cut to black at 74 and the fade from it to frame
  89, linear; `WINS THE GAME` from 120 to 179, then the 0.5 s fade to black (180-187), black at 188
  and `match over: rounds 0-2 in 12.6 s (BRUTE FORCE [2] / WINS THE GAME; the score limit): the
  capture ends here`. Set beside take01's frame 432 at the same size, the band covers the same rows
  (300-405 of 720), its two lines at the same heights and widths, the same colours to within a few
  levels over that ground.
* **A wipe, a win, a tie and the time** (the round-end recipe): the player's side killed at 2 s, the
  banner `FERAL HUNTING PACK` / `WINS THE ROUND` on the frame of the deaths (29), the bodies lying
  and the death camera turning through it, nobody handed over; round 2 on the swapped sides from the
  cut; `BRUTE FORCE` / `WINS THE ROUND` at 150; `TIE GAME` on one line at 240 (2-2: both credited);
  `TIME IS UP` at 24.0 s (frame 359, 59 frames: its own first frame counts), the fade, `match over:
  rounds 2-2 in 28.5 s (TIME IS UP; the time limit)`. The sweep's line at each new round (`8 lying
  guns` after the wipe). Run twice: 0 of 427 frames differ; after the review's changes (the guns run
  with the trigger let go, a dead player's hand-over alone held) and main's d794e78 merged in, the same
  427 frames as before them. (One run made while `cargo test` compiled beside it differed in 45 of the
  banner's frames, 44-88: the dead's lying guns lay elsewhere; a rerun was the same as the others again.)
* **TIE ROUND** at the score limit (`2@tie` with a limit of 1): one line, frames 29-88, the fade, the
  end at 6.5 s. **TIME IS UP over a round's banner**: the round's banner from frame 60, `TIME IS UP`
  in its place at frame 90 (6.1 s) to 148, then the fade and the end.
* **No fire** through a banner: the trigger held (`BF_TEST_FIRE`), Flint's shots at 1.1 and 2.8 s,
  none from the banner's 3.0 s to the cut at 7.0 s (the clip's count stays at 4 on the HUD), then
  7.1, 8.8 and 10.5 s; in the bots' fight (`BF_BOTS_START=1`), the shots at 1.0 s are the banner's
  frame's own (fired before the round's end in that frame) and there are none after it to the cut,
  bolts and missiles included, while the AI keeps raising its guns.
* **The map** (the map recipe, the view fixed over team 0's points): the radiation barrel at frame 30,
  broken at 2.5 s; Brutus's body and guns from 3 s, through the banner; after the cut (frame 135)
  the Feral Hunting Pack on those points, the barrel still gone and the body gone (the sweep: `2 lying
  guns`), the level's radiation glow there still; the Medkits' spawn-trigger copies stay taken
  (their timers run on); the item list's log `counts Frag 3, Medkit 4` before and `counts Frag 3`
  after, and `No Medkits` at 11 s.
* **The hummer** (play/vehicles.md, "Back where it was placed at a new round"): on sdm_e10, wrecked
  or burning before the round's end, whole and repaired where it was placed after the cut, with no
  fire or smoke left.
* **The match's clock under the menus** (#881), live (no capture: a capture's clock is the
  simulation's, which every menu that holds the game's clock stops already; `BF_MUTE=1
  BF_BACKGROUND=1 BF_SETTINGS=none BF_PAUSE_LOG=1 BF_WARMUP_LOG=1`, each output line stamped with
  the wall clock, the times from the LOADING cover's end; before #881 the clock ran on under the
  menus, as #800 left it). The pause menu:
  * a 10 s pause in a 30 s deathmatch (`BF_MAP=mp1 BF_DEATHMATCH=1 BF_MATCH=0.5,-
    BF_BOTS="flint;brutus" BF_TEST_PAUSE="look:0@1;esc@10;esc@20"`): `match: the clock stops at
    10.00 s: the pause menu` and `... goes on at 10.00 s: the pause menu closed`, the time limit 40.0 s
    after the cover (30.0 s on main's 6cf0e02e with the same pause, and 30.0 s with none);
  * no bots (`BF_MATCH=0.2,-`, `esc@4;esc@9`): the clock stands at 4.00 s, `match over: 0 kills in
    12.0 s` 17.0 s after the cover;
  * squad deathmatch (`BF_MAP=sdm_e34 BF_MATCH=0.2,5,0,0,1 BF_MATCH_ROUND=3`): the round's 4 s banner
    and the next round count, `TIME IS UP` 12.05 s after the cover with no pause and 17.06 s with
    `BF_TEST_PAUSE="esc@8;esc@13"` (the clock standing at 8.16 s);
  * the menu left up (`BF_MATCH=0.1,5,0,0,1 BF_TEST_PAUSE="esc@3;look:0@10;look:0@20"`, a 6 s
    limit): the clock stands at 3.00 s, the hook's lines at 10 and 20 s show the game going on, and no
    `TIME IS UP` comes;
  * the end still reaching the menu (#217): `BF_CAPTURE` with `BF_MAP=mp1 BF_DEATHMATCH=1
    BF_MATCH=0.1,- BF_BOTS=flint BF_TEST_PAUSE=esc@6.05` opens it in the very frame the limit is
    reached, the menu shuts, the fade and TIE GAME's results follow. Captures are main's (146 frames of
    that run, 310 of the 5 s pause `esc@3;esc@8` on a 12 s deathmatch, 220 of squad deathmatch's pause
    QUIT: 0 differ), and `BF_SCHEDULE_DUMP=1` sorted is main's on sdm_e34 and mp1 (781 lines each).

  The item list, Squad Command and the end of a match under a menu, the same way (times from the
  LOADING cover's end, against main's 6cf0e02e with the same hooks, `BF_ITEM_LOG=1` or
  `BF_SQUAD_MENU_LOG=1`):
  * B held 10.25 s in that 30 s deathmatch (`BF_TEST_ITEM_INPUT=3:tab:10.25`): `match: the clock
    stops at 3.26 s: the item list`, goes on 10.0 s later at 3.26 s, the match over 40.5 s after the
    cover (main 30.5);
  * the list opened ten times for 1 s each, no bots (`"3:tab:1.25;5:tab:1.25;...;21:tab:1.25"`): each
    stop and go at the same clock value, 10.05 s held in all, the end 40.0 s after the cover (main
    30.0);
  * Squad Command open 10 s (`BF_MAP=sdm_e34 BF_MATCH=0.2,5,0,0,1
    BF_TEST_COMMAND="3:brutus:0.4;13:back"`): `TIME IS UP` 22.07 s after the cover (main 12.00);
  * four opens of 2 s (`BF_MATCH=0.3,...`, `"2:brutus:0.4;4:back;6:brutus:0.4;...;16:back"`): 8.25 s
    held in all, `TIME IS UP` 26.25 s after the cover (main 18.01);
  * QUIT and RESTART from the pause menu (`BF_TEST_PAUSE="esc@3;row:quit@4;a@5;a@6"`, `row:restart`):
    `... the clock goes on at 3.01 s: the pause menu, the match over` and `..., the match left`.
* **A long frame** (#929): the clock counts the real clock (`Time<Real>`, `match_step`), every live
  frame whole, but a single freeze 5 s at most (`LONGEST_FRAME`, Reloaded's own rule, by the product
  owner's decision of 2026-12-26: after a stall of minutes a match doesn't end at once). Till #929 it took the world's step, Bevy's `Time<Virtual>`, which counts at most 0.25 s
  of one frame, so under load a time limit came late by the rest (#881's test: a 15 s limit after
  16.14 s of wall time). `BF_TEST_HITCH=<at>,<ms>` (play_match.rs `Hitch`) stalls one frame `ms` ms
  once the clock reaches `at` s and logs the next three frames' two deltas, and at the limit the wall
  time since the match's first counted frame. Live (no capture, `BF_MAP=mp1 BF_DEATHMATCH=1
  BF_MATCH=0.25,- BF_TEST_HITCH=5,1500`): the long frame was 1.56 s on the real clock, 0.250 s on the
  world's; on the old step the limit came after 16.35 s of wall time, now after 15.00 s. A 7 s stall
  (`5,7000`, no bots) was 7.019 s on the real clock and counted 5.000 s, the limit coming after
  17.10 s of wall time. A capture counts its own step, so the stall changes nothing there: an mp1 match of 110 frames with a 1.5 s
  stall gives the pictures of one without it, and of the release build's. What reads the clock: the
  time limit's checks (deathmatch's, the slots' and squad deathmatch's), `BF_MATCH_ROUND`'s times and
  the log's lines. Nothing shows it or counts it down (the game's deathmatch countdown commentary,
  FUN_00089470, has no sounds in any level's files, and Reloaded has none), the results show kills or
  rounds, not time; respawns (play_slots.rs), the banner's 4 s and the fades count the world's time, as
  before.
* **The cutscene bit outside squad deathmatch** (m04_c's `m04_c_shield1down`, its 122 at 4.07 s and its
  123 at 6.00 s; `BF_MAP=m04_c BF_SCRIPT=m04_c_shield1down,4 BF_SHOT_LOG=1 BF_SCRIPT_LOG=1
  BF_CAPTURE_FRAMES=150`):
  * nobody fires inside it (an intended difference from main): with a Shrike Soldier fighting the
    squad (`-- --test`, `BF_TEST_NPC="0.5,shrike soldier,enemy,fight,-57,-100.5"
    BF_TEST_NPC_HP=0.6,1,100000`) main's d794e78 build fired 8 shots between 4.07 and 6.00 s (Hawk
    5, Brutus 2, Flint 1), this branch none, its shots before and after the same as the review's
    first build's and its 150 frames too; the review's run (the Soldier under the crosshair at its
    start) had 17 on main's 0edfbb4 (the Soldier 9, Hawk 5, Brutus 2, Flint 1) and none on the
    branch;
  * the accuracy comes back through it: Tex's minigun held from 1 s (`BF_TEST_GOTO=-70,-105,-70,-105
    BF_TEST_FIRE=1`, no Soldier) is at 24 at the 122 and 59 at its first shot after it, at 6.13 s, as
    on main (the cap 60 less a shot's recoil); the review's first build, which ran no gun under the bit,
    left it at 24 (25.7 at that shot);
  * a living player's hand-over isn't held: with `BF_TEST_SELECT=2,3.9` as well Hawk takes control
    inside the cutscene and fires from 6.13 s, as on main; the review's first build held the hand-over
    to the 123 and Tex fired on to 6.27 s, Hawk from 6.47.
* **A turret's own fire** (play/turrets.md's e05 recipe, the turret on its own AI firing at Tex): the
  turret's lines and the 90 frames are main's (d794e78).
* **Against main** (0edfbb4's build, `capture_diff.py frames`): the bots' fight on sdm_e34 with no
  round end (450 frames), sdm_e34's squad deathmatch start (45), sdm_e10's hummer drive (90), the
  deathmatch on mp1 with the bots beside the player firing at them (900, no kill in it), its time
  limit (45, the same `match over: 0 kills in 3.1 s (the time limit)`), e34 and m01_a (120 each): 0
  differ in all; its kill limit (`BF_MATCH_KILLS=3`) ends with main's line, `match over: 3 kills in
  0.0 s (the score limit)`. The schedules (`BF_SCHEDULE_DUMP=1`) are main's but for the new
  `MatchUpdate` with its one system.
* **Unit tests** (`cargo test --bin bf_play match_rules round_banner`): a wipe of each side and both
  at once (a tie), the credit and the limit, the winner at the limit, `BF_MATCH_ROUND`'s times and
  teams, the next round's fresh characters with the store emptied, the banner's words and capitals.

The match's join page and SELECT SQUAD were checked that way (#786; `BF_MUTE=1 BF_BACKGROUND=1`,
1280 × 720 frames). No take shows the game's match join pages or its SELECT SQUAD (the multiplayer
shot list's M1 and M2 were never filmed), so their layout is the records', set beside JOIN CAMPAIGN
in #28's take01 (31.5 s and 33.5 s), whose record the join page uses: the quadrants, their words,
the profile's name, the arrows, the portrait and the legends at the same places.
* **Screenshots** (`BF_MENU_SHOT` at frames 40 and 240, beside main's 379b727 at the same frames):
  `BF_MENU_SCREEN=teams`, `BF_MENU_PICK=1`: SELECT SQUAD with Team 1 and Team 2 at their record's
  places, the arrows on Team 1's row, VS centred between the rows, Brute Force's and the Feral
  Hunting Pack's pictures in the right-hand column, A Select / B Back and no keyboard line (main's:
  its small font and "Left / Right change  Enter NEXT  Backspace BACK"). `members`,
  `BF_MENU_PICK=0|1`: JOIN DEATHMATCH and JOIN SQUAD DEATHMATCH on Select Profile (DEFAULT between
  the arrows), the other three quadrants "Press START to Join" over a pad in their disabled colours
  (main's: its rows in the small font, "Controller 1 is ready! Waiting on Host." and the keyboard
  line). At frame 40 the titles are still typing on both builds ("DEAT"; "SELEC" on main's SELECT
  SQUAD, "SELE" on this one's); at 240 every one is whole inside its box. The rules pages' shots
  are main's but for the selected row's echo, whose phase `BF_MENU_SHOT` doesn't repeat from run to
  run (two runs of main differ there too).
* **The DM walk** (the DM recipe above, 360 menu frames): DEATHMATCH RULES (menu frame 86), JOIN
  DEATHMATCH on Select Profile (100), Select Team on Blue with its flag (115), Select Character on
  Tex over the flag (130), the ready line "Controller 1 is ready! Press START to begin!" (145),
  LOADING (148 on), mp1 with `bots: squad 1 of 1: 4 characters on team 3`, then back on SELECT
  MISSION and B to the title (359).
* **The SDM walk** (the SDM recipe above, 380 menu frames): SQUAD DEATHMATCH RULES (101), SELECT
  SQUAD (116), JOIN SQUAD DEATHMATCH on Select Profile (131), Select Team on Brute Force with its
  squad's picture (146), Select Character on Flint, the squad's fourth (161), the ready line (176),
  sdm_e40 with `bots: the other team's squad: 4 characters on team 3`, the title at the end (379).
* **The quadrant's keys** (the quadrant's recipe above, 330 menu frames and 20 map frames):
  INVERTED (107) and back to DEFAULT, Red's flag (136), Green's (145), Tex to Flint (168), the ready
  line (185), B four times to "Press START to Join" in the player's own quadrant, enabled, over its
  pad (222), A four times back to the ready line with Green and Flint kept (268), START: mp1 as Flint
  (map frame 19).
* **The member picked, on the other team** (`BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;down@3.5;a@4.5;
  a@5.5;a@6.5;a@7.5;a@8.5;a@9.5;right@10.5;a@11.5;right@12.5;a@13.5;a@14.5" BF_MENU_FRAMES=700
  BF_CAPTURE_FRAMES=30`): Select Team on Team 2's Feral Hunting Pack (menu frame 150), Select
  Character on Outcast Shaman, the member kept (the squad's fourth, 165), Right round to Feral
  Colonist (180), the ready line (195); sdm_e40 with the Feral Hunting Pack as the player's squad
  (the log loads its four first, then Brute Force's for the bots: `bots: the other team's squad`),
  the player as Feral Colonist (map frames 10-29).
* **SELECT SQUAD's keys** (its recipe above, 290 frames, `BF_SOUND_LOG=1`): Team 2's row, Right to
  the Shrike Raiders and Left twice to Brute Force (the same squad on both rows), Team 1's row, Left
  round to the V-Squad (no picture; since #795 the list's last is the Feral Colonist Pack, with its
  picture) and Right back, A to the join page, B to "Press START to Join", B
  back to SELECT SQUAD (its title whole: a step back), B to SQUAD DEATHMATCH RULES. Its sound log:
  the move sound on Up / Down, the change sound on each of the five Left / Right, the select sound
  on A, the slide and the typing clicks as a page opens. Two runs: 0 of 290 frames differ.
* **Against main** (379b727, `python tools/capture_diff.py frames`): the campaign path's recipe (470
  menu frames, JOIN CAMPAIGN among them) and the panels' and rules pages' recipe (400): 0 differ in
  each. The walks above take the join page's three more A's, so main's frames don't line up with
  them past the rules page. Two runs of a walk that goes to a map and back differ after the map by
  when the return's LOADING ends (the cover's time-out is the machine's own time,
  [testtools/captures.md](testtools/captures.md)), and then show the same screens.
* **The other recipes above** with the join page's A's: the bot match (`match over: 5 kills in 16.7 s
  (the score limit): back to the menu`, back on SELECT MISSION) and the editor's run through
  DEATHMATCH (its join page, LOADING and mp1's `bots: squad 1 of 1`).
* **After the merge with main's 68d98cc** (#788's HOST SESSION, the six test squads): against
  main's build, the campaign path's recipe (470 menu frames), the panels' (400) and a host
  deathmatch walk (420: SESSION NAME with LAN Party typed, SELECT MISSION, DEATHMATCH RULES, A to
  WAITING FOR PEERS in the join page's place, its notice, B back to the title): 0 differ in each.
  A host squad deathmatch walk (360): 36 differ, all SELECT SQUAD's (menu frames 171-192 and
  231-244, this ticket's drawing of it), whose A still opens WAITING FOR PEERS. The DM and SDM
  walks: the same frames as before the merge up to the return from the map (whose LOADING's end
  varies, above). SELECT SQUAD's list is still nine squads: the six are the test tools' presets
  ([testtools/the-squad.md](testtools/the-squad.md)), not `character_class::SQUADS` (#795 adds
  them: fifteen, below).
* Unit tests (`cargo test --bin bf_play`, `cargo test --lib`): the title by the mode and the ready
  line by the controllers joined and ready, the quadrant's sequence forward on A and back on B, the
  team spinner (deathmatch's five colours with their flags; squad deathmatch's two squads, numbered
  only when they're the same), the character spinner (deathmatch's twenty in the game's order with
  their portraits; the joined squad's members), a player through the quadrant and back out, a squad
  player's team and member, a click on the join page, SELECT SQUAD round the list both ways, and
  game-options' five team colours.
* Not tried: the mouse (`BF_BACKGROUND` drops it), real keys and pad, a second device (#787); not
  heard: the sounds (`BF_MUTE`).

The join pages' devices were checked that way (#787; `BF_MUTE=1 BF_BACKGROUND=1`, a scratch
`BF_SAVES_DIR` each run, `BF_JOIN_LOG=1`, 1280 × 720 frames looked at). No take shows two players
on a match join page or the start checks' lines (the epic's shots M1 and M2 were never filmed), so
the flow and the lines are the code's; the status line is the one the campaign path's refusals use.
* **Two devices, deathmatch** (the recipe above, 390 menu frames): device 2's START wakes the second
  quadrant on Select Profile (menu frame 104), INVERTED (113); the first player on the ready line,
  "Controller 1 is ready!", the second on Select Team on Red with "Still waiting on players." (150),
  on Select Character (165); both ready, both lines "ready!" (180: "Controller 1 ready!",
  "Controller 2 ready!"), then "All players may not be on the same team!" (230), both on Blue; the
  second back on Select Team on Red, the first's line "is ready!" again (300); START with both
  ready: the box, "Attention", "Play with 2 to 4 players on one PC isn't available yet.", Accept
  (335), A back to the page with both on their ready lines, both "ready!" (350). The log: `join: p1
  Refused(h_e41e3614) on quadrant 1`, `join: p1 Refused(h_f0aa3e49) on quadrant 1` and `join: 2
  players ready, which Reloaded can't start yet (#597): quadrant 1 p1 DEFAULT Blue Tex; quadrant 2 p2
  INVERTED Red Tex`.
* **Four devices, squad deathmatch** (375 menu frames): the three free quadrants lit as the
  page opens (128), all four awake (160) on teams 1, 2, 1, 2; the first two ready ("is ready!") and
  the third on Select Character on Tex, the first player's Flint left out (215); the third Right past
  Brutus and Hawk (225, Hawk's portrait at full colour) to Flint, its portrait drawn disabled (232:
  darker, the background showing through), its A refused, Left to Hawk with "This character has been
  taken." (245); three ready, "is ready!", the fourth on Select Character (270); START with four
  ready: the box (300) and back (345), all four lines "Controller N ready!". The roster:
  `quadrant 1 p1 DEFAULT Brute Force Flint; quadrant 2 p2 DEFAULT Feral Hunting Pack Feral Colonist;
  quadrant 3 p3 DEFAULT Brute Force Hawk; quadrant 4 p4 DEFAULT Feral Hunting Pack Feral Shaman`.
* **Squad deathmatch's refusals** (310): the second quadrant on Select Team moved to Brute Force
  (150), its START on its ready line with the first on Select Profile: "Still waiting on players."
  (180); both ready on Brute Force: "One of the squads is empty." (250).
* **A made profile, one player with no bots** (330, a saves folder holding SARGE): BOT SQUADS NONE
  (110); the first quadrant on Select Team with SARGE and the second lit (150); the second on SARGE
  with "Custom profile already selected." (185), asleep again and lit after its B (200); the first
  ready (230), its START: "Need at least two players to start." (260). SARGE.toml unchanged.
* **Refusals queued**: START twice on the ready line 0.2 s apart with the second quadrant not ready
  (`a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;a@5.5;a@6.5;p2:start@7.5;a@8.5;a@9.5;a@10.0;start@10.5;start@10.7;p2:a@11.0`,
  300 frames): two `Refused(h_e41e3614)` in the log and "Still waiting on players." on the status line
  for 122 frames (149-270), two lines of 4 s one after the other.
* **One device as before**, against main's 99ee79d (`capture_diff.py frames`): #786's quadrant recipe
  (400 menu frames, 20 map frames): 0 of the frames both runs have differ; the runs differ only in
  how many LOADING frames there are (326 and 329 menu frames; two more runs: 320 and 319: LOADING's end
  varies run to run); after the review round and the merge with main's f15043e (#792), against
  f15043e's build: 0 differ again (349 and 350 menu frames). `BF_MENU_SCREEN=members` shots,
  `BF_MENU_PICK=0|1` at frame 240: 0 pixels differ. The DM and SDM walks into the map and back: the
  same up to the end of LOADING (DM menu frames 0-197, SDM 0-238) and in the 10 map frames; past
  LOADING the same screens come later or sooner by its length.
* Unit tests (`cargo test --bin bf_play`): the hook's device prefixes and a frame's devices, the
  devices there (the hook's alone under it), devices waking their own quadrants with 0x7cc60's teams,
  a sleeping quadrant on B and leaving only with all asleep, a made profile held by one quadrant, a
  squad member held by one player and Select Character opening on the first free one, each START
  check and Reloaded's one-player rule, the log's names for the refusals, two players ready (the
  ready lines as each gets ready and as a third device wakes, the box and the roster), the free
  quadrants lit for the devices there and a pad unplugged.
* Not tried: real pads, keys and the mouse (`BF_BACKGROUND` leaves the pads and the focus out:
  `BF_MENU_PRESS` fills the same `Asked` a device does, a device at a time); "Can't join a full team."
  on screen (four quadrants never reach it; unit tested); the taken member's dim portrait against
  the game (no take shows it: the colour is the code's default for a disabled item); not heard: the
  sounds (`BF_MUTE`).

Reloaded's ten on SELECT SQUAD and the join page were checked that way (#795; `BF_MUTE=1 BF_BACKGROUND=1`,
1280 × 720 frames):
* **SELECT SQUAD with each of the fifteen squads** on Team 1 (`BF_MENU_SCREEN=teams BF_MENU_PICK=1
  BF_MENU_SQUAD=<0-14> BF_MENU_SHOT=<png> BF_MENU_SHOT_FRAME=240`): every squad shows its picture in its
  box, the game's five and the Kingman Posse as before, the other nine Reloaded's own, and every name
  sits between the spinner's arrows (Feral Colonist Pack the longest).
* **Both teams on the Feral Colonist Pack** (`BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;down@3.5;a@4.5;a@5.5;
  a@6.5;a@7.5;left@8.5;down@9.0;left@9.5;left@10.0;a@11.0;a@12.0;right@14.0;a@16.0" BF_MENU_FRAMES=300
  BF_CAPTURE=<dir>`): Team 1 Left from Brute Force to the list's last, Team 2 Left twice to it; the join
  page's Select Team says "Feral Colonist Pack (1)" and "(2)" between its arrows over the squad's picture
  (menu frames 195 and 210), Select Character "Feral Colonist" with its portrait (240).
* **Select Character** (`BF_MENU_SCREEN=members BF_MENU_PICK=1 BF_MENU_SQUAD=<n> BF_MENU_PRESS="a@5;a@6"
  BF_MENU_SHOT=<png> BF_MENU_SHOT_FRAME=480`): the Terrorist Cell's Terrorist, the McTavish Clan's Terrorist
  and the Feral Outcast Pack's Feral Outcast stand over their squad's picture as Brute Force's Brutus and
  the Feral Hunting Pack's Feral Shaman over theirs; main's 99ee79d showed neither for the Cell.
* **A player on Team 2** (after the merge with main 7ac89e3's quadrants, #787;
  `BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;down@3.5;a@4.5;a@5.5;a@6.5;a@7.5;left@8.5;left@9.0;left@9.5;
  left@10.0;left@10.5;left@11.0;down@11.5;right@12.0;right@12.5;right@13.0;right@13.5;a@14.5;a@15.5;
  right@17.5;a@19.5;right@21.0;right@22.0;right@23.0" BF_MENU_FRAMES=370 BF_CAPTURE=<dir>`): Team 1 the
  McTavish Clan, Team 2 the Terrorist Cell; the first quadrant's Select Team Right to the Terrorist
  Cell (menu frame 260), and its Select Character the Cell's four with their own pictures, Subversive,
  Edward Kingman, Terrorist and the Red Hand (290-340), not Team 1's (`Teams::portrait` takes the
  list's team). The same walk with the game's squads (Brute Force: Select Team, Select Character on
  Flint and Brutus, the ready line; 260 frames) is main 7ac89e3's frame for frame (`capture_diff.py
  frames`: 0 of 260 differ).
* Unit tests: `select_squad_steps_round_the_list` (fifteen), and
  `the_character_spinner_has_the_games_characters` (a member of no game-options character shows its
  row's portrait, its own team's whichever team the player has joined).

Reloaded's three new presets' covers were checked the same way (2026-12-19; `BF_MUTE=1 BF_BACKGROUND=1`,
1280 × 720 frames): `BF_MENU_SCREEN=teams BF_MENU_PICK=1 BF_MENU_SQUAD=<15|16|17>
BF_MENU_SHOT=<png> BF_MENU_SHOT_FRAME=240` shows Team 1's box with the Hunter Lodge's, the Shrike
Assault Team's and the Seer Zealots' group pictures and their names between the spinner's arrows,
and `BF_MENU_SCREEN=members BF_MENU_PICK=1 BF_MENU_SQUAD=17 BF_MENU_PRESS="a@5;a@6"
BF_MENU_SHOT_FRAME=480` the Seer Zealots' group picture and their four members' select pictures
with "Lesser Priest" picked ([testtools/verified.md](testtools/verified.md)).

**Deathmatch's 20 characters** (2026-12-18, the product owner's request: Select Character beyond
Tex, Flint, Brutus and Hawk; `BF_MUTE=1 BF_BACKGROUND=1 BF_JOIN_LOG=1 BF_COMBAT_LOG=1`, 1280 × 720
frames):
* **The list**: the join page walked into a deathmatch on mp1 with bots, Right from Tex through all
  20 game-options characters (`BF_MENU_PRESS="a@0.5;down@1.0;a@1.5;a@2.0;a@2.5;a@3.0;a@3.5;a@4.0;a@4.5;
  right@5.0;right@5.2;...;a@<t>;start@<t+0.7>" BF_CAPTURE=<dir> BF_MENU_FRAMES=220`): menu frame
  128 of the Confed Marine run (four Rights, k = 4) is Select Character on "Confed Marine" with its
  face over Tex's flag; each run's join log has one "Changed on quadrant 1" per Right press (k for
  k = 0-19), and every run's `squad type h_<key>: <name> (model)` is the character at that position.
* **Every character plays its `dm` type**: all 20 runs (12 frames each) exit 0 with no WARN or ERROR;
  the log has the picked character's `dm` key and its own weapons line, and frame 11 shows the model
  in third person on mp1 with its HUD: Tex h_e00f4e1d (RVG50 Minigun, Confed LZR-23), Flint
  h_03445be9 (MK-ASLT, Foley 356 Tact), Brutus h_0068d2fc (Bower 20, Confed LZR-23), Hawk h_01289a16
  (Foley 356 Tact, Bower 20), Confed Marine h_048b8580 (Bower 20), Militia h_055acb5f, Gunthar Ghent
  h_1dc1aa6d and McTavish h_1e04e3d4 (MK-ASLT), Feral Colonist h_086bd9cc (Bower 20, RVG50 Minigun),
  Feral Shaman h_f9170e8a, Feral Outcast h_e3a313c1 and Outcast Shaman h_e973af9e (Confed LZR-23,
  RVG50 Minigun), Seer Follower h_ec4569c4, Seer Priest h_1a552c2a and Shadoon h_f1dead6f (Psionic
  Blast), Fire Hound h_0c1886c0 and Shrike Hound h_18ce0512 (Breath Attack), Shrike Soldier h_1afb57b7
  (MK-ASLT), Shrike Heavy h_1fd6ecfc and Hunter Lord h_e49fda49 (RVG50 Minigun). The bot squad's own
  four are still Brute, Flint, Hawk and Tex (its weapons lines unchanged). The older four now play
  their `dm` loadouts too: Flint's MK-ASLT and Foley 356 Tact, Brutus's Bower 20 and Confed LZR-23,
  Hawk's Foley 356 Tact and Bower 20, not their campaign guns.
* **McTavish's Tracking** (the k = 7 walk again with `BF_SKILL_LOG=1 BF_TEST_SKILL=0.4`, 40 frames):
  "t=0.47 McTavish: toggle (key) at stamina 100.00, off: Now { overlay: false }", "t=0.47 McTavish:
  skill on at stamina 100.00 ...", stamina 94.00 at 1.00, 84.00 at 2.00, 73.33 at 3.07, 63.33 at
  4.07; frame 25 has "Tracking" under the bars, the stamina bar shorter and cyan tracking markers on
  the walls.
* **A second pass with firing and the skill key** (`BF_TEST_FIRE=1 BF_TEST_SKILL=0.5
  BF_SKILL_LOG=1`, 40 frames each): all 20 exit 0 with no WARN or ERROR; frame 35 shows Tex's
  Berserker, Flint's Targeting, Brutus's Vengar, Hawk's Stealth, Confed Marine's Orbital Beam,
  Militia's Air Strike, Gunthar Ghent's Cloak, McTavish's Tracking, Feral Colonist's Vengar, Feral
  Outcast's Spirit of Garner and Outcast Shaman's Wrath of Garner active, with no toggle for Feral
  Shaman (set 7), the Seers (set 10), the hounds, the Shrikes and the Hunter Lord (set 0), as the
  code has them.
* **Reloaded's classes in Select Character** (2026-12-18, the product owner's request; the same
  walk with k = 20-31; values as run then; since #843 the V-Squad's Confed Marine is gone and Sgt.
  Gonzales on are one lower): the spinner goes on from Hunter Lord to Reloaded's twelve classes in
  `CLASSES` order with their select pictures; on Edward Kingman (k = 20) Select Character shows
  "Edward Kingman" with his grey-suited picture over Tex's flag (menu frame 133), and the ready
  line shows it too (frame 140). All 12 runs exit 0 with one "Changed on quadrant 1" per Right and
  Begin(1); each log has `character type h_<key>: <name> (model)` (Kingman h_1b39dea1, Subversive
  h_1f330430, Red Hand h_ebefd26c, Terrorist h_03589fbb, Supermutant h_16122b66, Molotov Mutant
  h_02f7069a, Ugly Mutant h_0ca8ee04, Filthy Mutant h_fa73c507, V-Squad's Confed Marine h_186ff89d,
  Sgt. Gonzales h_184cf5ca, Corporal Stout h_0d7c89ef, Private Cogburn h_ebc25f13) and the class's
  own weapons line (Kman Auto x2, Bower 20, Saryl-45, MK-ASLT, MNR-7 Bio, Confed LZR-10, Foley 356
  Tact, Jax-iP, Saryl-45, L-Shot-75, MK-ASLT, Jax-iR); frame 25 of every run shows the class's model
  in third person on mp1 with its HUD. `squads:` is "0 libraries (), 0 types, 1 archives (7 classes
  made)" for Kingman, Subversive and Terrorist (4 for Red Hand, 8 for the four mutants, 2 for
  Gonzales, Stout and Cogburn) and "1 libraries (sdm_ferg), 4 types, 0 archives (3 classes made)"
  for the V-Squad's Confed Marine. No WARN or ERROR except the two mutants' Corpse Eater notice
  ("the effect type h_1eeb36f7 isn't in this map's objecttypes (m03_a and m03_b define it)"). A
  second pass with firing and the skill key (the same 12, `BF_TEST_FIRE=1 BF_TEST_SKILL=0.5
  BF_SKILL_LOG=1`, 40 frames each, exit 0): frame 35 shows Kingman's Berserker (skill on at 0.60),
  Subversive's, Red Hand's, the V-Squad Confed Marine's, Gonzales's, Stout's and Cogburn's orbital
  beam (stamina -55 -> 45 or -99 -> 1), Terrorist's Cloak, the Supermutant's Ground Pound (on at
  0.60, off at 2.60), the Molotov Mutant's lit bottle and Self-Destruct label (stamina draining 3 a
  second), and the two mutants' passive Corpse Eater (the key refused, as a passive skill); the
  mutants' only WARN is the Corpse Eater notice above.
* Unit tests: `the_character_spinner_has_the_games_characters` (32 words and values: the 20
  game-options characters and the 12 classes; without the data 16: Reloaded's four and then the
  same 12 classes; `deathmatch_character`),
  `a_deathmatch_pick_is_any_of_the_character_list` (a pick of 22 kept, spinner on Red Hand, wraps
  round 32), `a_player_goes_through_the_quadrant` (32, 0),
  `the_deathmatch_rules_carry_the_picked_characters_type` (the 20 archetypes and all 12 classes'
  type keys), `a_deathmatch_character_takes_its_own_type_and_hud_place`;
  `cargo test --bin bf_play -- menu::multiplayer::tests:: ...`: 29 passed. `cargo build --bins`:
  0 warnings.
* **The Feral Meancast, the Lesser Priest and the Seer Slave in Select Character** (#832, 2026-12-19;
  values as run for #832; since #843, Sgt. Gonzales on are one lower;
  the product owner's choice: Reloaded's own tuned characters after the twelve classes; the walk
  above with k = 32 - 34 on mp1, `BF_TEST_GOTO=-15,-24,-15,-24 BF_TEST_SKILL=1.0 BF_TEST_FIRE=1
  BF_COMBAT_LOG=1 BF_CAMERA_LOG=1 BF_SKILL_LOG=1`, 90 frames): the spinner goes on from Private
  Cogburn to "Feral Meancast" with feral_meancast.tga, "Lesser Priest" with lesserpriest.tga and
  "Seer Slave" with slave.tga (the k = 34 walk's menu frames 160, 163 and 166). Each run saves its
  90 match frames with no WARN or ERROR; the logs have `character type h_117c2935: Feral Meancast
  (model)` (h_f32ff55a Lesser Priest, h_e1248570 Seer Slave), the weapons line (Confed LZR-50;
  Psionic Blast; Psionic Blast) and the camera of a dm type of the same body ("camera donor
  h_086bd9cc: Feral Colonist of mp_common's dm (load_camera_donors)", then the offset-walk [3.4, 7,
  0]; the Lesser Priest's [3.5, 3, 0] from the dm Seer Priest h_1a552c2a, the Seer Slave's [4, 8, 0]
  from the dm Seer Follower h_ec4569c4). The match frames: each in third person on mp1 with its own
  gun on the HUD; the Feral Meancast's Tracking on at 1.07 s and its Confed LZR-50 counting 99, 95,
  88 Regen (frames 5, 30, 60); the two Seers' Phase at 1.07 s (fading out, then at start point 14)
  and their Psionic Blasts on the wall (frames 50 - 89).
  `the_character_spinner_has_the_games_characters` pins the 35 entries: values 32 - 34 with the
  pictures h_10b1e538, h_e1555c19 and h_e848500e and the types `mp_feral_meancast`,
  `mp_lesser_priest` and `mp_seer_slave`, with the data and without.

The deathmatch's characters were checked that way (#852; `BF_MUTE=1 BF_BACKGROUND=1`, 1280 × 720
frames at 15 fps, the recipes above; the footage is todo/dm-bots' takes D1 and F1b). Until the draw
(below) the bots took the characters in turn, so the first six bullets' bots 1-7 are Flint, Brutus,
Hawk, the Confed Marine, the Militia, Gunthar Ghent and McTavish: the recipes of the first five now
name them in `BF_BOTS`, and the draw's bullet has what the front end's recipes give with the draw:
* **Each on its slot's point** (seven bots, `BF_DEATHMATCH=1 BF_MATCH=0.5,-,7 BF_GOAL_WATCH=1`, 60
  frames, on mp1, mp2, mp4, mp7 and mp8): the `starts:` lines put the player on start_point0 and
  bot k on start_point<k>, x and z the point's, no one in formation round another. The feet stand
  1.00 m under the point's y (to 0.05 m) on 30 of the 40 points; under the other ten the floor lies
  0.66 to 2.18 m down (mp4's start_point4 and mp2's start_point6 the two ends), and the feet are on
  it. The watch's heights hold to 0.000 m over the run's 5 s but where the fight moves a character
  (mp4's Militia knocked down, mp2's Gunthar Ghent dizzy, mp4's Gunthar Ghent put 0.43 m out of the
  log beside start_point6 on the first frame, his feet 0.15 m up the slope, then dodging).
* **The footage's starts**: on mp1 the player's feet are at y 19.88 on start_point0 (-6.30,
  -27.69) and bot 1's at 19.88 on start_point1 (4.79, 24.46), D1's P1 and P2; on mp4 at 13.82 on
  (-45.98, -56.30) and 14.05 on (55.66, 44.68), F1b's. Bot 1 on mp1 faces -91°, +x, as D1's P2
  (1.55 rad in the game's watch, which turns from +z where Reloaded's yaw turns from -z). The first
  build logged 89° there and took it for D1's 1.55 rad: the same number in the other turn, so it
  faced -x, half round from the game (the start facing, below).
* **The frames over each point** (`BF_VIEW_AT=<x>,<y+10>,<z+15>,0,-27` and closer views, frame 3,
  brightened): on mp1 every bot stands on its point, start_point0 the player's own view down the
  corridor; on mp4 all but start_point6's Gunthar Ghent, under the leaves (a view from the side
  shows him by the log); on mp8 all seven, start_point4, 5 and 7 from closer or from the side.
* **The teams** (mp1, seven bots, the watch every 0.5 s; measured again on the review round's
  build, below, merged with main bd43efb9): all on No Allegiance, the Confed Marine (bot 4) takes
  McTavish (bot 7) 23.9 m off from 0.53 s, and McTavish takes Gunthar Ghent (bot 6) 40.9 m off;
  both Blue (the player Red) the Confed Marine takes no one, and McTavish still takes No
  Allegiance's Gunthar Ghent; Blue and Red (the player Green) the Confed Marine takes McTavish
  again. The player 5.1 m in front of bot 1 (`BF_TEST_GOTO=9.8,24.5,9.8,24.5,21`), he on Red and it
  on No Allegiance: Flint takes him (`Squad(3)`) from the first frame and hits him from 2.73 s (14
  hits in 4 s, `BF_COMBAT_LOG=1`); with the player on No Allegiance the same; with bot 1 on Red it
  takes no one and no hit comes. The first build, its starts facing half round, had McTavish take
  the Confed Marine from 0.53 s, and the player in front of bot 1 at (-0.2, 24.4).
* **One team refused**: `BF_BOTS="flint:blue;hawk:blue" BF_TEAM=blue` logs `bots: refused: "All
  players may not be on the same team!" (...)` and starts no bot; Blue and Red start two, and
  `flint:none` with the player on none one (No Allegiance is never one team). `BF_MATCH=0.5,-,2,1,2`
  logs the match's squads left out (`a deathmatch has no squads`) and starts two bots.
* **Through the front end** (the DM walk recipe, #420's presses): mp1's rules page shows BOTS: 3
  (the map's recommended 4 less one), and the match starts Flint, Brutus and Hawk on
  start_point1-3, the player Blue on start_point0. #785's score-limit recipe ends `match over: 5
  kills in 5.1 s` with `BF_BOTS_START=4` (bot 1 on start_point12, beside the player; main's, with
  `BF_BOTS_START=1`, 8.7 s); with `BF_BOTS_START=1` the bots stand on start_point1, 10 and 11 and no
  kill comes in 60 s. #787's profile recipe on fresh saves, three Lefts, gives
  main's join sequence with its one Left (p2 refused h_e5aaad1d, then p1 refused h_16f8a761); 44 of
  its 330 frames differ, all on the rules page (BOTS and its values), the rest are main's.
* **Against main** (0417746c, `capture_diff.py frames`, 45 frames; the first build, before the start
  facing below turned the start points): sdm_e34's squad deathmatch
  (`BF_MATCH=0.5,-,0,1,2`), the same with a bot squad (`0.5,-,1,1,2`) and e01's campaign: 0 differ.
  mp1 with `BF_DEATHMATCH=1` and no match, and with `BF_MATCH=0.5,-,1` and no flag (neither a
  deathmatch of slots: the one has no match, the other no deathmatch): 1 frame differs, frame 5
  by one pixel at (366, 300), (1, 1, 1) against (0, 0, 0). `BF_STATE_LOG`'s states are the same
  line for line (`capture_diff.py state`), and main's exe against itself and this build against
  itself give 0. The cause is the build, not the code: main's exe is built with `incremental =
  false` (its config), and #852's review built this branch so (`CARGO_INCREMENTAL=0`) and found 0
  differing frames.
* **Reloaded's own characters as bots** (the product owner's decision of 2026-12-19; the recipe
  above, 60 frames, `BF_COMBAT_LOG=1 BF_GOAL_WATCH=1`): `BF_BOTS="edward kingman;mp_lesser_priest;33;
  supermutant;sgt. gonzales;feral meancast;red hand"` loads six archives and makes Reloaded's types
  (`squads: 0 libraries (), 0 types, 6 archives (42 of Reloaded's own types made)`), each bot's
  `bot type h_<key>: <name> (model)` (h_1b39dea1 Edward Kingman, h_f32ff55a Lesser Priest, h_e1248570
  Seer Slave, h_16122b66 Supermutant, h_184cf5ca Sgt. Gonzales, h_117c2935 Feral Meancast, h_ebefd26c
  Red Hand) and its own guns (Kman Auto x2, Psionic Blast, Psionic Blast, MNR-7 Bio, L-Shot-75,
  Confed LZR-50, Saryl-45), and starts each on its slot's point at the heights of the game's seven
  (the same `starts:` lines but the names). A view over each point (`BF_VIEW_AT`, frame 3) shows
  all seven standing there. With the player on Red 5 m in front of bot 1 (`BF_TEAM=red
  BF_TEST_GOTO=9.8,24.5,9.8,24.5,21` since the review round's start facing, -0.2,24.4,-0.2,24.4,25
  before), Edward Kingman takes him from the first frame and hits him from 2.6 s. That build found
  the seven take no one among themselves in 5 s, where the game's seven on the same points had
  McTavish on the Confed Marine from 0.53 s, and put it down to their types' sight (#854's). On the
  turned starts (the review round's build merged with main bd43efb9, 60 frames) they take the pairs
  the game's seven take: the Lesser Priest and the Feral Meancast each other from 0.00 s, and from
  0.53 s the Lesser Priest, the Supermutant and the Feral Meancast take Red Hand, and Red Hand the
  Feral Meancast. Seven bots in turn then still took seven of the game's twenty: that build's 7-bot
  mp1 run's log was the one before, line for line but a hash map's print order (the draw below has
  replaced the turn).
* **The draw** (the product owner's decision of 2026-12-19, all 34 at random; mp1, `BF_DEATHMATCH=1
  BF_MATCH=0.5,-,7`, 45 frames): two runs log `bots: the draw's seed 852 (a test run's (BF_CAPTURE),
  ...)` and start the same seven, the Feral Shaman, Brutus, the Seer Slave, Shadoon, the Molotov
  Mutant, Edward Kingman and the Hunter Lord (three of them Reloaded's), each on its slot's point,
  and `capture_diff.py frames` finds 0 of the 45 differ. With `BF_BOTS_SEED=fresh` two runs drew
  with seeds 6007397535785113584 (the Seer Follower, McTavish, the Shrike Soldier, Sgt. Gonzales,
  Flint, the Supermutant and Hawk) and 15726243281043084364 (the Militia, Corporal Stout, the Feral
  Meancast, the Subversive, the Feral Outcast, the Supermutant and the Lesser Priest), and
  `BF_BOTS_SEED=6007397535785113584` drew the first one's seven again; none of the five logs leaves
  a bot out or warns. Through the front end the DM walk now starts the Feral Shaman, Brutus and the
  Seer Slave on start_point1-3 (the Seer Slave with its Psionic Blast), and #785's score-limit recipe
  ends `match over: 5 kills in 5.5 s`, the player firing at the Feral Shaman beside start_point12
  (6.1 s on the review round's build below, back on SELECT MISSION all the same).
  sdm_e34's squad deathmatch (`BF_MATCH=0.5,-,0,1,2`) and e01, 45 frames each, against main
  0417746c: 0 differ. No run without a test marker was made (its window would open on the screen
  with the focus): that a real match draws with a fresh seed rests on `seed_of`'s and
  `fresh_seed`'s test and on `BF_BOTS_SEED=fresh`, which takes the same path.
* **#852's review round** (2026-12-20; this build made with `CARGO_INCREMENTAL=0`, as main's is):
  * **Each player a squad of its own.** The first build made a deathmatch's four colours its
    squads, which misread the set-up: 0x89080 calls the player manager's vtable +0x80 (0x8da70)
    with 1 at 0x890aa, before it makes any slot, and so sets the manager's +0x44 bit 1; with it
    set 0x8ccd0 finds no squad for a team key, and FUN_0008b010 makes one for every slot
    (`damage::same_squad`). Two players of one colour are one side, and let each other be, but a
    hit between them takes no FRIENDLY share. On mp1 with the player Blue 5 m from bot 1
    (`BF_TEAM=blue BF_BOTS="flint:blue;hawk:red" BF_TEST_GOTO=-0.2,24.46,4.79,24.46,21
    BF_TEST_GO_AT=99 BF_TEST_FIRE=1 BF_COMBAT_LOG=1`, 60 frames) the log has ten hits on Flint
    from 1.27 s, each `roll ... x damage-multiplier 1.00 x Bip01 Spine2 1 x none (n 0) squad 1.00
    x type 8 1.00 =` its roll (4.94, 7.28, 5.54 ...), no `x own side` among them, and no shot of
    Flint's at the player; with Flint on Red the same rolls land without a share too (he dodges,
    so other parts are struck).
  * **The start facing.** A character placed on a start point faces down the point's -z
    (FUN_001159c0's look point: 100 m along minus the orientation's third column), not +z as
    before, so every start had turned half round. Checked at frame 20 against three takes' starts:
    mp1's start_point0 and 1 (`BF_DEATHMATCH=1 BF_START=0`, `1`; in the first person,
    `BF_FIRST_PERSON=1 BF_CAMERA_PITCH=0`, the carved emblem walls down the corridors ahead, the
    walls D1's P1 and P2 face at 20 s, where main looked at a wall corner); mp4's (`BF_START=0`,
    `1`: the hill ahead, and the bush with the broad-leaved plant on its right, F1b's at 75 s); and
    sdm_e34's start_point00 (`BF_START=0`: the rocky path with the ruin up on the left and the
    boulder below, S1's P1 at 3.0 s, where main looked into the dark gully with the barrel). Bot 1
    on mp1 logs -91° in the goal watch, +x. Everything that starts on a start point turns with it:
    the player on an mp or sdm map, the squad's formation round it, a deathmatch's bots on their
    slots' points, a squad deathmatch's squads on their team points, the bot squads
    (`BF_BOTS_START`). The campaign's levels have no start points (their squads start at their
    spawn-triggers, which faced -z already).
  * **A MIRV child** (NEUTRAL, side 2) reads the team table's row 2, hostile to No Allegiance (7)
    alone, so in a deathmatch its search finds the No Allegiance players (play_missile.rs
    `hostile`; unit tested, no run).
  * **A point's taken across** (`ON_POINT`): a point counts as someone's when its x and z are
    within 1.5 m of their feet, whatever the height (the feet stand 0.66 to 2.18 m under it). The
    review's case, `BF_MAP=mp2 BF_DEATHMATCH=1 BF_MATCH=0.5,-,7 BF_START=11`, had bot 6 start
    0.0 m from the player, whose feet stood 2.18 m under start_point6; now bot 6 logs `the
    farthest point from those before it (start_point6 has someone on it)`, on start_point14, and
    the least gap is 24.7 m.
  * **`BF_BOTS` off an arena** says so: `BF_MAP=sdm_e34 BF_BOTS=flint` logs `bots: BF_BOTS lists a
    deathmatch's bots (BF_DEATHMATCH=1 on an arena, mp1-mp8), and sdm_e34 isn't played as one: its
    1 taken as 1 bot squad(s) of four, ...` (with `BF_DEATHMATCH=1` and two bots, two squads), and
    on e01 `its 1 left out`.
  * **Against main** (0417746c, `capture_diff.py frames`, 45 frames each): e01 0 differ; sdm_e34's
    squad deathmatch (`BF_MATCH=0.5,-,0,1,2`) and mp1's deathmatch (`BF_DEATHMATCH=1`) differ in
    every frame, their start views turned; mp1 with `BF_TEST_GOTO=-6.3,-27.69,0,-27.69,21`, which
    sets its own facing, 0 differ (a deathmatch has no squad: on an sdm map a run with
    `BF_TEST_GOTO` differs too, as `squad_at_start` forms the squad round the turned start point,
    only in the radar's squad blips, sdm_e34 `BF_TEST_GOTO=0,0,0,-20` in 45 of 45 frames by #852's
    review). So every capture that starts on an mp or sdm map's start point differs from main's (the
    view, and what the characters do from it), and a deathmatch's drawn bots (the draw, above). A
    recipe driven by keys from a start point goes the other way: vehicles.md's "chopper by the new
    keys" took W and takes S now, boarding at 1.93 s as before; the hummer recipes on sdm_e10 that
    put the hummer by the squad's start find the squad on the leader's other side
    ([captures.md](testtools/captures.md)).
* **Unit tests** (`cargo test --bin bf_play`: 1668 passed, 1 ignored; `cargo test --lib`: 277
  passed, 2 ignored): `play_damage`'s `a_deathmatchs_sides_follow_the_team_table` and
  `a_deathmatchs_players_are_each_a_squad` (the review round's: it was
  `a_deathmatchs_squads_are_its_colours`); `play_bots`'s `the_slots_points_are_the_games_table`,
  `a_maps_bots_are_its_recommended_most_less_one`, `a_match_all_on_one_team_is_refused`,
  `the_bots_draw_their_characters`, `a_draw_repeats_with_its_seed_and_varies_without`,
  `the_bots_play_reloadeds_own_characters_too`, `a_deathmatch_bot_is_one_character_of_its_type`
  and `each_slot_starts_on_its_own_point` (with the review round's player 2.18 m under his
  point); `play_missile`'s `a_mirv_child_takes_no_allegiance_players_for_hostile`; `play_match`'s
  `a_no_allegiance_players_death_is_a_kill` and `bf_bots_lists_each_bots_character_and_team`.
  `cargo build --bins` (`CARGO_INCREMENTAL=0`): 0 warnings. With main bd43efb9 merged in, the same
  but 1683 passed in `bf_play` (#740's and #745's tests with them).

The respawn and the score were checked that way (#853; `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`
and a scratch `BF_SAVES_DIR`, 1280 × 720 frames at 15 fps, the recipes above; the footage is
todo/dm-bots' D2a-D6 and their notes, measured with the game's watch where it has one):
* **The respawn**: the player killed by bot 1 at 3 s lies under the death camera to frame 135 (no
  HUD, no countdown) and is on start_point14 at frame 136, alive at full health with his HUD and
  his gun, 91 frames after the death's: `you (Blue) respawns 6.07 s after its death, on
  start_point14 (6), 64.9 m from bot 2 (Brutus, No Allegiance), the nearest other character`; the
  second death at 12 s again 6.07 s. Before the respawn went to the frame's start (`SlotsRespawn`),
  frame 135 showed the HUD's empty frame over the death camera's last view. With `BF_TEST_GOTO`
  driving him toward (0, 0) he runs up the steps from start_point14 from frame 137 (control back at
  the new place); his first frame there looks into the vines, as the autopilot turns the camera
  toward its goal on the cut's frame, which has no wall test (FUN_000702a0's cut, play_camera.rs).
* **The kit** (the front end's deathmatch as the game's Tex): `inventory: Tex's type carries 1
  Medkit (h_192d5337): its store's at a deathmatch start (#832)` and the same reserve line again at
  the respawn; the clip set to 20 before the death is 80 at frame 136, the reserve 160, his type's
  High ROF (#813; D2a's Tex comes back with 80 and 160; before #813 it read 600, a full stack).
* **The credit**: bot 1 killing the player `kills +1 (1), score +1 (1)`, his `deaths +1 (1)`; his
  own hand `score -1 (-1), deaths +1 (1)`, then the fall `score -1 (-2), deaths +1 (2)` (D3: S-1
  then S-2); Blue Flint killing the Blue player `, one of its own side: bot 1 (Flint, Blue) score
  -1 (-1)`, no kill, `scores: Blue -1 (you (Blue) 0, bot 1 (Flint, Blue) -1), Red 0` (D5: S-1 K0);
  the No Allegiance player shooting No Allegiance Flint `kills +1 (1), score +1 (1)` (D4: S1 K1).
  Flint respawns at 12.67 s on start_point14 and his old body, in the player's view, is there to
  frame 218 and gone at 219, 30 frames after the respawn's.
* **Where**: with the Shrike Heavy on start_point1, start_point14 and start_point0, the player
  respawns on start_point14 (91.9 m from it), start_point1 (91.6 m) and start_point3 (60.6 m): D2a's
  three respawns and D3's.
* **The end**: the score limit 2 (one kill credited) reached by the player's kill at 6.60 s: the
  `the top score 2, Red's (...) (the score limit): a 0.5 s fade to black` line, the picture darkening
  from frame 99 and black at frame 106, then `match over: ... in 7.1 s (the score limit): the capture
  ends here` (D6: darkening 0.2 s after the kill, black by 0.5 s, the results at 0.6 s); #785's
  recipe back on SELECT MISSION, `... in 6.6 s (the score limit): back to the menu`; the time limit
  of 6 s at 6.07 s, `the top score 1, bot 1 (Flint, No Allegiance)'s (...) (the time limit)`.
* **Captures repeat**: the first recipe run twice, 300 of 300 frames the same and the same lines; the
  No Allegiance kill and Flint's respawn twice, 240 of 240.
* **Against main** (7e4660be's build, `capture_diff.py frames`): sdm_e34's squad deathmatch start
  (`BF_MATCH=0.5,-,0,1,2`, 45 frames), its rounds and end (#800's recipe with the four deaths and
  `BF_MATCH_ROUND="100,10@0,16@tie"`, 430 frames, every third) and mp1 with a bot squad and no
  deathmatch flag (`BF_MATCH=0.05,-,1`, 45 frames): 0 differ in all, and the same `match` lines.
* **Unit tests** (`cargo test --lib --bin bf_play`: 1697 passed, 1 ignored in `bf_play`, 295 passed,
  2 ignored in the library; `cargo build --bins` and the test build with `-D warnings`, 0 warnings): `play_slots`'s
  `each_death_is_credited_by_the_games_rules`, `the_players_turret_kill_is_his`,
  `a_colour_team_adds_its_scores_up`, `the_respawn_comes_once_six_seconds_are_over`,
  `the_respawn_point_is_the_one_farthest_from_the_others` and `a_dead_character_comes_back_afresh`;
  `play_stats`'s `the_death_rules` with a slot's kill of another slot and a slot's own death.

The BOTS page was checked that way (#809's second round, 2026-12-20; the branch merged with main
a0bed710, built with `CARGO_INCREMENTAL=0`; `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none` and a scratch
`BF_SAVES_DIR`, 1280 × 720 frames at 15 fps, the recipes above; its keys and figures are as it was
then, when the rules page's A opened the BOTS page and a row not set played HARD, and those recipes
have changed since, #874). No footage exists: the game has no bots, so the page is Reloaded's own,
and what was checked is that it works and fits its panel:
* **Screenshots** (`BF_MENU_SCREEN=bots`, `BF_MENU_PICK=7` and `3`): the panel and title, the heads
  over their columns, BOT 1 to BOT 7 (or 3) lit on the first, RANDOM between the arrows, No
  Allegiance and HARD, the help line under the rows and the legends; every word inside the panel's
  picture, the labels 4 units in from its inner edge and the difficulty column clear of its right band.
* **The keys** (the BOTS page's recipe above, `BF_SOUND_LOG=1 BF_JOIN_LOG=1`): BOTS 3 to 7; the page
  on BOT 1's character; Right Tex, Left RANDOM, Left the Seer Slave (the wrap); E the team, Right Blue
  (the wrap); E the difficulty, Left STANDARD, Left BRUTAL (the wrap); E back round to the character,
  Q the difficulty; Down to BOT 2, Right BRUTAL; Up, and Up at the top (the error sound; since #950 it goes round to the last row); B to the
  rules page, A back on BOT 1's character with the rows as they were; A to the join page, B (`join: p1
  Asleep`), B back to the page (`join: p1 Leave on quadrant none`), A, and the join page's four A's
  into mp1. The sounds in order: the move sound for each Up / Down and Q / E, the change sound for each
  Left / Right, the error sound once, the select and open sounds for each A. The match's lines, with
  `BF_DIFFICULTY=standard`: `bots: bot 1 (Seer Slave, Blue): BRUTAL, n 4 (game-options
  difficulty-settings hard), accuracy 0.60 (its type's 50%, FUN_00024ae0)`, bot 2 (the Feral Shaman)
  BRUTAL, bots 3-7 HARD, n 0, accuracy 0.50: their rows' levels, not the match's.
* **START's refusal** (its recipe above): one bot on Blue and the player on Blue, START gives `join:
  p1 Refused(h_f0aa3e49) on quadrant 1`, the error sound and "All players may not be on the same
  team!" on the status line for 4 s; the player back to Select Team, on Red, and START: the match,
  `starts: you (Red)` and `bots: bot 1 (Feral Shaman, Blue): HARD, n 0 (...)`.
* **The ten recipes the page moved** (the EDITOR-then-DEATHMATCH run, the DM walk, the join page's
  quadrant, two devices, the locks, the character cheat's first and third runs (its second, squad
  deathmatch's, run between them as written), the fresh folder's Accept run, the score-limit match
  and the respawn's kit), each run as written above: every one reaches the screens and lines its
  comment gives. The DM walk and the
  EDITOR run start mp1 with the Feral Shaman, Brutus and the Seer Slave, each `HARD, n 0`; the walk
  ends on the title. The quadrant's ends with the player on Green as Flint; two devices give "Still
  waiting on players." (`Refused(h_e41e3614)`), "All players may not be on the same team!" and the
  box (`join: 2 players ready, which Reloaded can't start yet (#597)`); the locks the padlock at menu
  frame 180 and "This character is locked." twice; the cheat runs the Confed Marine open, the
  Ferguson Platoon open on SELECT SQUAD, then the Confed Marine locked with the cheat off; the Accept
  run "Saving...", the line and the Confed Marine open. The score-limit match gives the top score at
  4.87 s and `match over: ... in 5.4 s (the score limit): back to the menu`, back on SELECT MISSION,
  as main's build does with the old presses (its 17 captured map frames the same as main's); the
  respawn's kit run the death at 3.07 s, the respawn at 9.13 s on start_point14, the Medkit and the
  reserve's lines again and 80 / 600 at frame 136 (80 / 160 since #813).
* **Against main** (a0bed710's build, `capture_diff.py frames`): a deathmatch with BOTS at NONE (the
  rules page's A straight to the join page, its four A's, "Need at least two players to start.", B
  back through the pages to the rules page; 260 menu frames): 0 differ, and the same `join:` lines.
* **The hooks**: `BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="tex:blue:standard;flint:red:brutal;-;hawk:green:0;edward
  kingman:none:hard"` and the same with `BF_DIFFICULTY=brutal` give the `bots:` lines quoted in
  [brain/bots.md](brain/bots.md) ("A bot's difficulty").
* **Unit tests** (`cargo test --locked --lib --bin bf_play`: 1721 passed, 1 ignored in `bf_play`, 296
  passed, 2 ignored in the library; `cargo build --bins --locked` and both test builds with `-D
  warnings`, 0 warnings): play_multiplayer_menu.rs `the_bots_page_takes_its_keys` (the wraps, Q / E,
  a held Down, B and A), `the_bots_page_is_a_local_deathmatchs_with_bots` (replaced by #874's
  `only_the_bots_row_opens_the_bots_page`), `the_bots_page_fits_its_words`,
  `one_player_and_bots_on_one_team_are_refused` and `the_ready_lines_start_checks`; play_menu.rs
  `the_rules_pages_a_opens_the_bots_page` (now `only_the_bots_rows_a_opens_the_bots_page`),
  `the_bots_pages_rows_are_the_matchs_bots` and `b_up_the_menu_tree_is_a_step_back`'s steps through the
  BOTS page; play_bots.rs `each_bot_keeps_its_rows_difficulty` and
  `each_bots_difficulty_line_says_where_it_came_from`; play_match.rs
  `bf_bots_third_field_is_a_bots_difficulty`.
* **Not checked** (at #809): real keys, pad and mouse (`BF_MENU_PRESS` fills the same `Asked` they do;
  the page had no mouse targets until #874); the sounds heard (`BF_MUTE`: the log lists them); whether a
  BRUTAL bot hits more often than a STANDARD one over a match (the accuracy is the game's rule,
  FUN_00024ae0). The product owner kept the page's help line.

The page's being opened from the BOTS row, its mouse and the STANDARD default were checked that way
(#874, 2026-12-23; on main 774bc83a, `CARGO_INCREMENTAL=0`; `BF_MUTE=1 BF_BACKGROUND=1
BF_SETTINGS=none` and a scratch `BF_SAVES_DIR`, 1280 × 720 frames at 15 fps; main's build where it says
so). No footage exists (Reloaded's own behaviour):
* **The rules page** (the rows recipe above): with BOTS 3 and the keys on the row, the A legend "A Set
  Up Bots" and the help line under the description, on two lines that end clear of the panel's bottom
  edge; on SCORE LIMIT, TIME LIMIT and at BOTS NONE, "A Select" and no help line. Main's build, run on
  the same presses, differs in the 30 frames with the row selected and bots, in the help line's and the
  legend's pixels only.
* **A**: from SCORE LIMIT's and TIME LIMIT's rows straight to the join page; on the BOTS row to the
  page, B back to the row, A to the page again, A to the join page. At NONE, A goes to join.
* **The mouse** (the mouse recipe above): the point selects BOT 2's character (the move sound); each of
  the six clicks on a value or an arrow steps it (the change sound), B's legend goes back to the rules
  page, the BOTS label opens the page with the rows as set, A's legend goes to join. A click on the
  label with SCORE LIMIT selected opens the page, and at NONE only picks the row.
* **The hook's jump**: `BF_MENU_SCREEN=bots BF_MENU_GO=1` goes on to the join page and the map as before
  (a shot at frame 700 is in the match, and the log has seven bots, STANDARD).
* **The bots**: a run that never opens the page logs `bots: bot 1 (Feral Shaman, No Allegiance):
  STANDARD, n -4 (game-options difficulty-settings easy), accuracy 0.30 (its type's 50%,
  FUN_00024ae0)`, bots 2 and 3 likewise; the keys recipe gives bots 1 and 2 BRUTAL, n 4, and 3 to 7
  STANDARD at `BF_DIFFICULTY=brutal`; a row set BRUTAL on the page is BRUTAL again in the next match
  after the results screen's X (the other two STANDARD both times).
* **The recipes** that pressed the BOTS page's extra A, as written: the EDITOR-then-DEATHMATCH run, the
  DM walk, the join page's quadrant, the two devices, the locks, the four cheat runs, the score-limit
  match (t 5.93, 6.5 s, the bots STANDARD; 5.40 and 5.9 s with all three set HARD on the page, main's
  figures) and the respawn's kit; START's refusal, and play/results.md's front-end walk (Y and X).
* **Schedules**: `BF_SCHEDULE_DUMP=1`, sorted, is main's on the front end (707 lines) and on mp1 with
  bots (781): no system or ordering edge is added.
* **Unit tests** (`cargo test --locked --lib --bin bf_play`: 1763 passed, 1 ignored in `bf_play`, 305
  passed, 2 ignored in the library; `cargo build --bins --locked` and both test builds with `-D
  warnings`, 0 warnings): play_multiplayer_menu.rs `only_the_bots_row_opens_the_bots_page`,
  `a_click_on_the_bots_row_is_a_press_on_it`, `the_bots_page_takes_the_mouse`,
  `the_bots_page_takes_its_keys`, `deathmatch_rules_gain_the_bot_squads_row` and
  `the_bots_page_fits_its_words`; play_menu.rs `the_hooks_points_and_clicks`,
  `the_hooks_pixel_finds_the_top_target`, `only_the_bots_rows_a_opens_the_bots_page`,
  `the_bots_pages_rows_are_the_matchs_bots` and `b_up_the_menu_tree_is_a_step_back`.
* **Not checked**: real keys, pad and mouse (`BF_BACKGROUND` drops the mouse's events; the hook finds its
  target as bevy_ui's focus finds the mouse's but doesn't run that system); the sounds heard (the log
  lists them).

The held direction was checked that way (#882, 2026-12-23: the first round on main 607c7309 with the
change, the second, after its review, on main 7c1b18f5; `CARGO_INCREMENTAL=0`; `BF_MUTE=1
BF_BACKGROUND=1 BF_SETTINGS=none` and a scratch `BF_SAVES_DIR`, 1280 × 720 frames at 30 a second
unless said). No footage shows a held key on these screens; the ramp is the game's, from the code ("A
held direction" above):
* **The ramp** (the rules page's recipe above, measured again in the second round): TIME LIMIT steps
  at frames 0 (the press), 8, 15, 22, 28, 33, 37, 40, 43, 45 and 47 of the hold, 5:00 to 60:00, then
  nothing; held Left the same back. SCORE LIMIT (NO LIMIT to 50 and back) and BOTS (3 to 7, then
  down to NONE) alike, a change sound a step and none at the ends; three single Rights step three
  times; Up held on SCORE LIMIT gives the error sound once, at the press, Down moves twice (since
  #950 both go round the rows: the next record). SELECT
  MISSION's carousel (its recipe above): 31 steps right and 32 left round the arenas, on the same
  frames.
* **The BOTS page** (first round; 7 bots, `right@..:3.0` on BOT 1's character, `:2.0` on its team and
  difficulty, `down@..:2.0` and `up@..:2.0`): 32 characters and 17 teams and difficulties round on the
  same ramp, then 6 bot rows down and 6 up, silent at the ends.
* **Lists and spinners** (first round): the main menu 4 each way; IMPORT LEVEL 32 rows down and 32 up
  in 3 s each; SELECT SQUAD's Team 1 24 steps round its 15 squads in 2.5 s; ENTER NAME's keys round
  its rows; CAMPAIGN TYPE's buttons 4 each way; the DEMOS launcher's two entries, silent at the ends.
* **Two devices** on the join page (first round): device 2 holding Right from 18.5 s and device 1
  Left from 19.0 s, each on its own ramp (17 steps each).
* **A while holding** (first round; SELECT MISSION, `right@5.5:3.0;a@7.067`, on a step's frame): A
  goes on to DEATHMATCH RULES alone, where the held Right steps SCORE LIMIT from its first frame.
* **A key down before the menu saw it** (second round). `BF_MENU_PRESS` can't hold a letter, so real
  key messages were posted to the run's own window (PostMessage to its handle, never the keyboard),
  against the first round's build: SESSION NAME's D down, Enter 20 frames later, D up 6 frames after
  that (the deathmatch walk's presses to SESSION NAME, 330 frames): SELECT MISSION stays on Arena, its
  frames main's but one (menu frame 234, where the posted D was taken a frame later: the posting's own
  timing), where the first round's stepped it to Chamber with the change sound as it opened. The
  credits skipped with a W posted as they start and let go 2 s into the main menu: the menu stays on
  CREDITS, where the first round's ran up to CAMPAIGN (4 moves). A W pressed on the main menu itself
  and held repeats there (moves at 0, 8, 15 and 22 frames of the hold, then silent at CAMPAIGN). Not
  run: an editor rename's last letter and a movie's skip (the same rules: the unit tests below).
* **A repeat that changes nothing** (second round, against main's build, `capture_diff.py frames`):
  TIME LIMIT taken to 60:00 by eleven presses, then Right held 3 s there (500 frames: main's build
  takes the hold as a press) and the MULTIPLAYER submenu with Down held 2 s from DEATHMATCH (220):
  0 differ in each, where the first round's build differed in 103 and 81 (the selected item's echo
  starting over at each repeat).
* **A key the screen doesn't take** (second round): X pressed every 0.1 s through TIME LIMIT's held
  Right (360 frames): the same frames as without it, and the same 11 steps, where on the first round's
  build the last step came 2 frames late (14 frames differ).
* **Unchanged** against main's build (7c1b18f5 in the second round; 607c7309 in the first, the same
  figures), `capture_diff.py frames`: OPTIONS' slider recipe (215 frames at 15 a second, 0 differ, the
  same sounds), the campaign path to JOIN CAMPAIGN (470 at 15 a second, 0), the join page's walk with
  devices 2 to 4 (375, 0) and squad deathmatch's refusals (310, 0), both from the recipes above.
  `BF_SCHEDULE_DUMP=1`, sorted, is main's on the front end (707 lines) and on mp1 (781): no system or
  ordering edge is added.
* **Unit tests** (`cargo test --locked --lib --bin bf_play`: 1799 passed, 2 ignored in `bf_play`, 305
  passed, 2 ignored in the library; `cargo build --bins --locked` and both test builds with `-D
  warnings`, 0 warnings): play_menu_repeat.rs
  `a_held_direction_steps_on_the_menus_ramp`, `a_screen_starts_the_timer_again`,
  `a_key_down_before_the_menu_saw_it_doesnt_repeat`, `a_frame_unseen_drops_the_arms`,
  `a_letter_typed_isnt_a_held_direction`, `the_join_pages_devices_step_apart`,
  `a_quadrants_page_starts_its_timer_again`, `a_press_passes_while_another_is_held` and
  `a_press_takes_a_repeats_frame`; play_menu.rs `a_held_direction_stops_at_an_end_in_silence` (the
  sounds asked of `play`, so it holds under `BF_MUTE`; `a_list_goes_round_at_its_ends` since #950) and
  `a_menu_compares_with_itself`.
* **Not checked**: a pad and the mouse for real (`BF_MENU_PRESS` holds what a pad would); a join
  quadrant's page change under a held direction in a run (the unit test only); the sounds heard (the
  log lists them).

The lists' ends were checked that way (#950, 2026-12-27, against the build of the release branch it
started from, 6671b585; `BF_SOUND_LOG=1`, 15 frames a second unless said). The rule is the game's, from
its code ("Up and Down" above); no footage shows a list's end on these screens:
* **Round at both ends**, 37 presses over three walks, each with the move sound and none with the error
  sound, the frames after each press looked at. The versus pages (title, main menu, MULTIPLAYER,
  DEATHMATCH TYPE, DEATHMATCH RULES, BOTS, SELECT SQUAD):
  `BF_MENU_PRESS="up@0.5;up@1.0;a@1.6;up@3.0;down@3.5;down@4.0;a@4.6;up@6.0;down@6.5;a@7.1;up@8.4;down@8.9;a@9.5;a@11.0;up@12.4;a@13.0;up@14.6;down@15.1;b@16.0;b@17.4;b@18.8;b@20.2;down@21.6;a@22.2;a@23.6;a@25.0;a@26.4;up@28.0;down@28.6;up@29.2;up@29.8"
  BF_MENU_FRAMES=480`. CAMPAIGN TYPE and SELECT DIFFICULTY (a fresh saves folder):
  `BF_MENU_PRESS="a@0.5;a@2.0;up@4.0;down@4.6;up@5.2;down@5.8;a@6.4;a@9.0;a@11.5;a@14.5;up@17.0;down@17.6;down@18.2;down@18.8;up@19.4"
  BF_MENU_FRAMES=310`. The editor's menu and CREATE LEVEL:
  `BF_MENU_PRESS="a@0.5;up@2.0;up@2.5;up@3.0;a@3.6;up@5.0;down@5.6;up@6.2;down@6.8;a@7.4;up@8.8;down@9.4;up@10.0;down@10.6"
  BF_MENU_FRAMES=170`.
* **Held** (the rules page's ramp recipe above, 1095 frames at 30 a second): Up and then Down held 1.5 s
  each go three times round the three rows, 9 steps each, at the press and then 8, 7, 7, 6, 5, 4, 3 and 3
  frames apart, where the release's build stopped at the ends. Only those holds' frames differ from its
  (114, from 966 on): the values' holds are the same.
* **The listboxes as they were**: SELECT PROFILE, SELECT CAMPAIGN and IMPORT LEVEL, Up on the first row,
  then Down and Up held past the ends (`BF_MENU_PRESS="a@0.5;a@2.0;a@4.0;up@6.0;down@6.5:2.0;up@9.0:2.0;a@11.5;up@14.0;down@14.5:1.5;up@16.5:1.5;b@19.0;b@21.0;b@23.0;down@25.0;down@25.5;a@26.0;down@28.0;down@28.5;a@29.0;up@31.0:1.0;down@32.5:5.0;up@38.0:5.0;b@43.5"`,
  660 frames, a saves folder with one campaign): 0 frames differ.
* **Unchanged**, 0 frames and no sound different: the BOTS page's mouse (its `point=` and `click=` recipe,
  300 frames), SELECT MISSION's carousel (its recipe, 420), the campaign path to JOIN CAMPAIGN (470),
  the four-device join page (375) and OPTIONS with Up, Down and Right held (260). `BF_SCHEDULE_DUMP=1`:
  the front end's 707 lines and mp1's 781 are the same.
* **The pause menu's hold**: [play/pause-menu.md](play/pause-menu.md) "How it was checked".
* **Unit tests** (316 in the library and 2007 in `bf_play`, 0 failed): play_menu.rs
  `a_list_goes_round_at_its_ends`, play_multiplayer_menu.rs `the_bots_page_takes_its_keys`, and the pause
  menu's.
* **Not checked**: real keys and a real pad; the sounds heard (the log lists them).

OPTIONS was checked that way (#507), with `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none
BF_SETTINGS_LOG=1 BF_SOUND_LOG=1` (1280 × 720 frames, the 640 × 480 screen cut out and set beside
the spec's stills of takes 02 and 03). The settings log's times stand at 0.00 in a front-end
capture (its clock is `BF_TEST_PAUSE`'s: [settings.md](settings.md)); the order of the lines is
what tells.
* **The opening** (`BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;down@2.0;a@2.5" BF_MENU_FRAMES=90`): the
  panel, the row, the legends and the tab strip in the screen's first frame, the title empty, "O"
  two frames in (+0.133 s), then a letter every two frames, whole at +0.93 s; the select sound,
  then seven clicks. The description's brightness against its last (its glyphs over the panel):
  the game's ramp, within 0.04 of it at each frame (the tester's measurement in #507's review).
  Music Volume at 1.0, selected, at the pulse's peak (+1.0 s) and its trough (+1.47 s), beside
  take02's Sound FX at 16.1 and 16.6 s: the same places and colours, and (since the review's fix,
  below) the same dimming of the lit segments at the trough.
* **The slider** (the same, then ten `left` taps 0.2 s apart from 3.5 s, `left@6.0:2.5`,
  `right@9.0:3.0`, `b@13.0`; 215 frames): 50% after the taps (10 lit, beside take02 at 32.2 s); the
  held LEFT from 0.5 stepping at frames 0, 4, 8, 11, 14, 17, 19, 21, 23 and 24 of the hold (waits
  of 4, 4, 3, 3, 3, 2, 2, 2 and 1 frames: the timer's 0.25 ... 0.05 s at 15 frames a second), then
  silent at 0; the held RIGHT from 0 to 1 in 34 frames, then silent at 1. The log has every value
  on the twentieths (0.65, not 0.65000004) and 40 change sounds for the 40 steps; B went back to
  the main menu on OPTIONS, with its line.
* **The tabs, the spinner, A and X** (#507's run, when AUDIO and GAMEPLAY were the only tabs with rows;
  today GAMEPLAY is `tab_next` twice from AUDIO, and AUDIO `tab_prev` twice from GAMEPLAY: the opening,
  then `tab_next@3.5;right@4.5;a@5.5;right@6.5;x@7.5;tab_prev@8.5;left@9.0;x@9.5;a@10.0;down@10.5;
  tab_next@11.0;tab_next@11.5;b@12.5`; 195 frames): GAMEPLAY's AIMING beside take03 at 23.17 s (the label, the arrows at the box's ends,
  the value centred); RIGHT to INVERTED with its description; A stepping it back (D1); X putting
  it back, silent; A on the slider the error sound; Down on a tab of one row nothing; Q / E round
  the two tabs with the move sound. A second run gave the same 195 frames
  (`tools/capture_diff.py frames`).
* `BF_MENU_SCREEN=options BF_MENU_PICK=2 BF_MENU_SHOT=<png> BF_MENU_SHOT_FRAME=90`: the GAMEPLAY
  tab.
* **The review's round** (the same recipes on the fixed build, against the first round's frames):
  the opening differs only in the slider's segments, which now run from 140 140 180 at the peak
  to 97 124 159 in the frames either side of the trough (the exact trough falls between two
  capture frames; take02's still at 16.6 s: 101 125 159, its trough at 16.53: 95 119 153), where
  they read 136 148 186 before; set beside the stills `t02_audio_sfx_selected_peak` and `_trough`
  the bar dims as the game's. The tabs and slider runs differ besides in the tab's echo: its
  pulses now come every 5 frames through every change of row or value, where the screen made
  again had moved them up to a frame. The sound log gives each menu sound with its volume (the
  40 slider steps `1dffc5a1 vol 0.85`).
* **The four volume rows** (#508; `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=<a file with the four
  volumes at 0.35> BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;down@2.0;a@2.5;down@5.0;down@7.0;down@9.0"
  BF_MENU_FRAMES=215 BF_CAPTURE=<dir> BF_CAPTURE_FRAMES=215`): the AUDIO tab with Master, Sound FX,
  Music and Speech Volume, each with its slider (7 of 20 segments lit) and "35%", the selected one
  bright and the others dim, its description beneath: frames 45, 75, 110 and 140 select the four
  in turn ("Increase or decrease the volume of everything.", "... sound effect volume.", "...
  music volume.", "... the volume of voices."). **The panel under the bars by slot**: the gaps
  between take02's segments, measured again for #508 (the Sound FX row's 21.2 68.0 113.8 and the
  Music row's 14.6 56.9 106.7) are the first two colours of `PANEL`; the demo's third and fourth
  rows take the slots 2 and 3's, a fit that no take shows (its comment says how it was made). The
  demo's second row (Sound FX, at slot 1) at its trough, cropped beside take02's Music row at its
  trough at the same scale: the bar dims over a panel of the same darkness as the take's, as the
  first row does against take02's Sound FX. The order is the demo's choice: Master first, the
  game's two rows in the game's order (Sound FX, Music), the demo's Speech last.
* **The six Gameplay rows** (#510; `BF_MENU_SCREEN=options BF_MENU_PICK=2 BF_MENU_SHOT=<png>
  BF_MENU_SHOT_FRAME=90..130 BF_MUTE=1 BF_BACKGROUND=1`, `BF_SETTINGS` a fresh copy of a scratch file,
  `BF_MENU_PRESS="down@0.3;down@0.6;..."` to select a row): the tab with its six rows and AIMING
  selected (STANDARD between its arrows, "Move the mouse up to look up."), Look Sensitivity at its
  default with ten of twenty segments lit and "x1", Mouse Sensitivity "x1" with ten lit, First-Person
  View OFF, HUD ON, Help Line OFF, each row selected in turn with its description (the game's "Increase
  or decrease look sensitivity.", the demo's for the rest; a toggle's changes with its value, the long
  ones wrapping onto a second line inside the box). A file with `look_sensitivity = 0.65`,
  `mouse_sensitivity = 2.5` shows 13 lit and "x1.15", 15 lit and "x2.5"; `look_sensitivity = 0`,
  `mouse_sensitivity = 0.12`, INVERTED, the toggles flipped: no segments and "x0.5", one lit and
  "x0.12" (the third decimal of the first try, "x0.125", ran over the panel's edge onto the frame:
  the steps and `factor_text` came from that capture), INVERTED with "Move the mouse up to look
  down.", ON / OFF / ON. Pressing through the rows with a fresh file made it write `first_person =
  true`, `hud = false`, `help_line = true`, the mouse's two lefts back to x1 a comment again
  ([settings.md](settings.md)). **The "Help Line:" label's gap between its H and its e** (#510's tester,
  `shots/help_label_zoom.png`) is the game's: the 14-point font's H has an advance of 11 for 9 of ink
  (an N: 10), and the renderer (FUN_000ccd20) moves the pen by the table's offset and advance with no
  kerning, so "He", "Hi", "Ho" and "HU" have 4 units between their inks where most pairs have 0 to 2.
  It isn't the layout (`play_fonts.rs` says so); no take has an H before a lowercase letter at that
  size to set it beside.
* **The HUD row's description, the grid and the keys' steps, by capture** (#510's review round;
  `BF_MENU_SCREEN=options BF_MENU_PICK=2 BF_MENU_PRESS="down@0.3;down@0.6;down@0.9;down@1.2"
  BF_MENU_SHOT=<png> BF_MENU_SHOT_FRAME=130`, a copy of `hud = false` and `BF_SETTINGS=none`): with OFF
  the description is three lines ("Hide the HUD: radar, bars, weapon and item boxes, messages, cash and
  title card. The Squad Command menu and the item list still show. A change comes with the next
  level.") and ends inside the box's frame; with ON two ("Show the HUD: ..."). **#478 changed the
  words**: both name the turret's rings among what the HUD holds ("... messages, cash, turret rings and
  title card"), and the OFF one says what still shows is "The Squad Command menu, item list and turret
  controls" (the turret's "[A] to disconnect" row stays with the HUD off); the OFF text is still three
  lines and ends inside the frame (a capture of `hud = false`: the third line "turret controls still
  show. A change comes with the next level." with the frame's bottom edge under it), the ON text two
  ("... cash, / turret rings and title card. A change comes with the next level."). A file with
  `look_sensitivity = 0.33` and `mouse_sensitivity = 1.05`: one right on each writes `0.35` and `1.2`
  (the first build wrote `0.38000003` for the first), one left `0.3` and the mouse's default x1 (a
  comment again); the numbers beside the sliders showed "x0.83" and "x1.05" before the step.
* **The scrolling and its marks, for the first time on a real tab** (#510): Gameplay has six rows,
  which is what fits (`SHOWN`), so two rows were added for the capture ("Subtitles:" as an ON / OFF
  spinner and a slider, on `TABS`' Gameplay) and taken out again, and the tab's eight rows captured
  with `BF_MENU_PRESS` downs: with the first row selected the **down mark** (the listbox arrow at
  half size, at the rows' left edge by the last row shown) is up and no up mark; the sixth row
  selected: the same; the seventh: the window slid one row (the second row now first), **both marks**;
  the eighth: the window at its last place (rows 3 to 8), the up mark alone; an Up from the first row
  went to the eighth at once (the window the last), a Down from the eighth to the first (the window
  the first, the down mark back). The marks read at the size and place the spec's guess gave; the
  sliders in other slots take their slot's panel colours (`PANEL`) as the slots change. The mouse
  wheel is #507's path (`scrolled` and the wheel's turns, unit-tested), not captured (`BF_BACKGROUND`
  drops it).
* **The six Video rows and the "Keep these settings?" box** (#509; `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_VIDEO_LOG=1
  BF_MENU_PRESS="a@0.5;down@1.5;down@2.0;down@2.5;a@3.0;tab_next@4.0;right@5.0;a@5.5;b@9.0;right@10.0;a@10.5;a@13.0"
  BF_CAPTURE=<dir> BF_MENU_FRAMES=240`; **`BF_MENU_SCREEN=options` doesn't open the screen in a `BF_MENU_PRESS` run**, which starts at the
  title, so the keys go through it): the VIDEO tab with WINDOWED, "1280 x 720", "1: DISPLAY2", VSync ON, Frame Cap OFF and the
  Brightness bar at 100% (ten lit) with the first row's two-line description; Right on Window Mode shows BORDERLESS, Resolution
  "2560 x 1440" (the monitor's) and the description "Play in a window the size of the monitor, without its frame." with "Press A to
  try the choices made on Window Mode, Resolution and Monitor." under it; A puts the box up alone (the OPTIONS panel isn't
  drawn under it), "Attention", "Keep these settings?" and "The old ones come back in 15 s." counting 15, 14, 13, 12 ...,
  the legends A Accept and B Back; B brings the screen back with WINDOWED and 1280 x 720; A keeps (BORDERLESS stays, the
  description's second line back to "A tries the choices made on these three rows, then asks whether to keep them."). The
  rows at once: VSync OFF, "60 FPS" and 130% with the file written, and X putting the tab back. The same screen at 1280x720,
  1920x1080, 1280x960 and 1024x768 (`BF_WINDOW_SIZE`). The log and the numbers: [settings.md](settings.md) "How it was
  checked"; no mouse (dropped under `BF_BACKGROUND`: the click on the box's legends is `box_legend_at`'s unit test and the
  legends' boxes in the log, (218, 313) and (332, 313), 110 x 20).
* Unit tests (`cargo test --bin bf_play`): `menu::options` (six rows above the description; the
  repeat's waits and, at 30 frames a second, its steps 8, 7, 6, 6, 5, 4, 3, 3, 2 frames apart, as
  take02b's log has them; the wrap and the scrolling; the slider's twentieths, its silent ends and
  its lit test, and a step from a value between two (0.33 to 0.35 and 0.30); the slider's colours over the panel at the peak and the troughs; the segment a
  click lights; the spinner's wrap both ways; the mouse's hit boxes; the rows' getters and
  setters; the strip within the panel; the first tab with rows; a tab's timer and echo anew; the
  AUDIO tab's four sliders by their keys; the panel by the row's slot; #510's: the Gameplay tab's six
  rows each on its own setting, Mouse Sensitivity's twenty-one steps by ratio (and a file's factor
  between two steps standing between them, shown as itself, stepping to the table's next),
  Look Sensitivity's number the pad's factor, every sensitivity word within the value's box, the ON / OFF spinners, and
  X on the Gameplay tab alone),
  `menu::campaign` (the typing's letters and clicks by the frame, none again for a screen made
  again and none on a step back, the fade's colour, the echo carried across a rebuild),
  `menu::tests::b_up_the_menu_tree_is_a_step_back`,
  `menu::tests::a_front_end_entered_part_way_down_steps_as_from_the_title` (the review's failing
  path: SELECT MISSION entered from a map, B, B, then MULTIPLAYER a step forward) and
  `menu::tests::menu_presses_read_and_hold` (the hook's holds).
* **The mouse** can't be captured (`BF_BACKGROUND` drops its events), so its path was run with a
  temporary probe (removed again) that put the cursor at screen points and pressed the buttons
  from `mouse` on: hovering GAMEPLAY lit it in the selected colour and a click opened it (the move
  sound); clicks on AIMING's right arrow, left arrow and value stepped it on, back and on (the
  change sound each); the X legend reset it (silent) and the A legend stepped it (D1); a click on
  the slider at x 350 set 0.3, a drag to 380 0.45, to (420, 200) off the row 0.7, past the right
  end 1.0, past the left 0, and letting go ended the drag; the right button went back to the main
  menu on OPTIONS. The window-to-screen step (the cursor's position less the screen's margin,
  over the UI scale `fit` sets) was not in that run: it is the formula `fit` lays the screen out
  by.
* **The campaign path's mouse** (Reloaded's own): `menu::campaign::tests::mouse_targets_cover_rows_arrows_and_legends`
  (each legend's item name and its button, a listbox's row and arrow boxes) and
  `menu::campaign::tests::mouse_pointing_picks_and_clicking_asks` (the handler `point` on each
  kind of target: buttons, slot rows, list arrows, keys on ENTER NAME and profile ENTER NAME,
  the carousel's pictures, JOIN's quadrant, the legends and the box's Back; pointing picks with
  no ask, a click asks as A, legends do their button, arrows step, the carousel scrolls or takes,
  JOIN joins, another screen's target does nothing). SELECT PROFILE's rows (which go through
  `select_profile_row` as the keys do) and the spawning of the targets in `build` are not in
  those tests. The six screens' captures (`BF_MENU_SCREEN` `campaign`, `profile`, `slot`, `name`,
  `difficulty` and `join`, `BF_MENU_SHOT_FRAME=120`) and the keyboard run to JOIN CAMPAIGN (the
  recipe above, 470 frames) show the six screens drawn as expected, with no visible target box
  (there was no before-the-change capture to diff against). SELECT MISSION's screen was not
  captured in this check; its targets use the same constants as `select_mission` draws with, and
  its handler is unit-tested. Not checked: the real mouse's hover and click through Bevy's UI
  focus (it needs the real window's pointer, which `BF_BACKGROUND` takes away); try it by hand.
* **SELECT MISSION's wheel** (Reloaded's own): `menu::tests::the_carousel_steps_with_the_keys_and_the_wheel`
  (Left / Right and wheel up / down, wrapping, one item, a key wins over the wheel),
  `menu::tests::the_map_carousel_takes_the_wheel` (the multiplayer carousel's wheel, wrapping, and
  A on to the rules page, #785: on its first row) and `menu::campaign::tests::the_mission_carousel_takes_the_wheel` (the
  campaign handler moves the mission on wheel up / down and wraps). The real wheel through Bevy's
  input (dropped under `BF_BACKGROUND`) was not run; try it by hand.
* **JOIN CAMPAIGN's character spinner**: `menu::campaign::tests::join_characters_follow_the_zone`
  (the zone's list: the tutorial's Tex; m01_b's Tex, Brutus; m02_a's Tex, Brutus, Hawk; e34's four
  squad members, with no V-squad extras; the saved last character and a chosen one) and
  `menu::campaign::tests::the_character_spinner_scrolls` (Left / Right and the wheel over m02_a's
  three squad members, wrapping, a joined controller's spinner, the tutorial's one character).
* **Not checked**: real mouse, keys and pad (the product owner tries them by hand; the hook fills
  the same `Asked` and `Held` the keys and pad do); the sounds heard (`BF_MUTE`: the log lists
  them).

**#507 changed the shared helper's screens too** (`play_campaign_menus.rs`, the product owner's
D7): its texts and fills fade in by their colour as well as their alpha (`fade_level`, the record
texts' `bright`), its titles show their first letter at +0.125 s (`typed_letters`), and each
letter clicks where one open sound played (`type_on`, the letters clicked kept in `Clicked`, so a
screen made again part-way through its title neither repeats a click nor drops one). **A step
back shows a typed title whole** from its first frame, with no typing and no clicks, while the
rest of the screen slides and fades in again (the spec's finding 4: B back to OPTIONS in take02
91.4 and take01b 16.5). A step back is B up the menu tree: the screen opened is an ancestor of the
one shown before through the screens' B targets (`play_menu.rs` `b_target` and `stepped_back`: B
along the campaign path, SELECT MISSION back to the MULTIPLAYER submenu, a submenu back to the
main menu); any other open is a step forward. It is decided from the tree, not from the screens
opened so far, so a front end entered part-way down (a run started in a map and backed out to
SELECT MISSION, or `BF_MENU_SCREEN`'s jump) steps as one entered at the title does (#507's third
review: the trail of opened screens this replaced had A on MULTIPLAYER, after B and B from SELECT
MISSION, a step back for the rest of the run). Against main's build (c221ce6) with the same
presses: the campaign path to JOIN CAMPAIGN (the recipe above, 470 frames) differs in 143 frames, all in the
first second or two after CAMPAIGN TYPE, SELECT PROFILE, SELECT CAMPAIGN, ENTER NAME, SELECT
DIFFICULTY and JOIN CAMPAIGN open (the fading texts darker in their first 0.5 s, the title a
letter behind while it types; at most 1.73 mean); a run through MULTIPLAYER to MATCH SETUP and
back (`a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;b@6;b@7;b@8`, 150 frames) in 30, the submenu's first second
each time it opened (1.07 at most: the second time "MULTIPLAYER" whole where main retyped it).
CAMPAIGN TYPE to SELECT PROFILE and back (`a@0.5;a@2.0;a@4.7;b@7.3;b@9.5`, 170 frames): "CAMPAIGN
TYPE" whole in the back step's first frame (main typed it again), the sound log 13 clicks as it
opened, 14 for SELECT PROFILE and none on the way back. The title, the main menu, SELECT MISSION
and the match's screens are as they were (their own fades and typing: `play_menu.rs`, not this
helper; SELECT MISSION's title still types again when MATCH SETUP's B comes back to it), and so
are the tutorial and sdm_e34 (90 frames each: 0 differ). The third review's path, a run started
in a map and backed out to SELECT MISSION (`BF_MAP=mp1 BF_TEST_BACK=30
BF_MENU_PRESS="b@1.0;b@2.5;a@4.0" BF_MENU_FRAMES=100 BF_SOUND_LOG=1`): "MULTIPLAYER" whole in the
first frame after B (menu_005) and no click; then, after B to the main menu, A on MULTIPLAYER
types it letter by letter (menu_051 on), its 11 clicks after the select sound. With the menu tree
the campaign recipe above repeats the trail's frames exactly (170 frames, 0 differ, the same
sound log).

Record texts (the campaign path's, the end screen's, the status line) are made before the UI's
frame starts (`play_fonts.rs` runs before bevy_ui's Prepare and Stack sets and the visibility
propagation): a glyph node made after them isn't drawn until the next frame, and a text made
anew every frame (sliding or typing in) would never show.
`BF_MOVIES=<mission>` plays that mission's briefing movies after the boot instead of the opening
movies, then the title (briefing.md).

The arenas Chamber (mp2), Ammo Depot (mp3) and Cavern of Fire (sdm_m07) are built from objects
alone, with no terrain mesh. Their rooms are lit by the
level's point lights (see Point lights below).
