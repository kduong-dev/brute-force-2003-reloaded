# Map editor (`src/bin/play_editor.rs`, #191)

The test map's own edit mode: the home of the map creation epic (#190). Editing, the user is out
of the gunplay: no character in the world, no gun, crosshair or squad HUD, a free camera, and
every editing tool on a toolbar and a key, its list in a browser on the left (the editor's
screen, #520: "The screen", below). F5 plays the map from where the mouse points and goes back to
editing, the camera where it was. Demo tooling, not the game: the keys, the camera and the layout
are the demo's choices (the camera's controls are the level viewer's, `bf_level`: the right button
held looks, WASD flies, E / Q up and down).

```sh
cargo run --bin bf_play -- --edit                 # the test map, editing
BF_MAP=sdm_e34 cargo run --bin bf_play -- --edit  # building on a level
cargo run --bin bf_play -- --test                 # as before: playing, F5 to edit
cargo run --bin bf_play                           # the front end: EDITOR in the main menu (#193), its menu (#309)
```

`--test` still starts in play, so every test hook runs as it did; `--edit` in its place starts
the same session in edit mode. F5 switches either way, and so do the hooks (below). The tools
themselves (NPCs, objects, scenery, sky, music, level) are [testtools.md](testtools.md)'s.

## From the front end (#193)

The main menu's EDITOR ([menu.md](menu.md)) opens the same editor from a normal session, no
command line needed. Since #309 it opens the editor's own menu first (`play_editor_menu.rs`;
[menu.md](menu.md), "EDITOR", has its screens), whose four entries each start a session as below,
on their own map:

* **CREATE LEVEL**: an empty map, the flat test floor bare (play.rs `bare_floor`, the product
  owner's call in #309's review: none of TEST LEVEL's pillars, weapon rack, pickups and music), with
  a flat ground of the size chosen in its middle (the ground tool's sizes, 16 to 1024 m, 0.5 m
  apart, 1 m at 192 and 256, 2 m at 384 and 512, 4 m at 768 and 1024: #693), laid whole with one
  of the ground tool's level textures or left the checker
  ("The ground", "Painting the ground"). The map ends at the ground's edge, a drop with nothing
  round it (#674, "The edge of a created map", below; until then the floor's 200 m checker plane
  stayed round it, ground to stand on past its edges), and the start is the test map's, the map's
  middle on the ground
  (Shift+F5 plays from there; there's no start point of the map's own to move yet). The ground goes
  in on the map's first frame as a map file's does (`Ground::load`, after `start_map` has made the
  ground anew: no undo step), with "A new map: a 128 m ground of sdm_e40 layer 1" on the status
  bar. Saved, its file says `"bare": true` ("The file", below), so loading it again (LOAD LEVEL,
  the level tool's Load, `BF_TEST_MAP_FILE`) makes the floor bare again; the music menu can still
  give it music, which the file keeps as any map's.
  **A name** (#690, the product owner's ask): CREATE LEVEL's third row, **Name**, optional and
  empty at first, is typed on LOAD LEVEL's rename keyboard ([menu.md](menu.md), "EDITOR"). A name
  given is the map's own from its first frame (`MapFiles::name_new_map`, set by the menu's `apply`
  after `maps` has made the new map nameless, `MapsSet`): the status bar says "A new map, "Castle":
  a 64 m ground of sdm_e40 ground", the level tool (L) says "now: flat (the map "Castle")" and its
  Save button "Save as "Castle" (Ctrl+S)", and Ctrl+S writes `Castle.json`
  ("Saving and loading a map") without a question. A name a save would ask about (another saved
  map's in any case, or one whose file holds another map or a file that isn't a map file: #188's
  Save as rule) is refused on the menu, in red over the keyboard, as the rename refuses one (the
  simpler of the ticket's two ways: nothing waits for the first save), and checked again as A makes
  the map (one taken since, a saved map renamed to it say, opens the keyboard on it, refused), so
  the first Ctrl+S has no question to ask; a file put there after the map is made is still asked
  about, as any is. With no name the map is nameless until its first save, `test map <n>`, as before. The name
  is the one map's: back from the editor, CREATE LEVEL's Name row is empty again. The Name row's keyboard,
  and the rename's, take the characters their field can draw and no others (#794: [menu.md](menu.md) "LOAD
  LEVEL").
* **LOAD LEVEL**: a saved map of the maps folder, on its level, loaded on the session's first map
  as `BF_TEST_MAP_FILE` loads one (`MapFiles::load_on_first_map`; "Saving and loading a map"). The
  menu also deletes a saved map (after asking) and renames one, the file kept byte for byte but its
  `name` value, a name refused where Save as would ask.
* **IMPORT LEVEL**: one of the game's levels, everything of it kept, as the level tool's switch
  opens it (an arena alone); built on, it saves as a map on that level.
* **TEST LEVEL**: the flat test map, as #193's EDITOR opened it.

What the session is, whichever opened it:

* **In**: LOADING while the map (the flat test map, or the level) loads on a thread, with the test map's data on top
  (`testmap::load_weapon_data`: every weapon, grenade and character type the tools offer) and as
  a test session's map (`LoadedMap::test`: the player's character alone, the roster's slots).
  As it starts, `editor::open_from_menu` sets up what `--edit` sets up at startup: the
  `TestMap` resource (instant kill on), a fresh tools session (`testtools::Session`, so the
  `BF_TEST_*` hooks are read for its first map), the editor's help shown, the `FromMenu` marker,
  and `EditorMode::Edit` with `AppState::Playing`, so `start_map` takes the squad out at once
  and puts the edit camera behind and above the start. The test map's rack, pickups and music
  (on the test map, but CREATE LEVEL's bare floor), the tools, F5 and the level switch are all as
  on `--edit`.
* **Out**: Backspace twice within 2 s (in edit mode or in play; the edit mode's help and the
  controls panel (H) both name it) leaves for the editor's menu, on the entry that opened the
  session, its screens' choices as they were (`menu::Return::editor`, `play_editor_menu.rs`
  `back_to`; #193's went to the main menu on EDITOR, which the menu's B now does). The map isn't
  kept. A level switch (L) in between doesn't change that: the session is the menu's until the
  front end is back.
* **No match's rules**: the session is handed none (`Rules::default()`), so a multiplayer level
  imported has no limits and no bot squads. #193's was handed the MULTIPLAYER screens' rules (the
  last match's, or the screens' defaults), which the test map never reads.
* **What's left behind: nothing.** As the front end opens (`OnEnter(AppState::Menu)`,
  `leave_for_menu`) a session opened from EDITOR ends: `FromMenu`, `TestMap` go, the tools'
  session and the editor's state start anew. Every test-map system runs on `TestMap` (or
  `testtools::active`), so CAMPAIGN and MULTIPLAYER's DEATHMATCH and SQUAD DEATHMATCH (#310)
  then play as without it: their squads, no tools, no controls panel. A session the command line made (`--test`,
  `--edit`) keeps its `TestMap` as before.
* **The mode after a round trip**: whatever the session, the front end puts `EditorMode` back
  to Play, so the next map from the menu plays (before, after `--edit` or F5, Backspace twice and
  a mission, the mission started in edit mode).

## Controls in edit mode

| Key / mouse | Does |
|---|---|
| right mouse button (hold) | look: the cursor hides and the mouse turns the view; let go, the cursor is back where it was. Over the screen (toolbar, browser, status bar) or the gallery's picture panel it does nothing: the look starts only over the world |
| WASD | fly along the view |
| E or Space / Q or Ctrl | up / down |
| Shift | four times faster |
| wheel over the world (no menu open) | the camera's speed: x1.25 a notch, 1.5-96 m/s (6 at first), shown in the help. With a menu open, the menu's own wheel (the object and scenery copies' turn, Shift: their distance; the NPC tool's next NPC's turn, 15 degrees a notch, which its see-through copy shows (#521; in play the NPC menu's wheel still picks); the other lists' pick) |
| wheel over the browser's list or its scroll bar | scrolls the list, 3 lines a notch (a touchpad: a line for each 20 px it scrolls); the grid (#521) a line of pictures a notch (a touchpad: a line for each 108 px); over the rest of the screen, nothing; over the gallery's picture panel, its pages |
| the mouse pointer | where the tools act: the ray through it places, spawns and picks, and the menus' see-through copies follow it. With no pointer (the cursor off the window, or `BF_BACKGROUND`) the crosshair's place, marked with a small white cross; while looking, the cross stands where the pointer was; while it's over the screen the world's pointer holds where it last was |
| left click in the world | the open menu's click at the pointer (place, spawn, pick). With the squad, sky, music or level menu open, nothing (#520: their rows are clicked in the browser). With the selection open or no menu open: selects what's under the pointer, outlined white as the pointer passes over it (with none open the click opens the selection, #187: "The selection", below) |
| left click on the screen | a toolbar entry opens its tool (the open one again closes it), Invincible is F6 (lit while on), Freeze is F7 (lit while frozen), Play is F5, Help is H; a row picks it (in the grid, a picture: #521); a category's heading folds or opens it; the count line's List or Grid shows the tool's rows as a list or as a grid of pictures; the scroll bar scrolls (click or drag); a button is its option; the search box takes the keyboard. On the gallery's picture panel, nothing. Never a click in the world |
| `/` | the open tool's search box takes the keyboard (as a click on it): every other key reader sees nothing until Enter (picks the first match; with nothing typed it only leaves the box), Esc (leaves the box) or a click elsewhere |
| Up / Down, Page Up / Down | the open tool's pick, in the browser's order (Page: the next or previous category's first row; a folded category opens as the pick comes into it). With the selection open, they move the thing selected instead (#187) |
| P O N T Y U L [ V B I | the tools (the registry, below): scenery, objects, NPCs, squad (#302: its slots, or a whole predefined squad (#339), which the next play makes), sky, music, level, gallery, select (#187: edit mode's only, V is the skill's in play), ground (#194: edit mode's and the flat test map's only, B is the medkit's in play), lights (#189: edit mode's only, I is the objectives screen's in play). The key again or Esc closes the menu. In play (the test map's play mode) P is the first-person view's instead ([first-person.md](play/first-person.md), #268) and the scenery menu opens on `\` there |
| with the selection open | drag: move (Shift as it starts: up and down); arrows, Page Up / Down: a step across, up, down; End: onto the floor under it; R / Shift+R and the wheel: turn (Shift + wheel: up and down); Alt held with Page Down, Shift + the wheel or a Shift-drag: a placed piece or object goes on down under the ground (#769, "Under the ground" below); Delete; G / Shift+G: the grid / angle snap; F: look at it; Ctrl+C, Ctrl+D (with it open), Ctrl+V, Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z (open or no menu open): copy, duplicate, paste, undo, redo ("The selection", below); C: how a door opens, the next way (#1001, #725), Shift+C: which half of it, Alt+C: whether it stays open once it has opened ("Doors that work" below). With Ctrl held no tool's key opens its tool, and Ctrl flies down only once held 0.25 s with none of those letters |
| with the scenery menu open | C: how the door about to go in opens, the next way (#1001, #725), Shift+C: which half of it, Alt+C: whether it stays open once it has opened; the menu's buttons under its first four do the same ([testtools/scenery.md](testtools/scenery.md), "Doors that work" below) |
| with the light tool open | a click in the world: a light placed, the tool's height over where the pointer meets the ground; the wheel over the world: the next light's range, Shift + the wheel: its height; Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z: undo, redo ("Lights", below) |
| with the ground tool open | the left button held in the world: the brush sculpts where the pointer meets the ground, a cyan ring showing it (with a texture or Erase picked, #195: paints or erases there; with a liquid picked, #186: a drag marks a pool out and pours it, a click picks the pool under the pointer); the wheel over the world: the brush's radius, Shift + the wheel: its strength (sculpting's or painting's; nothing with a liquid picked); Up / Down: the pick (a brush, a liquid, Erase, a texture); Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z: undo, redo ("The ground", "Painting the ground", "Pools", below) |
| J / ; / ' / Delete | on the NPC under the pointer: team, fight or dummy, follow the leader or stay (#364: the apostrophe; a follower stands in edit mode, whose stand-in leads nobody, and follows again once play starts), remove (Shift+Delete: all). With a turret picked in the object menu J is the next turret's team instead (#538, "Turrets", below), and with an effect picked it switches the effects between Once and Stays (#691, "Effects that stay", below); either way it leaves the NPC alone |
| Home | put back the pickups taken in play (the test map's grid and the ones the object tool put down, each where it was; `BF_TEST_RESET_PICKUPS`, [testtools.md](testtools.md) "Putting pickups back") |
| Ctrl+S | save the map to a map file (#188, "Saving and loading a map", below): under the map's own name (the one it was loaded under or last saved as), else `<level> <n>`; the level tool's Save as button saves under the name typed in its search box, and its Load button loads. With Ctrl held S doesn't fly back |
| Y / N | while a save asks `Replace the saved map "castle"? Y/N` (its file isn't the map's own and holds another map, of any name, or another file: #188's review): Y writes over it, N saves nothing; the level tool's two buttons answer it too. Meanwhile they open no tool (otherwise the sky's and the NPCs') |
| F5 | play from the pointer (Shift+F5: from the map's start) |
| F6 | the squad takes no damage, on or off (#618, "Invincibility", below; in play too) |
| F7 | the world stands still, or runs again: the editor works on (#192, "The freeze", below; in play too) |
| H | hide or show the help |
| Esc | closes the open menu, and nothing else |
| Backspace | twice within 2 s: leave for the front end (the map isn't kept; opened from the front end: the editor's menu on the entry that opened it, #309). In play too, in a test session; the first press says so |

Nothing else leaves edit mode: F, the game's keys (1-4, X, V, G, Tab, Z, C, M) and the
clicks that teleport in play's free camera do nothing there but the selection's edits (V opens it;
with it open F looks at the thing selected and G snaps, and Ctrl+Z, Ctrl+C ... edit: #187). A cyan ring with an arrow marks
where F5 puts the squad's leader and the way they'll face (no menu open). The tools' messages
show in the screen's status bar (the HUD's message line is hidden with the HUD).

## The screen (#520)

Edit mode's tools as a mouse-first screen (`src/bin/play_editor_screen.rs`, part 1 of the editor
UX epic #519). Demo tooling, the layout and the controls the demo's; the look borrows the game's
front end ("panels with a touch of the original game's style", the product owner's): the pause
menu's frame (the picture set h_e78d23b5: its title bar, body and footer bar), the body font's
small records (play_fonts.rs BODY12 and BODY10), the menu styles' colours (game-options'
`<menu-style>`s: the text 153 209 251, the bright 215 236 251, the headings' fill 100 100 160 at
160, the highlight band h_1a2ccbdc 153 209 251 at 100) and the menu sounds. It's laid out in
screen pixels (the product owner's choice), so the small fonts draw texel for texel. In play the
tools' panels at the right are as before: the screen is edit mode's.

* **The toolbar** across the top: the registry's tools (Scenery, Objects, NPCs, Squad, Sky, Music,
  Level, Gallery, Select, Ground, Lights), then Invincible (F6, #618: "Invincibility" below), Freeze (F7, #192: "The freeze"
  below), Play (F5) and Help at the right. A
  click opens a tool as its key does, the open one is lit. Between the tools and Invincible: what's
  placed on the map ("3 placed: 1 object, 2 lights", `Placements::summary`: the lights counted among the placed
  things and the kinds with none left out since #189; where that doesn't fit, its counts alone, "4 scenery, 3
  objects, 2 NPCs, 3 lights", `placed_words`), in sight with or
  without the help; with the pointer over an entry, its key and what it's for in that place instead (a
  tool's after the tools, the right group's against it), so the tip never covers the browser.
  The two switches are left off the bar where the middle would have under 260 px with them (`MIDDLE_MIN`), Freeze
  first (a window under about 1,240 px wide; 1,245 before #189), then Invincible (under about 1,150 px since #194's
  ground tool and with #189's lights too, whose entry's 59 px came back from 2 px less a side on every entry,
  `ENTRY_PAD` 8, 10 before; 1,090 before #194, the 640 px minimum included, where its box would otherwise cover
  Level and Gallery; #618's review): F6, F7 and the help's lines still work. Where even the bar without them doesn't fit (the 640 px minimum, with #189's lights the eleventh tool),
  the room each side of a word shrinks from 8 px to 3 at 640 (5 with ten tools, 7 with nine; `MIN_ENTRY_PAD`, 3 since #189, 4 before, at the least), so no entry overlaps another.
  At 1280 x 720 the middle has 300 px with both switches on the bar (295 before #189's lights, which without the
  narrower padding left it 236 and Freeze off the bar; 392 with Invincible alone, before #192;
  `the_hit_boxes` asks for `MIDDLE_MIN`; it asked for 400
  before the tenth tool): a tip longer than that is cut short with "...", the squad tool's (484 px) and the selection's (408) among them.
  The right group's tips fit it (`the_right_tips_fit_at_1280`): #192 shortened Invincible's and Play's (386 and 379 px)
  to "F6   the squad takes no damage (now off)" and "F5   play at the pointer (Shift+F5: map start)". Under it a thin line: the footer bar
  h_f6eb1bbb's inked texels (its columns 0-448, rows 4-12) stretched across the window.
* **The browser** on the left, for the open tool: its name, a search box, how many rows match,
  the list, a note of the tool's state, and its options as buttons. The rows are under their
  categories' headings (scenery by level, but for its doors and gates, which stand first in a category
  of their own, "Doors and gates" (#1001: [testtools/scenery.md](testtools/scenery.md)); objects by group, the NPC tool's predefined squads under
  "squads" before its types, NPC and squad types by where the type is defined, levels, skies and
  music banks by the level list's group, the gallery's pages by group), each heading with its
  count; a click on one folds or opens it. A list of more than 300
  rows (the scenery's 2,447) starts folded but for the pick's category. Each list keeps its own
  search, folds and scroll (`Views`, by the tool and the list: the music menu's banks and a bank's
  tracks are two, so `e13` typed over the banks doesn't empty sdm_e13's tracks). The count line
  says "1 row", "54 rows", "1 of 54 rows matches", "19 of 149 rows match". With no tool open it
  shows the editor's help (shorter lines than before: the toolbar's tips say what each tool is
  for); H or Help folds it away. The gallery's picture panel sits right of it, under the toolbar.
  Each row has a small picture at its left, and the list can be a grid of bigger ones (#521: "Thumbnails
  and the grid", below).
  The frame's title bar and footer are drawn as the game blends them: their colour alpha 180 made
  over as `gamma_blend` makes a texel of that alpha over (`over`: alpha 1 - (1 - a)^2.2, the
  colour scaled by a / a'^(1 / 2.2)), since Bevy blends in linear light and the game its stored
  sRGB values.
* **Hover and pick** (the product owner's choice): the pointer over a row only marks it, with a
  faint band (h_1a2ccbdc's colour at 40); a click picks it, its band h_1a2ccbdc's own, steady as
  the game's listboxes keep their selection (their styles turn the pulse off). The picked row's
  detail is bright too (the grey read at a contrast of about 1.3 on the band, the bright at 2.95),
  and the headings' counts are in the text's blue (4.36 on their box). Picked, the object
  and scenery copies follow the pointer in the world, where a click places; an NPC type is spawned
  by a click in the world, and so is a squad of the NPC tool's list (the predefined squads first,
  `Presets`, the squad menu's #339: the campaign squad, game-options' five squad deathmatch squads,
  the four deathmatch classes' and Reloaded's own nine presets of 2026-12-18 and 2026-12-19, whose
  members spawn with the guns their squad lists where it has a loadout: [testtools/the-squad.md](testtools/the-squad.md)): its members together, the one in Tex's place at the click and
  the other three at their places in formation round it (`place_in_formation`), each a placed NPC
  of its own (`Placements`). Since #832 the types part lists Reloaded's own under "reloaded/dm" (its
  fourteen deathmatch characters since #843) and under "reloaded/<squad>" for each of its thirteen squads (the
  four member types, each with its seat and guns: "Feral Meancast (reloaded/feral_outcast_pack,
  bottom, 75 hp) [Sweeper V]"), so one member is placed alone as its squad has it, its loadout its
  type's own guns, and a map saved with it keeps it by its type ([character-types.md](character-types.md)
  "Reloaded's own types"). The squad's, sky's and music's rows act at the click (the slot filled,
  the sky shown, the music played; the sky tool's fog view's, #699, the fog set); the level's row is
  picked and its button loads it. With those four open a click in the world does nothing.
* **The search** (`/` or a click on the box): the rows every typed word is in stay, by name,
  hash, category or detail (`e34`, `h_0baf`, `shrike 50 hp`), every category they're in open.
  Backspace takes a character off, and every change to the text puts the list back at its top.
  Enter picks the first match (with nothing typed it only leaves the box), Esc leaves the box (the
  text stays; its x clears it), and so does a click anywhere else. While the box has the keyboard no
  other reader sees a key (`hide_keys` holds the frame's keys aside once bevy_input has read them,
  and gives them back at the frame's end): WASD, the tools' letters, Backspace twice, F5 and the
  menus' Esc stay still, and a key held through the typing is still held after it. Silent (the
  product owner's choice).
* **The keys stay**: every tool's letter, Enter, Delete, J / ; / ', Left / Right and Esc as
  before. Up / Down and Page Up / Down move the pick in the browser's order (taken from the tools,
  which kept their own order before).
* **The options** are buttons naming their key: the NPC's team, fight and follow; the copies'
  turn and distance, and a turret's team (#538); the squad's slot and emptying it; the music's tracks, previous and next bank
  (and back from the tracks); the level's load; the gun the next NPCs hold, the gun of the squad's slot,
  and the selected NPC's ("Gun: ...", "Give a weapon...", #629: [the selection](#the-selection-187)). A button
  whose words don't fit half the row takes a whole one.
* **The status bar** along the bottom: the open tool and its pick, where the pointer's ray meets
  the ground, and the tool's mouse and keys, or a tool's message while it shows.
* **The mouse on the screen is the screen's**: a click, the right button and the wheel over a
  panel are taken off the input before the editor and the tools read it, so a click on a panel
  never places in the world and the look starts only over the world. The gallery's picture panel
  is the screen's for the buttons too (its box as Bevy laid it out, `ComputedNode`), but its wheel
  is still the gallery's, which turns its pages. The mode is read from `EditorMode`'s state, so a
  hook on a map's first frame in edit mode is taken there. Under `BF_BACKGROUND` the
  screen reads no cursor at all (bevy keeps the window's last cursor position there), so nothing
  hovered shows in a capture: the hooks below drive it.
* **Sounds** (sounds-common.xml, at their entries' volumes, as the game's event player plays a
  menu's), one an action: a click's own, the select sound h_e6b8bf54 (0.65) for a row and for an
  entry that opens a tool, plays or shows the help, the change sound h_1dffc5a1 (0.85) for an
  option, the error sound h_e47668bc (1.0) for a click that can't act; else the move sound
  h_ed2b5e99 (0.75) when the keys move the pick or a tool opens by its key. Closing is silent (a
  click on the open tool's entry, Help folding the help: a game menu's Back has none, 0x100250).
  A click marks the frame (`EditorScreen::acted`), so the tool it opened or the pick it moved adds
  no move sound, and each sound plays once a frame. Each is a voice of the menus' class
  (`SoundClass::Menu`, #508, [play/sounds-and-test-hooks.md](play/sounds-and-test-hooks.md)): the
  Master slider alone reaches it, as no class volume reaches the game's menu sounds. `BF_MUTE`
  plays none; `BF_SOUND_LOG` prints them with how the gain was made ("sound ed2b5e99 vol 0.75 (the
  editor screen's) [class menu: own 0.75 x master 1.00 = gain 0.75]").
* **The seam** (`editor_screen::ToolLists`): each tool publishes its rows (`ListRow`: the label,
  the category, a detail at the right, more words to search by), its pick, its buttons and a note
  while it's open in edit mode, and takes the screen's requests at the top of its system
  (`ToolList::take`: the row asked for, `Ask::Move` from the keys or `Ask::Click` from a click,
  and the button pressed). The screen drives the tools themselves; what's picked stays theirs. A
  new tool's list joins the same way: publish, take.

In play (after F5) everything is as on the test map ([play.md](play.md)): the squad, the follow
camera, the HUD and the controls panel (H), and the tools' menus at the crosshair as before. F5
goes back to editing.

## Invincibility (#618)

An invincibility switch for the squad, so a map can be play-tested without the squad dying
(`src/bin/play_invincible.rs`). **The demo's own**: the game has no map editor and no god mode, so nothing
about it is from the game's data; the key, the button and the hook are the product owner's request.

* **The switch**: F6, the toolbar's "Invincible (F6)" button (between the tools and Play; lit while it's
  on, its hover tip says which way it is) or the hook `BF_EDITOR_INVINCIBLE` (below). **Off by default**,
  in every test session (`--edit`, `--test`, the front end's EDITOR), in edit mode and in play. F6 is the key
  beside F5: every letter is read by the game's controls or the editor's tools, and the editor's other keys
  are `[`, `\`, `/`, `;`, `'` and the arrows. The editor's help shows it ("F6: the squad takes no damage
  (off)"), and a switch says so on the status line: "Squad invincible: on" (the editor's status bar in edit
  mode, the HUD's message line in play) and in `BF_COMBAT_LOG` / `BF_TOOLS_LOG` ("t 0.33: squad invincible: on").
* **What it does**: a member of the squad (`Player::in_squad`: the controlled character and the others,
  whatever their type) loses no hit points to a hit, a blast, a fall, a liquid, a burning area, a gas cloud,
  a damage plate or the test map's instant kill. Everything else about the hit goes on: the blood and its
  decals, the hurt line, the hit reaction and the dodge, the blast's push, the red tint, the effects. The
  squad's HP bar stays where it was. **Placed NPCs and turrets are not the squad** (`npc` set, or no
  `Player`) and take damage as before, so a hostile turret still fires at the squad and the squad still
  kills it.
* **Where it's held**: not at each cause. Every hit, blast, fall, liquid and trigger goes through
  `take_hit` (play.rs, by `hurt` and `burn`), and the three places that take a part of a tick off without
  killing (a damage plate, an area's tick, a gas cloud's tick) did `health -= amount` by hand; all four now
  call `Player::lose_health`, which asks `invincible::protects`: the one place a hit point is lost. A hit's
  bio build-up (type-3 damage) still counts; with the hit points kept nobody dies of it.
* **Its schedule**: the key and hook are read by one system in a schedule of its own after `Update` and before
  `PostUpdate` (`InvincibleUpdate`, as the selection's `SelectUpdate`): a system added to `Update` re-sorted the
  whole schedule (the first build, with `switch` in `Update` and a `SystemSet` on `screen_input` to order it, moved 299 of
  318 systems, and the meshes' draw order with them: 15 of 123 `vis.hash` lines different from main's on sdm_e34 with the
  editor off; the reviewer's measure), and a system in `OnEnter(Menu)` could do the same (not measured), so the session's end is
  a call from `leave_for_menu`. The status line shows a frame after the press. `BF_SCHEDULE_DUMP=1` of this build
  against main's differs by the new schedule alone.
* **What it doesn't stop**: a deliberate kill of the squad's own. X on the test map (a character's own
  suicide, [play/test-map.md](play/test-map.md)), `BF_TEST_SUICIDE` and `BF_TEST_DIE` go through
  `invincible::deliberately`, which sets the switch aside for the one hit, so the death, the death camera,
  the hand-over and #615's respawn can still be tested with it on (the squad then comes back as ever, and
  the switch is still on). K's instant kill of a squad member by the player's shot is not one: it's held.
* **How long**: the flag is a process-wide static (as `script::in_cutscene` is), so F5's fresh squad
  (`fresh_squad`, made new each time) and the campaign respawn of a test session (#615, play_testsquad.rs
  `respawn`, the same `fresh_squad`) are covered as the squad before them was; nothing is copied over. It
  stays through a level switch (L) and every F5, and **ends with the editor session**: the front end
  opening switches it off (`end_session`, called from `leave_for_menu`, so `--edit` and `--test` sessions end it too) ("squad invincible: off (the editor session ended)" in
  `BF_TOOLS_LOG`), and nothing outside a test session can switch it on (the key and the hook are gated on
  `testtools::active`). Out of the editor the flag is never set, and `lose_health` is the plain subtraction, except for the driver parked in a hummer, who loses nothing (#649).
* **Hook**: `BF_EDITOR_INVINCIBLE=<s>[,on|off][;...]` sets the switch at sim time `s` (the controlled
  character's clock, which edit mode carries on), or flips it with no second word; `0,on` is invincible from
  the start. Forms: the second word may be `on`, `1`, `off`, `0` or `toggle` (any case; nothing flips it); a
  `=1` alone means "flip at 1 s", not "on", and a value with no time (`=on`) is dropped without a line, as every hook's is; an unknown second word is dropped with one. Unlike the
  other `BF_EDITOR_*` hooks it works in play too. `BF_TEST_KEYS=<s>,f6` presses the key.

## The freeze (#192)

The world stands still while the editor works on, so a scene can be set up and then started when it's
ready: two sides placed facing each other, a grenade or a missile caught in the air
(`src/bin/play_editor_freeze.rs`, part of the map creation epic #190). **The demo's own**: the game has no
map editor, so nothing about it is from the game's data; the key, the button, the badge and what stands
are the product owner's request (the ticket) and the demo's choices.

* **The switch**: F7, the toolbar's "Freeze (F7)" button (between Invincible and Play; lit while the world
  is frozen, its hover tip says which way it is) or the hook `BF_EDITOR_FREEZE` (below). **Off by default**,
  in every test session (`--edit`, `--test`, the front end's EDITOR), in edit mode and in play. F7 is the key
  after the editor's F5 and F6. The editor's help shows it ("F7: freeze the world (running)"), and a switch
  says so on the status line, "World frozen   (F7: unfreeze)" or "World unfrozen" (the editor's status bar
  in edit mode, the HUD's message line in play), and in `BF_TOOLS_LOG` ("t 3.27: map editor: the world
  frozen (0 voices paused; 0.00 s held so far)"). The switch takes effect at the next frame's start
  (`FreezeStart`, after `First`), so a frame is frozen or not from its start to its end, as the pause menu
  takes the game's pause.
* **What stands**: the game's clock, held as a menu holds it (play.rs `PAUSED`, with the editor's own bit
  `PAUSE_EDITOR`), so `frame_dt` is 0 and the world's update runs at dt 0: the characters (their steps and
  clips), the shots, the missiles and the grenades in the air and their fuses, the effects (their clock,
  `AleClock`, is `frame_dt`'s), the liquids' clock and their damage, the doors, the pickups' and the squad's
  respawn and the test map's rack. No character's AI runs (play.rs `update_player`: no sight, goal or aim,
  and none of their random draws: run at dt 0, an NPC with no target still drew its aim's numbers each
  frame, and the fight after the freeze went another way than one never frozen); a body is only posed where
  it stands. `read_input` takes no input (in play the controlled character stands too), and the HUD stands
  as under a menu. The player controller's item section stands as under a modal menu (play_itembox.rs
  `item_controls`): a grenade charging at F7 keeps its charge and is thrown at the release after the freeze,
  as far as one never frozen (#192's review: it was let go at F7, thrown at the charge it had). An instant
  ray's frames before it lands count only frames the clock runs (play.rs `projectiles`). The level's triggers
  stand as under a modal menu (play_triggers.rs `stands`: nothing queued is lost and no timer moves; they
  don't run in edit mode at all, #230). The world's sounds pause where they are: every voice but the music's
  (a level's `LevelMusic` bed, a voice of the music, menu or movie class), and one that starts meanwhile is
  held too (`hold_new`, at the frame's end, before its sink is made: an observer of the voice's arrival would
  come before the command that marks a level's bed `LevelMusic`, play_sound_triggers.rs); they go on with the
  world. A hummer's horn (#645) stands as under the pause menu (play_vehicle_horn.rs `HOLDS_SINKS`): its toot
  goes on after the freeze from where it was, its rounds and fade on the game's clock (#192's review: it was
  stopped as under another menu, its voice gone, so one voice fewer resumed than were paused).
* **What runs**: the editor, on its own clock (play.rs `editor_dt`: the frame's time, unless another pause
  holds the game's clock too): its camera and the flights between the modes, the free camera, the screen
  and the tools (placing, the selection's moves and drags, the ground tool's strokes), the status line's
  messages and the test hooks. In play, Escape frees a captured mouse and a click takes it again, as in a
  cutscene (play.rs `read_input`: the freeze is no menu to take the presses).
* **What's put down meanwhile stands too**: an NPC stands in its pose with its team and behaviour (fight or
  dummy) set, and starts with the rest; an object put in the air hangs there until the world goes on. Bodies
  put down overlapping are still pushed apart, as in the running editor.
* **Play while frozen** (F5): **the freeze stays until F7.** The squad is put down and the camera flies
  down behind it as always, and the world, the squad with it, waits there for F7: a battle set up in edit
  mode starts when the user says so, watched from the follow camera. F5 back to edit mode keeps it too.
  (The team lead's recommendation for the ticket, over unfreezing at F5: the set-up starts when the user
  chooses, and F5 still lets them look at it from the squad's place first.)
* **How it shows**: a badge at the top middle of the window, "FROZEN   F7: unfreeze" in the screen's
  bright words on its lit band (`badge`; 8 px under the toolbar's line in edit mode, 8 px from the top in
  play, clear of the HUD's bars), the toolbar's Freeze button lit, and the status line's message at each
  switch.
* **The hooks' clock**: the test tools' hooks ran on the controlled character's sim time (the stand-in's in
  edit mode), which stands with the world, so they now run on it plus the time the freeze held it
  (`editor_freeze::hooks_clock`): a hook's time is still the seconds since the map began, frozen or not, and
  a map never frozen has the sim time itself.
  * **On the hooks' clock**: the test tools' script (play_testtools.rs `read_hooks` and `run_script`: every
    `BF_EDITOR_*` hook, `BF_TEST_NPC` and the other NPC hooks, `BF_TEST_KEYS`, `BF_TEST_PLAY`, `BF_TEST_EDIT`,
    `BF_TEST_POINTER`, `BF_TEST_PLACE`, `BF_TEST_SCENERY_PLACE`, the menus' hooks, `BF_TEST_LEVEL` and the rest
    of the test tools' table, [testtools/test-hooks.md](testtools/test-hooks.md)), `BF_TEST_FLY`'s flight
    (`fly`), the selection's wait for the things asked of the tools (`MAKE_WAIT`) and a map file's load (#188:
    `LOAD_WAIT` and the hooks it puts in the script, play_editor_maps.rs). A freeze neither cuts their waits
    short nor stalls them.
  * **On the sim time, so they wait out the freeze**: the hooks the game's own modules read, each due the
    time held later by the hooks' clock. Among them `read_input`'s and the autopilot's (`BF_TEST_GOTO`,
    `BF_TEST_GO_AT`, `BF_TEST_FIRE`, `BF_TEST_JUMP`, `BF_TEST_DODGE`, `BF_TEST_SPRINT`, `BF_TEST_CROUCH`,
    `BF_TEST_STOP_AT`, `BF_TEST_AIM_FOR`, `BF_TEST_USE`), `BF_TEST_THROW` (play_itembox.rs), `BF_TEST_DRIVE`
    (play_driving.rs), `BF_TEST_PILOT` (play_chopper.rs, #562), `BF_TEST_HORN`, `BF_TEST_VEHICLE_ENTER` and
    `BF_TEST_VEHICLE_LEAVE` (play_vehicles.rs) and `BF_TEST_FIRST_PERSON`. A recipe that mixes the two and freezes
    moves the second kind later by the time held: `BF_TEST_THROW=1.5,1.0` with a 2 s freeze at 1.8 lets G go at the
    hooks' 4.5, the sim's 2.5.
  * **The logs**: the world's own (`BF_COMBAT_LOG`, `BF_SOUND_LOG`, `BF_SCRIPT_LOG`, the tools' NPC lines)
    and `BF_TOOLS_LOG`'s own lines (the selection's, the placements', the ground tool's and the editor
    screen's: "selection: ...", "placement ...", "ground: ...", "editor screen: ...") print the sim time,
    which stands while frozen; the hook lines ("hook ...") and the freeze's own ("map editor: the world ...")
    print the hooks' clock. After a 3 s freeze the first are 3 s behind the second.
* **How long**: a map's. Every map starts unfrozen (`editor_freeze::start_map`, from play_editor.rs's
  `start_map`, a level switch's too), and the front end opening ends it (`end_session`, called from
  `leave_for_menu`: "map editor: the world runs again (the editor session ended)" in `BF_TOOLS_LOG`). The
  pause menu never opens in a test session, so the two never hold the voices together.
* **Its schedules**: `apply` in `FreezeStart` (after `First`), `hold_new`, `switch` and `badge` in
  `FreezeUpdate` (after `Update`, before `PostUpdate`), both its own (as `InvincibleUpdate` is), so no other schedule's
  order moves: `BF_SCHEDULE_DUMP=1` of this build against main's differs by the two new schedules alone.
* **Saving and loading** (#188, "Saving and loading a map", below): a map file keeps the map as made, each
  placed thing where it was put; not the world as the freeze holds it (where the characters stand, the shots
  and the effects in the air), and not the freeze. A save while frozen saves the same file as one while the
  world runs. A loaded map starts unfrozen, as every map does (its level is switched to: `start_map`), and F7
  holds it again; a freeze during a load holds the world while the load goes on making its things (its waits,
  `MAKE_WAIT` and `LOAD_WAIT`, are on the hooks' clock, below).
* **What doesn't resume exactly**: a moving effect's particles in the first frames after the freeze. An
  effect spreads a frame's new particles from where it was the frame before, which it reads a frame late
  (the transforms propagate after ale_fx.rs `emit`); the first frozen frame takes the last move with no new
  particles (dt 0), so the first frame after the freeze makes its particles at one point rather than along
  that move. A grenade's smoke trail differs by a few levels in a 20 x 30 px patch for 2 s; everything else
  (the characters, the shots and their hits, the random state, the deaths) goes on as if the world had
  never stood. In edit mode the effects' lights, which follow a frame late, catch up in the first frozen
  frame.
* **Hook**: `BF_EDITOR_FREEZE=<s>[,on|off][;...]` sets the switch at `s` on the hooks' clock, or flips it
  with no second word; `0,on` freezes from the start (a recipe's NPCs and things then stand until the
  switch). In play (`--test BF_EDITOR_FREEZE=0,on`) that holds the level's start fade too (play_mission.rs
  `LEVEL_FADE`, 1 s from black on the game's clock): the screen is black under the badge until the switch,
  then fades in. Edit mode has no start fade (`begin`), so `--edit` shows the map at once. The second word
  as `BF_EDITOR_INVINCIBLE`'s: `on`, `1`, `off`, `0` or `toggle` (any case; nothing flips it), an unknown one
  dropped with a line. It works in play too. `BF_TEST_KEYS=<s>,f7` presses the key and `BF_EDITOR_CLICK` the
  button.

## Thumbnails and the grid (#521)

Part 2 of the editor UX epic #519 (`src/bin/play_thumbs.rs`): a picture for every row of the
browser, so a piece is picked by sight. Demo tooling: the view, the sizes and the look are the
demo's.

* **What's drawn.** The rows with a model are rendered as their tool spawns them: every scenery
  piece (the 2,447, each from its own level's archive, or common's, as its level draws it:
  `level_scene::object_parts`), every object (the pickups, weapons, grenades and breakables, from
  the object tool's model, `testtools::object_model`; a weapon turned side on, as it isn't seen from
  its muzzle) and every character type of the NPC and squad tools (standing as a new NPC stands,
  `npc_ghost::standing`: the idle of its first gun's stance at its start, the gun in its hand, the
  face at rest; for a type of its own its MOTION table's idle of that stance since #888, which
  raised the cache's VERSION to 2: the Meancasts, mp_tex and the squad deathmatch Tex stand in
  their cannon carry, [play/weapons.md](play/weapons.md)). The rest have an icon the demo draws in the menu styles' blues (`Icon`): the ALE
  effects (a burst of stars), the effects put on a body (a figure in a ring), the skies (a sun over
  a cloud), the music banks and tracks (notes), the ambience tracks (waves), the levels (a folded map
  with a pin), the "none" and "off" rows (a slashed circle), the gallery's pages (a framed
  landscape), the predefined squads (four figures), and a model that couldn't be made (a cross).
* **The picture**: 128 px square (`THUMB_PX`), the model framed to fill it (its vertices seen along
  the view, the camera backed off until the farthest is inside the picture less an 8% margin), from a
  fixed three-quarter view (in front, 35 degrees round to the model's right and 25 above, through a
  30-degree lens), on a flat dark slate (sRGB 50 55 64), lit by a key light, a fill and an ambient of
  its own (the test floor's manner, turned to the camera) with the console's look (no tone mapping:
  `console_look`). Their colours are set in linear light (`KEY`, `FILL`, `AMBIENT`), where the test
  floor's are sRGB, so they're much brighter than the floor's: the key 1.4-1.6 times, the fill and
  the ambient 6.5-10 times, so a dark texture still reads on the slate and the side away from the key
  isn't black (checked by eye). A list row's picture is 18 px (`SMALL_PX`, the row's height less 2),
  rendered at that size by a camera of its own: the big one drawn that small aliased.
* **How.** Six render slots, each two cameras (128 and 18 px) on a render layer of its own (8 to 13)
  that only its model and the two lights are on: the world never sees them and they never see the
  world (the effects' and the sky's camera followers pass them over: `scene::OffscreenView`). A job's
  picture is taken once the render world has had no pipeline to compile for 3 frames, after at least
  3 (`warmup::Probe`; at most 90), and in a capture, whose pipelines compile as they're queued, after
  3. A model is built off the main thread (next), a level's scenery archive is read on a thread (one at
  a time, held while its pieces are wanted) and the icons are drawn on a thread, all of them the
  first time one is needed (about 33 ms). In a capture the archive, the icons and the models come
  at once, in the frame, instead (2 models a frame), so its frames repeat.
* **Off the main thread** (#522; `src/bin/play_thumbs_build.rs`). A model used to be built in the frame
  that asked for it, on the main thread (a character's pose, its textures decoded and made into
  images, a piece's meshes and materials), so a first browse had frames of 14-28 ms ("What it
  costs"). Now the main thread prepares a request and a worker builds it, handing back finished
  meshes, materials and textures with the camera's frame of the model:
  * *What a worker runs* is the app's own code, unchanged (`scene::static_meshes` for an object or a
    character, `level_scene::object_parts` for a piece), on stand-ins for the asset stores
    (`Assets<A>` can be made anywhere). What it makes is moved to the main thread as values and
    added to the app's stores there (`build::import`: the images and the meshes for the render world
    alone, so bevy doesn't clone them whole at extraction, a character's textures being 10 MB; each
    texture handle a material holds replaced by its counterpart, found by reflection). A level's
    pieces are built by the thread that read its archive, which holds the archive's game and the
    materials its pieces share (made once, shipped once); an object or a character by one of a pool
    of 1 to 3 threads (a quarter of the machine's), from a request that carries what it reads of
    the app's game (the geosets and the tables of the materials they wear: `Game::material_subset`).
    A material costs a worker about 1 ms (a 256 px texture decoded 0.25, made into an image 0.25,
    its roughness map 0.65), a character 3-8 of them, a big piece 9-12 ms.
  * *What stays on the main thread*: a character's pose (`npc_ghost::standing` reads the app's game:
    0.3-2.7 ms, 1.1 on average, nine tenths of it loading the model), the import and the spawn of a
    result (0.03 ms for a piece, up to 0.2 for the biggest) and each cache picture's two images.
  * *The budget*: the frame's thumbnail work on the main thread is held to 3 ms (`FRAME_BUDGET`,
    `Budget`): the results handled, the jobs started, the pictures kept and a dump's items looked at
    (`DUMP_SHARE`, a third of it: two file checks an item) one after another until it's spent, a
    result and a dump's item always, the rest in the next frame. A start waits when its job's
    preparation (`Thumbs::prep_estimate`: the longest of the last few, at most `START_CAP`, 2 ms)
    wouldn't fit what's left, so the heaviest character starts in a light frame.
  * *The disk cache* is read and decoded by the pool too (16 PNGs at a time, `LOADS_AT_ONCE`); in a
    capture 12 a frame on the main thread, as before.
  * *Changing the scenery archive* (`hold_arrived`): the archive read next takes the held one's place
    only once no piece of that is being built, as a piece's result names its archive by an id and one
    that came back after the archive was replaced was dropped, its picture asked for again and the
    archive read again (50-130 ms each time). With each piece's build slowed by 12 ms (a scratch
    build, not kept) the scenery dump read 66 archives and dropped 17 pieces that way; with the switch
    held back, 54 reads (main's 54) and none dropped. A read that failed changes nothing and is taken
    at once; while a finished read waits, no new piece of the held archive starts, so those in flight
    come in. A result that still finds its archive gone says so in the log and asks for the picture
    again.
  * *A thread that can't be started*: the archive's thread fails its read (its pieces get the mark,
    and a dump goes on); with no pool thread, a model's build is an error (the mark) and a cache
    picture's read is "absent" (it is rendered instead). Nothing waits for an answer that can't come.
  * *Shipping*: a piece's materials are marked shipped (so its archive's next pieces don't ship them
    again) only once the piece is built whole; a piece that fails part way marks none, and a part
    whose material did not come across is left out and counted in the log's "didn't come across".
  * *The pose's cost.* A female character's pose (the 90 and 94 bone skeletons) took 5-17 ms: not the
    pose but the model's loading, where `character::attach_rigid` (hair and gear attached to the bone
    that dominates the nearest skinned vertices) compared every rigid vertex with every skinned one.
    It finds the nearest through a grid now (`NearestGrid`: the same vertex, ties to the lowest
    index as the scan gave them): 0.15 ms on average over the NPC tool's character types, 0.4-0.6 ms
    on the 90 bone skeletons and 1.1-1.2 ms on the 94 bone ones. The grid's answer is the scan's: its
    stop test keeps a few ulps of the largest coordinate in play off the distance to the cells not yet
    looked at, so it stays exact far from the origin (the unit tests move the points from 4,096 to 10
    million away and put queries at the middles of a lattice's cells, where 2, 4 or 8 points tie), and
    over the data itself every rigid vertex of the 125 character types and the 17 characters, loaded
    as the test map loads them (the deathmatch classes are those types with a rule applied, so their
    models are the same), was compared with the scan's pick by an assertion in `attach_rigid` that a
    test build makes: 6,976 vertices, none different (`cargo test --lib -- --ignored every_character
    --nocapture`, which needs the game's data). The scan stays the rule: a point that isn't a number,
    or a box too wide to measure, is scanned.
* **Nothing to draw.** A job's big picture is read back from the GPU (3 frames after it's done, 4-5 in
  the frames after a map change) and looked at before it shows (`blank`): one with next to nothing
  on the slate, fewer than 1 texel in 100 (164 of the 16,384) off the slate's colour by more than 8
  levels in a channel, shows the missing mark (the cross) instead, as a model with no vertices does.
  Of the scenery's 2,412 rows, 35 came out so (8 pieces, all their meshes out of sight or a speck at
  that size: h_f73266de (9 rows), h_f29724a8, h_ff297df3 and h_fda9208e (4 each) bare; h_0834c24b,
  h_1e289c90, h_e1455889 (4 each) and h_0521cd2a (2) a speck of 12-106 texels); the thinnest real
  piece has 226 (m08_a's h_0c318d44, a railing), the next 240. Live, a picture shows once it's read
  back and looked at, so a blank one goes from the slate to the cross; in a capture a picture shows
  as its job ends, as before (the frame a readback comes in may vary), and a blank one turns to the
  cross 10 frames later (`DET_CHECK`: twice the slowest readback seen).
* **On demand.** The screen asks for the pictures of the rows it shows each frame, then for the rows
  just past the window (`Thumbs::prefetch`: a page of the list, four lines of the grid); nothing else
  is made. A picture still being made shows the slate. At most 600 are kept (about 64 KB each on the
  GPU), the least recently shown let go first, and of those shown in the same frame the first made
  (`evict`), so the same go in every run. Only edit mode starts new work (a model built, an archive
  read, a dump's next items): in play the jobs and readbacks under way finish, and the rest waits for
  edit mode. A piece of an archive that couldn't be read gets the mark (`BF_THUMB_FAIL` tries it).
* **The disk cache.** Each picture rendered is read back from the GPU and saved as a PNG on a thread,
  in `%LOCALAPPDATA%\BruteForceReloaded\thumbs\v1-<stamp>\` (`$XDG_CACHE_HOME` or `~/.cache`
  elsewhere), by the data's file and the piece: `scenery/<archive>/<archetype>.png`,
  `objects/<group>/<key>.png`, `characters/<archive>/<type>.png`, each key in 8 hex digits
  (`scenery/sdm_e40/0513f18c.png`). The folder's name changes with the data files (the stamp: an
  FNV-1a hash of the data folder's archives' names, sizes and times) and with the look (`VERSION`,
  1). A piece with nothing to draw is an empty `<key>.none` there instead (`none_mark`), so the next
  start shows its mark without rendering it. The next start loads them instead of rendering (read and
  decoded by the worker threads, 16 at a time; in a capture, 12 a frame in the frame). **A change to
  how the pictures look needs `VERSION` raised** (the materials, the textures, the pose, the lights,
  the view, the blank check): the stamp follows the data files, not the code, so without it the old
  pictures stay (until the stamp covers the code too). A dump looks for a picture among the files
  already sent to the writer thread as well as on the disk (`in_cache`): the thread may not have got
  to one rendered a moment ago, and a repeating run's dump with a cache (`BF_THUMB_DIR`) found it
  missing, rendered it again in another slot, and its pictures shifted. With the writer slowed by 40
  ms a file (a scratch build) the NPCs' repeating dump rendered 130 pictures instead of 104 and 130 of
  its 140 files differed from the unslowed run's; with the sent files counted, 104 and none differ.
  **A test run uses none** (the settings file's test markers: `BF_CAPTURE`, `BF_BACKGROUND`, a
  `BF_TEST_*` hook ...; `BF_SETTINGS` set, as an agent's sound or input check sets it to `none`; or
  any `BF_EDITOR_*` hook: play_settings.rs `private_run`, which the maps folder shares since #188's
  review; it was play_thumbs.rs's `own_markers`), so captures repeat and the player's cache is
  left alone: `BF_THUMB_DIR=<folder>` gives one a cache there, and `BF_THUMB_DIR=none` turns it off
  in any run.
* **The grid.** The count line's List and Grid (at its right) show the open tool's rows as the list
  or as a grid of the big pictures, three to a line, each with its name under it (cut to fit), under
  the same headings (a click folds them); a click that changes the view plays the change sound. Each
  tool keeps its own choice, from map to map too. The wheel scrolls the grid a line a notch, and the
  scroll bar by its lines; a picture is hovered and picked as a row is (the faint band, the pick's
  band), and Up / Down and Page Up / Down move the pick in the same order, the grid scrolling to keep it
  in view. Only whole lines show: the room under the last is left empty. A tile's name is cut to fit
  and many cut names look alike (the effects', the levels'), so while the pointer is on a tile the
  status bar's left gives its whole name, its category and its detail (`bio_bullet_shrap (ALE effects
  (unused in the game))`), in the normal blue and with the pointer's ground's room too.
* **What it costs** (measured on this machine, an RTX 3080, at 1280 x 720, `BF_THUMB_LOG=1`): with an
  empty cache, the scenery's 2,412 rows take 12-14 s from when its list is in, if every one is asked
  for (the `BF_EDITOR_THUMBS` dump: 2,354 pictures rendered, 38 with nothing to draw (35 blank, 3
  with no vertices), 20 rows showing the same piece as another, 54 archives read), and the cache then
  holds 2,354 pictures, 27.3 MB, and 38 marks. The objects' 223 rows take 0.5-0.6 s (82 rendered, 141
  icons), the NPCs' 140 and the squad's 149 0.6-1 s (104 and 112 rendered, the others rows of a type
  already drawn, and 9 icons). Browsing renders only what's shown: a page of the list in a few
  frames. From the cache, the scenery grid's first page: 21 pictures loaded, none rendered, no
  archive read.
  **What the main thread spends on them in a frame** (`Cost`: the whole of the thumbnails' system
  each frame, builds, loads and all; live runs on sdm_e40, empty cache, the machine quiet, two runs of
  each; "before" is main's build, 1b715ba, with only the counting added):

  | run | before #522: worst frame; frames over 4 ms; over 8 | after |
  |---|---|---|
  | the scenery grid, its first page and 9 scrolls (32 s) | 9.0-9.2 ms; 1; 1 | no frame over 4 ms |
  | the scenery dump (2,412 rows) | 16.8-17.0 ms; 112-125; 21-22 (12.1-13.0 s) | 2.2-3.5 ms; 0; 0 (12.5-13.8 s; 16-20 s in three runs with the machine busy) in seven runs of nine; the other two below |
  | the NPCs' grid, 7 scrolls (25 s) | 23.2-24.0 ms; 36-38; 8-9 | no frame over 4 ms |
  | the NPCs' dump (140 rows) | 24.7-25.4 ms; 103-112; 14-15 (0.9-1.0 s) | 3.5 ms; 0; 0 (0.6 s) |
  | the squad's dump (149 rows) | 23.7-24.0 ms; 92-94; 16-21 (0.9 s) | 3.3-3.6 ms; 0; 0 (0.6-0.7 s) |
  | the objects' dump (223 rows) | 5.3-5.6 ms; 1-2; 0 (0.6 s) | 1.1-1.3 ms; 0; 0 (0.5-0.6 s) |

  The scenery's worst piece, sdm_e40's h_0513f18c (67 meshes, 15,359 points, its archive's first
  piece), took one frame 9.1 ms to build; the main thread now spends 0.1-0.2 ms on it (the import
  and the spawn) and a worker 9-12 ms. A character took 5-24 ms of a frame (1.5-6 of it the pose,
  the rest its textures; the first from an archive up to 27.6); the pose now takes 0.3-2.7 ms of the
  main thread's (1.1 on average) and the build 3-10 ms of a worker's. A model is spawned 6-8 ms
  after it was asked for on average (at most 28), a frame or two later than it was. The dumps take
  about as long, the scenery's 0 to 0.9 s more (12.2-12.5 s against main's 11.4-12.3 s in three
  interleaved pairs of runs; 13.4-13.5 against 12.5-12.6 in two more): a model comes back from its
  worker a frame after it was asked for, so a slot's job holds its slot a frame longer. Counting that frame
  as one of the job's rendered ones (an experiment with a scratch build, not the pictures' rule: they
  need those frames after the model is spawned) the dump took 10.9-11.7 s, main's range. Building a
  slot's next model while its last job renders would give the frame back (not done). The race in the
  archive switch (above) isn't the cause: it didn't show in the runs without the slowed builds.
  Of the scenery dump's nine runs on this build, two had frames over 4 ms: the first run after the
  build, with the machine busy (4 frames over 4 ms, the worst 11.6 ms; the build before, run just
  after it, had 12.9 ms), and one frame of 359 ms in another, at the start of the archive read of
  mp8 (the main thread's part of a read, `scenery_base` and the thread's start, took 0.3 ms and 0.5
  on average, 0.7 and 0.9 at most over 54 reads in two probed runs, main's build making the same two
  calls), not seen again in the six runs after it; stalls from outside the demo, a guess.

## The NPC's see-through copy (#521)

The product owner's widening of #521 (`src/bin/play_npc_ghost.rs`). With the NPC tool open in edit
mode, the type picked stands under the pointer as a see-through copy in the object and scenery copies'
look (alpha 0.6, a faint blue glow, no shadow: `testtools::ghost_material`), in its idle pose with its
first gun in hand (`standing`, which the type's thumbnail shares; the gun the tool's "Gun" button has
chosen for the next NPCs, #629, takes the first slot, in its class's stance, and the copy is made again
when the choice changes), facing the way a click will spawn it:

* **Where**: the ground point under the pointer (`ground_point` of its ray, the spot the click
  spawns at), its model raised as a new character's is (its root `GROUND` above the ground, the soles
  lifted onto it: `sole_lift`).
* **Facing**: toward the controlled character (the stand-in at the edit camera), as the NPC tool has
  always spawned one, turned by the wheel over the world or the tool's Turn -15 / Turn +15 buttons,
  15 degrees a notch (`Tools::npc_turn`, `testtools::npc_facing`: the spawn and the copy both use it).
  The turn is edit mode's: in play the NPC menu's wheel picks as before and its NPCs face the
  controlled character.
* **A squad's copies**: with one of the NPC tool's predefined squads picked (the NPC menu's list
  has them first, in play under "[predefined squads]" and in the map editor under "squads"), the
  four members stand as four see-through copies in their places
  in the squad's formation round the pointer: the member in Tex's place (`testsquad::LEADER_PLACE`,
  3) where a single NPC's copy stands, the other three at `formation_place`'s spots behind it (the
  places a click spawns them at, `Preset::members`, `place_in_formation`), each in its own type's
  standing pose and holding its first gun: a predefined squad's member the guns its squad lists
  (`Preset::guns_in`, in place of its type's own), then the gun the tool's "Gun" button has chosen
  in slot 0 over them (#629).
* **When**: it hides while the pointer is over a panel of the screen (where a click is the screen's),
  is made again when another type or squad is picked, and goes when the tool closes or play starts.
* `BF_TOOLS_LOG=1` prints the copy's place as it moves ("t 1.40: NPC copy h_ff66c6c2 at [2.15, -1.05,
  0.73] facing -165 deg") and the spawn's ("t 2.00: NPC 1: enemy Confed Marine (dummy) at [2.15,
  -1.05, 0.73] facing -165 deg, type h_ff66c6c2"), so the two can be compared. A squad's copies log a
  line each, their place the ground point their feet stand at, as the spawn's lines have it;
  spawning a squad adds one line for the squad ("t 2.00: Spawned V-Squad (4 NPCs)").

## The modes (`EditorMode`)

A Bevy state, `Play` (the default, and the main game's) or `Edit`, switched by F5 or the hooks:
the key asks for the switch (`edit_input`) and the state's change makes it (`to_edit`,
`to_play`, in `OnEnter`), so `in_state(EditorMode::Edit)` holds exactly while the squad is out.

* **Edit**: no character is in the world. The squad leaves it (`bench`): the controlled
  character's body and the squad's go, the squad's members leave `Squad` (its NPCs stay, in their
  order, and so do the level characters that joined the squad, #265: the tutorial's marines, one the
  player controls let go first, `leave_world`; the stand-in is of the slot of a member of the squad's own,
  never a marine's, `leader_slot`) and the AI's hits on their way are dropped (counted by place in the squad). Every system
  takes `Player` as the one in control, so a stand-in without a body takes its place
  (`Player::stand_in`): it's never given a body (`spawn_player`), and it counts as dead, so
  everything that acts on characters passes it over (sight and the AI's targets, shots, blasts,
  gas, Energy bolts, Sentries, pickups, doors, the death camera's hand-over), with a death's marks
  counted as made (no blood, pool or memory chip). It stands at the edit camera: the NPCs' sounds
  are heard from there (`play_sounds`), and the NPC menu puts its NPCs facing it. It carries on
  the controlled character's clock, which the test hooks run on (the editor counts it on). The
  HUD (`HudRoot`) and the controls panel are hidden; `read_input`, the follow camera and the
  camera shake don't run; `capture`, the map's pickups and the tools' map audit don't wait for a
  body. **An overlay made outside `HudRoot` isn't hidden with it**: it shows in edit mode unless
  its own logic hides it (Flint's marker window, play_targeting.rs, does: #191's review). A new HUD
  overlay goes under `HudRoot`.
* **The world goes on** in edit mode: NPCs set to fight fight each other (a dummy is nobody's
  target), loose things fall, effects play, a medkit put in the air drops. F7 freezes it (#192, "The freeze", above).
  A level's triggers don't (#230): they're held while edit mode is up. Their timers keep where
  they were, no detector, spawn-trigger or damage plate acts, no script or cutscene they started
  goes on, and the world's events for them (a death, a pickup) wait; back in play they go on
  from there ([triggers.md](triggers.md), "Edit mode"). A cutscene under way doesn't take the
  edit view: no letterbox, no cutscene camera, the HUD left hidden ([cutscenes.md](cutscenes.md));
  one still under way when play comes back has the view again. Checked with `BF_MAP=tutorial
  --test BF_TEST_GOTO=46,-20,46,-20 BF_TEST_EDIT=4 BF_TEST_PLAY=9 BF_TRIGGER_LOG=1`: no trigger
  line from 4.07 s (edit) to 9.07 s (play); the lava yard's timer383 pulsed at 4.00 s and next at
  13.07 s (its 4 s plus the 5 s held), timer384, due at 6.00 s, at 11.00 s.
* **Play**: the test map as it always was.
* **The squad's death never ends the level in the editor** (#615; the demo's own rule, not the
  game's: there the squad-dead countdown, FUN_00089d30, ends the mission with SQUAD KILLED). On a
  campaign map (`BF_MAP=e05`, the editor opened with `--edit`, `--test` or from the front end:
  anything with a `TestMap`), play_mission.rs `frame` doesn't run the countdown:
  * **Edit mode**: the stand-in counts as dead and the squad's members have left `Squad`, so the
    squad record had no one alive and, once any death had been counted (`Cash::lost`), the 3 s
    countdown ran and ended the level. It doesn't run now: edit mode stays up as long as you like,
    with the squad mates dead or not.
  * **Play mode**: with the whole squad dead (the controlled character dead, no living member in
    the world, no hand-over under way) the squad respawns instead (play_testsquad.rs `respawn`, with
    the test map's lone death's wait, #302): RESPAWN_TIME (4 s, the death camera's time) later a fresh
    squad is made the way F5 makes one (`play_editor.rs fresh_squad`, which `to_play` calls too: the
    level's squad spawns, each member dressed with its spawn's loadout and `<ai>`, the roster's
    slots, at the level's start, its leader the character who led), not where each died (a squad
    that died in lava or after a fall would respawn into it again). The dead bodies go, the
    reserve is stocked and the death camera starts anew, as at F5; the squad's carried items reset
    with it (medkits and items picked up are restocked from the level's start, as at F5, not kept
    as the test map's respawn keeps them). The placements (scenery,
    objects, turrets, NPCs) aren't touched and F5 still reaches edit mode. "Respawned" shows. A
    campaign level only (`Campaign::in_mission`); a deathmatch level a test session loads keeps its
    own rules, and the flat test map's lone death is as before (the player alone, where it stood).
  * **A level's exit or zone end never leaves the editor's map** (#616; the demo's own rule too: in the
    game the level-over ends the mission, 0x89d20 and FUN_000e0410, and a zone's end loads the next
    zone, 0x207f70, both through `AppState::Menu`, which would end an EDITOR session
    (`leave_for_menu`) and make the next zone a plain mission). In a test session (a `TestMap`)
    play_mission.rs `frame` doesn't run the mission flow at all; `editor_flow` takes what the level-over
    and zone triggers asked (the same `Triggers::take_flow`) and shows it on the status line (the
    blue line at the bottom of the picture, 3 s, `EDITOR_BANNER`; since #740 1 s when another line
    waits behind it, the status line's cut: [mission.md](mission.md) "The status line", so a level-over
    and a zone end in one frame show 1 s and then 3 s), nothing else changing: no fade to
    black, no "Saving Campaign...", no end screen, no zone loaded, `MissionMode::over`, `ended` and
    `zone_end` never set, so no menu is closed and no end-of-level cutscene bit is set.
    * **Play mode**: a level-over (the mission's end) shows the end screen's title it would open with
      ("MISSION SUCCESSFUL" when every enabled primary objective is complete, else "MISSION FAILED":
      `endmenu::level_over_title`, FUN_00107e50's selector 0 / 1) and "- the editor stays on this map"; a
      zone's end shows "Zone end (next: m01_b) - the editor stays on this map" (the zone the zone-trigger
      names, 0x207de0; "no zone named" with none). The level goes on, the squad and the placements
      as they were, F5 still reaches edit mode. Identical banners don't stack (`Console::say_once`:
      skipped while the same text is shown or waiting: a zone end with no use limit, fed by a detector,
      asks again and again); the status line is emptied when a map of the session begins (the level
      tool's next one) and when the front end comes back, so a banner never shows over either.
    * **The exit scripts end too** (`Cutscenes::end_all`, play_script.rs): the level's exit script
      holds and warps the squad and brings the letterbox in for an end that never comes here
      (e05_farcast_out's trigger_letterbox250 is never stopped, its trigger_level_over251 fires at 8.68 s;
      m01_b_farcast_out is the same), so a level-over or zone end also stops every script (as its own
      stop does: the squad let go), takes the letterbox out at once, the view back to the game's
      camera and the cutscene bit off, and a script's fade to a colour that is under way or done is taken
      off (`fade.on = false`: m14_d_kill_HL sends its level-over and then fades to white, m05_c_ship_destruction
      fades to white 0.23 s before its level-over, the main flow's end step replaces them with its fade to black,
      which a test session never starts; it also covers a script cut between its fade out and fade back,
      m14_c_shield_away, M09_B_Whiteout, m09_b_startup's red, m03_kingman_intro). This only happens while a
      cutscene is up (`Cutscenes::is_up`: the cutscene bit, the letterbox in or going in, or a script
      camera shown): a zone end fed by a detector with no use limit (m04_a, m07_a, m02_a, m14_a) asks on
      every entry, so a request with no cutscene up stops nothing (the looping scripts go on); one while
      a cutscene is up ends it, whichever it is. Without
      the stop each return to play showed full bars and a HUD at alpha 0.
    * **Edit mode**: the flow doesn't run and nothing is taken. The held (#230) triggers make no
      request while editing; one made in the frame F5 to edit was pressed in is taken at once, in
      that frame's play, and the events that come due while editing are delivered, and their
      requests taken, once play resumes. A banner already queued still shows its 3 s. A zone end's
      fade can't be under way at F5 now: none starts.
    * The squad-dead countdown's own gate (#615) is the same early return, so the line there is gone.
  * **Outside a test session** a mission is unchanged: the countdown, SQUAD KILLED and the end
    screen (see "Verified": the same run on main's build).

## Play from here, and back

* **F5 in edit mode**: a fresh squad (`to_play`). Its leader is the character who last led (Tex
  at first, `BF_CHARACTER`), standing where the pointer's ray meets the ground (`ground_point`:
  the floor under what it meets first, a roof or a ledge if that's it; with nothing within 300 m,
  the ground under the camera), facing the camera's way, pushed out of any wall there
  (`player_at`); the others in formation round them, on the floor and out of the walls, as at a
  map's start (`squad_around`, which `squad_at_start` now calls). Shift+F5 (`BF_TEST_PLAY=..,start`)
  puts them at the map's start instead (`player_at_start`, `squad_at_start`). On a level whose
  triggers spawn or place the squad (the tutorial, e40, m09_a) only the members it has come, the
  map's start being each one's spawn ([triggers.md](triggers.md), #220), in the world at once
  once the level's start has run: they don't wait for a spawn-trigger that may have fired while
  editing (#222, [cutscenes.md](cutscenes.md)). Its slots are the map's roster's (#302,
  `testsquad::Roster`, [testtools.md](testtools.md) "The squad": the map's start squad, the test
  map's the player's character alone, as the squad menu has changed it since (a slot at a time, or
  all four from a predefined squad, #339), in either mode):
  `testsquad::apply` empties the slots it leaves empty and gives each its type, the leader's
  too, a member it adds at its formation place round the leader. The NPCs and the joined marines
  stay after them in `Squad` (`keep_after`: a marine whose slot the roster gives a type of its own
  is replaced by it; `apply` leaves a marine's slot alone). The squad is fresh each time: full health and stamina, a full clip, the start's
  grenades (play_grenade.rs `stock_inventory`) and the reserve stocked again (play_ammo.rs
  `stock`); a weapon taken from the rack stays in its slot (it's the session's data). The mouse is
  captured, the menus close.
* **The transition**: the camera flies from the edit camera to the follow camera behind the
  leader in FLIGHT_TIME (0.75 s, eased in and out; the demo's choice), following it as it moves;
  the HUD shows once it's there.
* **F5 in play**: the squad leaves again (`to_edit`), the mouse is freed, the menus close, and
  the camera flies back to the edit camera where it was when play began (or the pose a hook asks
  for; the first time in a session started in play, from where the camera is).
* **A map's start in edit mode** (`--edit`, or a level switch while editing): the squad leaves at
  once and the edit camera is behind and above the map's start, looking at it: the first of 9 m
  back and 5 m up, 6 / 9, 3 / 13, 1 / 18 with nothing of the map between it and the start's
  eyes (sdm_e34's start is in a canyon with a rock behind it: 6 / 9 there), else the one with
  the most room, pulled in 0.3 m short of what's in the way.
* A level switch (L) keeps the mode; the new map starts with nothing placed (the help says so on
  L's line).

## What carries over

**The map as it is, both ways.** Nothing placed is lost in either direction: the switch doesn't
touch the map. What was broken, taken or killed in play stays so: a broken barrel is gone, an NPC
killed lies where it fell. A taken pickup stays gone, as on a level (#18: nothing puts one back;
a spawn-trigger's copy comes again by its trigger's timer, pickups.md); Home puts back the test
map's grid and the object tool's pickups where they were, in either mode
([testtools.md](testtools.md)). The squad isn't the map's: it leaves with its
bodies (the guns they dropped, their blood and their memory chips stay) and comes back fresh. To
start again from the edited state, save the map before playing and load it after (#188, "Saving and
loading a map", below: the file holds the map as made, each thing where it was put); else what play
changed stays.

## The tool registry and the placed things

* **`TOOLS`**: each editing tool's key, its menu (`testtools::Panel`), its name and what it's for.
  `open_tools` opens and closes the menus from it, in both modes (the tools no longer read their
  own keys), and the edit mode's help lists it. A new tool adds an entry and a `Panel`: #187's
  selection did (V, `Panel::Select`; edit mode's only), and #194's ground (B, `Panel::Ground`, the last entry;
  edit mode's and the flat test map's only: one entry for the ground's sculpting, #195's painting (its rows) and
  #186's pools), and #189's lights (I, `Panel::Lights`, the last entry; edit mode's only: "Lights", below).
* **`Placements`**: the one list that owns what the tools have put on the map. Each entry: its
  number (1, 2, ... in the order placed), what it is (`Thing`: an object menu entry by its label and
  kind, a turret's also its team (#538); a level's scenery by its level, type and archetype; an NPC by its number, type, team,
  behaviour, whether it follows the controlled character (#364) and the level placement it came
  from), where it was put (an object's lowest point, a
  piece's origin, an NPC's feet) and its turn, whether it was put in the air, and its root in the
  world (an object's or a piece's, marked `PlacedId`; an NPC is `Squad`'s, by its number). The
  object, scenery and NPC tools add to it; J / ; / ' and their hooks keep an NPC's team, behaviour
  and follow there (`Placements::set_npc`; `BF_TOOLS_LOG`'s "placement 1 NPC 1 (type h_1639d89c,
  team 0, dummy, follow) ..."); Delete strikes an NPC off (taken off the map, not lost). `track` follows what play does:
  `Here`, `Dead` (an NPC's body) or `Gone` (its root is no more: broken, a pickup, weapon or
  grenade taken; an NPC no longer in `Squad`). A pickup Home puts back keeps its number and is
  `Here` again (`Placements::remake`: the new root, marked `PlacedId` with it). A thing that drops
  comes to rest elsewhere: its root has where it is now. The list is a map's: a level switch
  starts the next one empty.
* **`Tools`** (play_testtools.rs) now carries the edit mode (`edit`), the pointer (`pointer`,
  `aspect`), the frame's click in the world (`click`, made once in `before_input`) and the camera's
  speed; `crosshair()` is the ray every tool acts along (the pointer's in edit mode).

What the later tickets plug into: #187 selects with `crosshair()` and `Tools::click`, moves and
deletes through `Placements` (by `PlacedId`; `Placements::moved`, the tools' remakes for its undo)
and the level's own objects through #553's moves, its tool in `TOOLS` ("The selection", below);
#192's freeze holds the game's clock in both modes (play.rs `PAUSE_EDITOR`, with the editor on its own clock,
`editor_dt`: "The freeze", above); #188 saves `Placements` with the world menus' sky and music, and its load makes them
again through the tools' remakes ("Saving and loading a map", below). #193 enters the
editor from the front end by setting `EditorMode::Edit` with `AppState::Playing`
(`open_from_menu`; `start_map` benches the squad then), leaves it as Backspace does, and resets
`EditorMode` to Play whenever the front end opens ("From the front end", above). The editor's own
menu (Create / Load / Import / Test Level) is the next ticket's: it would take EDITOR's place
in `start_editor` (play_menu.rs).

## Turrets (#538)

The object tool's group "turrets" (after the breakable scenery, before the effect types;
`src/bin/play_testtools.rs`, `src/bin/play_placed_turrets.rs`, closing the turrets epic #233): the four turret
types the levels define, each with the model's thumbnail in the list and the grid ("4 of 227 rows match" for
`turret`; the list had 223 rows before). The game's full side of it is
[play/turrets.md](play/turrets.md), "Turrets 10"; here is what the editor does.

* **The rows**: "Human turret (e05)" (h_13e090b2), "Human turret (m03_b - 9999 hp)" (h_fb6e2a46),
  "Shrike turret (m09)" (h_e2bbcbc5) and "Shrike turret (m14)" (h_f35e1e0e), the demo's labels (the types'
  own names aren't recovered; a label can't hold a `,` or `;`, the hooks split on them). Their types are
  loaded from the levels' archives with the test map's character types, on the flat floor and on any level.
* **Placing one**: the click (or Enter, `BF_TEST_PLACE`) puts the model down turned as the wheel or the Turn
  buttons have set it (+z at yaw 0, the way its barrels point at rest): on the ground the pointer's ray meets
  or, in the free camera, in the air `air` m along the ray (short of what it meets first; Shift + wheel) unless
  that is on the ground. A turret hangs where it is put, as breakable scenery does, since a level's turret is
  fixed where it was placed (m14_a's hangs from a doorway's head). In that same frame
  (the first turret on the flat floor a frame later, once the empty list of usables is made),
  `play_placed_turrets.rs` makes it a turret: the components, the hit points and debris, the
  collision and the wreck's, and its own usable for taking it over. Nothing about it is special to a placed
  one, so everything that reads a level's turrets sees it: the squad's AI (#540), the turret's own (#480),
  the crosshair's lock, the take-over, the HUD (#478), Y (#479), the kill reward (`pay_rewards`, paid in a
  campaign mission only).
* **Its team** (#538's choice (c)): the tool's next-turret team, hostile (`ENEMY_TEAM` 1, as the level's 49) at
  first, or the squad's own side (0). J while a turret row is picked switches it (J is then the turret's: the
  NPC tool's J, the team of the NPC under the crosshair, isn't read), the panel's fifth
  button "Team: enemy (J)" does the same (`BF_EDITOR_OPTION=<s>,4`), and its note says what it means:
  "team: enemy (hostile to the squad: it fires at it)" or "team: friend (the squad's side: it fires at its
  enemies)". `BF_TEST_PLACE`'s seventh value (`friend`, `enemy`, `neutral` or 0-9) sets it for the turrets put
  down from then on. A hostile turret fires at the squad in play and the squad fires at it; a friendly one at
  the squad's enemies. **The NPCs the NPC tool places answer it too** (#619): one set to fight, a friend or an enemy, takes a
  turret hostile to its team within 50 m, its ray clear, as its contact and fires at it (EVT_TURRET's GOAL_ATTACK_GUARD, over
  its attack goal; [play/turrets.md](play/turrets.md), "Turrets 8", "The test map's NPCs"), a friend a hostile turret, an
  enemy a friendly one; a dummy never fires at one, as at anyone (the semicolon on the NPC under the pointer switches fight and dummy).
* **In play and back**: F5 plays with the turret in the world (the squad can take it over by holding X within
  2.5 m, looking at it: "Hold [X] to activate Turret."; A leaves, Y reprograms or self-destructs); what play
  does to it stays, F5 back to edit mode with the squad out of the world leaves it standing or, once
  broken, its wreck.
* **`Placements`** has it as `Thing::Object { label, kind: Turret(type), team }` at where it was put, its
  root marked `PlacedId`; `track` marks it `Dead`/`Gone` when it breaks ("placement 1 object Human turret
  (e05) (Turret(333484210), team 1) at [0.00, -1.05, -9.00] turned 180 deg: Gone"). `BF_TOOLS_LOG` (or
  `BF_TURRET_LOG`) prints each one made: "placed turret h_06aaf5b1 (placed:0): type h_13e090b2, model
  h_ee8ee849, at [0.00, -1.05, -6.00], team 0, 50 hp, object 0, breakable 0, collision 188 triangles,
  wreck 72 in 1 bodies".
* **The stand** (#614): the levels stand each human turret on a static base, a `game-object` of type h_1b0b40ec (3.8 m,
  object-type 2, 40 hit points, EXPLOSION x10, no debris) placed at **the turret's own transform**: e05's is the
  game-object h_06bc85b3 beside the turret-object h_e6c32f56 at (42.20804, 50.76033, -58.8993), e16's, m03_b's two and
  m08_b's four the same (eight pairs in the four levels, no offset between the two: the model hangs below its origin, so
  the turret sits on top of a tower whose foot is 3.0 m under that point). The Shrike turrets have none. The base was
  already in the Scenery tool (P) as static scenery, listed in those four levels ("h_1b0b40ec 3.8 m"), which puts down
  its collision and none of its hit points. The Objects tool has two entries more (6 of 229 rows match "turret",
  227 before):
  * **"Turret stand (the levels' base)"**, in the "scenery" group: the base alone, with its hit points and collision. It
    is a breakable object of the scenery's list (`Scenery::add_turret` takes any `Game::shootable` type): shots and
    blasts hurt it (BALLISTIC x1 on the 8 to 10 rolls: Tex's rifle killed it in 4.2 s) and at 0 it dies and stays (no
    debris list), as the level's does; its collision is the arena's, under its own object number. Its lowest point goes on
    the ground where it is put, as the other scenery's does.
  * **"Human turret on its stand"**, in the "turrets" group, after the four: **the demo's own convenience** (the levels
    place the two as separate objects, and the panel's first line says so: "turned 0 deg - the demo's own pairing").
    One click puts e05's turret (h_13e090b2) and a stand at the one transform, the stand's foot on the ground and the
    turret 3 m above it, a turret as any other (team J and the fifth button, the usable, the AI, the take-over, Y,
    the kill reward). One placement in `Placements` ("object Human turret on its stand (OnStand(333484210), team 1) at
    [0.00, -1.05, 6.00]"), its root the turret's (`PlacedId`); the stand is a root of its own with `StandUnder` naming it,
    for the selection to take along (#187 picks the turret through it; #623 moves, turns and deletes the two as one). It reads `Gone` when the turret breaks although the stand stays, as the level's
    base does. A turret taken from the ground needs a use point a character can reach (the pivot is 4 m up, the reach
    1.7 m), so the pair's usable sits at the stand's foot (1 m over it: "Hold [X] to activate Turret." from beside the
    tower) and its line passes the stand's collision as well as the turret's own.
* **The selection** (#623) moves, turns, copies and deletes a placed turret with its stand, and its placing is
  one of its undo steps ([The selection](#the-selection-187), "Turrets"). A map file saves and loads it (#188): its
  type, team, place and turn from the `Placements` entry (the pair as one, `turret_on_stand`). It goes with the map
  (a level switch starts the next map without it; its number, `placed:<n>`, starts again at 0 with each play of a
  map).

## Vehicles (#662)

The object tool's group "vehicles", the list's last (after the ALE effects, so every entry before it keeps its place;
`src/bin/play_testtools.rs` `VEHICLES`, `src/bin/play_placed_vehicles.rs`): three rows beside the two ships after them ("Ships", below), each with the model's thumbnail in
the list and the grid: "Hummer" (`fv_hummer`, h_f624d98a; "4 of 273 rows match" `hummer`: the three `exp-hummer-*` ALE effects and
this one), "Attack chopper" (`fv_chopper`, h_f96a4b05, 400 hp; #824) and "Transport chopper" (the original `xv_transport`,
h_f8f66fa8, 40 hp; #824). One hummer put down is the drivable hummer a level places; one chopper put down is flown as a level's
chopper is. The game's side of the hummer is [play/vehicles.md](play/vehicles.md) ("A hummer the map editor puts down" has the
rest) and of the choppers that page's "Choppers the map editor puts down"; here is what the editor does. Demo tooling: the
game's vehicles are all a level's placements, and the game has no editor.

* **Placing one**: the click (Enter, `BF_TEST_PLACE=<s>,hummer,<x>,<z>[,<yaw>[,<height>]]`) puts it down turned as the
  wheel or the Turn buttons have set it, its tyres (its lowest vertex) on the ground the pointer's ray meets. In the
  free camera it goes `air` m along the ray, in the air, and **falls** (the product owner's choice, 2026-12-10): its
  car is made at once (play_driving.rs `Driving::drop_in`) and the drive's physics takes it down and lets it come to
  rest (put 5 m up on the flat floor: down in 0.7 s, one bounce, at rest 2 s after it was put). In the frame it's put down,
  `play_placed_vehicles.rs` makes it what a level's hummer is at the map's load: its `Vehicle` record (measured as a
  level's), its type's 100 hit points and damage factors, its collision (476 triangles) and **its blocker** (the
  archetype's h_01fcdabb surface, 112 triangles, which FUN_0023f960 reads into the archetype's +0x28; every level puts
  one at each hummer's transform) in the arena under one object number past the level's (`Arena::place_vehicle`), and
  its usable with the prompt "Hold [X] to drive the hummer.".
* **Drawn as a level draws its hummer, lit by the level** (the product owner's choice): its geosets are level
  materials with the light usage LU_GEOSET, what 21 of the levels' 25 hummer placements have. On the flat floor and
  a created map, which have no level lights, it's lit by none, as the scenery tool's pieces are there (dark).
* **The choppers (#824)**: "Attack chopper" (`fv_chopper`, h_f96a4b05, 400 hp; the Confed chopper a level places, #562) and
  "Transport chopper" (the original `xv_transport`, h_f8f66fa8, 40 hp: m01_a's animated transport, used as a makeshift transport
  chopper until #973 gives it its own flight, seats and doors). One put down is made as a level's chopper is: its `Vehicle` record
  (measured as a level's; the flight reads its hardpoints from its own model), its hit points and debris in the scenery's list
  (`Scenery::add_turret`), its collision in the arena (`Arena::place_vehicle`), its usable with the prompt "Hold [X] to fly the
  chopper.", and the flight of play_chopper.rs flies it as it flies a level's, the ceiling's tops measured once for the map. Each
  chopper's collision is its own model's (`Arena::place_vehicle`); the transport's leaves out the collision shells of its two
  sliding doors, which lay across the open doorways (the doors drawn are the hull's own triangles, cut out and slid, and the cabin is
  walkable inside). It flies as the chopper does (the same speeds and controls), and its type has no debris:
  shot down, it dies where it is. Its name is `vehicle:<n>` as a placed hummer's (`BF_TEST_VEHICLE_ENTER=<s>,vehicle:<n>`). Put in the
  air, it hangs where it is put (a hummer falls there); in play it is got into within reach (as hanging clear of the ground, it
  has no spot to come out on until it lands) and flown from there.
* **Its name** is `vehicle:<n>` (from 0, in the order made on the map, again from 0 on each map), what the hooks and
  the logs call it, as a level's are `fv_hummer_<n>`: `BF_TEST_VEHICLE_ENTER=<s>,vehicle:0`,
  `BF_TEST_VEHICLE_DAMAGE=<s>,<amount>,<type>,vehicle:0`, `BF_TEST_VEHICLE_ROLL`. A paste, a duplicate and an undone
  deletion are new vehicles, with the next n; a placed chopper takes a number in the same count.
* **In play** it is a level's hummer in everything, as nothing reads it as a placed one: the prompt, the ride and the
  exits, the HUD's bar, the ride's camera, the engine and door sounds and the horn (on a map whose level has no
  hummer the first one put down borrows the sounds from the levels that have them: on sdm_e34 the engine from e34's
  libraries and the fire loop from e01's, read on a thread, at once in a run made to repeat), the damage stages
  (smoke, sparks, fire), the death and its blast, the wreck swapped in, the run-over, the AI's look at the driver,
  the mates boarding (#561) and those out of reach running to it (#678), the righting and the overturn's throw
  (#635, #668). Its blocker holds a character off its side as a level hummer's does. On a map made with CREATE
  LEVEL it can be driven off the edge, and its riders go down with it ("The edge of a created map", below).
* **The selection** moves, turns, copies, pastes, duplicates and deletes it, its placing one of the undo steps
  ("The selection", "Hummers"); a level's hummer copied pastes as this entry, and a level's chopper as the chopper entry of its
  type (#824).
* **Saving and loading**: `"object": "vehicle"`, its type (`h_f624d98a` hummer, `h_f96a4b05` attack chopper, `h_f8f66fa8`
  transport chopper), and its place and turn as it was put: a vehicle driven or flown off is saved where it was put, as play moves
  no placement ("The file", below). Loaded, it's made again, drivable or flyable.
* `BF_TOOLS_LOG` (or `BF_VEHICLE_LOG`) prints each one made: "placed hummer h_0a7fafcc (vehicle:0): type h_f624d98a,
  model h_f624d98a, at [0.00, -1.05, -8.00], 100 hp, object 0, breakable 0, collision 476 triangles, blocker 112
  triangles; drawn by light-usage 3 with 22 parts" (with "in the air (it falls)" after the place for one put there).
* **Kept**: the scenery tool's static hummer pieces (its levels' `fv_hummer` scenery) stay as they were, pieces that
  can't be driven (the product owner's choice).
* **Not done**: the other vehicle types (set pieces, or static and in the scenery tool already), the transport's own flight,
  seats and doors (#973), bots driving a hummer (#558) or flying a chopper, the mounted gun (#560), doors that open for it (#634),
  the light of a moved or driven hummer (#633), the editor's things in its bed as cargo, what play did to it saved with the map,
  blockers for the object tool's other placed objects.

## Shrike aircraft (#974)

The Vehicles group includes **Shrike Dropship** (h_efed0932, 600 hp) and **Shrike Ship-X** (h_e5684b16, 200 hp).
The editor loads their types and models from m14_b and m14_c, the levels listed in scenery_groups.tsv. Each placement
uses the ship's own collision, hit points and debris. In the free camera both hang where placed. A saved map keeps
each as a vehicle object with its own type and air flag. A teal pad takes the pilot to the bridge. See [large aircraft](play/vehicles.md#large-aircraft).
The optional `ship_pads` array records the vehicle placement `id` and ground position `at` for each boarding pad.
The editor preserves it on save. A ship without a guide uses ground below the placement. The campaign's
scripted ships are unchanged.

The catalogue test checks the labels, type keys and suspension in the air. The vehicle map test writes both aircraft
in the air, reads them back and compares the saved map text.

For a conquest layout, run `python tools/map_shrike_ships.py MAP.json GUIDE.json OUTPUT.json` with the map's
`vehicles.json` or `points.json` as the guide. The output must be a new file. The tool adds only the two Shrike
types marked for hovering, at the recorded heights and headings, skipping existing copies at those coordinates.
It reproduced the five updated maps byte for byte. A second pass added nothing, and six other layouts stayed unchanged.

## Ships (#1016)

After the Shrike aircraft, the group "vehicles" has two ships with rooms: "Atlas troop ship", 54 m long, and "Phoenix", 35 m, each with its picture in the
list and the grid. They are ships with rooms that people walk through, parked with their legs and their ramp down.
[maps/troop-ship.md](maps/troop-ship.md) and [maps/phoenix.md](maps/phoenix.md) have what they are: how they are built from the
player's own files, lit, and met by people, shots and cameras. Here is what the editor does with one (`src/bin/play_placed_ships.rs`;
`play_ship_kit.rs` makes a kind ready, `play_ships.rs` stands each on the map). The game has nothing like it, so all of this is
Reloaded's own. The game's own parked troop ship and the wreck that the Phoenix is made from stay in the scenery list (P), h_1e50b5e0
under sdm_e10 and e10 and h_09515506 under e40 and e06.

* **Placing one**: the click (Enter, `BF_TEST_PLACE=<s>,phoenix,<x>,<z>[,<yaw>[,<height>]]`, or `atlas`) stands it with its middle on the
  ground the pointer is at, turned as the wheel or the Turn buttons have set it (at 0 its nose points to -z). So it is in the free camera
  too, where other things go a few metres along the ray: a ship never hangs in the air, and it's seen whole from farther off. It leans with
  the ground under its legs, and its ramp is let down to the ground. There can be several on a map, of both kinds.
* **The first of a kind on a map is built** once the tool's pick is on it, or it's asked for: read from other levels' archives and put
  together on a thread of its own, a fifth of a second to a second, while the editor goes on; up to 2.3 s where both kinds are asked for at
  once and the PC hasn't read their archives since it was started. The panel and the status bar say so ("The
  Phoenix is being made ready"), and one clicked meanwhile stands there as soon as it is. All others of its kind on the map have the same
  meshes and pictures and stand in the click's frame. Where an archive of the player's is missing, a prop goes without what only that one
  has, as the log says, and a ship whose hull it had isn't placed: "it can't be made: can't read sdm_e10.tgz" on the panel, "Can't place the
  Atlas: ..." on the status bar. A map file keeps it all the same. A run that has to repeat itself, a capture, waits for the thread.
* **The see-through copy** is the ship from outside as it would stand there, leaning with the ground, its ramp down.
* **Ground that doesn't suit it** is said in words: before the click on the panel's last line, after it on the status bar for 6 s
  (`FAULT_TIME`), and in the selection's notes for as long as it's selected. What there is to say (`Body::stand`): "too steep: it leans 21
  degrees, 6 at most"; "there is no ground under one of its legs"; "one of its legs hangs 0.8 m over the ground" or "is 0.8 m in the ground",
  from half a metre on; "the ground at its ramp is too high to get up it"; "there is no ground at its ramp's foot"; "its ramp ends 1.6 m
  over the ground", from 0.3 m on. It's put there all the same. Its rooms are checked for a lean of up to 6 degrees and no more. Only where
  none of its legs has ground under it a click puts none there ("Can't place the Phoenix there: no ground under it").
* **What it stands on** is what it was put on: the terrain, whatever else lies there, so that a crate under the ship doesn't lift it; or a
  landing pad, a roof or a deck where the pointer met that, and past its edge the terrain again. Water and lava count for nothing: over a
  pool it stands on the ground beneath, and nothing says so.
* **The selection** moves, turns, copies, pastes, duplicates and deletes it, its placing one of the undo steps ("The selection", "Ships").
* **When the ground under it changes** (the ground tool's brushes, an undo of theirs, a made map's own ground that comes in after it), it
  stands anew on it, by itself, once that has been still for 20 frames; what lies in it isn't moved along.
* **Its light** goes by the map lighting page's: the outside by the map's, the rooms by their own lamps whatever the page says. A change made
  while it stands there is taken up in the same frame. The people in it are lit by its lamps too, on the flat floor and a made map as on a
  level, and so is what the editor puts into its rooms, for as long as it is in there ("In a ship's room" in "Indoor light and the shade", below).
  Nothing else on the map is: they are none of the level's lamps, so no light of theirs is left on anything when the ship is moved or deleted,
  and the light tool copies none of them.
* **Saving and loading**: an entry of `placed` with `"kind": "model"`, its source and its name in words ("The file", below), where it was
  put and how it's turned. A version before this one passes the entry over, saying so, and keeps it in the file. As a map is loaded, the
  people and the things that were saved within a ship's length of one wait until it stands (`Dock`): each is put on the floor under its place as it's made,
  and before the ship is there that is the ground under it. A ship that stood on a piece of scenery waits for that first.
* **In play** it's what its page says of a parked ship. Nothing of it moves with it: it doesn't fly yet, its ramp and its doors don't
  move, and the AI knows no way through it.
* **A Phoenix's guns, rocket pods and engines** (#982) are on each one that is placed. The guns and the pods don't fire yet, and of its engines
  nothing is seen while it's parked. What the hooks show of them goes by each ship: its flames, its light and its glow go where it is
  put and go with it, and the dust that it had raised doesn't stay behind. The Atlas has no jets yet. `BF_TEST_SHIP_STATE`,
  `BF_TEST_SHIP_TURRET` and `BF_TEST_SHIP_WRECK=<s>,<n>`, which brings down the `n`th that came and no other: [maps/phoenix.md](maps/phoenix.md),
  "Test hooks".
* **On a map without one** nothing of this runs but a look, each frame of an edit or test session, whether one was asked for, and no file
  is read for it.
* `BF_TOOLS_LOG` prints each one made ("t 0.50: placed Phoenix as 1 at [0.00, -1.05, -30.00] turned 0 deg"), and each time one is stood
  the log has "Phoenix: parked at [0.00, 5.54, -30.00], turned 0 deg, leaning 0.0 deg; its feet -0.04 to 0.05 m over the ground, its ramp
  down 26.9 deg; the arena's 13240 triangles".

## The selection (#187)

V in edit mode (`src/bin/play_editor_select.rs`, part 3 of the editor UX epic #519, after #520's screen):
select what's on the map with the mouse, move it on the ground or in the air, turn it, copy it, delete it,
and undo and redo up to 100 steps, on the flat floor and on any level. Demo tooling: the game has no
editor, so the keys, the look and the steps are the demo's.

* **Selecting**: with the selection open (V, the toolbar's last entry "Select", `BF_EDITOR_TOOL=<s>,select`)
  or no tool open, what's under the pointer is outlined in white (`HOVER_LINE`) and a click selects it: its
  outline turns the yellow of the tools' marks (`PICKED_LINE`), with a ring on the ground under it and a
  line down to the ring if it hangs in the air. With no tool open the click opens the selection. A click on
  nothing lets it go, and so does closing the tool (Esc, V, its entry, another tool). The pick is the drawn
  faces the pointer's ray meets first (Reloaded's own ray at the meshes since #839, "The ray" below; not the
  collision), short of the terrain. What can be picked:
  * what the tools placed (`Placements`): objects (pickups, guns, grenades, breakable scenery), the scenery
    tool's pieces, NPCs (by their bodies), the turrets of #538 (a click on a #614 stand picks its turret), the
    lights of #189 and the effects that stay of #691 (by their markers);
  * the level's own objects, by the `LevelObject(index)` each root now carries (`level_scene.rs`: its place in
    `Level::objects`, the number the arena gives its collision): breakables, pickups, guns, turrets (a click
    on the stand a level puts under a turret picks the turret, `Things::pair`, #623), liquids and the rest. A spawn template (hidden) and an object that broke (its root gone or hidden) can't be.

  Without a pointer (the cursor off the window, `BF_BACKGROUND`) nothing is outlined: the hooks select by
  name, number, row or `BF_TEST_POINTER` instead.
* **The ray** (#839, `src/bin/play_editor_ray.rs`, `MeshRays`): what the pointer's ray meets of what's drawn
  is Reloaded's own test, in place of bevy_picking's `MeshRayCast`. That one's triangle test is a copy of
  Scratchapixel's GPL-3.0 `raytri.cpp` (#817's sweep, [release.md](release.md)), and the selection was the only
  thing that put it in the exe; with it gone, the release exe has no code of bevy_picking's mesh ray cast
  (#839's symbol check, release.md), and viewer/Cargo.toml leaves its feature out
  (`bevy_mesh_picking_backend`), so it isn't built at all and a use of `MeshRayCast` doesn't compile. The new
  test keeps `MeshRayCast`'s rules as the selection called it (`RayCastVisibility::Visible`, the selection's
  filter, the first hit), and in #839's comparison it picked what that picked ("Verified"); where it departs
  from it is listed after the rules:
  * what it meets: the drawn meshes (`Mesh3d`) with a box (`Aabb`: ale_fx's particles' quads, which have
    `NoFrustumCulling`, have none) that are shown in the hierarchy (`InheritedVisibility`), their triangles
    as their meshes have them (U16 or U32 indices, or none). A character's skinned meshes have
    `NoFrustumCulling` too (scene.rs), so neither this test nor `MeshRayCast` meets them: an NPC is picked by
    its body (`ray_body`);
  * how: each mesh by its box first, then by its triangles with Möller's and Trumbore's test, written from
    their paper ("Fast, Minimum Storage Ray/Triangle Intersection", journal of graphics tools, 1997; its
    culling branch), from the front only: a face seen from behind or edge on is passed through, as
    `MeshRayCast` culled the back faces of a 3D mesh. The front is the face bevy draws, its corners
    counter-clockwise as the ray sees them;
  * which: the nearest hit short of the terrain, of the meshes whose owner the selection can pick (`owner`).
    The meshes are taken nearest box first, and one whose box begins past the nearest hit so far isn't looked
    at, so a big level costs its boxes and the triangles of the few meshes the ray crosses before its hit
    (5 to 15 µs a pick more than bevy's, whose box test runs on several threads: #839's timing, "Verified").

  Where it departs from `MeshRayCast` (#839's review; bevy's triangle test wasn't read for this one):
  * a mesh whose place mirrors: it meets the side bevy draws (below), and none does;
  * a face seen nearly edge on: the floor under which it's passed through is the paper's (1e-6 of the
    determinant), so a face `MeshRayCast` met nearly edge on can be passed through;
  * a hit has to be ahead of the ray's start (t > 0), where `MeshRayCast` took one at it (t ≥ 0);
  * an index list whose length isn't a multiple of 3: its whole triangles are tested, the one or two indices
    left over passed over;
  * a ray through a triangle's very edge: the rounding there may differ (the test compares before it
    divides).

  The ray is taken into each mesh's frame (the inverse of its place) rather than each vertex into the world,
  which gives the same distances. A frame that mirrors has its triangles taken the other way round, so that
  the front stays the side bevy draws; but none does: the game's mirrored meshes have it in their vertices
  (level_scene.rs `mesh_of` winds their triangles along their normals), and of the selectable meshes on the
  53 levels (92 on mp2 to 3,078 on e06) and of the flat floor's placed things (60), none mirrors and one is
  scaled at all (on m03_b, its determinant 1.0013; #839's count, "Verified").
* **The panel** (#520's browser): what's on the map that can be selected, one row each: "placed" (the
  tools' things, numbered as in `Placements`: "1: NPC 1 (Hawk)", "2: Supply crate"), then the level's by
  kind ("level: breakables", "level: pickups", "level: weapons", "level: turrets", "level: liquids", "level:
  scenery and objects", each row a level object's type in words, its number on the right); a click on a row
  (`BF_EDITOR_ROW`) selects it, the search finds a row by its name, hash or level (sdm_e34: 226 rows, e34:
  514, m01_a: 507, sdm_e10: 611). A row's picture is its object tool entry's, its piece's or its NPC type's,
  where it has one. Three lines of notes, each cut to its line: what it is (a placed object's label, "NPC 1
  (Hawk)", a level object's type, number and name, "h_09a6856d (level object 261, h_e45338bd)"); where it is,
  turned how and how high ("9.00, -1.05, 20.00  0 deg  on the ground", "1.50 m up"; a level object's height
  is its foot's over the floor under it); and the snap and the undo's depth ("grid 0.5 m  angle 15 deg   undo
  63 / redo 0"), or why it can't move; an NPC's first line also names the gun in its hand ("NPC 1 (Shrike
  Soldier), MK-ASLT", #629). Seventeen buttons: Undo, Redo, Copy, Paste, Duplicate, Delete, Turn -15
  and +15 (the angle snap's step when it's on), To the ground, Look at it, Grid and Angle, each in turn
  through `GRIDS` (off, 0.25, 0.5, 1, 2, 4 m) and `ANGLES` (off, 5, 15, 45, 90 degrees), "Give a
  weapon..." (below; always there, so the list under the buttons keeps one size, and it says so when what's
  selected is no NPC), `Light (M)` (#705, "Its light" below: `Light: indoor (M)`, lit, while what's
  selected is switched; the name line adds ", indoor light"), `Door (C)` (#1001, #725, "Doors that work" below:
  `Door: shut (C)`, or `Door: auto (C)`, lit, while what's selected is a placed door or its switch; the name line
  adds ", automatic"), `Leaf (Shift+C)` (#725: `Leaf: both (Shift+C)`, or `Leaf: left (Shift+C)`, lit, for a
  door that has halves) and `Once open (Alt+C)` (#725: `Shuts again (Alt+C)`, or `Stays open (Alt+C)`, lit, for a
  door that opens in play; the name line adds ", stays open"). The screen keeps a
  row's click and a button's press for the selection until it takes them, after `Update`
  (`ToolLists::drop_untaken`, `panel_ops`): it drops every other tool's untaken requests at the end of its
  frame, and the first round's last build dropped the selection's too, so its buttons and rows did nothing
  (the tester's find).
* **Moving**: a drag (the left button held on it, past 4 px) moves it with the pointer across the level
  plane through where it was grabbed, or up and down with Shift held as it starts. The arrows move it a step
  across (left, right, away and back, along the world axis nearest the view's), Page Up / Page Down a step up
  and down, End onto the floor under it; a step is the grid's size, or 0.1 m (Shift: 1 m). With the grid on a
  move puts its origin on the grid. A thing on the ground keeps its height over the ground as it moves, the
  ground being the highest floor under it at most a step (0.5 m, play.rs `STEP_UP`) over its lowest point
  (`ground_of`; a character's floor for an NPC), or the terrain where there's none so near (a move onto a
  hill): a drag looks from where the thing was the frame before, so it follows a slope or a ramp up and goes
  down off a ledge or a platform, as a character walks. A door's or gate's lowest point is its lift under its
  origin ("How a door opens" below). A level object's lowest point is its drawn box's
  foot (`Things::foot`), and its own faces are never its ground (`Arena::floor_below_except`, #187: looked for
  from a step over its foot, a thin object's own top would hold it up), so End stands a crate on the floor of
  the building it's in, not on the terrain under the floor, and Ctrl+D seats a level object's copy on the floor
  beside it as a thing of the copy's kind (a placed breakable, a pickup). One in the air keeps its height. A
  loose pickup, gun or grenade lies down where it's let go on the ground and falls from where it's let go in
  the air, as the object tool puts one (play_pickups.rs `PutDown`; `Held` keeps its body still while it's
  dragged).
* **Under the ground** (#769, the product owner's: a rock half buried, a crate set into the floor): a move down
  stops where the thing's lowest point meets the ground (its origin's lift over it, `Things::rest`). Holding
  Alt with it takes a placed piece of scenery or object (a breakable, a turret, a stand, an effect that stays:
  what hangs or is solid but a hummer, `Things::sinks`) on down past that, by the same steps and grid: Page Down,
  Shift + the wheel (both read Alt as the key comes), and a Shift-drag (Alt read each frame of it: let go of
  Alt and the drag is back at the stop). Its lowest point goes under the floor it stood on, which stays its
  ground however deep: the listing keeps how far under it is (`Placement::sunk`, the move's `Lie`), and its
  ground is looked for from where it would stand on it (`Things::base`: `at` that much up), so the floor
  under that, or the terrain, isn't taken for it. Then:
  * its line says how far under the ground it is, "0.00, -1.45, -6.00  0 deg  -0.40 m up", and a move's
    message ends ", 0.40 m under the ground";
  * Page Down without Alt takes it no further down and doesn't pop it up onto the ground ("is there
    already"); Page Up brings it up by the step, out of the ground and into the air as any thing goes;
  * moved across (arrows, a drag, `moveto`), it keeps its depth under the ground where it goes, which it rides
    up a step as a thing on the ground does;
  * End stands it on the floor it's set into; a turn keeps it as it is;
  * undo and redo put it back as deep as it was (the history's step keeps the depth either side); a copy
    (Ctrl+D beside it, Ctrl+V where the pointer meets the ground) is set as deep where it's put, and an undone
    deletion is made again as deep (its tool makes it at its listing's place, which is under the ground
    already, and `Placements::sink_next` tells the listing how deep);
  * the map file saves the depth (`sunk`, "The file" below), a load and play show it where it was, and the
    ground sculpted under it takes it up or down by as much, still as deep ("What stands on it" below).

  An NPC, a loose pickup, gun or grenade, a light and a hummer keep to the ground with Alt as without (each
  "is there already" at the stop; a hummer because its drive casts its wheels' rays and finds its contacts
  from its body down, which would start inside the floor), and a level's own object has no stop either way.
  Alt lifts the stop only going down: Alt + Page Up (or a Shift-drag up) under a low walkway stops on it as
  without, rather than leaving the thing inside it. Alt isn't any other key of the
  editor's. The parts under the ground keep their collision, a hole in the terrain isn't cut, and during a
  drag the line's place follows it but its last words are the listing's until it's let go ("on the ground"
  while it goes under, as while a drag takes a thing up into the air). Alt+Shift may
  switch the keyboard's language where Windows has two layouts and that shortcut set (not tried here), and
  AltGr is Ctrl+Alt to Windows, so with it the selection takes no key (Ctrl held). `BF_EDITOR_EDIT`'s
  `nudge,down,alt` and `moveto,<x>,<z>,<under 0>`, `BF_EDITOR_DRAG`'s `alt`, `BF_TEST_KEYS`' `alt` and
  `BF_EDITOR_WHEEL` drive it ("Test hooks" below).
* **Turning**: R a step to the left (counter-clockwise from above), Shift+R to the right, the wheel over the
  world a step a notch (Shift + the wheel: a step up or down); a step is the angle snap's, else 15 degrees,
  about the vertical through its origin, and with the angle snap on it ends a whole number of steps round.
* **Copy, paste, duplicate, delete**: Ctrl+C copies it (what it is, its turn, its height if it hangs);
  Ctrl+V puts a copy where the pointer meets the ground, Ctrl+D one 1 m to the right of it; the copy is made
  by the tool of its kind as its click makes one, and selected once it's there. A level's pickup, gun or
  breakable is copied as the object tool's entry of its type (sdm_e34's crate h_09a6856d pastes as "Supply
  crate"); a level's static scenery (#622) as the scenery tool's piece of its level and type, which that tool
  makes from its level's archive (sdm_e34's Kingman silo h_ebace085, level object 268, pastes as "scenery
  sdm_e34 h_ebace085"): turned as the level turns it about the vertical (a tilt isn't kept), its origin on the
  ground as the tool puts a piece (a door's its lift over it, #1001), so a copy of something the level sinks stands higher than it (the silo's origin
  is at 28.17 in levels-sdm_e34.xml, where the terrain is at 29.29: its copy pasted where it stood is at 29.29,
  1.12 m higher), at the tool's size. Which level objects are static scenery is the tool's own list once it's in, and before
  that bf/pieces.rs's rule on the loaded types (`testscenery::is_piece`: a `<game-object>` of type
  OT_STATIC_GEOMETRY with a model that doesn't break; a level's own door isn't one: the list has its type
  (#1001), but a door the level works isn't copied). A turret (#623) is copied as the object tool's entry of its type, with its team, on its stand if it's on one: a
  placed one as it was put, a level's as its type's entry (e05's, e16's and m08_b's as "Human turret on its stand",
  m09_b's as "Shrike turret (m09)"), but not m03_b's two, whose type has no "on its stand" entry ("no tool makes a
  h_fb6e2a46 on its stand"). What no tool makes can't be copied ("no tool makes a ..."). An edit
  after a paste or a duplicate waits for the copy and is the copy's (`select_made`, before the next edit: the
  tester's paste, paste, delete took the original barrel out when the copy was selected after the edits).
  Delete takes it off the map: a placed object's root goes (a pickup off Home's shelf, a breakable off the
  breakables, a piece's collision out of the arena, a turret's with its stand's, below), an NPC through the NPC tool's remove; a level object is put 1000 m under where it is with its
  collision, and hidden (nothing takes a level's object out of the arena), so its undo puts it back as it
  was (a turret with its stand, and out of the fight while it's away, below). What the level keeps for it
  elsewhere goes down with it and comes back with the undo (#624, below: a door's plates and sounds, a
  console's use point, the lamps and effects hung on it). A shot's holes in a non-breakable one stay
  floating where it was (they stay where they were when one is moved too: a follow-up); a breakable's holes go
  with it (play_fx.rs `OnObject`), but a deleted one's don't come back with the undo.
* **Giving an NPC a weapon** (#629, `src/bin/play_gun_choice.rs`; demo tooling, the game has no editor):
  with an NPC selected, "Give a weapon..." (the panel's last button, `BF_EDITOR_OPTION=<s>,12`; the hook
  `BF_EDITOR_EDIT=<s>,weapons`) swaps the panel's list for the **gun list**: "The type's own", then the
  guns the object tool's "weapons" group offers (`testmap::hand_weapons`: 27, one a model) under their
  class (pistols, rifles, cannons: the weapon types 0, 1 and 2), each with its picture, its clip ("30 rds")
  and its hash and class to search by (`BF_EDITOR_SEARCH=<s>,minigun`); the pick opens on the gun it has
  now. A click on a row (`BF_EDITOR_ROW`) or Enter on the pick (Up and Down move it; the grid view works,
  `BF_EDITOR_GRID`) gives the NPC that gun and goes back to the things, "Back" goes back with no change
  (Esc closes the tool, the list with it), and the note says whose gun it is and what it holds. The gun
  **replaces the one in the NPC's hand** (a character with none gets its first slot), its clip full, and is
  in its hand at once: the gun is built as a pickup's grab builds one (`put_gun`: FUN_0014ce00 makes the gun
  in the slot, FUN_0014d020 puts it in the hand; FUN_0022daf0 loads a grabbed gun's clip from the reserve
  and clears its burst counter, which the demo does too, but it makes the clip full with nothing taken from
  the reserve: the ticket's "ammo full", the demo's choice; the recharge, accuracy and fire cooldown start
  afresh as a new weapon object's do, FUN_0014ce00 / `FireState::new_gun`; its muzzle flash, hold and stow
  places and stance by the type's pickup mode), so what follows is that gun's data: its shots,
  sound, muzzle effect, casings, rate and bursts, its reach and spread for the AI's aim and its clip for
  the reload (an NPC reloads from an endless reserve as it always has). "The type's own" gives back the
  gun its placement or its type gave it. A dead NPC isn't given one, and a thing that is no NPC says so
  ("Supply crate is no NPC: select one to give it a weapon").
  * **A give that can't go in leaves nothing behind**: the status bar says why and there is no history step
    and no listing change (`can_give`, asked before either is written: a dead NPC; a gun the data lacks, with
    no clip (a grenade, a natural weapon, a prop: the lists don't offer them, and `BF_EDITOR_EDIT=<s>,weapon,Frag`
    says "Frag isn't a hand gun") or whose model doesn't load; a "type's own" the NPC has no gun of in its
    slot). An NPC in the middle of a weapon switch or a weapon pickup's clip (`Player::switching`,
    `Player::gun_use`) is given the gun when that's done, a frame at a time (`give_guns`): the switch's
    grab would otherwise put the other slot's gun in its hand over the new one, and the switch clips are
    read per gun held.
  * The NPC's listing keeps it (`Thing::Npc::weapon`; the placements' log says "gun h_0629d0df"), so a
    copy, a paste, a duplicate and an undone deletion hold it. It's a history step (`Step::Weapon`: a
    Ctrl+Z puts the old gun back, a Ctrl+Y the new one) and a hook: `BF_EDITOR_EDIT=<s>,weapon,<weapon>`
    (a label in any case or a hash with `h_` or `H_` first, as `BF_TEST_WEAPON` names one; `own` is the
    type's own again).
  * **The NPC tool** has the choice too, its sixth button "Gun: its own" (`BF_EDITOR_OPTION=<s>,5`): a
    row of the same list chooses the gun the next NPCs it spawns hold (`enemy::State::gun`, which
    `spawn_unit` puts in the first slot of the inventory its placement or its type gave them:
    `inventory_of`); `BF_TEST_NPC`'s ninth value does it for a hook.
  * **A squad mate** isn't in the world in edit mode (the squad is benched: [the modes](#the-modes-editormode)),
    so the selection can't pick one; **the Squad tool** has the choice, its last button "Gun: its own" (for
    the slot picked): the member of that slot is given the gun in play (in place, as an NPC is) and the
    **fresh squad F5 makes holds it** in the first slot of its inventory, the next F5s too, as does a campaign
    map's respawn and a new member the squad menu puts in the slot in play (`Guns::squad`, the map's, as the
    roster is). Its ammo is the squad's reserve of that ammo type (play_ammo.rs `Reserve`): a full stack of
    every type on the flat floor and on maps with no squad placement, only what the squad carries on a
    campaign map (a type it carries none of can't be reloaded: the dry click, as a pickup's).
  * **Reloaded's own nine squads' loadouts** (2026-12-18 and 2026-12-19, [testtools/the-squad.md](testtools/the-squad.md))
    are the guns each member carries in place of its type's own (`Guns::squad_guns`, a slot's list, the
    map's as `Guns::squad` is): a squad chosen in the Squad tool's list or the NPC tool's one
    (`testsquad::OWN_SQUADS`) gives its four members their guns, and F5's fresh squad holds them. The
    Squad tool's "Gun" button shows the slot's given gun, else its loadout's first gun
    (    `Guns::slot_gun`); a gun the gun list gives the slot replaces slot 0 over the loadout, "The type's
    own" there takes the loadout away too (`Guns::choose`), and a single type put or a slot emptied
    clears the loadout. The NPC tool's copies hold the member's loadout
    (`play_npc_ghost.rs`), and a click spawns its members with it (`Spawn::loadout`). A map file keeps
    the loadouts as the `squad`'s `weapons` (below); on load each slot's is asked of its hook
    (`Hook::SquadGuns`, after the slots' types).
  * **Guesses**: the hold pose. A gun goes in the hand the way the character's type holds a gun of its
    class (`stance_for`), as a pickup's does, so a type the game never armed with that class (a monster with
    a cannon) holds it as the demo's pickups do: a Filthy Mutant's arm hangs by its side with the gun in
    its hand, where a Feral Outcast with the Minigun holds it up; a gun on a model with no hand mount is
    hidden (`weapon_fx`) and fired unseen. No take shows either. The NPC tool's see-through copy holds the
    gun the tool has chosen (`play_npc_ghost.rs`: it's made again when the choice changes), in that gun's
    class's stance.
* **Its light** (#705, `src/bin/play_editor_indoor.rs`; "Indoor light and the shade" below): M, the
  `Light (M)` button or `BF_EDITOR_EDIT=<s>,light[,<level|indoor|outdoor>]` switches the selected piece of
  scenery or object through as its level, indoor and outdoor, or to the one named ("Supply crate now lit
  indoor (undo 3 / redo 0)"; "... is lit indoor already"). A step of the history, undone and redone as a gun
  given is. A level's own object isn't switched ("it's lit as its level lights it (a copy of it can be
  switched)"), nor an NPC, a light or an effect ("has no light of its own to switch"). The light goes with
  the thing: a copy, a paste and an undone deletion keep it, and the map file saves it.
* **How a door opens** (#1001, #725; which pieces are doors, and their open pose: [testtools/scenery.md](testtools/scenery.md)):
  C, the `Door (C)` button or `BF_EDITOR_EDIT=<s>,door[,<shut|open|auto|green|red>]` takes the selected placed door
  or gate to the next of its five settings, or the one named ("e16 h_0792d16a stays open (undo 1 / redo 0)"; "...
  stays open already"): what each does in play, its switches, its halves and staying open once it has opened are
  "Doors that work" below. Set to `open`, its leaves move to the end of the clip that opens them, its collision with
  them, under an arena number of its own again (the old one is taken out). A step of the history, kept in its listing:
  a copy, a paste and an undone deletion hold it, and the map file saves it (`pose`, `opens`, `stays_open`). A level's
  own door isn't set ("... is the level's own: place a door from the scenery list to set how it opens"): the level's
  triggers work it. Anything else can't open ("... can't open").
  A placed door or gate (`Piece::is_door`) stands its **lift** over the floor it's put on, as it does over its
  level's ([testtools/scenery.md](testtools/scenery.md), "Its height"): its origin that far up (under the
  floor for a gate its level sinks), the see-through copy showing it there. Its lowest point, where its ground
  is looked for, is that much under its origin (`listed_base`, `listed_rest`), so a move keeps it on the
  ground, up a slope as down, how far it's raised or sunk is counted from there, Alt takes it on under,
  End stands it as it was put, the ground sculpted under it takes it along, and a copy, a paste, a
  duplicate, undo, redo and the open/shut toggle keep it. The map file has it (`lift`, below). A door
  from a map saved before this one had it (0.2.1's, or an earlier build's) has none and stays where it was,
  its lowest point its origin as before; delete it and place it again to stand it as in its level.
* **Undo and redo** (Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z, the panel's buttons): the last 100 steps (`History`).
  A step is a move or a turn, a deletion, a placing (a tool's click, a paste, a duplicate), a gun given to an
  NPC (#629), a piece's light switched (#705), how a door opens (#1001, #725), a door's switch moved or
  deleted (#725) and an NPC taken
  off by the NPC tool's Delete or `BF_TEST_NPC_REMOVE`. A placed thing deleted is made again by its tool from
  its listing under the number it had, so the steps before and after still find it. It's made anew, as its
  tool's click makes one: an NPC deleted dead comes back alive, a breakable deleted damaged comes back whole
  at its full hit points. The edits wait in turn
  while a thing asked of a tool is being made (the tools take the selection's asks in the next frame's
  `Update`; 30 s at most), so an undo of many steps runs through them all. The history is the map's (a level
  switch starts it empty; the snap stays) and edit mode's: what play does (a pickup taken, a crate broken)
  isn't a step, and a step whose thing play took away is passed over, saying so.
* **The level's own objects** move with their collision, their blocker and the faces shots meet, through
  #553's API behind one function (`Things::move_level`: `Arena::movable` at the object's placement in the
  level, then `Arena::move_object`; one with no collision has its model moved alone), a breakable's scenery
  record with them (`Scenery::moved`; its decals follow its model), as
  [maps/moving-objects.md](maps/moving-objects.md) describes. The change is the map's (`LevelEdits`: each object
  moved or deleted), and a map file saves it and makes it again as it loads (#188, `load_edits`: "Saving and
  loading a map", below).
* **A liquid pool** (#625), a level's (not the ground tool's pools, #186: the selection can't pick those yet, #641), moves, turns and deletes
  with its volume as the other level objects do: the liquid queries read a moved pool's copy where it is now
  (`Arena::liquid_tris`, behind `liquid_at`, `liquid_inside`, `liquid_below` and `liquid_crossing`), so a
  character wades, sinks, is burnt and splashes there, a shot, a grenade or a missile splashes there, the AI's
  and the followers' liquid guards and a hummer's exit spots meet it there, and none of it happens at its old
  place. Deleted, it's 1000 m under with the rest; the undo brings it back. Its surface is drawn under its
  root, so it goes along. It keeps its height over the ground as anything moved does (#187's rule: the floor
  under its drawn box's foot, its own faces left out): `moveto,-40,-80` puts the tutorial's east lava pit at
  11.15 (the level's 8.93), its surface at 16.62 (the level's 14.40), a flat sheet over the valley's grass cut
  by its slopes; the pit's bed is the level's and stays, empty. The AI's routes keep out of lava by the level's
  graph ([nav/lava.md](nav/lava.md)), which doesn't move: they may lead into a moved pool, where the liquid
  guard (play_liquids.rs `burning_ahead`, which reads the queries above) holds a member at its edge (from the
  code; not tried).
* **What goes with a level object** (#624, `src/bin/play_editor_follow.rs`, `Follow`): what the level keeps for
  it away from its model and collision is put where the move takes it, from where the level puts it (the move
  `by` is the object's placement now times the inverse of its placement in the level, its scale left out: a
  turn swings it round the object's origin, and many moves add up to no drift). A deletion takes it all 1000 m
  under with the object, out of every reach, and the undo brings it back: it's parked there, not taken out (a
  sconce's lamp and flame burn on 1000 m under, and `BF_LINK_AT`, which counts the lights near a place across
  the ground alone, still counts its flame's light there). BF_TOOLS_LOG says what went with
  each move ("selection: with level object 60 (h_196659f4): its triggers h_11f5c617 h_f4fa5e07 h_15c7ee32").
  * **A door** (an object an `anim-trigger` plays): its leaves hang under its root and their faces are its
    collision's, so they open and close where it is and stop blocking there while it's open (#553's
    `Arena::set_door_open` holds for a moved door's faces). Its **own triggers** move with it (`follow::door_own`,
    `Triggers::moved_with`): the plate and proximity detectors in its doorway whose signal reaches its
    anim-triggers (directly or through routers; "in its doorway": the volume grown `DOORWAY`, 5 m, across holds
    the door's origin), so it opens as someone comes to its new place and not at its old one; and the
    sound-triggers its anim-triggers send to with no object of their own (its opening and closing sounds,
    `Sound::moved_to`). `DOORWAY` is the demo's, set between the data on each side of it: of the 67 detectors in
    the levels that reach one door, 39 hold its origin (the tutorial's 60 x 8 m yard plate among them: it goes
    with the gate) and six miss it by 4.61 m at most: m01_a's two plates 5 m in front of its hatch (2.21 and
    2.37 m) and four of the 13 that open a door of type h_e509629f, m09's and m14's doors (m09_c's h_08b49656 by
    0.61 m, m14_b's sphere h_1e415857 by 1.46 m, m09_a's h_ed74a433 by 3.8 m and m09_b's h_1afe1968 by 4.61 m, 6.1
    and 6.6 m from their doors; the other nine hold their door's origin). The rest, trip plates that open a door
    as the squad reaches a place, miss by 6.2 to 81 m (the nearest, m09_b's h_f3ab8ec9, is a 60 x 20 m plate with
    twelve targets). 5 m takes in every opener of that door type alike and nothing more, as nothing lies between
    4.61 and 6.2 m; #624's first rounds had 3 m, which left m09_a's and m09_b's behind (the review's third round).
    (#624's first survey turned each plate's frame the wrong way and gave 2.61, 5.23 and 6.6 m here, with the yard
    plate outside and m09_b's plate inside; the code was right, as the second round's log shows: "with level
    object 30 (h_06537687): its triggers h_eefcb023" on the tutorial, nothing for m09_b's h_028fb555 at 3 m.) The
    trip plates stay with their place, as do the sounds a router before the anim-trigger plays beside a door
    (e34's gate's, m08_a's doors') and a console that opens a door from elsewhere. So does what it shares with
    another object an anim-trigger plays, which each one's move would put at its own place, so it would be
    wherever the last one moved took it (`Triggers::moved_with` puts it where it's told; #624's review): a sound
    with no object that the other's anim-triggers play too, and a detector that reaches the other's anim-triggers
    and whose doorway holds the other's origin as well (a plate between two leaves; none in the data). A doorway's
    plate that also opens a door farther off goes with its door: e10's h_f5f5e199 holds h_fa29ecfd's origin and
    reaches h_fd12266b's anim-trigger through a router, 20.4 m away (the first round of the review left it behind,
    so h_fa29ecfd moved opened at its old place). sdm_e34's door shares none: its three triggers move with it as
    before.
  * **The sounds that play at it**: a sound-trigger whose first object is the object plays where that object
    is (FUN_00205fb0, play_sound_triggers.rs `sound_place`), so it's told where the object is now, as a
    script's move tells it (`Triggers::object_moved`, #392): m09's and m14's Shrike doors' sounds, the
    tutorial gate's.
  * **A console or a wall panel**: its button, use point and facing, from where the level puts them
    (`Usables::level_moved`, `Usable::home`), and a special use's points (#145), so the prompt, the ring, the
    reach, the line of sight, the take-over of the turret it drives and a special use's walk go with it. A
    placed turret's use point moves with `Usables::turret_moved` (#623), and a hummer's is measured from where
    it is now (#554), so neither is one of these.
  * **The lamps hung on it** (`LevelLamp::parent`, a `<parent>` link to it: the torches' and sconces' glows,
    m14_d's capsules'; `LampsOut::move_lamp`): their place in the light buffer the level materials read
    (`lamp_move`, the materials' bind groups made again `TOUCH_AFTER` frames on, as for a lamp put out) and for
    the characters (`LampsOut::moved`, read by `lamp_light_at`). A lamp put out stays out. A deleted object's
    lamps go 1000 m under with it and stay in the buffer, lighting nothing anyone sees.
  * **The effects on it**: the level's placed effect objects attached to it or sitting at its hardpoint
    (`EffectObject::parent`, `holder`: e01's barrel fires, the torches' flames), their entities moved, so their
    next particles come from there (those already out finish their lives where they are) and their light
    effects' lamps go with their newest particles.
* **The scenery tool's pieces** (#622) move, turn and delete with their collision too. The tool puts a piece's
  triangles in the arena under an object number of their own (`Arena::place`: the arena's count, past the
  level's objects, which the editor's turrets and stands take theirs from as well), and its root keeps that
  number with where the piece was put (`InArena`, play_editor.rs). A move makes them movable there and moves
  them (`Arena::movable`, `Arena::move_object`; `move_collision`), each frame of a drag too, as a level
  object's are; a deletion takes them out of the arena for good (`Arena::take_out`: the piece's body is left
  out of the static index, and its copy dropped if it had moved), and the undo has the scenery tool make the
  piece again from its listing, under the number it had in `Placements` and a new number in the arena. The
  floor it keeps its height over is the one under it but its own faces (`floor_below_except` with its
  number), so it goes onto a roof and down off one as a level object does. Placing one is a step now (its undo
  takes it off), and a piece is copied, pasted and duplicated, the copies made by the tool. The tool's count on
  its panel ("3 placed on this map") is of the pieces on the map, after deletions. One put or moved into a
  hummer's bed isn't its cargo, nor is a turret or a stand put there: at the hummer's first drive it's left out of
  the hummer's contacts and stays where it stands, with its collision (play_driving.rs `Car::board` carries the
  level's objects alone, [play/vehicles.md](play/vehicles.md) "Cargo"; the review of #622 and #623 found its
  collision carried off without its model).
* **Turrets** (#623), placed or the level's, move, turn and delete with the stand they're on, as a pair. A placed
  turret's root and its stand's (#614, `StandUnder`) keep their arena numbers and where they were put (`InArena`,
  as a piece's), so a move takes both collisions along (`move_collision`), the turret's breakable record and the
  stand's (`Scenery::moved`) and its use point, its ring and reach (`Usables::turret_moved`). Nothing else needs
  moving: the turrets' systems read the root's place every frame, so the aim, the muzzles, the view, the
  crosshair's capsule and the AI's rays go with it. A deletion takes both collisions out of the arena
  (`Arena::take_out`), their records off the scenery's list and gone (`Scenery::take_off`, `Arena::set_gone`: a
  turret that's gone isn't shot, locked on or taken over), its usable off the list (`Usables::remove_turret`) and
  the roots away; the undo has the object tool make the pair again from its listing (a new turret: `placed:<n>`
  with the next n, new numbers). Placing one is a step (its undo takes it off), and it's copied, pasted and
  duplicated (above). A level's turret goes with the stand the level put at its position (`Things::level_stand`:
  e05's, e16's, m03_b's two and m08_b's four), which keeps its place and turn on the turret's (the turret's move
  times its placement's inverse times the stand's: turned with it on e05 and m08_b, unturned on e16 and m03_b);
  a click on the stand picks the turret (`Things::pair`). Deleted, both are put away as a level object is, and the
  turret is out of the fight while it's away (`Turret::alive` false: its AI, its slew, the crosshair's lock, the
  contacts' list and its console's take-over leave it, and nothing pays for it); the undo has it fight again,
  unless it had died. The stand is looked at before either moves, so a move that fails moves neither: one whose
  root is gone is no stand (the turret moves alone), and the undo of a deletion shows the stand again only if it
  was shown when the pair went (#623's review). Neither happens on the levels as they are: a stand has no debris
  list, so one that breaks stays, shown. A level's turret is taken over at its console, which moves on its own
  (#624, above).
  The floor a turret keeps its height over is the one under its stand's foot, with neither one's faces
  (`Things::own`), so a pair goes down off a roof's edge as a level object does, and a move doesn't bring it back
  up more than a step: e05's moved 8 m west leaves the roof and ends 5.5 m lower (34.21, 45.46, -58.90).
* **Hummers** (#662, "Vehicles" above): one the object tool put down moves and turns as a placed turret does, its
  collision and blocker with it (`InArena`); the drive takes it up where it's put (play_driving.rs `drive`, "moved
  by another") and its prompt reads its place from the arena. Deleted, its usable comes off the list
  (`Usables::remove_vehicle`), its record is gone and its collision out; the undo has the object tool make it again
  (a new `vehicle:<n>`). A level's hummer moves and deletes as before (#554) and is **copied as the object tool's
  hummer**, not as the scenery tool's static piece, so its paste is drivable. It's listed as "Hummer" under "level:
  vehicles" with the entry's thumbnail (before, "h_f624d98a" under "level: scenery and objects": the hummer's type is
  one of the levels' `h_e275fb80` entries, which `Game::weapons` reads as guns, so the label came from there). A
  hummer's duplicate goes its own length further than another thing's (`Things::clearance`: its hull's longest side
  seen from above, so the two collisions aren't one inside the other: 7 m on sdm_e10, where the first build's 1 m
  copy sat in the original and the driven one climbed onto it). A paste at a place (`BF_EDITOR_EDIT`'s `paste,<x>,<z>`)
  finds its floor as any paste does, from 50 m over the controlled character down, so on sdm_e10 (57.6, -31.5) it's
  the garage's roof (27.7 m), where it can be driven off.
* **Ships** (#1016, "Ships" above): one moves by a drag, the keys and the turns over the ground as an NPC does (`Class::Ship`): it isn't
  lifted, hung or sunk, and it has no light switch, as its rooms have their own lamps. What is seen of it goes along as it stood; its lean, its
  ramp, its collision and its lamps follow once it has been let go of and has lain still for 20 frames (play_ships.rs `settle`: that takes some
  hundredths of a second, too long for every frame of a drag). What stands in it or on it isn't its cargo and stays where it is. A
  duplicate goes its own length further. A deletion takes everything of it along, its collision, its lamps, its rooms' light (`cast_off`), and the undo
  stands it there again under its number.
* **What can't be edited yet** (`Things::locked`): it's selected, listed and looked at, its notes' last line
  says why, and an edit does nothing but say so. An object that broke isn't moved (it stays where it broke;
  a liquid is since #625, above). A hummer (#554) is moved, turned and deleted, its prompt with it (its reach
  and ring are measured from where it is now, [play/vehicles.md](play/vehicles.md)), and since #662 copied as the
  drivable one ("Hummers", above). A placed one destroyed reads `Gone` once its wreck is swapped in ("placement 1
  object Hummer ... : Gone"), so it's not edited: its wreck isn't a placement.
  A dead NPC is deleted and copied (as a live one) but not moved; an undone deletion is a new thing, not the
  one deleted (above). The liquid pools (#186) are the ground tool's, picked and changed there ("Pools" below):
  the selection can't select or move them yet (#641). A placed light (#189) is picked by its bulb and edited as
  a placed breakable hung in the air is, but moved across it keeps its height over the ground under it
  (`Class::Light`, "Lights", below).
* **Its keys** are edit mode's (in play V is the skill's, and the selection lets go of everything): Ctrl+Z,
  Ctrl+Y and Ctrl+V with the selection open or no tool open, the rest with it open (the controls above). While
  it's open the arrows and Page Up / Down are the thing's, not the list's (`ToolList::own_keys`); with Ctrl
  held no tool's key opens its tool (Ctrl+V, Ctrl+Y), and the edit camera flies down on Ctrl only once it has
  been held 0.25 s alone (`CTRL_ALONE`), D not flying while it's held (Ctrl+D). Either Ctrl does all of this
  (play_testtools.rs `fly`; out of edit mode the free camera flies down on the left Ctrl alone, as before).
* **Its schedule**: the selection runs in a schedule of its own, `SelectUpdate`, after every update schedule
  and before `PostUpdate`, with `put_down` after it; its map-start reset is a call from play_editor.rs
  `start_map`, not a system of its own. The gun list's systems (#629: `fill_list` before the selection,
  `give_guns` and `tidy` after it, against the `SelectSet` its system is in) are in `SelectUpdate` too, and its
  state (`Guns`) is reset in `start_map` as the placements are, for the same reason. Its first build had a system in `Update` and one in
  `OnEnter(Playing)`, and bevy's order of both schedules moved (the meshes' draw order, `vis`, differed from
  main's in a fight with the editor off: [testtools/captures.md](testtools/captures.md)); now every other
  schedule runs main's order to the system.

## Doors that work (#725)

A door or gate put down with the scenery tool opens and shuts in play, as its level's own does
(`src/bin/play_placed_doors.rs`, its switches `src/bin/play_door_switches.rs`, what is read of its clips
`src/door_rig.rs`). It's the first part of #725: every type whose clip opens it works, the 14 of
[testtools/scenery.md](testtools/scenery.md) ("Doors and gates"). A level's own doors are untouched.

* **How it opens** is a setting of the placed door, the product owner's five. C, the `Door` button or
  `BF_EDITOR_EDIT=<s>,door[,<word>]` goes through them on the selected door, and with the scenery menu open on the
  next one to put down:

  | Button | Word | In play |
  |---|---|---|
  | `Door: shut` | `shut` | stays shut (a new door's) |
  | `Door: open` | `open` | stays open (#1001) |
  | `Door: auto` | `auto` | opens when anyone walks up, and shuts behind the last one |
  | `Door: green` | `green` | opens with its green switch, for anyone, and shuts after 10 s |
  | `Door: red` | `red` | opens with its red switch, for Hawk alone, and shuts after 30 s |

* **One half alone.** A door whose leaves stand in two halves can open one of them, the other staying shut
  and blocking: Shift+C, the `Leaf` button or `BF_EDITOR_EDIT=<s>,leaf[,<both|left|right>]`, "left" and
  "right" as seen from the door's front, looking through it. It goes with every setting but `shut`. The big gate
  h_0792d16a, the side door h_09f42ad8, the iris h_e509629f, the craft gate h_f8f66fa8, the hut h_0d8aa8f7 and
  the dome h_0942805a have halves (`DoorRig::halves`). The doors whose two leaves part up and down (h_e7fb17bb,
  h_e445003a) and the one-leaf gates have none, nor has the shutter h_01ea42aa, whose eight slats all go up.
* **Open once.** A door that opens in play, by itself or with a switch, can stay open once it has (the product
  owner's, for doors like the wooden tree hatches): Alt+C, the button after `Leaf` or
  `BF_EDITOR_EDIT=<s>,stays[,<on|off>]`, on the selected door or, by the key and the menu's button, on the next one to
  put down. The button reads `Shuts again`, as every door does unless asked, or `Stays open`, lit. It goes with all
  three ways and with one half alone. On a door set to `shut` or `open` it says nothing: the button reads `Once open`
  and the status bar "... stays shut: set how it opens first (C)". What was set is kept while a door goes through
  those two. In play:
  * from the moment it starts to open nothing shuts it: it opens all the way, though whoever set it off has gone, no
    timer runs and an empty plate changes nothing. It plays its opening sound, and none after that;
  * its switches stay as they are while any door is open: they can't be used and offer nothing, the red one's cover stays
    open, and the light is green;
  * it stands shut again, without a sound, in edit mode (and so each time play starts from there), on a map made or
    loaded anew and as a squad deathmatch's next round starts (`round_reset`; the other doors stay as the round left
    them, as the level's own do, and shut by themselves).
* **What a door does in play.** Each leaf moves along its level's clip by one clock, at the clip's pace: 1.21 s
  for the doors, 4.96 for the big, the small and the craft gate, 3.97 for the palisade and the Shrike gate, 3.79
  for the shutter, 3.29 for the iris, 1.47 for the hatch and the ramp, 0.8 for the hut, 6.17 for the dome. It lets
  through past 0.6 of the clip, a level's door's rule. Once it's fully open its leaves block where they stand, so
  the dropship's ramp is walked on. Characters, shots and hummers go through an open one and stop at a shut one.
* **Automatic**: the doorway has a plate, as the levels' doors have their `<plate-detector-trigger>`s
  (`DoorRig::plate`): the doorway's width and height with 0.5 m round it, 4 m before and behind it for a door that
  opens in 2 s or less and 6 m for a slower one (most of the levels' are 4.0 to 5 m, sdm_e34's largest 6.2, and 5.6
  to 6.1 at the shutter and the irises). Any living character on it for 0.1 s opens the door, the player, a squad
  mate, a bot or an NPC, and so does the hummer the player drives; it shuts once they have all been off it for
  0.2 s. A hummer standing there with nobody at the wheel doesn't open it.
* **It never shuts on anyone.** A door doesn't start to shut while a character or a hummer stands where its leaves
  shut, and one on its way opens again for whoever steps in it before it blocks. A door with somebody in its
  doorway as play starts starts open.
* **It does shut on the dead**, and on a hummer's wreck once it has come to rest, which is the map's by then and
  stays as it lies (`Vehicle::blocks`; a chopper leaves nothing solid). A body lies on in the leaves without meeting
  them ([ragdoll.md](ragdoll.md), "A placed door's leaves"), till something throws it out of them or the door opens. A
  gun or a pickup in the doorway can still be taken after the door has shut on it. A loose one that lies on leaves, or
  against them, falls as they go and comes to rest again (`let_fall`): a medkit put in the middle of a doorway settles
  on the door's sill. On the **dropship's ramp**, which goes from under what lies on it, a body and a loose gun or
  pickup fall as it lifts, and a wreck of which any part lies on it or under it keeps it down, by the box it lies in
  (`Wrecks::boxes`).
* **Its switches.** A door set to green or red gets two by itself, one before it and one behind it, as the levels'
  big gates have one on each side (Reloaded's own rule for the rest: a door that shuts by itself couldn't be opened
  from its other side with one). Each is a thing of its own in the selection, in the list under its door ("green
  switch of 1 (front)"):
  * it's **moved and turned** as anything is, and goes along when its door is moved, turned, copied, pasted,
    duplicated or brought back by an undo: where it hangs is kept in its door's listing, in the door's own frame;
  * it's **deleted** by itself, and the door then has the other one alone. Deleting the last one sets the door to
    stay shut. Undo brings it back, the door's setting with it;
  * it isn't copied by itself ("copy its door (placed 1): the copy has its own"). A door set to open another way
    keeps where its switches were for when it's green or red again, and green and red have the same two places.
* **Where a switch hangs** if nobody moved it (`DoorRig::switch`, play_door_switches.rs `beside`): where the levels
  have theirs, on the big gate's jambs (sdm_e34, e34, e16), beside the small gate (e01) and on the wall beside the
  door h_e7fb17bb (m08_b); on the other types' frames, or on the wall beside them, at places of Reloaded's own. On a
  wall it's the wall's face that counts, looked for up to 1.2 m further out than the door and 0.5 m further in. The
  Shrike gate's frame leans, and its levels stand it anywhere from 0.29 m out of the ground to 1.6 m in it, so its
  face is looked for in the same way. A made map may have no wall there, or another one in between, so it takes the
  first of these that can be reached from the doorway:
  1. on the door's frame, for a type that has it there; else on the wall beside the doorway, on the right or the
     left of it, at its own distance, 0.6 or 1.2 m further along;
  2. on the wall at the right or the left of the way, 1.5, 2.5 or 4 m before the door, turned as that wall is and
     over the floor in the middle of the way (a passage's or a tunnel's side);
  3. over the edge of a wall beside the doorway;
  4. in the air there: the panel has no post.

  Its height counts from the door's floor (`lift`), or, for a door of a map file from before #1001, which has none, from
  the floor found under its doorway. It's worked out again when the door moves, when something is placed and, while
  editing, by turns. `BF_DOOR_LOG=1` says which it was ("put up on the wall beside it, at [..] facing 90 deg").
* **The green switch** is the levels' wall panel (world-button-object h_ee4c83c9): "Hold [X] to activate panel.", held
  0.5 s. **The red one** is m08_b's special-use panel (h_effacfe2, reticule action 6, action 1): Hawk's System Bypass.
  Hawk reads "Hold [X] to bypass  (Moderate).", another character "Hold [X] to order Hawk to bypass (Moderate)." and she
  goes and does it; it takes her 5 s. Without a Hawk in the squad its ring is red and nobody can use it. Its cover opens
  as she works and shuts with the door, and it shows its green light while the door is open or moving (the model has a
  clip for that, which no level plays: Reloaded's own use of it). A switch can't be used while its door is open or
  moving.
* **The times**, `OPEN_FOR`: 10 s for the green one and 30 s for the red, from when the door is fully open. Reloaded's
  own: the levels' gates opened by a panel stay open. One set to stay open has no time.
* **Its sounds** are the levels' for that type (`NOISES`), heard from the doorway. A type whose level never shuts it
  plays its opening sound again as it shuts; the craft gate and the dome have none. The tree hatch and the hut's door
  open without one in their levels, and have the palisade gate's here, `wood_door_8`, the one wooden door among the
  game's sounds: Reloaded's own choice.
* **While editing** every door that works stands shut and still, whatever goes on in the world. The see-through copy
  is shut too.
* **The squad, NPCs and bots.** Mates, NPCs and bots open automatic doors by walking up. Nobody but the player, and Hawk
  on an order, uses a switch. A deathmatch bot whose way leads through a shut door runs at it for 2 s, counts as stuck,
  and picks another way, which may be the same one again: its way-points don't know a placed door. A made map has no
  match yet ("No match's rules", above), so today that is seen with the hooks alone ("Verified", below).
* **Between players over the network**: there is no network play yet (#612). A placed door is part of the one game that
  runs it, and #612 has to carry its state.
* **The map file** keeps the settings on the door's `scenery` entry ("The file", below).
* **Not here**: gates with no clip that sink, one switch for several doors, a door worked by any trigger (#524 to #527),
  the blade doors (#999). A gun or a grenade that a map file, or the editor, puts on the dropship's ramp stays in the air
  as the ramp moves from under it: it has no body that could fall till something moves it (play_pickups.rs
  `put_down`), as a pickup and a dropped gun have. Bullet marks and blood on a leaf stay in the air as it opens, as they
  do on a level's own door; on the dropship's ramp, as it lifts, they show. A thrown grenade can go through a shut leaf,
  as through any thin wall: that is #917's (the ray along its step, `Arena::ray_normal`, meets a placed door's leaves
  where they block and nowhere else, `a_placed_door_opens_and_shuts`).

## The ground (#194)

B in edit mode (`src/bin/play_editor_ground.rs`, of the map creation epic #190): sculpt the flat test map's
ground into hills, pits and slopes, with its collision. Demo tooling: the game has no editor and no ground
that changes, so the brush, the sizes, the keys and the look are the demo's; the limits a body walks it by are
the game's.

* **The tool**: B, the toolbar's last entry "Ground" (`BF_EDITOR_TOOL=<s>,ground`). Edit mode's only (in play
  B is the medkit's) and the flat test map's only (`BF_MAP=flat`, `--edit` or `--test`): on a level its note
  says "The ground tool works on the flat test map only" and a stroke does nothing, a level's terrain isn't
  the editor's. Its rows are the brushes, under "Sculpt": Raise, Lower, Smooth, Flatten, Set height, and Cut
  and Fill (#692, "Cut and Fill" below); then Carve and Fill rock, under "Caves" (#714, "Caves: the volume
  ground" below); then the levels' liquids, under "Liquids" (#186, "Pools" below); then Erase and Shade (#705,
  "Indoor light and the shade" below), under "Paint", and every level's ground textures under their levels
  (#195, "Painting the ground" below). Its notes:
  the brush ("Raise: radius 10.0 m, falloff 100%, 8.00 m/s"; "Cut: radius 4.0 m, falloff 0%", no strength)
  and the ground ("Ground 64 m at 0.5 m (128 cells a side)", "Ground 32 m at 0.5 m (64 cells a side, 208 cut
  out)" with holes in it, or the one a stroke will make). Thirteen buttons: Undo (Ctrl+Z) and Redo (Ctrl+Y),
  lit when there's a step to take; Radius - / + (x1.25, 0.5-24 m; Carve and Fill rock 0.5-12 m, #714);
  Strength - / + (x1.5, 0.25-8 m/s); the falloff, a whole row, in turn none, 25, 50, 75 and 100% of the radius
  ("Falloff: the outer 50% of the radius"); Set height - / + (0.5 m a step, lit with Set height picked); the
  next ground's Size (16, 32, 64, 128, 192 m, and since #693 256, 384, 512, 768 and 1024 m) and Spacing (0.25,
  0.5, 1, 2 m, and 4 m since #693); New ground; Remove ground.
* **Sculpting**: the left button held in the world sculpts where the pointer meets the ground, every frame
  it's held; a cyan ring on the ground shows the brush there, a fainter one where its falloff starts. The wheel
  over the world sets the radius, Shift + the wheel the strength. Each frame every vertex within the radius
  (but the ground's edge) moves by the brush's rule at its weight: the whole of it out to the falloff's share
  of the radius from the rim, then easing to nothing at the rim (a half cosine). Raise and Lower move it up and
  down at the strength (m/s); Smooth toward the mean of its four neighbours, Flatten toward the height under
  the brush's middle where the stroke began, Set height toward the set height over the floor (2 m at first),
  each at most the strength. The ground stays within 25 m under and 50 m over the floor (`DEPTH_RANGE`). They
  leave a hole's vertices alone (#692: a vertex that's a corner of cut cells only, `Shape::on_ground`), and
  Smooth evens a vertex by its neighbours still on the ground; its rim's vertices move as any. They leave the
  corners of the volume ground's cells alone too (#714, `Shape::frozen`, "Caves: the volume ground" below:
  there the rock is reshaped with Carve and Fill rock).
* **The brush's measure** (#716, `brush_distance`; the demo's rule): the sculpting brushes (Raise, Lower,
  Smooth, Flatten, Set height), the paint and Shade measure "within the radius" seen from above, from where
  the pointer meets the ground to each vertex, as before #716: the brush a plan circle, its ring that circle
  laid on the ground, on a steep face too. **Cut and Fill measure in 3D**: from that point, at its height, to
  each cell's middle, at the mean of its corners' heights, and their rings are drawn where the measure
  reaches the radius and the inner ring's share of it (`rim`), so they outline what will be taken.
  * **Why only Cut and Fill** (the product owner's choice after #716's fifth round): the ticket's bug was
    Cut aimed at a wall taking the wall's whole column, the plan circle's stripe from its foot to its top,
    and Cut's 3D measure mends that. Measured in 3D the sculpting brushes and the paint went through five
    builds and each had an edge on a steep face, where a cell is a facet metres tall: measured to the
    vertices alone a brush smaller than the facet moved nothing; the facet's corners measured in plan
    stood a one-cell tooth out of a sheer wall; the facet taken only where the sphere reached no vertex
    stalled a small brush held there; and the last, a vertex as near as the nearest point of its facets
    (the fourth and fifth rounds), moved every facet the sphere met, at the full weight a facet past the
    sphere. The tester's run on that last one: its ring popped as the pointer moved (jumps of up to 185
    pixels), a Raise or Shade dragged along a wall's top left a serrated edge and a fin a cell wide, a small
    paint or Shade brush spilled a facet past its ring, and a 24 m brush on a steep face took the frame from
    7.2 to 10.4 ms (median). So they're main's plan circle again, which on a wall takes the stripe down it
    (a 3 m Raise aimed half way up the 10 m test cliff moves the floor below and the top above as far as
    2.5 m off in plan, `a_heights_brush_on_a_wall_measures_in_plan`).
  * **On flat ground and gentle slopes** (up to 45 degrees, `PLAN_GRADE`) Cut's and Fill's measure is the
    distance seen from above, as before #716: the plan circle, and the ring that circle laid on the ground,
    to the bit (the regressions below: 0 frames differ from main). The bar is the ground's, not the hill's: a
    hill whose flank passes 45 degrees under the brush is measured partly in 3D there, its Cut's ring a few
    pixels off main's. The line is drawn at 45 degrees because a plan circle there already reaches 1.41 radii
    down the slope.
  * **Aimed at a steep face** (65 degrees or more, `SPHERE_ANGLE`: the steepest a body walks up, the game's
    0x30c440) it's the straight-line distance: the brush is a sphere, and the ring is where the sphere meets
    the face, a circle on it of the radius. Before, a plan circle a few metres across covered a sliver of a
    wall across and the wall's whole height, so Cut's ring was a tall thin ellipse down it and Cut took that
    stripe; now Cut aimed at a wall takes the area round the aim. Between 45 and 65 degrees it's a squashed
    sphere (`sqrt(plan^2 + w rise^2)`, `w` 0 to 1 by the angle). A Fill begun aimed on the ground is the
    plan circle here too, its ring as well; only a Fill begun over a hole is the sphere ("Over a hole"
    below).
  * **How steep** is the steeper of the ground under the brush's middle (its slope over a cell either side,
    `sphere_share`) and the line from the middle to the point. So aimed at the flat at a wall's foot or on
    its top, the flat part is measured from above and the wall's part as the sphere: Cut's ring is a half
    circle on the flat and an arc up (or down) the wall, and Cut doesn't take the wall's whole column.
  * **Over a hole** (#716's two review rounds, `reach_of`): a hole keeps the heights the ground had when it
    was cut (#692), and sculpting round it since leaves them behind, so the line to or from them says little
    of the ground now. The ground's slope under the middle (`sphere_share`) aimed on the ground leaves out a
    side over a hole; aimed over a hole it takes all four sides, the leftovers and the ground where a side
    falls on it. Then, by the brush:
    * **Cut** always uses the line's slope: held or dragged, from its second frame its middle is over the
      hole its first frame cut, and without the line a Cut held at a wall's foot or on its top took the
      wall's whole column from there (the second build: 90 cells then 22 more on the face, the ticket's bug
      back; `a_cut_held_beside_a_wall_keeps_to_its_sphere`). **Its cost**: aimed into an older hole whose
      rim was raised or lowered since, Cut measures from the rim's height under the aim to the leftovers and
      the rim round it, and takes little or nothing there (a Cut of 4 m into a 3 m hole whose rim a 6 m Raise
      lifted: none, where main's took 96 more): aim it at the rim to widen the hole. (Moving a hole's
      leftovers with the sculpting round it would mend that; not done.)
    * **Fill** never uses it (its cells are holes), and its footprint is decided as its stroke begins
      (#716's third review): a Fill held over a wall's own hole puts back the cells under its middle, which
      is on the ground from its second frame, and taken again each frame it went to the plan circle there,
      its ring jumping and a second hole higher up the wall put back with the first (the third build: 6
      cells, then 4 more 7.5 m up; now 6, `a_fill_held_over_a_wall_keeps_its_footprint`). Begun aimed on
      the ground it's the plan circle, its ring too, so a Fill from a steep raised rim puts back what main's
      did at once (a rim a 6 m Raise at 4 m/s lifted 12 m in 3 s: 36 cells aimed at (3.25, 0), 26 at
      (3.75, 0); the second build put back 2, 2 and then nothing,
      `fill_from_a_steep_rim_takes_its_plan_circle`); begun over a hole it's as much of a sphere as the
      slope there, so a wall's own hole fills as the wall's sphere, and a hole whose rim was raised since
      fills less near that rim than main's on its first frame (the slope there takes in the raised rim) and
      the rest on the next as it's held (a 3 m hole, a 6 m Raise at 2 m/s held 3 s over it, Fill aimed at
      (2.75, 0) over the hole: 16 then 30 cells, main's 46 at once).
    * **A Fill dragged** (#716's seventh round, `cut_brush`'s `began`): the heights Fill gives the cells it
      puts back (`fill_heights`) are a surface across the hole from its rim, and the brush's middle is on
      them as it goes. Dragged back along a Cut's path on a wall's face it rode up the face on them, 2 to
      4 m over where the Cut's middle had been, and left the floor's cells at the foot out of its sphere
      (the tester's runs on the 10 m test cliff, a Cut and a Fill dragged along x 7 from z -12 to -4: 13 of
      102 cells left with 2 m, 8 dragged slower, 5 of 191 with 3 m, 1 with a 2 m Cut and a 3 m Fill; main's
      put back all). So a Fill begun over a hole keeps the ground as its stroke began, and takes a cell its
      measure reaches on either, that ground (from its height under the middle) or the ground now: it
      reaches what a Fill begun there would, and still what the cells it put back bring in reach (the
      raised rim's second frame above). Its ring is the further of the two each way. Never past the plan
      circle.
  * **Past a ridge** Cut reaches further than its ring shows: the ring's spoke stops where the measure
    first comes to the radius, but past a ridge the line's slope eases again and the ground there can be in
    reach (a Cut of 4 m aimed at the floor 1.5 m from a 5 m ridge one vertex wide takes 42 cells past it, out
    to 3.75 m from the aim, where the ring's spoke stops at 1.38 m). The ring would need more than one line
    to show that; not done.
  * **Never more than before**: the measure is never less than the plan distance, so Cut and Fill take
    nothing outside their old plan circle, only less of a steep face.
  * **Cut still takes whole cells**, top to bottom, of the heights alone, and leaves the rock's cells whole
    (#714, `Shape::taken`: a cave is Carve's): on a wall a cell is a facet as tall as the wall rises over its
    width (a 10 m wall over two half-metre cells: 5 m facets), so the hole is the facets whose middles are
    in the sphere, and goes past the ring where they do.
  * **Aimed at the rock** (#714's caves, `measured_from`; the coordinator's call on #716's merge of #714):
    the pointer meets the rock's mesh there, a cave's floor, wall or roof, or a lump, metres off the heights,
    and Cut's and Fill's measure reads the heights alone. So where the pointer's point is more than 1 cm
    (`ROCK_GAP`) off the heights under it, on a ground with rock, they measure from the heights' top over
    (or under) it, as if aimed there: the ring is on that surface and the brush takes what it outlines,
    the rock's own cells left whole. Measured from the point itself, a Cut aimed into a deep cave took
    nothing (the heights all out of reach) and its ring shrank to a point inside the rock, and one aimed
    at a cave's floor near its mouth took the plain round the mouth with no ring to show it. **Its cost**:
    a Cut aimed into a cave holes the hill's top (or flank) over and beside it, as one aimed at the top
    would, not the cave; to cut round a mouth, aim at the ground there. In #714's tunnel (a 5 m Cut, falloff
    0): aimed at the floor 2.5 m in from the mouth, 24 cells on the flank and the top either side of the
    tunnel, its ring the arc over the mouth (from the floor itself 54, the plain's at the mouth, no ring
    seen; main's plan circle 90, 14 on the top); at the floor 8 m in, 58 on the top either side, as main's;
    at the chamber's wall 30 on the top, as main's; at the face over the mouth (0.24 m off the heights there)
    16 on the flank beside it, main's 96 from the plain to the top; a 3 m Cut at the floor near the mouth
    nothing (the flank's cells round it are the rock's). None panicked; that the rock's cells stay whole is
    `a_cut_aimed_at_the_rock_measures_from_the_top`'s (a saved map keeps no rock yet to check it by).
* **Cut and Fill** (#692, `cut_brush`; demo tooling, the game's terrain has no holes of its own): the left
  button held, each frame every cell under the brush is taken out of the ground (Cut) or put back (Fill),
  whole cells, in or out. A cell is under it where the brush's weight at its middle is half or more (the
  sculpting brushes' half cosine, `weight`), inside the inner ring these two draw at the radius less half the
  falloff's share of it, and so is the cell under the brush's middle, so the smallest brush takes one; the
  strength isn't theirs. Cut leaves a cell of the volume ground's whole (#714, "Caves: the volume ground"
  below: its rock has no hole). A step a stroke, in the one history: "Cut: 3 frames, 208 cells taken out", "Filled: 3
  frames, 112 cells put back", "Undid the cut", "Redid the filling" (`Change::Holes`: the cells' flags before
  and after, with the heights Fill gave).
  * **A hole is nothing**: not drawn, from above or below (its cells have no triangles, `chunk_indices`), not
    painted, and with no surface (`Arena::cut_ground` takes its cells' triangles out of what's met;
    `GroundGrid::height_at` gives none there): nothing stands on it, comes down on it or meets it, shots and
    the camera go through. Its cells keep their heights, so the brush and its rings over a hole sit where
    the ground was (`hole_hit`: the pointer meets a hole's cell, so Fill can be aimed at one).
  * **The rim** is a plain edge: the cells round the hole are drawn and met as they were, on the same
    vertices, so it has no crack and no stretched triangle; no lip and no side face (the ground is a sheet
    with no thickness; its back faces are culled, so from under the ground it's nothing). Whole cells make
    it stepped, the spacing's steps (0.5 m at first).
  * **What's under a hole** on TEST LEVEL as on a created map: the void, as past a created map's edge (the
    floor's plane is drawn and met only round the ground, "The look" below): black, or with a sky picked the
    sky dome's lower half, one flat colour (sdm_e34's tan; the product owner's #674 choice for the edge).
  * **What falls in** (src/bin/play_editor_edge.rs, the edge's rules, "The edge of a created map" below): a
    character that walks, runs or is thrown into a hole past its ledge grace, how far a ledge holds it (0.8 x
    its type's capsule radius, 0.24 to 0.4 m: [nav/ledge-stop.md](nav/ledge-stop.md); the player stands
    at the rim within it), a grenade, a loose pickup, a dropped gun or a body falls through it; a character
    dies 20 m under the floor, or under where its fall began if that was lower (a hole in a pit's floor);
    a body is taken out 100 m down, a grenade, pickup or gun at -500 m. On a ground with a hole, deep under
    the ground is the void too (a floor looked for from more than `UNDER_GROUND`, 0.5 m, under the ground's
    top; the demo's choice): the rim has no side (the product owner's hollow cut), so a grenade thrown
    across a hole that goes under its far rim falls on (play.rs `floor_y`'s fallback, `void_below`), a body
    dead 20 m down that drifted under the rim lays no blood on the ground beside the hole and falls on (a
    ragdoll's, `void_under`), where the flat floor's height had put them back up on it, and a character
    falling in a hole whose move takes it under the far rim falls on there and dies 20 m down as over the
    hole (`void_under_rim`, `in_void`; held at the rim's side before, it died 30 or 44 m down). A thing only
    a little into the ground comes up onto the ground's top there: on the flat floor as on any map (the test
    map's tall pickup, dropped with its lowest point 0.7 m into the floor: with the void under the ground
    wherever, a build of this ticket's sank it into the floor, "Verified" below), and in a lowered pit onto
    the pit's floor, not up to the flat floor's height. A ground with no hole is as #674 made it ("The edge of
    a created map" below: under the ground the flat floor's height, a ragdoll's the void on a created map).
    The AI stops at a rim as at any drop (`ledge_ahead`, [nav/ledge-stop.md](nav/ledge-stop.md));
    one standing where a hole is cut falls through it (`falls_through`). A place the squad is put at over a
    hole (F5's, a formation's, the test map's respawn, an NPC from a map file, and where the squad stands as
    a map file's ground comes: its start was made before the ground, `squad_off_holes`) is brought onto the
    ground beside it (`onto_ground`: the middle of the nearest cell 1 m clear of every hole). The test map's
    respawn of one dead deep under the ground round a hole (its fall took it under the rim) is brought up
    onto the ground over where it died, 1 m clear of the hole (`out_of_void`, by where its feet were):
    before, its floor looked for from there was the void's, and it came back 1000 m down and stayed there
    (#692's test: Tex dead under the far rim at (-0.50, -14.76), and the driver of a hummer driven into a
    hole). A hummer (#662)
    driven into a hole goes down with all it carries, as off the edge ("The edge of a created map" below: its
    origin in the void, `gone_over`, `down_with`, `place_thrown`, `in_void`); they die 20 m under the floor,
    not 20 m under the seat each frame's ride puts them in (`death_line`), and one it lets go of on its feet
    in the air (a Move To, the driver's body dead first) falls from where it got out (`let_go`).
  * **The last hole filled**: when the ground loses its last hole (filled, undone, a ground with none in its
    place) what's deep under it with nothing under it is taken out at once (`seal`, `buried`): a loose
    pickup or gun, a grenade, a body, and a character still falling there (dead from its fall, its body
    gone with it, and its guns in its hands: `take_out_buried`; its death makes no splash, `died_falling`).
    With no hole left nothing would end its fall: the flat floor's height put a medkit that fell through
    back up beside the filled hole, on its side, and the first fix's Hawk, killed under the ground, left his
    two guns and the death's blood splats on the ground over where he had fallen in.
  * **What's placed over a hole stays where it is** (the product owner's rule, 2026-12-11): a cut, a fill,
    their undo and redo, and sculpting round a hole move, drop or reseat no placed thing: a piece of
    scenery (an arch or an overhang across a hole stands), a breakable, a turret, a light, a placed gun, the
    level's own objects stay where they were, in the air over the hole if that's where it leaves them
    (`Ground::lifts` gives nothing a lift over a cell whose hole changed, nor over a hole). What moves by
    itself falls in once the world runs, as anywhere with nothing under it: an NPC, a loose pickup (a
    placed medkit, the test map's pickups), a dropped gun, a grenade. The world runs in edit mode too
    unless it's frozen (F7, "The freeze" above), so with it running those fall as the hole is cut. As for any
    sculpting, a piece lifted more than 5 cm over the ground (`AIR_MIN_HEIGHT`, "What stands on it" below)
    is kept still when the ground under it is sculpted.
  * **Fill** puts a cell back at its heights; a vertex it puts back on the ground that was on none (a
    corner of cut cells only, whose height is a cut's leftover and the brushes didn't move) is given the
    ground's round it (`fill_heights`: along x and z the line between the nearest vertices still on the
    ground either side, blended by how near each is, then evened 8 times, `FILL_PASSES`): exact on a plane,
    so a hole filled in a slope comes back as the slope (`fill_puts_the_slope_back`), and close on a curved
    hill (the check below: the filled patch the hill as it was to a pixel's shift of its checker).
  * **Pools**: a pool needs a bottom. Cut leaves a cell under a pool alone and says how many it kept ("Cut:
    nothing taken out, 16 cells under a pool kept (a pool needs a bottom)"); a pool isn't poured over a hole,
    nor made wider, longer or round over one ("A pool needs a bottom: 2 cells under it are cut out (Fill them
    first)", the change not made; `editor_pools::bottomless`, `Pool::over_cell`); a map file's pool over a
    hole is left out (and kept, "Kept" below).
  * **Not done**: a thing placed with the pointer over a hole goes where a click on nothing puts it (the
    ground under the camera), and one a hook puts at x, z over a hole onto the void's floor (1000 m down),
    as past a created map's edge; the selection's Drop (End) over a hole seats a thing at the floor's height
    (`terrain_y`'s fallback). The ground changed under what falls through a hole (#692's review, left for a
    follow-up): the last hole filled or undone while a hummer falls in it leaves the driver's hidden body and
    the riders held under the ground (the seal takes out no rider, `take_out_buried`, and the ride goes on);
    the whole ground taken away (Remove ground) while something falls through a hole leaves it under the
    flat floor with no void under it (`buried` asks for the ground). Caves, tunnels and overhangs of the
    ground itself are the volume ground's (#714, "Caves: the volume ground" below); Cut leaves its cells
    whole (its rock has no hole).
* **The ground** (`Shape`: bf_viewer's arena.rs `GroundGrid`, its corner, spacing and cells, its heights, and
  its holes, #692: a flag a cell, `cells^2`, cell (i, j) at `j cells + i`):
  a square grid of heights centred on the map's middle, flat at the floor's height to start. The first stroke
  makes it (64 m at 0.5 m, 128 cells a side, unless Size and Spacing chose another), New ground makes another
  of the chosen size and spacing in place of the last, Remove ground takes it away. At most 256 cells a side
  (`MAX_CELLS`): 64 m at 0.25 m, 128 m at 0.5 m, 192 and 256 m at 1 m, 384 and 512 m at 2 m, 768 and 1024 m at
  4 m (the biggest; #693, "Big grounds" below says why the cap stays at 256); Size makes the spacing coarser
  where the new size wouldn't fit at the old one, and Spacing passes over a spacing too fine for the size. Its edge stays
  at the floor's height, so the two meet. It stays when play starts (F5) and goes with the map.
* **Collision**: the ground is terrain in the flat floor's arena (`Arena::set_ground`: one body, two triangles
  a cell, split and wound as the drawing's; `Arena::shape_ground` makes again in place the triangles of the
  cells a stroke changed, each frame). The arena's flat ground (`Arena::flat`) isn't under it: its floor,
  rays and faces answer only outside the grid (`flat_at`, `flat_faces`), and on a map made with CREATE LEVEL
  nowhere (#674: the map ends at the ground's edge, "The edge of a created map" below), and the pillars the
  ground covers stop nothing (play.rs `pillars`). So a body walks it as a level's terrain: a step up of 0.5 m at most
  (`STEP_UP`), up a slope less steep than 65 degrees (the game's ground limit, `FLOOR_NORMAL`, 0x30c440), held
  by a steeper one as by a wall, and down off it; its world material is the floor's (0, no slide flag: the
  levels' 50-degree slide of slide-flagged terrain doesn't start on it). Shots, bolts, missiles, the
  crosshair's and the AI's sight rays, decals, the camera and the ragdolls meet it through the arena's rays
  and faces as they meet a level's terrain. A grenade bounces off its side: it looked for its floor under its
  own height, which a slope steeper than its flight rises over within one step, and flew on inside the hill;
  a step from over the terrain to under it is now met where it crosses (play_grenade.rs `into_terrain`,
  [grenades/throwing-and-placing.md](grenades/throwing-and-placing.md)). A cell cut out (#692) has none of
  this: `Arena::cut_ground` takes its two triangles out of the arena's index of what's met (`set_ground` too,
  for a ground made or loaded with holes), and a Cut or Fill frame changes only its cells' entries.
* **Undo** (the selection's history, #187: `Step::Ground`): a stroke is one step when it ends (the heights it
  changed, before and after; a Cut or Fill stroke's cells, #692), and so is a ground made, made anew or removed; Ctrl+Z and Ctrl+Y (with the ground
  tool open, the selection, or none), the buttons and the hooks undo and redo them among the selection's
  steps, in its one history of 100. An undo or redo asked for during a stroke waits for its end. "Undid the
  sculpting (undo 5 / redo 1)".
* **What stands on it** (play_editor_select.rs `reseat`, each frame the ground changes, by how much the ground
  under each thing moved): an NPC on it (its feet), a placed object or breakable on it, a loose pickup at rest
  on it (by its lowest point: a tall one's origin is a metre over it, play_pickups.rs `Body::resting_base`) go
  with it, put down on it again; a placed piece of scenery or turret (its stand with it) goes up or down with
  its collision, as a move of the selection's takes it (`Things::put`, #622, #623); what hangs in the air, a
  dead NPC and a pickup still moving stay (a moving one meets the ground by itself). Each goes by the ground
  under its origin, where the selection's Drop (End) seats it: a big piece across a slope that changes
  unevenly under it sinks into the side that rose more and floats over the side that rose less (sdm_e34's
  14 m silo at the edge of a 3 m hill's top, "Verified": its far side about 2 m over the hill's side, where a
  character run at it is held at its edge). Seating a piece by the lowest ground under it isn't done. What's
  put more than 5 cm over the ground (`AIR_MIN_HEIGHT`, play_testtools.rs: the listing's `air`) hangs, and the
  ground sculpted under it keeps it still. A piece or object set into the ground (#769, "Under the ground"
  above) goes with it too, by where it would stand on it (`Things::base`), so it stays as deep: a rock 0.40 m
  in and a crate 0.50 m in, a 3.07 m hill raised under them, are 0.40 and 0.50 m into the hill's top ("Verified"). Nothing over a hole is moved, whatever the brush (#692, the product
  owner's rule: "Cut and Fill" above; `Ground::lifts` gives it none).
* **The look** (`draw_ground`): in the flat floor's checkered material, its texture laid on as the floor's
  (seen from above, the same 2 m squares, the pattern running on across the seam), lit by the floor's lights
  through its normals (from the heights either side of each vertex) and in their shadows; the floor's plane
  is drawn with a hole where the ground is (play.rs `FloorParts`: four rectangles round it, the plane's own
  mesh back when there's no ground), not at all round a ground on a map made with CREATE LEVEL (#674, below),
  and the pillars it covers are hidden. Round a ground bigger than the plane (256 m and up, #693) the plane
  goes on past it, as far past the ground's edge as the map's own fog for its size ends (`plane_half`, "Big
  grounds" below), so on TEST LEVEL no gap opens round it. In pieces 32 cells a side (`CHUNK`),
  so a stroke makes again only the pieces it changed. Its paint is drawn over it ("Painting the ground", below), the
  layers following the heights a stroke changes. A cell cut out (#692) has no triangle in its piece nor in its
  paint's (`chunk_indices`, play_editor_paint.rs `paint_of`), so through a hole there's what's under the
  ground: nothing ("Cut and Fill" above).
* **Its data**: `Shape` (its grid, heights, layers of paint and holes) is plain data, the map's (it goes with a level
  switch); the brush, what the list's pick does and the next ground's size and spacing are the session's. A map
  file saves and loads it (#188, "Saving and loading a map", below), held as it loads to what the editor makes
  (`check`): 1 to 256 cells a side, a spacing of the Spacing button's, within 512 m of the map's middle each way
  (`MAX_HALF`, the biggest ground's reach, #693; before it, on the floor's 200 m plane), `(cells + 1)^2` heights
  in the editor's range, a hole's flag a cell (#692); a grid of no cells
  has no surface (`GroundGrid::height_at` and `Arena::reshape_ground` pass one by: they panicked on one, #194's
  review), and the brush and the drawing don't take one.
* **Its schedule**: `GroundUpdate`, after the selection's `SelectUpdate` and before `PostUpdate` (outside
  `Update` for the selection's reason, "The selection" above): the paint's textures (#195, play_editor_paint.rs
  `textures`), the pools' liquids (#186, play_editor_pools.rs `liquids`), the tool, `reseat`, the paint's
  drawing (`draw_paint`), `draw_ground`, then the pools' (`draw_pools`); its map-start reset is a call from
  play_editor.rs `start_map` (the paint's and the pools' too, `editor_paint::start_map`,
  `editor_pools::start_map`). Every other schedule runs in main's order (`BF_SCHEDULE_DUMP=1` against main's
  1c3c3ca: the same lines but `GroundUpdate`'s five; with #195 its eight, five systems and three sync points;
  with #186 its eleven, against main's 4e68e67: seven systems and four sync points).
* **The limit and the frame time** (`BF_FRAME_TIME_LOG=1` with no capture, the debug build at opt-level 2,
  the 1280 x 720 window in the background, the biggest brush (24 m) held 5 s at 1 m/s at the middle; medians
  over the frames after the first tenth of each stretch, "whole" the frame from start to start):

  | Ground | Brush each frame | Frame, whole (median / 95%) | The ground's own work a frame (arena / in all) |
  |---|---|---|---|
  | none (edit mode idle) | - | 3.8 / 7.2 ms | - |
  | 128 m at 0.5 m (256 cells), idle | - | 4.6 / 6.7 ms | - |
  | 128 m at 0.5 m, stroke | 9,025 vertices, 16 pieces | 5.0 / 7.7 ms (922 frames in 5 s) | 0.15 / 0.37 ms (max 0.46 / 0.95) |
  | 64 m at 0.25 m (256 cells), idle | - | 5.2 / 6.4 ms | - |
  | 64 m at 0.25 m, stroke | 36,481 vertices, 49 pieces | 9.7 / 12.0 ms (510 frames in 5 s) | 0.7 / 1.4 ms (max 1.1 / 2.2) |

  Making a ground of 256 cells anew takes 90 ms once (64 pieces); one of 128 cells 22 ms. At the limit the
  worst case, the whole 64 m ground under the brush, keeps about 100 frames a second; a finer or bigger ground
  is refused rather than slowed ("128 m at 0.25 m is 512 cells a side: 256 at most").

  #693 measured it again for the bigger sizes, every row on its build, one run each with no build running
  beside it (the same hooks, falloff 50%, the brush at strength 1 m/s, and VSync off,
  `BF_TEST_SETTINGS=vsync=false`: with it on, the settings' default, a frame waits for the monitor, 5 ms
  here, which floored the idle rows):

  | Ground (all 256 cells a side) | Brush each frame | Frame, whole (median / 95%) | The ground's own work a frame (arena / in all) |
  |---|---|---|---|
  | 64 m at 0.25 m, idle | - | 4.7 / 6.3 ms | - |
  | 64 m at 0.25 m, stroke | 36,481 vertices, 49 pieces | 8.3 / 14.1 ms (473 frames in 5 s) | 0.65 / 1.60 ms (max 1.72 / 3.35) |
  | 128 m at 0.5 m, idle | - | 4.3 / 5.9 ms | - |
  | 128 m at 0.5 m, stroke | 9,025 vertices, 16 pieces | 5.3 / 6.6 ms (811 frames) | 0.16 / 0.48 ms (max 0.75 / 1.09) |
  | 256 m at 1 m, idle | - | 3.7 / 4.6 ms | - |
  | 256 m at 1 m, stroke | 2,209 vertices, 4 pieces | 4.2 / 5.6 ms (1,006 frames) | 0.04 / 0.13 ms (max 0.12 / 0.28) |
  | 512 m at 2 m, idle | - | 4.9 / 5.5 ms | - |
  | 512 m at 2 m, stroke | 529 vertices, 4 pieces | 4.1 / 5.7 ms (996 frames) | 0.01 / 0.10 ms (max 0.05 / 0.30) |
  | 1024 m at 4 m, idle | - | 4.0 / 5.0 ms | - |
  | 1024 m at 4 m, stroke | 121 vertices, 4 pieces | 5.0 / 6.6 ms (869 frames) | 0.00 / 0.10 ms (max 0.03 / 0.27) |
  | 64 m at 0.25 m, Cut's 24 m rings at the pointer (#716's run, not #693's: on its fourth round, whose rings walked as Cut's still do, `rim`; VSync on, other work on the machine, a timer round the two `ring` calls) | 65 spokes of 192 and 96 steps (about 19,000 heights) | 5.7 / 10.8 ms (2,317 frames in 25 s) | the rings 0.74 / 1.24 ms |

  The last row is Cut's and a Fill's begun over a hole (#716): their rings walk out along 65 spokes a frame
  whenever they're picked, the ring at the radius and the inner one, to find where the 3D measure reaches
  them. The sculpting brushes', paint's and Shade's rings, and a Fill's begun on the ground, are the plan
  circle and walk nothing.

  The ground's own work goes by the vertices under the brush, so a stroke at 256 m and up is the cheapest of
  all; the whole frame's medians there (4 to 5 ms) are within what the idle frames vary by from run to run on
  this machine (3.7 to 4.9 ms; VSync on, every idle row was 5.0, the monitor's). The 64 m stroke's 95%, 14.1
  ms, is one run's: VSync on it was 10.2 (8.3 median), and #194's 12.0. With a build running beside, the same
  rows came out 2 to 6 ms higher and are left out. Making the ground anew and a change of the pools grow with
  the reach, not the cells ("Big grounds" below).

* **Big grounds** (#693, the product owner's ask of 2026-12-11, "extend the map sizes beyond 192 for bigger
  maps"; demo-own, the game has no editor):
  * **The sizes**: Size steps through 16, 32, 64, 128, 192, 256, 384, 512, 768 and 1024 m (`SIZES`), and Spacing
    through 0.25, 0.5, 1, 2 and 4 m (`SPACINGS`; the 4 m spacing the product owner's, for the biggest). Within
    the 256 cells a side the finest spacing a size takes is 0.25 m up to 64 m, 0.5 m at 128 m, 1 m at 192 and
    256 m, 2 m at 384 and 512 m and 4 m at 768 and 1024 m, and any coarser one: Size makes the spacing coarser
    where it must, and CREATE LEVEL's Map size row takes 0.5 m or, past 128 m, the finest
    (play_editor_menu.rs `spacing_for`, [menu.md](menu.md) "EDITOR"). **The largest is 1024 m at 4 m**, 256 cells
    a side. A 4 m cell rising a step (0.5 m) is 7 degrees: walked, but a step-high ledge can't be shaped on it.
  * **Why the cap stays at 256 cells**: every size asked for fits within it; a stroke at the new sizes costs
    less than at 64 m at 0.25 m, the worst case before #693 (the table above: the 24 m brush covers 36,481
    vertices at 0.25 m, 2,209 at 1 m, 529 at 2 m and 121 at 4 m); and a raise would pass the map file's limit: a
    256-cell ground with its 8 layers of paint is about 6 MB of map file (play_editor_maps.rs's reckoning, not
    saved again here) and the file is 16 MB at most (`MAX_FILE_BYTES`), so 512 cells would be about 24 MB,
    besides four times the triangles
    (524,288), the pieces drawn (256) and the make. So the pieces needn't be made or reshaped in chunks over
    frames: the make stays one frame, as before.
  * **What grows with the reach**: the arena's index (arena.rs `CELL`, 2 m): a cell wider than 2 m has its two
    triangles indexed in more of its cells (a 4 m cell's in up to 9, a 0.25 m cell's mostly in 1), so the make
    and every copy of the arena cost more at 512 m and up: the make (64 pieces, once: New ground, the first
    stroke, a map's load, CREATE LEVEL) 95 to 118 ms at 64, 128 and 256 m, 136 to 139 ms at 512 m and 148 to 149
    ms at 1024 m (#194: 90 ms); a change of the pools (a pour, Width, Length, Remove pool, their undo:
    `Arena::set_pools` copies the arena) 2.6 to 5.1 ms at 64 m at 0.25 m, 7.1 to 9.6 ms at 512 m at 2 m and 22 to 39 ms at
    1024 m at 4 m (`BF_GROUND_LOG`'s "pools: 1 (in the arena): arena 22.23 ms"), one frame each. A thing placed
    copies the arena too (`Arena::place`), not timed. A stroke reshapes the arena in place (0.00 to 0.04 ms a
    frame at the new sizes).
  * **The test map round it**: on TEST LEVEL the floor's 200 m plane goes on round a bigger ground, as far past
    its edge as the map's own fog for the size ends (`plane_half`: 1024 m, out to 2012 m each way), so the
    checker runs on past the ground into the fog with no gap (Tex run off a 1024 m ground's south edge goes on
    over the plane). The plane's entity is given the new mesh's box (bevy makes an entity's box once, from its
    first mesh: the 200 m plane's box culled the bigger plane whenever the floor's middle was out of view, and
    the first build's Tex ran off onto black). On a created map nothing is round the ground (#674); round TEST LEVEL's the
    arena's flat floor, which has no edge (`Arena::flat_at`), holds a body up.
  * **The fog** grows with the ground on the flat test map, so the whole of a big map can be seen ("The fog",
    "A big ground's fog" below: 512 m, 200 to 800 m; 1024 m, 400 to 1500 m, the camera seeing as far); up to
    192 m it's the test map's 25 to 90 m as before.
  * **For scale**, the game's levels' terrains (levels-*.xml `<Terrain>`: `width` and `length` in blocks of 16
    cells, `h_e023cdc9` the cell in m):

    | Terrain | Levels |
    |---|---|
    | 842 m, 256 cells of 3.29 m | m09_b, m09_c |
    | 768 x 288 m, 384 x 144 cells of 2 m | m07_a, m07_b |
    | 640 m, 128 cells of 5 m | m14_a, m14_b |
    | 608 m, 304 cells of 2 m | m03_a, m03_b, sdm_m03 |
    | 576 x 320 m, 2 m cells | m02_a, m02_b, m02_c |
    | 512 m, 256 cells of 2 m | e16, e40, m01_a, m01_b, m03_c, m08_a, m08_b, sdm_e40 |
    | 512 m, 128 cells of 4 m | e13, m07_c, sdm_e13, sdm_m07 |
    | 512 x 256 m, 2 m cells | m04_a, m04_c |
    | 486 m, 128 cells of 3.8 m | m09_a, m09_x |
    | 456 m, 304 cells of 1.5 m | m05_c, m05_d |
    | 422 m, 256 cells of 1.65 m | e06 |
    | 420 m, 336 cells of 1.25 m | m05_a, m05_x |
    | 256 m, 256 cells of 1 m | e01, e10, e23, sdm_e01, sdm_e10 |
    | 256 m, 128 cells of 2 m | tutorial, e05, e34, m05_b, m05_y, mp3, sdm_e34 |
    | 243 m, 64 cells of 3.8 m | mp2 |
    | 192 m, 96 cells of 2 m | m14_c, m14_d, mp8 |
    | 168 m, 112 cells of 1.5 m | mp4 |
    | 128 m, 64 cells of 2 m | mp1, mp6, mp7, splash_screen |

    So 512 m is a big zone's terrain (e40's, m08's), 768 m m07_a's length, and 1024 m past every level's (m09_b's
    and m09_c's 842 m the biggest); the game's 4 m cells are e13's and m07_c's. Its own grids run to 336 cells a
    side (m05_a) and 384 along one (m07_a), past the editor's 256.
  * **Not done**: the brush's radius stays 0.5 to 24 m (`RADIUS_RANGE`; the rock's brushes 12 m, #714): at 4 m
    a brush under 2 m moves one vertex or none, and shaping a 1024 m ground takes many strokes (a radius that
    grows with the spacing is a follow-up). The pointer meets the ground within 300 m of the camera (play_testtools.rs `PICK_RANGE`):
    the far side of a big ground says "pointer: no ground" until the camera flies nearer (the edit camera up to
    96 m/s, `SPEED_RANGE`). The paint is a weight a vertex, so on a 4 m ground a painted edge blends over 4 m.
    Pool Width + can take a pool past the ground's edge, as before #693.

## The edge of a created map (#674)

A map made with CREATE LEVEL ends at its ground's edge: past it there's nothing, and what goes over it falls
(`src/bin/play_editor_edge.rs`). The product owner's choice in #674: a drop at the edge, not an invisible wall
or a dark floor round it. Demo tooling: the game has no editor, and its levels have no edge of their own (their
terrain runs on behind the mountains, [maps/holes.md](maps/holes.md)), so the rules and the depths are the
demo's, each invented value marked a guess. The same rules hold in a hole the ground tool's Cut brush takes out
of the ground, on any map with the editor's ground (#692, "Cut and Fill" above): `Arena::over_void` is past the
edge or over a hole, `Arena::has_void` a map with either.

* **Where**: the flat test map with a bare floor (#309, play.rs `bare_floor`: CREATE LEVEL, a map file saved
  from one, a level switch onto one) and a ground. Its arena ends at the ground (bf_viewer's arena.rs
  `Arena::set_ground`'s `ends`, `ends_at_ground`; `Arena::edge`, `Arena::past_edge`): the flat floor's plane
  is nowhere (`plane`), so past the edge there's no floor to stand or come down on, no ray meets anything
  there (shots, the crosshair, the camera's wall test, decals) and no face holds a ragdoll; the ground is the
  floor as before. The plane isn't drawn either (`draw_ground` hides the floor's plane, `FloorParts`, while
  a bare map has a ground): with no sky, from above the ground alone on black, and at eye level the ground
  ends with the dark beyond it. With a sky picked (the sky tool, `BF_TEST_SKY`, a map file's `sky`), the void
  shows the lower half of the sky's dome, a flat band of one colour (sdm_e34's tan, mp1's blue, sdm_e13's
  orange) under its horizon at eye level and all round the ground from above, which reads as a floor or a sea
  past the edge: the product owner's choice (2026-12-11) is to leave it so, not to draw black under the
  ground. The ground tool's Remove ground on a bare map gives the whole plane back, drawn and stood
  on, as before #674 (the edge needs a ground). TEST LEVEL with a ground (the plane round it), the plain test
  map (`BF_MAP=flat`) and the levels are as they were.
* **Characters** (play.rs `update_player`'s ground loop): one that walks, runs or is thrown over the edge
  falls, after the ledge grace a ledge gives it (`floor_around`): `floor_y` and the ground loop find the void's floor
  past it (`VOID_FLOOR`, -1000 m, the demo's), so it walks off a ledge (JUMP_FALL) as off any other. It dies
  `DEATH_DEPTH` under the floor's height (20 m, **a guess**: #674's example, about 1.5 s into the fall at
  18 m/s^2; `fell_to_death`): a fall's death (`Cause::fall`, all its hit points and a stamina shield's),
  through the squad's invincibility too (`invincible::deliberately`: out of the world nothing holds it), with
  no blood and no death splash (play_fx.rs `spawn_fx`, `died_falling`: nothing hit it, and nothing is under
  it for the splats). The controlled character's death is any other: the death camera (its pivot stays where it died,
  so the body falls out of its view), the hand-over to the next living member 4 s on, or with nobody left
  the test map's respawn 4 s on, brought onto the ground (below). A falling character's place has the void
  floor's height, its height over it kept apart, as in any fall (play.rs: an airborne character's place is
  its floor's, -999 m here): at its death its place is put where its body went down (`settle_body`, and
  each frame for one killed in the fall there by anything else), so the death camera's 4 s and what goes
  by places after (the squad's sounds, the chatter's gates) have it there; a kill the hit refuses (play.rs
  `take_hit`: a cutscene has the world) isn't a death, and it falls on. The hand-over (FUN_0005cc20's
  50 m) measures a living character where its body is, in the air too, and a dead one at its place
  (play_orders.rs `body_at`): one dead in the fall here has its height in its place already, and on a level
  a dead one's height stays as it died, so its place is where main measured it. A switch to the next member
  after a fall here, or during one, is the near case's: the followers follow the one taken.
* **The AI** doesn't walk off: past the edge there's no floor under its move and its drop probe meets
  nothing, so the demo's stand-ins for its routes hold it at the edge as at any drop
  ([nav/ledge-stop.md](nav/ledge-stop.md): no floor under it, `ledge_ahead`, #539's slide along it). A
  follower whose leader went over stands at the edge running in place; an enemy chasing stops there.
* **Brought onto the ground** (`onto_ground`: the nearest point `INSET` inside the edge, 1 m, the demo's;
  the ground's middle for one narrower than 2 m): F5's spot with the edit camera's pointer out over the void
  with nothing under it (play_editor.rs `fresh_squad`), each formation place round it (play.rs
  `place_in_formation`: a 16 m ground's edge is in the back rank of a formation round the floor's middle), the
  test map's respawn (play_testsquad.rs `fresh`: not into the void it died in), an NPC made from a map file or
  an undo at a place over the void with nothing under it (play_testtools.rs: one put down before the ground was
  made smaller), and one the AI steers found standing past the edge with nothing under it (`put_on_ground`: a
  squad placed before a map file's ground came; in edit mode too, where it moves the NPC's body and not its
  placement, so the file keeps the old place and its load brings it on again). Not one within the ledge grace a ledge holds a body up by (play.rs
  `ledge_grace_of`: Tex's here is 0.32 m): the player can stand that far out, and a member control was taken from there is held there
  as at any ledge (`--test`, the 16 m squad map, `BF_TEST_GOTO=0,-6,0,-8.25 BF_TEST_SELECT=0,4`: "tex AI stop
  (no floor under it) at (-0.07, -8.12) ... held", then on along the edge after Brutus).
* **Things**: a thrown grenade falls on past the edge (its fuse counts from its first contact, so one that
  meets nothing never goes off; one that goes off in the air there blasts where it is, not on the void's
  floor: play_grenade.rs `blast`, and the Energy's bolts), and so does a loose pickup, a dropped gun or a
  used medkit (play_pickups.rs `physics`); one lying at rest past the edge (put down before the ground was
  made smaller, then F5) is set moving and falls.
* **Something hung over the void** (#1022, #1045): scenery can stand past the edge or over a hole, and a made
  map may have most of its floor there. What stands on a piece isn't in the void (`over_nothing`: a floor that
  stands still, `Arena::still_floor_below`, under it or a step up from it): a character there doesn't die for
  how deep it is, a body or a pickup lying there stays, F5 and an NPC put there keep their place (`off_void`),
  and a formation's place off the piece's side comes back toward the leader on it (`beside`) and not onto the
  ground. One that walks off its side falls and dies as past the edge. Before, the squad and the NPCs were
  brought onto the ground from there, and a pickup there never came to rest. Only over the void is a floor
  looked for at all, so nothing changes on a map with none.
  * **A piece the editor moves** is no floor there while it moves, nor in the frame after, as the hummer that
    goes over the edge never is; once it stands still it's one where it is now.
  * **How far down** the floor may be: at any depth for what falls, which lands on it. A pickup or a gun that
    lies still needs it within a step (0.5 m) of its lowest point, so one left over a cut hole, or past the
    edge of a ground made smaller, falls and doesn't hang there over a piece far below. F5's spot, a place in
    the squad's formation and an NPC a map file or an undo makes again need it no more than `PUT_DROP` under the
    place's own height (5 m, **a guess**: the longest drop that hurts nobody): a mate whose place is past the
    edge his leader stands at is brought onto the ground beside him, not put down on a hull 40 m below.
  * **Round a map's start**, where no leader is the formation's origin (Shift+F5 and a respawn on a map with no
    start points), a place looks for its floor from the floor's height, as `stand_y` does there: a plate that
    stands up to a step over the floor, past the edge or over a hole, is no floor to it, and the mate goes onto
    the ground. Looked for from a step higher he stayed on the plate's column and fell out of the world.
  * **Deep under a holed ground** (#1045): a piece down there holds what stands on it beside a hole as under
    one (`held_up`), so one standing there isn't in the void for its depth.
  * **Out of the world isn't a floor** (#1045): a hummer that fell under -500 m stops there with its collision,
    and the editor parks the level's objects it deletes 1000 m down. Neither is a floor to anyone falling in
    that column, though its top may be above -500 m (`still_floor_below` leaves out floors under the world's
    and everything of a thing whose origin is under it).
  * **A save keeps the place**: an NPC made from a map file or by an undo keeps its saved place in its listing
    wherever it has to stand for now, as an object does, so a save has it there still even when what it stood
    on is missing.
* **Taken out**: a grenade, a loose pickup or a gun under `OUT_OF_WORLD` (-500 m, the game's 0x3a5524:
  FUN_00157c40 refuses an object under it; about 10 s of fall) goes (`fallen_out`: the grenade with no
  blast, play_grenade.rs `fly_grenades`; a pickup or gun despawned by `take_pickups`, `Pickups::fallen`, as
  `physics` has no commands). A body sooner: once its ragdoll's root is `BODY_DEPTH` under the floor (100 m,
  **a guess**; about 4 s after a death 20 m down) it's taken out as a vaporised body is
  (`take_out_fallen_body`, `Player::vaporised`: no ragdoll, the model hidden). Each goes by its depth alone,
  wherever it has drifted: on a created map only what went over the edge gets that deep (the ground's pits
  are 25 m deep at most). The game's -500 m isn't a body's (FUN_00157c40 leaves a dead character out, whose
  vanish timer takes it, FUN_00115d50), and the demo's ragdoll slows down in a long fall: a body took
  minutes to get there (at -340 m a minute after its death). Until then a body's floor past the edge is the
  void's (`void_under`, play_ragdoll.rs `floor_under`; its own fallback was the floor it died over), so one
  killed on the ground and thrown over the edge makes no thud in the air.
* **The hummer** (#662, the object tool's "Vehicles" above, which puts one on a created map): driven off the edge it
  falls, and **its riders with it**; into a hole in the ground too (#692). Gone over the edge (`gone_over`: its origin
  in the void, past the edge or over a hole, `in_void`) it takes everyone in it
  down (`down_with`): the riders in their seats, who die there `DEATH_DEPTH` under the floor as anyone gone over the
  edge (play_vehicle_riders.rs `seat`, `fell_to_death`), and the driver's hidden body, put beside it in the air
  each frame (play_vehicles.rs `ride_along`), which the ground loop kills there, ending the ride (`End::Dead`): the
  death camera, and with nobody left the test map's respawn on the ground 4 s on. A rider getting out there, dead or
  alive, comes out beside its seat in the air (play_vehicle_riders.rs `get_out`, `in_the_air`), a dead one going on
  at the hummer's speed at its seat. A rider the hummer throws out as it noses over or rolls (#668: 80 degrees or
  more) lies limp falling with its place at its body, doesn't get up on the void's floor (play_ragdoll.rs
  `floor_at_root` is `VOID_FLOOR` there: the product owner's note on #674), and dies `DEATH_DEPTH` under the floor
  (`place_thrown`). Those it carries die at the floor's line whatever their `fall_from` (#692's death line under
  where a fall began, `death_line`): a seat's and the ride's teleport each frame (`testtools::teleport`, a standing
  start) set it at the seat, so the line went down with the hummer and they died 520 m down as the ride ended
  (#692's review). One it lets go of in the void, a rider put out in the air (thrown, or on its feet: a Move To
  while it falls, the driver's body dead first, the ride's end) or the driver's body left where it was parked or
  set down at the end (a controlled rider comes out where that body is), keeps that line, and one on its feet is
  set falling where it got out, from rest (`let_go`: JUMP_FALL over the void's floor, as off a ledge). Before
  #692's review the teleport left it standing there: over the void the ground loop's walk-off began its fall
  where it stood (it died 20 m under that); one the AI steers deep under the ground beside a hole (its spot
  0.7 m past the side of a hummer in a narrow hole) was held there by the AI's hold (no floor under it) and
  lived on under the ground, and one past the edge was put back on the ground (`put_on_ground`) and lived
  (main's #662 too: a Move To mid-fall). Before, the driver's body stayed on the last ground the hummer was over and every rider was set
  down there: the ride went on until the hummer left the world 500 m down (play_driving.rs `OUT_OF_WORLD`, #555,
  `End::Gone`), and they all got out at the edge alive. The empty hummer still falls on to -500 m, where it's driven
  no more. A level's hummers are as they were: no level ends at its ground.
* **Saving and loading**: nothing new in the file: a map's `"bare": true` and its ground make the edge ("The
  file", below), so a reload has the same one. A load makes the pieces before the people and the objects
  ("Saving and loading a map", #1045), so a guard or a pickup saved on one over the void stays there.
* **The schedule**: no systems of its own. The edge's rules are called from the systems that move each thing
  (a system added to `Update` can move unrelated ones, [testtools/captures.md](testtools/captures.md)), so
  every other map's frames are as before ("Verified").
* **Not done**: the void's look has nothing of the game's to match (black, or the sky's lower half: "Where",
  above). A placed object, breakable or piece of scenery left past the edge by a smaller ground hangs there
  (only loose pickups and guns fall). A follower held at the edge runs in place (#539's hold, as at any
  drop). While a living character falls past the edge (the second and a half to its death) its place's
  height is the void floor's, and what goes by places has it 1000 m off: a follower's log has its leader
  999 m off (`BF_FOLLOW_LOG`: "its leader beyond d0; its leader 999.0 m off"); the squad's and the NPCs'
  sounds, which go by the distance between a member's place and the player's (play.rs `play_sounds`), are
  at their quietest (the distance factor's 0.15) while either of them is the one falling; and the chatter's
  gate (play_chatter.rs `distance`) refuses a line whose block is cut beyond 45 m, steps one stepped beyond
  15 m a priority down, and starts a speaker's voice at its quietest. From its death its place is its body's
  (`settle_body`, above).

## Caves: the volume ground (#714)

The same Ground tool (B; the rock in `src/bin/play_editor_volume.rs`, its faces' marching cubes in
`src/bin/play_editor_cubes.rs`, the two brushes in `src/bin/play_editor_ground.rs`, its collision in bf_viewer's
`src/arena.rs`): dig a cave into the ground, a tunnel through a hill and a chamber in it with the rock kept over
them, that the squad walks into and out of; and fill it again. Part 1 of the caves epic #653 (its parts 1 and 2:
the volume ground, and its collision for the characters, the grenades and the camera). Demo tooling: the game's
ground is a height field and the game has no editor, so the sizes, the rules and the look are the demo's: the
choices below.

* **The rows**: under "Caves", after Cut and Fill: Carve ("a cave into the rock") and Fill rock ("the rock put back,
  or more"; the hooks' `carve` and `rock`). Their note has the radius, the falloff and the strength ("Carve: radius
  1.9 m, falloff 50%, 8.00 m/s"), and the ground's counts the cells the rock has ("Ground 64 m at 0.5 m (128 cells a
  side, 944 of rock)"). The sculpting brushes' buttons, wheel and limits (strength 0.25 to 8 m/s), but the radius
  goes to **12 m** (0.5 to 12, `ROCK_RADIUS`; the heights brushes' 24 m): the PO's choice, for the frame time ("Its
  cost" below). A larger radius kept from a heights brush shows and acts as 12 m (`radius_of`: the note, the ball,
  the stroke; "Brush: Carve (radius 12.0 m: Carve's and Fill rock's most)"), Radius - / + step from the 12 m shown
  ("Brush radius 12.0 m (Carve's and Fill rock's most)" at the top), the hooks' `carve` and `rock` hold theirs to
  it, and a heights brush picked again has its own back if it wasn't changed meanwhile
  (`the_rock_brushes_go_to_12_m`). A cyan ball marks the brush in place of the rings (`editor_volume::mark`): the
  ball it takes out or puts in.
* **The brushes** (`editor_volume::brush`): the left button held in the world digs where the pointer meets the
  ground or the rock (the arena's faces: held there, it goes on in as the rock goes), each frame: each sample within
  the radius (and the blend) moves toward the rock as the stroke began without the brush's ball (Carve) or with it
  (Fill rock), the two blended over half the radius times the falloff (a smooth minimum: the mouth of a cave is
  rounded, by about a quarter of that width; none with no falloff), at most the strength (m/s) a second. A stroke's
  balls come out as one shape: held still the brush takes its ball out and no more. The blend is taken against the
  rock as the stroke began, not as the frame before left it: taken against the last frame it ate on into the rock as
  the ball came near (the first build's tunnel floor 0.2 m under its 1.9 m ball, a chamber's 0.75 m under its 3 m
  one; `a_stroke_takes_its_balls_out_and_no_more`). A step a stroke, in the one history: "Carved: 91 frames, 36
  chunks of the rock changed, 876 cells of rock (undo 3 / redo 0)", "Filled with rock: ...", "Undid the carving",
  "Redid the rock filling" (`Change::Rock`: the chunks it changed, before and after; a chunk's samples are shared
  with the ground until a brush changes them, so a step holds only its own chunks).
* **The rock** (`Volume`, in the ground's `Shape`): a grid of samples over the whole ground (`Grid`), **0.5 m apart**
  (`STEP`; the ground's spacing where that's finer, 0.25 m; on #693's grounds of 1 to 4 m a cell has 2 to 8 steps
  a side), a sample column on each of the ground's vertices, from 1 m under the ground's lowest (25 m under the
  floor, `DEPTH_RANGE`) to 1 m over its highest (50 m over: `MARGIN`, 2 layers no brush changes, so the rock has a
  bottom and the air a top). A sample's value is how far it is into the rock (m: over 0 rock, 0 or under air).
  Where no brush has been a sample follows the heights (the ground's top over its column, less its height: the
  rock is the ground's), so only the samples a brush changed are kept, in **chunks of 8 a side** (`SIDE`, 4 m; NaN
  for a sample that follows the heights). The faces take a following sample's value whole (`under_top`); the
  brushes take it held within 2 m (`follows`, `REACH`, 4 steps), and keep theirs within that. A brush changes the
  samples its ball and blend come within 1 m of (`BAND`, 2 steps: those a step either way of the new surface's
  corners, which its lighting is taken from) and no further. Why 0.5 m: STEP_UP's step, about a body's 0.4 m
  radius, a 3 m tunnel six samples across, and a frame's work a few chunks; 0.25 m would be eight times the
  samples and faces for what a character can't tell apart.
* **The seam** (the rule; `Shape::taken`): **the volume takes over whole cells of the ground**. A cell is the
  volume's once a brush has changed a sample on its square (its sides and corners too) and it isn't a hole (#692).
  There the volume's faces are drawn and met, and the heights' two triangles aren't (arena.rs `take_cells`, as a
  hole's; play_editor_ground.rs `chunk_indices`, play_editor_paint.rs `paint_of`). On a side between a taken cell
  and one that isn't no sample was changed (the side is on the other cell's square too), so the samples there
  follow the heights and the rock's surface crosses that side on the heights' own edge: down each sample column at
  the vertex's height, and between them on the edge's straight line, at any slope (the faces take those samples'
  values whole, `under_top`). The two meet with no gap and no overlap (the volume's corners along the edge are on
  it: T junctions, not gaps; `the_seam_is_the_heights_edge`, and on a 12 m cliff over four cells,
  `the_seam_is_the_heights_edge_in_a_cliff`). #714's first build held those values within 2 m: on a hillside
  steeper than 76 degrees the crossing between two columns was off the edge, by up to half a step on a tall cliff,
  and the tester's mesa (Set height 12 m, falloff 0, caves carved into its side) showed the sky through the seam
  from the side (its frames 210, 219, 236; none since, the same views). The heights
  brushes leave the corners of a taken cell alone (`Shape::frozen`), so the seam holds there; Cut leaves a taken cell
  whole (its rock has no hole); a hole's side of a taken cell is open, as a hole's rim is.
* **Its faces** (`chunk_faces`; play_editor_cubes.rs, marching cubes: no meshing crate is in Cargo.lock, and the
  method is short enough to own): made a chunk at a time, its cubes over taken cells alone, so a brush's frame
  makes again only the chunks round the samples it changed and those over the cells it took or gave back
  (`settle`). The table is made once, from the cube's faces: each face's segments between its crossed edges, a
  face with its two rock corners across from each other keeping them apart (the same on both sides of the face, so
  two cubes meet with no crack), each segment run with the air on its left; a loop of 3 corners is a triangle, 4
  two, more a fan round their middle. A face's corners are where the samples' line crosses 0 along the cube's
  edges, the same bits from either cube (the chunks meet with no crack), its normals the samples' gradient (lit
  smooth). Only a face with two corners at one place is left out, so the faces close round the rock to the bit
  (`a_ball_is_closed_and_faced_out`).
* **The look**: the flat floor's checkered material, as the ground's: its texture laid on from above (x, z, the
  ground's 2 m squares) wherever no brush changed a sample of a face's cube (`RockFace::heights`: the heights' own
  top over a tunnel and round a cave's mouth, laid on as the heights' cells beside it however steep) and where a
  face the brush made is within 70 degrees of level, facing up or down (`FROM_ABOVE`: its corners' normals' y 0.35
  or more either way); else from the side it faces most, as a cave's walls. So the texture changes at the mouth's
  rim (about a metre round it, where the brush reshaped the hillside), not at the taken cells' edge: the first
  build laid every face steeper than 60 degrees on from the side, which showed a box of side-laid squares round a
  mouth in a steep hillside (the taken cells), and 70 degrees for all of them still did on the recipe's hill,
  steeper than that. Lit by the floor's lights and in their shadows as the ground outside: inside a hill a cave is
  dark (its light is part 4). The mouth's rim is soft (the samples' gradient across it). On a cliff the heights'
  own cells have their texture from above, drawn down the cliff in streaks, beside the brush's faces round a mouth
  laid on from the side in squares (the tester's mesa): the two lit alike, the texture not; part 3's paint is where
  the two would meet.
* **Collision** (arena.rs `shape_volume`): each chunk's faces are terrain of the ground's material (0) in the floor's
  arena, a body a chunk (with room for a remesh that grows: `Slots`), **met from the air's side alone** (`Tri::volume`,
  their winding): a cave's floor is a floor, its walls walls and its ceiling a ceiling to a character's sweep (the
  arena's `WallSection`: a ceiling under the head stops a body), and the shots, decals, the crosshair's and the AI's
  sight rays and the camera's wall test meet its faces as the ground's.
  * **Characters**: a character put down over the rock (play.rs `stand_y`: BF_TEST_GOTO's start, a formation's
    place, F5's spot) stands on the floor under it where its height is in a cave's air (arena.rs `in_rock`: the
    nearest face of the rock over it faces down, or none is over it), or on the rock's face too steep to stand on
    under it where that's higher (`Arena::slope_below`, which leaves out a ceiling: a tunnel's curved side by its
    floor, which it slides down as on the heights' steep face); else on the rock's top. Where its height is in the
    rock but STEP_UP (0.5 m) over it is in the air, the same from there. A squad mate's place round a leader in a
    tunnel is half its formation's spot off him (`place_in_formation`), which can be in the tunnel's wall or past
    the rock's cells, in the hill the tunnel goes through (the cells taken round the recipe's 1.9 m tunnel end 3.5
    m from its axis, its 3 m chamber's 5 m from its middle): with its height and STEP_UP over it both buried and the
    leader's place not, it's brought toward him to the first of eight points on the way that isn't (`into_cave`),
    stood there and pushed out of the wall. Buried is in the rock (`in_rock`) over its cells, and, with the leader
    in a cave (over the rock's cells and under its top there), under the terrain's top (`Arena::ground`) past them;
    with the leader in the open (at a hill's foot, on its top) a place past the rock's cells stands on the hill as
    on the heights, and a map without rock places its squad as before. Without these a place in the wall stood on
    the rock's top: #714's review found Flint on the hill over a 1.9 m tunnel (y 6.95) after F5 in its middle at x
    -6 and 0, facing along it, his place 1.75 m to the side; now on the tunnel's side by its floor (y -0.41) and
    the squad all in the tunnel. Its second review found the rock's cells alone not enough: facing across the
    tunnel (yaw 0) F5 put Flint 4 m to the side, past the cells, on the hill (-4.25, 6.95, -20.25) and Hawk 5.75 m
    (-6.80, 6.95, -22.00); in the chamber Hawk the same, and the squad menu's Flint and Hawk put back round the
    leader there too. Now they're in the tunnel by its floor (Flint -5.24, -0.41, -17.40; Hawk -6.16, -0.41,
    -17.40), Hawk in the chamber (-0.30, 0.05, -18.30).
  * **A jump under the rock** (play.rs `under_rock`): a body's rise in the air stops under the rock over it, its
    top (the head's height, or BODY_HEIGHT, and HEAD_ROOM over it: 0.1 m, a guess) under the lowest face a ray up
    meets at its axis and four points round it at its radius (`editor_volume::ceiling_over`, from the body's middle).
    Its upward speed is kept, as the game's step keeps it (FUN_0012cd10: the sweep FUN_00153810 stops the move
    before a face and nothing feeds that back to the speed, which gravity alone takes; a step blocked in the air
    ends the fall only under -5 m/s), so it stays under the ceiling until its speed has run out and falls: a
    standing jump in a 2.6 m tunnel holds the feet at 0.43 m for about 0.35 s. Without it the jump took Tex's head
    0.6 m into the rock, the follow camera with it (the void on screen), and his head into a test map thing over the
    hill, whose solid took him out 1.1 m to the side in a frame (`out_of_rocks`). On the heights and the levels
    `ceiling_over` meets nothing (no volume ground) and a rise is as before.
  * **On a ground with a hole** a cave isn't the void (play_editor_edge.rs `deep_at`, `under_terrain`): deep under
    the ground's top is the void only where the point is in the rock and UNDER_GROUND (0.5 m) over it too (the first
    build asked the second alone: a point just under a cave's ceiling was in the void, and an Energy grenade going
    off there let its bolts go at its own height); one in a cave falls to its floor, or to its steep side where
    that's higher (`slope_below`).
  * **Grenades** (play_grenade.rs `into_rock`, arena.rs `ray_rock`): a step that meets a face of the rock from the
    air's side is put the grenade's radius off it and bounces off it as off a slope (on a level face, the floor's
    rule). The floor's check looks for a floor under the grenade's height alone and the walls' push leaves out
    ceilings and floors, so without it a grenade thrown up in a chamber went on into the rock over it, and the
    first fix's (walls and ceilings only) let one that came down a chamber's wall roll on into the bowl's rising
    side.
  * **The camera**: the follow camera's wall test meets the faces as the ground's, so in a tunnel it stays inside,
    behind the leader. Its eye is held EYE_ROOM (0.15 m: over the 0.1 m near plane) under the rock over it
    (play_camera.rs `under_rock`: a ray up from the body's middle height under the eye), on every path, the cut
    frames' too, where EYE_ROOM over the eye is in the rock (`Arena::in_rock`): a jump under a low ceiling raises
    the pivot (the head) toward it and the eye with it, which took the eye into the rock before. An eye in the air
    is left alone: under an eye over a hill the ray can start under a tunnel in it (in the rock under it or in it:
    a character at the hill's foot, the eye behind him over the hill) and meet its ceiling, which pulled the eye
    down into the tunnel (#714's second review; `the_eye_is_held_under_the_rock_alone`). The editor's flight
    from the edit camera to the follow camera at F5 (play_editor.rs, 0.75 s, a straight line) can pass through
    the rock: two frames of the void on the way into the recipe's low tunnel (as through any hill on the way).
* **Undo**: a stroke is a step (above); New ground and Remove ground take the rock with the ground (`Change::Remade`).
* **Its schedule**: no systems of its own. `draw_ground` settles the rock after the ground (`editor_volume::settle`:
  the cells it took in the arena, the chunks' faces drawn and put in the arena). A frame with more than 48 chunks
  to make again (`ALONE`), and a brush's frame over more than 512 (`BRUSH_ALONE`, a ball of about 12 m and more),
  shares them out on up to 8 threads (`THREADS`, `each`), each taking the next chunk; the results are put in in the
  chunks' order, the same as on one thread (`faces_on_threads_are_the_same`, `work_on_threads_comes_back_in_order`),
  so captures repeat.
* **Its cost** (the cost run in "Verified" below: a 64 m ground at 0.5 m with a 12 m hill; `BF_GROUND_LOG`'s times
  and `BF_FRAME_TIME_LOG`'s frames, VSync off, no capture, on the i5-13600KF with other agents' builds and demos
  running, so runs differ by a few ms): a 2 m ball taken along a line through the hill, the brush 0.05-0.4 ms and
  the settling 1.1-3.0 ms a step (up to 86 chunks made again); an 8 m ball held, the brush 0.5-1.4 ms and the
  settling 3.5-7 ms (up to 720 chunks: the faces up to 3 ms, the arena up to 5), the frames 6-9 ms (median) and
  11-20 ms (95%). The largest ball, **12 m** (`ROCK_RADIUS`), held 1.5 s: the brush 1.2-1.7 ms a step and the
  settling 2.5-10 ms (median; at most 12-18 ms: up to 2,000 chunks made again and 100-160 changed in the arena, the
  faces up to 3-13 ms, the arena up to 9-12 ms), 26 to 42 steps in the 1.5 s. Against the 24 m ball it was capped
  from (the same recipe on #714's first build):

  | Ball held 1.5 s | Frames, whole (median / 95% / most) | The rock's settling a step (median / most) | Chunks made again (most) |
  |---|---|---|---|
  | 12 m (the cap) | 6.1-9.5 / 15-22 / 20-36 ms (eight runs; the 36 ms one's idle frames 6.8 ms against 4.9-6.1) | 2.5-10 / 12-18 ms | 2,000 |
  | 24 m (before it) | 8.0-14 / 33-61 / 40-95 ms (four runs; the tester's two: 9 / 40 / 48-58 ms) | 6-40 / 30-71 ms | 5,120 |

  A step that changes samples settles the rock. In one run the 24 m ball's took about 40 ms a frame for its first
  nine steps and 15-25 ms after, to the end of the hold (its deep samples have 4 m to go, held at 2 m either way; the first
  build's note here, "nothing once its samples have come to the ball", was wrong: the tester's frames were 40 ms
  and more for the whole hold); the 12 m ball's, 15-23 ms. The arena's part is on one thread (each changed chunk's
  old faces out of the cells' index and its new ones in, a cell's list kept in order) and grows with the ball's
  surface. **The cap is the PO's choice for the frame time** (#714's review): Carve and Fill rock stop at 12 m, the
  heights brushes keep their 24 m.
* **Not done** (#653's other parts): its paint (part 3: a taken cell shows the checker, the paint's layers aren't
  drawn on it, and nor is #705's Shade, a layer of the paint: the rock's faces and the cells it took round a
  mouth aren't darkened by it; play_editor_paint.rs `paint_of`, `Shape::shown`), its light and shadows inside
  (part 4: lit as the ground outside, dark in a hill's shadow), the AI's routes through it (part 5: the squad
  follows and the AI walks in by the stand-ins for its routes, which know nothing of caves), and the map file
  (part 6: #188's file has the heights, the paint and the holes; a saved map loses its rock, a loaded one has
  none). A save of a ground with rock says so on the status bar, "Saved map "cave test" (its caves aren't saved
  yet)", and in the log, "map file: "cave test" saved without its caves: the file has no rock yet (#653's part
  6)" (play_editor_maps.rs). What a stroke buries or leaves in the air stays where it is, as for a cut (#692). The
  heights brushes don't move a taken cell's corners: a hill with a cave in it is reshaped with Carve and Fill rock
  there.
* **Limits**: a sample's value where no brush has been is its height under the heights' top, straight up or down;
  the brushes take it held within 2 m (`follows`, REACH) and change the samples their ball and blend come within
  1 m of (BAND): those cells are taken (more than the ball's), and on a hillside steeper than 70 degrees a face
  whose cube has such a sample is the brush's and laid on from the side (the bands of side-laid squares round a
  mouth, about a metre wide). In that band, outside the ball and its blend, where the hillside should be as it was,
  a changed sample's value (the rock's held at 2 m, mixed with the ball's distance straight through the rock) moves
  the face between it and an unchanged one off the heights' surface: on hillsides of 63, 76, 80.5 and 85 degrees by
  at most 1, 5.5, 10 and 12 cm across (0.02, 0.22, 0.6 and 1.4 m measured up or down), the most nearest the mouth
  (a test of play_editor_volume.rs's made for #714's review, not kept). The first build's band reached 2 m past the
  ball and its blend (434, 782, 675 and 791 such corners on those four hillsides; now 326, 338, 300 and 311); the
  most is as it was. The seam itself is on the heights' edge at any slope ("The seam"). The switch from above to the
  side is each face's own, so a mouth's rim shows the two in steps (part 3's paint is where they'd blend).

## Painting the ground (#195)

The same Ground tool (B; the textures, their looks and the layers' drawing in `src/bin/play_editor_paint.rs`,
the brush and the layers in `src/bin/play_editor_ground.rs`, the levels' textures read by bf_viewer's
`src/bf/grounds.rs`): paint the sculpted ground with any ground texture the game's levels use. Demo tooling:
the game has no editor. The textures, how each is laid on, and how layers blend are the game's levels';
the list, the brush and the limits are the demo's.

* **The rows**: after the brushes, Erase under "Paint" ("back to the floor") and Shade ("darker, the baked
  light": #705, "Indoor light and the shade" below), then every level of the game's
  list that has terrain, a heading each ("e34  Ripe for Plunder"), its terrain's textures under it: its ground
  first, then its layers in their order, each by its colour texture's name (h_fc7b2b42), the layer it is
  there ("ground", "layer 3") and its picture, the texture itself (its 128-texel level in the grid, made
  small for the list; `Thumb::Made`). 139 textures from 50 levels, 145 rows with the brushes and Erase (147
  since #692's Cut and Fill, which put the rows after the brushes two further down, and 148 since #705's
  Shade, one more before the textures). The
  search finds a texture by its name, its material's hash or its level. The pick is what the left button
  does: a brush sculpts, Erase erases, a texture paints ("Paint: e34 h_1b752b97 (layer 3, a repeat every
  15.4 m)"). The notes: "Paint e34 h_1b752b97: radius 4.0 m, falloff 50%, 1.00 a second", the ground with
  how many textures are on it ("Ground 64 m at 0.5 m (128 cells a side), 3 textures"), and what's under way
  ("listing every level's ground textures...", "loading e34's textures..."). With a texture, Erase or Shade
  picked, eleven buttons: Set height's two are sculpting's alone, and Strength - / + set the paint's strength (x1.5,
  0.1-8 a second, 1 at first); radius and falloff are the brush's, shared with sculpting.
* **The list** (`grounds::scan_all`): read the first time it's wanted (the tool opened, a hook's texture, a
  layer to draw), once a session, from every level's archive on up to 8 threads: each level's `<Terrain>`
  mesh's geosets (level.rs `terrain_geosets`, as `Level::load` reads them), the ground's and each layer's
  material and colour texture, that texture's 128-texel level for the picture, and the plane its uv lies on
  (`GroundTexture::uv`: a least-squares fit of the layer's vertices' uv to their x and z, which gives the
  texture's scale, its turn and mirroring and its offset). The fit misses by under 2 in uv on most layers;
  sdm_e13's ground by about 30 (its uv isn't one plane). 0.8-0.9 s on this machine.
* **Drawing a texture** (`Game::load_ground`): its materials and textures come from its own level's archive,
  read on a thread when it's picked or a layer names it (e34's 8.4 MB of textures in 0.07 s), one archive
  held at a time (the last read, as the scenery tool holds its pieces'); each texture's look is made once a
  session (0.6-2.3 ms). Under `BF_CAPTURE` the list and the archive are read in the frame that wants them, so
  a capture of the paint repeats.
* **Painting** (`stroke_paint`): the left button held in the world paints where the pointer meets the ground, every
  frame (the cyan rings show the brush, as for sculpting; with no ground yet a stroke makes one first). Every
  vertex within the radius, the ground's edge included, takes more of the texture at the brush's weight (the
  strength a second at the full weight, up to all of it) and loses as much of each texture painted after it,
  so what's painted shows over what was; those before it keep theirs. Erase takes as much off every texture,
  and off the shade (#705, "Indoor light and the shade" below), back to the floor's checker. A hole's vertices (#692: a corner of cut cells only) aren't painted or erased,
  and a cell cut out shows no paint, so a stroke across a hole paints up to its rim; Fill puts its cells back
  with the paint their corners had.
* **The layers** (`Layer`): each texture painted is a layer of the ground, a weight at each vertex (0 to 1), in
  the order first painted, as a level's terrain is its ground and its layers in their file's order, each
  blended over the ones before by its mask. A stroke with a new texture adds a layer on top; one a stroke
  leaves with no paint is taken off when it ends. 8 at most (the levels have 1 to 5, e34 5): "8 textures on
  the ground at most: erase one's paint to paint another".
* **The look** (`look`, `draw_paint`): each layer is a mesh over the ground's cells with its paint at a
  corner, in the ground's 32-cell pieces, each vertex's alpha its weight (a level's mask is sampled at its
  vertices too), blended over the checker and the layers before it in their order. The layer's material is
  as `spawn_level` makes a terrain layer's where there's no baked light map: lit by the map's lights through
  the ground's normals, white for its tint (a level's terrain lights tint it; the flat map has none), its
  colour mixed with its detail within its fade distance of the eye (`level_scene::mix_detail`: the game's c20
  from the terrain material's begin, FUN_00090f50), no bump map (`spawn_level` lights one only over a baked
  light map), laid on as its level lays it (`GroundTexture::uv`; e34's ground painted round e34's start spot
  has the same pattern at the same scale, turn and place as e34's own ground there). Sorted before every
  other see-through thing and depth-biased 10 a layer, as `spawn_level` draws its layers
  (`TERRAIN_LAYER_SORT`), all 0.02 m over the ground (`spawn_level` lifts each further layer 0.02 m more; a
  blended mesh writes no depth, so that adds nothing to their order and would put the eighth 0.16 m up, over
  the feet of what stands on it). Casting no shadow, as the terrain's layers don't; the ground's shadows and
  the decals fall on them. Sculpting under paint carries it with the heights.
* **Lighting** (the ticket's "as the demo lights terrain, and #181 if that has landed"): #181 is still open,
  so it is the demo's lighting of terrain without a baked light map, above. The review's tester measured the
  painted ground at about 1.4 times as bright as the level's own and redder (the levels' terrain is dimmed and
  tinted by their baked light and terrain hue, which the flat map hasn't): accepted until #181.
* **Undo** (the selection's history, #187): a paint stroke is one step when it ends (`Change::Paint`: the
  layers over the vertices it painted, before and after, a layer it began or took off included), in the one
  history with the sculpting and the selection's edits: "Painted: 47 frames, 2 textures on the ground (undo 3
  / redo 0)", "Undid the painting (undo 2 / redo 1)". A ground made anew or removed takes its paint with it,
  and its undo brings it back.
* **Its data**: `Shape` holds the layers, each its texture (`PaintKey`: the level's zone and the layer's
  material hash) and its weights: plain data with the heights, saved and loaded with them in #188's map file. A
  layer whose texture can't be drawn (its level's archive unreadable, or a texture the list hasn't: a stale key,
  as a loaded map's may be) keeps its paint and isn't drawn; a stale key is passed over alone, the level's other textures still drawn
  (`Painter::unknown`: it marked the whole level failed before, #194's review).
* **What's made again** (`Ground::redraw`): a paint stroke's frame makes again only the colours and triangles
  of the layers it changed, over the pieces round the vertices it changed (`Painted`: the box and the layers,
  a bit each); a sculpting stroke's frame every layer's pieces round it, each piece's vertices worked out
  once for all its layers; a layer added or taken off, or a texture's look coming in, all of it.
* **The frame time** (as "The ground" above measures it: `BF_FRAME_TIME_LOG=1` with no capture, the debug
  build, the window in the background; the 256-cell limit, 64 m at 0.25 m, the biggest brush, 24 m, held at the
  middle; eight layers each painted there for 1 s at 8 a second, falloff 50%):

  | What | The brush each frame | Frame, whole (median / 95%) | The paint's drawing a frame (median / 95%, max) |
  |---|---|---|---|
  | eight layers, idle | - | 5.1 / 7.6 ms | - |
  | painting the eighth (a new layer) | 36,481 vertices, 36 pieces of 1 layer | 10.8 / 13.1 ms (92 frames in 1 s) | 0.9 / 1.3 ms (max 9.7, the frame it began: all made again) |
  | painting the third of the eight (it and the five after it change) | 36,481 vertices, up to 216 pieces | 11.4 / 15.1 ms (422 frames in 5 s) | 3.2 / 4.2 ms (max 5.0) |
  | erasing all eight | 36,481 vertices, up to 228 pieces | 6.6 / 8.6 ms (411 frames in 3 s) | 0.5 / 3.6 ms (max 4.4) |
  | sculpting under the eight (Raise, 1 m/s) | 36,481 vertices, 49 pieces of ground, 288 of paint | 20.5 / 29.0 ms (231 frames in 5 s) | 7.9 / 9.5 ms (max 12.9) |

  The worst case, sculpting the whole of a 256-cell ground's middle under eight layers of paint, keeps about
  50 frames a second here; the review's tester measured it at 26 / 34 ms (median / 95%), about 38 frames a
  second, on its own run (accepted). Painting, 65 to 90. The first build made every layer's pieces anew each frame of a
  paint stroke: painting the eighth layer took 23.0 / 27.9 ms a frame, 11.5 of it the paint's drawing.

  On a 512 m ground at 2 m (#693, "Big grounds" above; the same brush and steps, eight layers painted in turn
  at the middle, then the third of them again for 5 s), the brush covers 529 vertices a frame and the paint's
  drawing takes 0.09 to 0.11 ms a frame (median; 95% 0.14 to 0.16 ms, at most 2.0 ms, as a layer's first
  frame makes it), 0.10 / 0.58 ms painting the third of the eight. A build ran beside that run, so its whole
  frames (5.2 to 6.5 ms median) aren't the table's; sculpting under the eight wasn't timed there.

## Pools (#186)

The same Ground tool (B; the liquids, the pools' volumes and their drawing in `src/bin/play_editor_pools.rs`,
the pool edits in `src/bin/play_editor_ground.rs`, the levels' liquids read by bf_viewer's
`src/bf/liquids.rs`): pour pools of any liquid the game's levels use on the flat test map's ground. Demo
tooling: the game has no editor. The liquids, their surfaces and what they do to whoever is in them are the
levels' own, through the same code as a level's liquids ([levels/liquids-and-characters.md](levels/liquids-and-characters.md),
[levels/what-a-liquid-plays.md](levels/what-a-liquid-plays.md)); the shapes, the sizes, the dig and the limits
are the demo's.

* **The rows**: under "Liquids", after the brushes: each liquid a level places (its `water-lava-flow-object`s'
  liquid types), by its kind (the LT_ names, 0x3be754: swamp water, lava, ocean water, sludge, toxic waste,
  chloride), its first level in the game's list and how many more place the same liquid ("sdm_e10 and 7
  more"), with a picture of its surface's first texture (its 128-texel level). The same liquid: the same
  surface material and the same type (its damage, effects and sounds), and for a water its surface at the same
  height in its model (`same`): the 83 liquid types of 36 levels make 15 rows. The search finds one by its
  kind, its levels, their titles or its type's hash. The pick is what a drag does: "Pour lava of sdm_e13: drag
  on the ground to mark a pool out".
* **The list** (`liquids::scan_all`): read the first time it's wanted (the tool opened, a hook's liquid, a pool
  to draw), once a session, from every level's archive on threads as the ground textures' are
  (`grounds::scan_each`): each liquid object's type (bf/character.rs `LiquidType`, `Game::add_liquid_types` as
  a level's load reads them), its surface's material and first texture, the plane its uv lies on
  (`LiquidKind::uv`, fitted as a ground texture's) and its surface's height in its model
  (`LiquidKind::model_height`: a water's ramp coordinate). 0.7 s on this machine; under `BF_CAPTURE` in the
  frame that wants it.
* **Pouring** (`pour`): with a liquid picked, the left button dragged over the ground marks a pool out, the
  box from where it went down to where it came up (round: the ellipse in that box, Round's choice for the
  next pool), its outline drawn on the ground in the brush's cyan while it's dragged. Its surface is at the
  lowest point of the ground round its rim and its bed at the lowest under it (`rim_and_bed`), so a pit
  sculpted first is filled to its brim. Where the ground under it is flat (less than 0.25 m under its rim,
  `PIT`) its basin is dug: the ground's vertices more than a spacing in from its rim are lowered toward its bed,
  its depth (Depth's, 1.5 m at first: `START_DEPTH`, a squad member in it to the chest) under the surface, its
  banks running down at 45 degrees (`BANK_SLOPE`: walked into and out of) from a spacing in, so the cells
  across its rim stay at the surface's height. With no ground yet one is made first (a step of its own). A pool
  stays a spacing in from the ground's edge; it's 0.5 m a side at least (`MIN_SIDE`) and as long as the biggest
  ground at most (`MAX_SIDE`: 1024 m since #693, 192 m before); 32 pools
  at most (`MAX_POOLS`: each is a volume in the arena and a mesh a pass). A click (a drag under 0.5 m) picks
  the pool whose surface is under the pointer (the last drawn, on top), or none. **A pool needs a bottom**
  (#692, the demo's rule): none is poured over a cell the Cut brush took out, nor made wider, longer or round
  over one ("A pool needs a bottom: a cell under it is cut out (Fill it first)": play_editor_pools.rs
  `bottomless`, a cell under it where the pool's outline takes in the cell's point nearest its middle,
  `Pool::over_cell`), and Cut leaves the cells under a pool alone ("Cut and Fill" above).
* **The picked pool** (its outline drawn in the selection's yellow over its surface, its corners' drop to its
  bed): thirteen buttons, Undo and Redo; Surface - / + (0.25 m a step, over the bed it has: its depth goes with
  it); Depth - / + (0.25 m a step, 0.25-25 m: its bed under the surface it has; with none picked, the next dug
  pool's depth); Width - / + and Length - / + (1 m a step, half on each side); Round (the picked pool's shape,
  or with none picked the next one's); Dig its basin (the dig again, for its new size or depth: it lowers, it
  fills nothing); Remove pool. The notes, a line each: "lava of sdm_e13: drag pours, click picks" and "2 pools;
  the next round, dug 1.50 m deep", or "Pool 1 of 2: lava of sdm_e13" and "6.0 x 6.0 m, surface +0.25, 1.75 m
  deep"; then what's under way ("listing every level's liquids...", "loading sdm_e13's liquids...").
* **What it does** (`draw_pools`, `Arena::set_pools`): each pool is a liquid of its type in the flat floor's
  arena, one body, a closed volume (`PoolVolume`: its outline from its surface down to 1 m under its bed,
  `BELOW_BED`, as the levels' liquid volumes reach under their beds; a fan on top and below, a quad a side),
  added after the floor's ground, the pools taken off and added again when they change (`without_pools`,
  `with_pools`, in a copy of the arena: 1.3-2.7 ms for 1-8 pools). The liquid queries read it as a level's
  (`liquid_inside`, `liquid_below`, `liquid_at`, `liquid_crossing`): a character's parts in it take its damage
  (lava's: a hit for each part going in, 18 on the flat map, and the burn while in, about 16 a second), splash, ring and wade with its
  effects and sounds (play_liquids.rs), a grenade or a missile splashes going in, an instant ray splashes at its
  surface. Its effects and sounds are played from the test map's libraries (play_testmap.rs's archives), as a
  level's from its own: every liquid of the list has all of its own there (`BF_TOOLS_LOG`'s list: "4 of 4 in
  the test map's", chloride none, as its data has none). It isn't solid: a character walks down its banks to
  its bed and out again. The game has no swimming and no drowning (#152): a deep pool is walked through on its
  bed, burning in lava.
* **The look**: its surface is its outline at its height, a fan facing up (`surface_mesh`), drawn with its
  liquid's own materials, a pass each (level_scene.rs `liquid_materials`, as `spawn_level` makes a level's),
  made from its level's archive (read as a ground texture's is, the paint's one held archive; 1-11 ms a look,
  once a session); its textures laid on as its level lays them (`LiquidKind::uv`, at world x and z) on the level
  liquids' clock; a water's ramp read at its level surface's height in its model (`water_opaque_at`: opaque
  where its level's surface is, as sdm_e10's swamp water and sdm_e40's ocean); a lava's v0 the flat floor's key
  light (play.rs `FLOOR_KEY`: BF_LavaMaterial's v0 is the world's key light, 0x41b478). Drawn over the ground
  just under it by the liquids' depth bias (no seam where its rim cells meet it), keyed for the glare as the
  liquid is (the lava's glow), casting no shadow, as the levels' liquids.
* **Undo** (the selection's history): a pool poured (with the dig, after the ground made for it), changed or
  removed is a step (`Change::Pools`: the pools before and after, and the heights a dig moved): "Pool 1 poured:
  lava of sdm_e13, 8.0 x 4.0 m, surface +0.00, 1.50 m deep, its basin dug (undo 2 / redo 0)", "Its basin dug to
  its bed, -1.50 m", "Undid the pool's removal (undo 8 / redo 1)". The pools and the dig go together or not at
  all: an undo puts the pools back and then fills the basin, a redo digs it and then puts the pools; with the
  ground it was dug in gone (another made in its place), the step changes nothing and is passed over, as any
  step that can't be done (`Ground::apply`; the first build filled the basin before putting the pools back on
  an undo, the reverse of what its comment said, #194's review).
* **Its data**: `Pool` is plain data, the map's (it goes with a level switch): its liquid (`LiquidKey`: the
  level's zone and the type's name), its box, round or not, its surface and its depth. #188's map file saves and
  loads the pools (held as they load to what the editor pours, `editor_pools::check`; one whose liquid the list
  hasn't is left out).
* **Not done**: a surface raised over the ground round it floats, nothing drawn at its sides (the levels'
  liquids always meet their terrain); a basin stays as dug when its pool is resized, made round or removed (the
  pour's undo fills it back); the levels' lava and shore loops are their own placed sound-triggers, not the
  liquid's, so a pool has none; the Select tool can't pick or move a pool (#641: a level's liquid it can, #625),
  the Ground tool's buttons change one.

## Lights (#189)

`src/bin/play_editor_lights.rs`. The light tool (I, the toolbar's Lights, the last tool; edit mode's only: in
play I is the objectives screen's and the Squad Command menu's) places point lights that light what's round them
as a level's lamps light their level. Demo tooling (the game has no editor): the keys, the steps, the palette's
names, the pictures and the markers are the demo's; how a light lights is the level lamps' rule
([levels/point-lights.md](levels/point-lights.md)). Its lights add to the map's sun, fill and ambient, which the
map lighting (#704, "Map lighting" below) can take down to a night or a tunnel's dark, so a lantern lights
only what's round it.

* **Its list**: the levels' lamp colours (`PALETTE`, 25 rows under "the levels' lamp colours"): the colours of the
  levels' own point lamps that light something (the 1,844 point light-objects the levels place by themselves
  with a pair bit, their `h_f08eb2f3`; not the 373 hung on effect objects, whose colour, 1 1 1, and range, 10 m,
  on every one are placeholders their effect's light-effect sets, bf/level.rs `EFFECT_LIGHT`, #258),
  grouped where they're within 4/255 a channel, the most placed of each hue (white and grey, yellow, orange and
  red, violet, blue and cyan, green), each with the range most of its group's lamps have. A row's detail is its
  range and how many lamps have its colour ("15 m, 85 lamps"); its search words its hex and the levels most of
  them are on (`m09`, `#d86d2d`). On a level the level's own lamps follow, by colour and range ("lamps of
  sdm_m07": `#8c8d65 10 m, 21 lamps`, the most placed first). A row's picture is its light falling on a wall
  facing it (its colour x (1 - (d / r)^2) on the browser's background), its hue in a disc at the middle; the
  list's small one a disc of its hue. A row picked is the next light's colour and range, at intensity 1.
* **Its buttons**: Undo and Redo (the selection's history: a light placed is a step; Ctrl+Z, Ctrl+Y and
  Ctrl+Shift+Z work with the tool open), Intensity - / + (0.1 a step, 0.1 to 2), Range - / + (the wheel over the
  world: 2, 3, 4 ... 10, 12, 15, 20 ... 40, 50, 60, 80 m, the values most of the same 1,844 lamps have, 428 of
  them 10 m, 406 8 m, 185 15 m, 136 7 m, 133 20 m, 118 6 m; a value between two steps to the next), Lower /
  Higher (Shift + the wheel: 0.25 m a step, 0 to 20 m over the ground; 2.5 m at first). Its note: the next light
  ("#d86d2d, 15 m, 2.50 m up"; "x1.5" after the hex for an intensity that isn't 1, and "(held to 1)" after that
  where a channel of its colour x its intensity passes 1: "A light", below), where a click places it (the
  pointer, else the crosshair), and how many lights the map has of its 128. The message of a light placed
  says the same ("Placed light #ffffff x1.5 (held to 1), 7 m (1 of 128)").
* **A click** in the world places the next light its height over where the pointer meets the ground (as the
  object tool's click finds the ground: play_testtools.rs `ground_point`). Its see-through copy follows the
  pointer: its bulb at 60 % and its light, lighting what it would, with a yellow line down to the ground under
  it and a ring in its hue where its reach meets that ground (radius sqrt(range^2 - height^2); none when it's
  higher than its range).
* **A light** is a point light where it's put (level_scene.rs `lamp_light`, the effects' lamps' since #272), its
  colour x its intensity held to 0-1 a channel (`Lamp::lit`: the game's lamp pass hands a lamp's colour on so,
  FUN_0009cc60 through FUN_000a4d80). So an intensity over 1 brightens a light only until a channel reaches 1:
  white, at 1 already, is no brighter at x2, and a colour's brightest channel stops at 1 while the others go on,
  so it pales (the orange #d86d2d at x2 is #ffda5a). The demo's lighting module (src/lighting.wgsl `point_light`) lights a
  surface by it as lamps.wgsl lights a level's object by the level's lamps: colour x (1 - (d / range)^2) x N.L,
  nothing past the range, no shadow, no specular. That is its falloff: the falloff kind a light-object carries
  (3 or 4 on nearly all) is read by none of the game's lamp code (FUN_0009f0b0, code-map effects-ale.md), so a
  light has none, and the file keeps none. It lights both pairs, as a light-object made without a placement
  does (FUN_0014e550 sets both pair bits): the level's objects, the placed scenery and objects, the characters,
  the flat test map's floor and pillars, the editor's ground. Not a level's terrain, which no lamp lights in the
  demo yet (#181).
* **On a character** a light shades per pixel by N.L (bevy's lights on the character's own materials): the
  game's rule for a character's lamps (the skinned programs 0x1a-0x35 take up to three, the same term per
  vertex, FUN_0009cc60). The level's own lamps reach a character the demo's older way (play.rs
  `lamp_characters`: the light at its chest from every direction, half of it, as its texture added), so a
  character next to a placed light is lit on the side facing it and dark on the other, where next to a level
  lamp of the same values it's lit evenly all round.
* **Its marker** (`Bulb`): a ball of 0.2 m in its hue, unlit, casting no shadow, shown in edit mode only (the
  game's lights have no model; play hides it). The selection picks a light by it (#187: outlined white under the
  pointer, its box when selected) and moves, nudges, drops (End: onto the floor under it), turns, copies,
  pastes, duplicates, deletes, undoes and redoes it as any placed thing. Moved across (a drag, the arrows, a
  move to a place, a paste at the pointer, a copy beside it) it keeps its height over the ground under it, the
  height the tool placed it at (`Class::Light`; #189's review: it kept its height in the world, so taken onto
  an 8 m hill it went 5.5 m into it, and off it hung 10.5 m up); up and down (Shift + a drag, Page Up / Down,
  Shift + the wheel) it changes that height, never under the ground. The ground sculpted under it leaves it
  where it is (it hangs; one put at the ground, the tool's 0 m, rides it as the placed things on the ground
  do). Its row in the selection's list: "1: Light #d86d2d, 15 m" with its colour's picture.
  A turn is kept (and saved) but a point light doesn't show it. The ball is Bevy's icosphere of two
  subdivisions (`BULB_SUBDIVISIONS`, #817), as the shots' sparks and the muzzle flash are, with about the same
  outline as the 16 by 8 UV sphere it was and the same size: Bevy's UV sphere is a port of songho.ca's code,
  which the release exe leaves out now that nothing makes one.
* **Its ground** is the highest floor at or under its middle (play_editor_select.rs `reach`, #189's second
  review). The other placed things look for their floor from a step (0.5 m) over their lowest point, so that
  they go up a step with it; a light's lowest point is its middle, so one hung less than a step under a roof's
  top took the roof for its ground: 0.25 m under one, its line said "-0.25 m up", End took it up onto the roof,
  Page Up and a Shift-drag put it on the roof at their first step, a copy beside it was made in the roof, and a
  move out from under it left it 0.25 m under the ground outside. A light's floor is looked for from its middle
  with no reach: no floor over it is its ground (its height over its ground is under 0 only where the ground
  was sculpted up over a hung light, which stays where it is), End drops it to the floor under it, a move, a
  drag or a copy keeps a hung one under its ceiling, and taken up (Page Up, a Shift-drag) it goes through the
  ceiling, the roof its ground from there on. On its way up its floor is looked for from where it's going,
  whether it hung or was at the ground (`raised`), so one taken up from the floor to just under a roof isn't put
  on the roof either. Only a light at the ground (the tool's 0 m, or within 5 cm of a floor) that is moved
  across has the step's reach, so it rides a step or a kerb as the other things do; a hung one doesn't: moved
  across onto a ledge higher than its middle it keeps to the floor it finds lower down (the terrain where
  there's none). A light counts as at the ground within 5 cm over any floor, so on its way up through a ceiling
  whose own face the floor search takes for a floor (the hangar piece's ledge below) it's "on the ground" for
  the step that ends within 5 cm over that face, and hangs again at the next. The tool takes a light as hung
  when its middle is more than 5 cm over the floor under it, that floor looked for from 1 mm over its middle
  (`FLOOR_SLACK`, the rounding's; the object tool's 5 cm took a roof's top that near over the light for the
  floor it's on).
* **How many**: 128 a map (`MAX_LIGHTS`, the demo's). Bevy's clustered forward lighting takes every light
  where the GPU has storage buffers (DX12, Vulkan, Metal: the demo's), each costing the pixels within its
  reach; on WebGL2, which has none, the views keep 204 point and spot lights in all (bevy_pbr 0.16
  `MAX_UNIFORM_BUFFER_CLUSTERABLE_OBJECTS`, cluster/assign.rs `assign_objects_to_clusters`): every light, the
  effects' lamps among them, sorted by its kind (point lights first) and its entity, not by how near it is, and
  the first 204 a view's frustum touches kept, the rest dropped with one warning. Past 128 the tool places none, saying so ("Can't place a
  light: the map has 128, the most it takes"); a paste or a duplicate is refused the same way (play_editor_select.rs
  `paste`), and a map file's lights past the first 128 are skipped and kept. 128 lights of 15 m 5 m apart over
  the flat floor (each spot of it within reach of about 28) cost nothing measurable on this machine: a frame
  took 4.35 ms (median of 2,530, VSync off, `BF_FRAME_TIME_LOG`) against 4.26 ms with none.
* **Saved** with the map (#188's file): its `lights` section ("The file", below), each light's number, colour,
  intensity, range, place, turn and whether it hangs. Numbered as the placed things are (one number is a thing's
  or a light's). The file's version stays 1: a demo from before #189 keeps the section as a member it doesn't
  know and writes it back. Such a demo counts none of the lights' numbers, so a thing it places can take one: a
  light whose number another entry of the file has is numbered after the file's highest as it loads ("light 2:
  its number is used twice (numbered 3)", #189's review: skipped, it went at the next save) and saved under
  its new number; with none left (a thing numbered `MAX_ID`) it's skipped and kept. A light past the first 128
  is numbered anew the same way before it's kept (#189's second review: kept under a number a thing has, it
  went at the next save too).
* **Not done**: a placed light's values can't be changed once it's placed (delete it and place another, or
  copy its colour from its row); no shadow (the level's lamps cast none either); a level's terrain isn't lit
  (#181); the light's falloff over a lit surface reads weaker than the console's, as every lamp's (the
  arithmetic note in [levels/point-lights.md](levels/point-lights.md)).

## Effects that stay (#691)

`src/bin/play_editor_effects.rs`, with the object tool's switch in `src/bin/play_testtools.rs`. An effect of
the object tool can be put down as a placement that runs where it's put and starts again as its emitters end,
in edit mode and in play, and is saved with the map. Demo tooling (the game has no editor): the switch, its
key, the marker and the labels are the demo's; how a run is made is the game's effect object's
([effects.md](effects.md), "The effect object's life"), and when it starts again is the product owner's
("How it runs", below).

* **Once or Stays**: the tool's choice for the effects it puts next, its three effect groups' alike:
  "effects with damage areas (fires, clouds, blasts)" (below), "effects (unspawned types)" (#397) and "ALE
  effects (unused in the game)" (#397). **Once**, at first on each map, is as they always were: an effect type
  started once where it's put, an effect for a body put on the controlled character, an ALE effect played once.
  **Stays** places it. J while an effect row is picked switches it (J is the effect's then: the NPC tool's J,
  the team of the NPC under the crosshair, isn't read, as with a turret picked), the panel's fifth button
  "Once (J)" / "Stays (J)" (lit for Stays; `BF_EDITOR_OPTION=<s>,4`) does the same, and `BF_TEST_STAYS` sets
  it. The note says what a click does and what the choice means: with Stays a breakable's words, "a click:
  placed on the ground at the pointer" ("a click: placed 4.0 m along the pointer (hangs)" in the air), and
  "stays: starts again as it ends (J: once)"; with Once "a click: started once at the pointer" (or the
  group's own) and "once: as it always was (J: stays)"; in play the object menu's text, "click / Enter: place it at the
  crosshair: it STAYS, starting again as it ends" and "J: STAYS (J again: once)". `BF_TOOLS_LOG` prints each
  switch ("t 0.40: object tool: effects stay").
* **The effects with damage areas** (#691, the product owner's call): a group before the ALE effects with
  every effect type of the loaded data that has a `<Damage>` record: the levels' fires, clouds and blasts (the
  barrels', the gas mains', the racks', the tanks', the Molotov Mutant's cloud, the Orbital Beam's, the Air
  Strike's and the Wrath of Garner's blasts, the firehound's body). 44 types in the levels' and common's object
  types; the test map has 43 (`test tools: 43 effect types with damage areas`), every one but m04_c's
  h_01a7a984, a scripted explosion of the one archive the test map loads no types from; on a level its own are
  there. The types' own names aren't recovered, so a row is its first ALE effect's name and its first area:
  the damage type (the DTYPE_ table, 0x3bd9d4), the amount a second, the range, and how many more areas
  ("boss_mutant_molotov (flame 78/s 7 m)", "exp_ionbeam (laser 300/s 5 m +1)"); its detail at the row's right
  how long that area burns ("1 s", "0.5 s", "no end" for the firehound's 1e8 s); its picture the effects' icon.
  Five types share two labels, so the 44 make 41: exp-chopper-master's two (h_0e8aaf9c, h_ff51bc30) and
  exp-gas-smoke's three (h_02b37a16, h_0e2865cd, h_fbb764a6). Each of those rows has its type's hash after the
  label, as any two rows of a name have ("exp-gas-smoke (explosion 80/s 3 m) h_fbb764a6"), and a hook names
  one by that hash (`BF_TEST_PLACE=1,h_fbb764a6,0,-8`: a hook's word finds the row whose label is it, else the
  first that contains it). Once, a click starts the type where it's put as `BF_TEST_EFFECT` does: its ALE
  effects, light, sounds, shakes and damage areas, which hurt ([effects.md](effects.md)).
* **A placement**: put where the pointer meets the ground, or in the free camera hung `air` m along the ray
  (as breakable scenery hangs), turned as the copy is (a ring marks the spot, as for an effect played once).
  An effect for a body is placed at the spot too: neither of the two needs a body (the body is only where it
  rides), so no effect is refused and no button is greyed out for one that works only on a body (there is
  none). `Placements` lists it as an object ("placement 1 object boss_mutant_molotov (flame 78/s 7 m)
  (Effect(438658370)) at [-4.00, -1.05, -12.00] turned 0 deg: Here"), the status bar says "Placed <label>
  (stays)", and `BF_TOOLS_LOG` prints it.
* **How it runs**: each run is what the effect object makes as it's made: the type's ALE effects, each from its
  creation-time, by the game's count, shapes and facing, its light effect, its sounds, its push on the loose
  bodies, its damage areas and its shakes (`play_effects.rs` starts the last four, from where the placement
  is: `EffectSpawn::holder`). **Long effects loop on with no gap** (the product owner's choice, 2026-12-11): the run
  starts again as soon as every ALE effect of it has made all it will (`AleEffect::emitting_done`: each
  emitter past its life, or past the end of its rate for good, `Pair::last_emit`) and so has every effect its
  particles carry (the Molotov's fire_short flames, each riding a particle of its fire_short_master:
  `AleEffect::root`), but 2 s at least after its last start (`MIN_CYCLE`: the product owner's least gap,
  2026-12-11, so a short blast doesn't replay its sound and damage every half second; the long effects keep
  their own period), and not while an area or a shake of the last start runs or a sound of it waits for its
  delay (play_effects.rs `EffectsAtWork::holds`: the game's tick runs those on the effect's age while an ALE
  slot is filled, 0x21bc98, 0x21bca7, and its own restart comes later; starting at the emitters' end cut
  breakup_outridebase's area, from 2 s to 3 s, before it burned). The new run comes in with its light started over and its sounds, areas and shakes from
  their start, while the last run's particles live out their lives around it, so a fire burns on. **Two runs
  at most are out at once** (the product owner's cap, 2026-12-11): a run starts while the last one's
  particles fade, but the one after it waits till those, its carried effects' too, are all gone
  (`Staying::old` holds one run at most), so an effect whose smoke outlives its run builds up no thicker
  than two runs' (with the 2 s loop alone the review counted some eight of x_spore's runs out at once). The game's
  effect object, for a type that restarts (h_0d5e990b), waits longer: its tick starts the type again only
  once its eight ALE slots are empty, each slot emptied when its effect answers "finished" with its
  particles out (FUN_0021a850 at 0x21aafd), then calls FUN_0021c500, which makes them again, starts the light
  again and sets its age to 0 (0x21bc34, 0x21bc4d -> 0x21b9bb). No level's placed effect is seen to restart
  so (the levels' 31 types with the flag are ambient ones whose emitters never end), and #691's first build,
  which waited so, left a staying fire dark before each start (fire_short for 2.1 s of its 13.4 s, the gas
  main for 0.6 s of its 11.9 s). A run that lives on never starts again (`Compiled::lives_on`): one with an
  emitter that never ends (the firehound's body, the Vengar aura, ferix_fire, the `tornado` and `powerup` ALE
  effects) or a particle carrying an effect that lives past 100 s (`tornado_master` and `tornado_master_40`,
  whose particle carries its tornado for good); it runs on, as a level's placed fire does. With `BF_TOOLS_LOG`: "t 3.60:
  effects: placement 2 boss_mutant_molotov (flame 78/s 7 m) starts again, after 3.00 s (run 2):
  boss_mutant_molotov, light light_hound_fire, at user parameter 1.00", and "(no end)" after an effect that
  lives on. The runs measured: pshield, exp-gascan and splash_med every 2.00 s (short blasts, their emitters
  done well before it: pshield's at 0.29 s, exp-gascan's at 0.39 s; at the first guard, 0.5 s, they started
  again every 0.53 s and splash_med every 0.67 s), the pylon flash (h_e51fcf57) every 2.53 s (its shake),
  exp_hbomb and the Orbital Beam every 3.00 s (their second areas, from 2 s to 3 s), fire_short every 10.07 s,
  the gas main every 10.27 s. Where a run's particles outlive the next run's start, the two-run cap sets the
  pace, in pairs: the Air Strike's blast (h_007aa97d, its effects from 2 s) 2.40 s and 2.73 s apart in turn,
  breakup_outridebase 3.07 s and 3.33 s (its area from 2 s to 3 s), the Molotov cloud 3.00 s and 4.07 s,
  x_spore 2.00 s and 14.60 s (its smoke thinning between, never gone). The first run is at the type's user parameter, the
  later ones at 1, as the game's restart sets it (play_editor_effects.rs `RESTART_USER`; its light at the
  type's on the second run too, and an ALE effect the triggers' copies hold at 0, `held_out`, at 0: the log
  gives such an effect's own after its name, "(at 0.00)"). Only three of the 44 types have 0 for their own
  (the Orbital Beam's h_ff8e79d6 and m09_b's ion beam h_05194eca, both exp_ionbeam, and m02_a's crystal
  breakup h_e11f7a1c, breakup_crystal_med), none of them with a light.
* **It hurts**: the areas are any effect's ([effects.md](effects.md), "Damage areas", #373's rule): a placed
  fire or cloud hurts whoever is in it while its area burns in each run, the squad, the NPCs and the
  breakables, and keeps on doing so while it stays. Tex standing in a staying Molotov cloud took 2.59 a tick
  (78 x 1/15 x 0.830 x his 0.6 step, 1.19 m from it) for 1 s of every run (the runs 3.00 s and 4.07 s apart
  in turn, two out at once at most), and 20 m from a staying
  breakup_outridebase 7.5 HP a run, its area's whole second from 2 s to 3 s each time (the run waits for it,
  "How it runs" above). The firehound's body's area
  (5 FLAME, 1 m, no end) reaches nobody from a placement on the ground: a character's hips are 1.19 m up.
* **Its marker**: an orange ball of 0.2 m, unlit, casting no shadow, sitting on the point the effect is at, in
  edit mode only (an effect has no model); play shows the effect alone. The selection (#187) picks it by its
  marker and moves, nudges, drops (End), turns, copies, pastes, duplicates, deletes, undoes and redoes it as a
  placed breakable (`Class::Hung`: on the ground it keeps to the ground, in the air it hangs). Its effects,
  areas, shakes and the sounds still waiting for their delay go where it goes, the effects kept at it each
  frame; a delete (or the undo of its placing) takes its effects away at once with every particle, the last
  runs' still fading and those their carried effects left (a Molotov's low fire_short flames), as the game's
  destructor does (FUN_0021a4d0), and drops its areas, shakes and waiting sounds; an undo makes it again from
  its first run. Its ball is the lights' icosphere (`BULB_SUBDIVISIONS`, #817: "Lights" above).
* **In play and back** (F5): it runs on through both switches, as every placed thing stays (its marker hidden
  in play).
* **How many**: no cap of its own; its particles, and those of the effects they carry, come out of the budget
  the levels' placed effects share (ale_fx.rs `MAX_PLACED_PARTICLES`, `AleEffect::staying`), never the fight's
  (`MAX_PARTICLES`), so many fires on a map thin each other and the level's own placed effects, never gunfire
  or a hit. Each run is still made by a Once start's rules (its count, shapes and facing), only counted apart.
  A run's particles overlap the next run's while they live, two runs at most ("How it runs").
* **Saved** with the map (#188): an `object` entry of the word `effect` (an effect type, by its hash) or
  `ale_effect` (an ALE effect, by its name's hash), its place, turn and whether it hangs ("The file", below);
  a load makes it again, from its first run. The file's version stays 1: a demo before #691 skips the entry
  ("an object of a kind this demo doesn't know ("effect")") and keeps it.
* **Its sounds**: each run's, after their delays, as every effect's are played: at the grenades' blast volume by
  the distance (play_effects.rs `blast_volume`), not placed. #617 (open) is to play an effect's sounds at its
  place by their library distances; a staying effect's will follow it, as it goes through the same queue. A
  sound still waiting for its delay goes with the placement when it's moved and is dropped when it's deleted
  or its next run starts (play_effects.rs `EffectsAtWork::follow_holders`: the Air Strike's blast deleted 1 s
  after its start plays no boom at 2 s). One already playing plays to its end: the game's destructor stops it
  (FUN_0021c700 with 0), the demo doesn't.
* **Not done**: the effect's own settings (its user parameter, its time; #691's out of scope); a level's own
  effect objects through IMPORT LEVEL, and triggers (#523).

## The fog (#699)

`src/bin/play_editor_fog.rs`. The fog a map is drawn with, set in the editor and saved with the map. Demo
tooling: the game has no editor, and each of its levels sets its fog in its level file (`fog`, h_1a467f02: a
`<color>` of 0-255 a channel, a start-distance and an end-distance in metres, which the level loader
FUN_00198760 reads into the level's record; [code-map/levels-and-triggers.md](code-map/levels-and-triggers.md)),
drawn by the demo as bevy's linear distance fog on the camera (play.rs `setup`, bf/level.rs `Level::fog`). So
the view, its steps, the colour presets' names and the keys are the demo's; the fogs a preset copies are the
levels' own. It's in the Sky tool, not a tool of its own: the toolbar has no room for a twelfth at 1280 px.

* **The map's fog** is its own until one is set on it (`MapFog`). A level's own is its level file's (an IMPORT
  LEVEL map starts with it); the flat test map's (TEST LEVEL's, CREATE LEVEL's) is the demo's grey-blue from 25
  to 90 m (`TEST_FOG`, sRGB 0.47 0.55 0.66: play.rs `test_floor`'s since the demo's first version), farther with a
  ground bigger than 192 m on it ("A big ground's fog" below, #693). A fog is on
  or off, a colour, and where it starts and ends (m from the camera): clear up to its start, the colour alone
  from its end. Off, it's a fog that never reaches (its colour see-through, from a million metres: `OFF_START`),
  not the camera's fog taken away: bevy's pipelines are keyed on the camera having a fog (bevy_pbr 0.16.1
  `MeshPipelineKey::DISTANCE_FOG`), so taking it off, or putting it back, built every material's pipeline
  again, and on a live run (pipelines built on worker threads) the world went black for about 0.4 s, then
  showed its sky alone (round 1's m14_c, frames 46 to 69). Each new map starts with its own, nothing set: a
  level switch, a map file's load (whose file then sets its own), a new session from the front end.
* **Live, in edit mode and in play**: the main camera's `DistanceFog` is the map's fog (one camera for both
  modes), so whatever reads the fog follows: bevy's fog in every material that takes it (the levels', the
  ground's, the characters', the liquids'), and play_fx.rs `fog_at`, which fades the game's decals by the fog at
  them. The camera is written only when its fog isn't the map's, so a map with nothing set keeps the fog `setup`
  gave it, to the bit (its frames are main's), and it sees at least as far as the fog ends (the flat floor's
  camera has bevy's 1000 m: a fog to 1500 m takes it to 1500; never in).
* **Over the horizon** (`FogBand`; the product owner's ask of 2026-12-11, demo-own): the sky has no fog (a
  level's sky layers are drawn without it, as the game draws them, each level's fog colour made for its own
  sky), so a fog set on the map met a level's bright sky in a hard line (Dark's black ground under sdm_e34's
  beige band). With a fog set on the map that's on and isn't its own (`MapFog::band`), a band of the fog's
  colour lies round the camera: the colour alone up to 3 degrees over the horizon (`BAND_SOLID`), fading
  out (a smoothstep) to 10 degrees up (`BAND_TOP`), both guesses set by eye on sdm_e34's sky, whose own
  background colour shows under its panorama from the floor's edge to 3.3 degrees up (the edit camera 4 m
  over the flat floor); solid to half a degree or 1.5 (fading to 8, 10 or 12) left a brown line under Dark,
  a pale one under Grey, where that background meets the panorama. It sits 1.05 x the fog's
  end out (`BAND_PAST_END`), where the ground under it is all fog already, so it lies over the far ground
  without changing it, and is hidden by everything nearer (its depth test). A level's solid sky layers write
  their depth, so it stays inside the nearest one over the horizon (`band_reach`, at 0.9 of its nearest
  vertex's distance): measured from the level files' skies, only mp2's ring (1660 m) and e01's / sdm_e01's dome
  (2512 m) are near enough for a fog's end to pass them; the others are 8.9 km out or farther, or flat tops high
  over the horizon (sdm_e34's, 24 degrees up). It's drawn unlit and unfogged with the level materials'
  pipeline, sorted after the sky's layers and before the terrain's (`BAND_SORT`). The map's own fog never has
  one (the levels' frames are as before), nor a fog that's off; on the flat test map, whose sky is black, it
  fades the fog's colour into the black. `BF_TOOLS_LOG` prints "the band over the horizon shows: #040302, to 10
  degrees up, 94 m out", "is #627588 now" and "is hidden". On a live run its first appearance waits for its
  pipeline (built on a worker thread, a few frames); nothing else waits. Where a solid sky layer keeps it
  nearer than the fog's end (a fog ending past 1.5 km on mp2, 2.3 km on e01 or sdm_e01), the ground between
  the band and the fog's end, not all fog yet, is covered in the fog's colour under the horizon: not done.
* **The fog view**: the Sky tool's (Y) button **Fog...** turns its browser to the fog; Esc, Backspace or the
  view's **Back (Esc)** turns it back to the skies (Esc doesn't close the tool meanwhile, as in the music tool's
  track list). The Sky tool's note has the fog's line under the sky's ("fog: #788ca8, 25 to 90 m (this map's
  own)"). The browser's title stays the Sky tool's; the status bar says "Fog" and the row picked, with the
  view's hints ("a row: take it   Esc: the skies": `STATUS`, play_editor_screen.rs `ToolList::status`).
  - **Its list**: **this map's own** (its own again; its detail where it starts and ends); under "colours",
    **the sky's level's** (the fog colour of the level whose sky is chosen: the sky tool's pick, else on a level
    the level's own; "no sky" on the flat floor with none picked), the quick picks **Grey** and **Dark** (the
    product owner's ask of 2026-12-11; `QUICK`, two levels' own colours, each row naming its level), **Grey-blue**
    (the test map's) and nine of the levels' fog colours (`PALETTE`: the levels' `<color>`s grouped round the most
    used, each within 12 of 255 a channel of its group's; the groups two levels or more share): Olive `#3c3f2b`
    (12 levels: e06, e10, m01, m05, mp4, sdm_e10), Night blue `#010418` (9: m09, m14, mp1), Ember `#3d1603` (e13,
    m07_a, m07_b, sdm_e13), Dark violet `#151221` (e01, e23, sdm_e01), Violet `#2d2349` (m03), Brown `#4d3c2e`
    (m04_a, m04_c, mp7), Dark earth `#251814` (m02), Rust `#5f2b0e` (m07_c, sdm_m07), Haze blue `#7b94b3` (m08).
    A colour's row sets the colour alone.
    - **Grey** is e05's `#627588` (98 117 136): of the levels' fog colours of middle lightness (CIE L* 30 to
      70) the least coloured (L* 48, chroma 13; the next are sdm_e34's `#4d7582`, chroma 15.5, and sdm_e40's
      `#627491`, 18). It stands for the group of e05 and sdm_e40 too.
    - **Dark** is mp6's `#040302` (4 3 2): the darkest of the levels' fog colours (L* 0.9) and nearly neutral
      (chroma 0.5); the night levels m14 (`#010418`, L* 1.4) and m09 (`#02071e`, 2.3) come next, navy (Night
      blue). The far ground goes to near-black: on the flat test map, whose sky is black, it meets the sky
      without a seam; under a level's sky (the sky tool's pick) the band over the horizon (below) takes the
      sky's foot to the same black, fading into the sky above it.
    - Picked by measuring every level's `<color>` (sRGB to CIE L*a*b*, D65 white); the names are the product
      owner's.

    Then every level's whole fog,
    under the level list's groups (each row its zone and title, as the level tool's, and its distances:
    sdm_e40's "20-500 m"): **"as level X"**, its
    colour, start and end, read from each level file alone (`Game::level_file_of`, `Level::fog_of`) on a
    thread the first time the view opens (about a second; "(listing the levels' fogs...)" meanwhile; all 53
    of the list's levels have one). Each row's picture is its colour: a view over a grey floor into the fog,
    the colour alone over the horizon; the list's small one the colour in a grey frame.
  - A click on a row, or Enter, takes it; Up / Down pick.
  - **Its buttons**: **Fog: on / off** (lit while on), **Back (Esc)**, **Red - / +**, **Green - / +**, **Blue
    - / +** (4 of 255 a step, on the 255 steps the levels' colours are written in), **Start nearer / farther**,
    **End nearer / farther** (`DISTANCES`: 0, 5, 10, 15, 20, 25, 30, 40, 50 ... 100, 120, 150, 180, 200, 250,
    300, 350, 400, 500 ... 800, 1000, 1200, 1500, 2000 m; the levels' starts are 1 to 100 m and their ends 70 to
    700 m, m14_c's the farthest; a value between two steps to the next). The start stays nearer than the end:
    a step past it takes the other along. Any change but Off turns the fog on.
  - **Its note**: the fog now ("fog: #010418, 100 to 700 m"; "(this map's own)" while nothing is set, "(off)"
    while it's off), and what a row does. The status bar says what each change did ("Fog as m14_c: #010418,
    100 to 700 m", "Fog off", "The fog ends as far as it can").
* **Saved** with the map (#188's file, its `fog`: "The file", below): the fog set on it; none while it has its
  own. An older file, with none, loads with the map's own: the test map's 25-90 m, a level's own. A fog the view
  couldn't have made (a colour past 0-1, a start not nearer than its end, a distance past 2000 m: `check`) is
  left out with a line ("the fog: its start 90 m isn't nearer than its end 25 m (left out)") and kept: written
  back while the map has none set.
* **A big ground's fog** (#693, the product owner's decision of 2026-12-11: on a created map the fog's end
  grows with the ground's size so the whole map can be seen; today's sizes keep today's fog): on the flat test
  map (TEST LEVEL's and CREATE LEVEL's alike) the map's own fog follows the editor's ground (`ground_fog`):
  `TEST_FOG`, 25 to 90 m, with no ground or one up to 192 m (`TEST_FOG_UP_TO`: those maps' frames are as
  before), and for a bigger one the test map's grey-blue ending at the first of the view's distances past the
  ground's diagonal (from anywhere on it, all of it is nearer than the fog's end) and starting at the last one
  under `TEST_FOG`'s share of that (25 of 90): 256 m, 100 to 400 m; 384 m, 150 to 600; 512 m, 200 to 800; 768 m,
  300 to 1200; 1024 m, 400 to 1500. Before #693 the 512 m ground's map had the 25 to 90 m fog, its far side
  grey-blue from 90 m on. It's the map's own (`MapFog::set_own`), set as the ground is made, made anew or
  taken away ("t 0.00: fog: the map's own fog is now #788ca8, 400 to 1500 m (its ground's size)" under
  `BF_TOOLS_LOG`), so a fog set on the map (the view, `BF_EDITOR_FOG`, a map file) takes its place: the player's
  setting wins over it, and it isn't saved. The camera reaches out to the map's own fog's end even while a fog
  set on the map is nearer or off (`apply_fog`), so a big ground's far side is drawn (the flat floor's camera
  sees 1000 m: 1500 m with a 1024 m ground).
* **Its own schedule** (`FogUpdate`, after the ground's and before the map files'): a system added to `Update`
  moves the order of unrelated ones there (#187), and a new map's reset comes before a map file's load sets the
  file's fog (on the camera the frame after). While the view shows, the Sky tool (play_testworld.rs
  `world_menus`) passes the screen's requests on to it (`FogTool::asked`).
* **Not done**: the level files' fog `mode` (h_1260c685) and `density` (h_f414367e) aren't read: every level
  has mode 0 but mp2, mode 2 with density 0.009, which the demo draws linear as the rest (50 to 90 m); nor is
  their `enable`, true on every level but splash_screen. No height fog or fog volumes, no fog a trigger
  changes (#523).

## Map lighting (#704)

`src/bin/play_editor_lighting.rs`. A map's sun, fill and ambient, set per map and saved with it, so a made map
can be night, or dark where the light tool's lanterns don't reach, as The Anvil's tunnels are (m14_a). Part 1
of 2: #705 ("Indoor light and the shade" below) gives a placed piece its own light, the map an indoor light
(this page's `Indoor light...`) and the ground a Shade brush. Demo tooling (the game has no editor): the page, the presets' names, the steps and the palette are the
demo's; what the lights are and how they light is the game's ([levels/](levels/README.md), the light objects;
level_scene.rs `spawn_lighting`).

* **What it sets**: the map's outdoor pair and its ambient. The game lights a surface texture x (ambient +
  slot 0's colour x N.L + slot 1's colour x N.L) in gamma terms (vertex program 0x19, `0x3cf840`), its two
  slots filled from the pair by FUN_000dcc10 (`Level::slots`): slot 0 the light whose type has
  enable-specular, a level's key (the **sun** here), slot 1 the other, its **fill**. Each is a colour (a hue,
  its brightest channel 1), a **brightness** (0 to 1: a level light's colour x its strength,
  `LevelLight::lit_color`, comes to its brightest channel; a level's a hair over 1 is taken as 1, `BRIGHTNESS`:
  mp7's key is white at a strength of 1.0000082, m09_a's and m09_x's at 1.0000007) and the way toward it; the
  **ambient** is a colour and a brightness (the object ambient, `Level::ambient`; the static meshes' c14,
  `0xda19b`).
* **Where**: a page of the sky tool (Y), not a tool of its own: the toolbar has no room for a twelfth entry
  at 640 px (play_editor_screen.rs `MIN_ENTRY_PAD`). The sky menu's second button, `Map lighting: sun, fill,
  ambient` (after #699's `Fog...`), opens it (`BF_EDITOR_OPTION=<s>,1` with the sky menu open); its title is
  `MAP LIGHTING   (Y: the sky / Esc: close)`, the toolbar keeps the sky's entry lit (`shown_as`), Y or `Back
  to the sky` goes back to the sky menu's list of skies (not the fog view, which play_editor_fog.rs turns off
  once another page is open) and Esc closes it. Edit mode's, as the tools' pages are (F5 closes it); its hook
  sets the lighting in play too. The page's row and button clicks are taken every frame and done while it's
  open, as the light tool's are: a click from the frame the page closed isn't kept for its next opening.
* **Its rows**: `This map's own (<zone>)` (the level's pair and ambient as it loaded; the test map's key, fill
  and ambient, play.rs `test_floor`), `Night`, `Day (the test map's)` (the test map's own lighting, on any
  map), then every level of the level list under its group, as the sky menu lists them ("sdm_e34  SDM
  Level 5 Battle of Bulgar"). A level's row copies its outdoor pair's two slots and its object ambient, read
  from its level file (`read_level`): its archive is unpacked as far as `levels-<zone>.xmb`, which comes
  before the models (`objects-<zone>.ipn` and `.ivd`) in every level's archive, within its first 1.9 MB; and
  as far as `objecttypes-<zone>.xmb`, after the models (1.1 to 10.3 MB in), only when one of its light
  objects, a point light's too, has a type the running game doesn't know (`Game::light_types`: common's and
  the map's level's, or on the test map every TEST_LEVELS archive's), so one its own archive defines: a type
  not known might be a directional one. On a thread, in the frame it's asked in a capture; once, kept for the
  run (a level's data doesn't change), and one read a level at a time: a second click on the level being read
  waits for that read ("as m14_a (still reading its level file...)"), as does the indoor light (#705) asking
  for the level the map's lighting waits for, each taking its own light of it ("Map lighting and indoor
  light: as m14_a"); a value changed while it's read is lost when the level's lighting comes in (a row or
  another level picked meanwhile lets that light's wait go, the other light's going on; the next map lets
  them all go).
  `as sdm_e34`. A slot the level has no light in is black (mp3 has no fill, mp2 no outdoor pair at all). The
  pick is the row the lighting came from.
* **Night** (`night`, the demo's preset from the levels' own lights): the sun is e34's moon (h_011d2ada, the
  second light of its outdoor pair: 0.20 0.27 0.49, from 44 degrees up; e34's slot 0 is its dusk-red "key") at
  half its brightness (`NIGHT_SHARE` 0.5: see "Verified"), the fill m14_a's tunnel key (h_03a7075e, the key
  of its indoor pair, which the indoor light's page shows as `Key` on m14_a: 0.05 0.07 0.11, from below), the
  ambient e34's object ambient (0.05 0.05 0.05).
* **Its buttons**: `Sun -` / `Sun +` and `Fill -` / `Fill +` (0.05 a step), `Ambient -` / `Ambient +` (0.02),
  `Sun turn -` / `Sun turn +` (30 degrees round), `Sun lower` / `Sun higher` (10 degrees, -85 to 85), `Sun
  colour` (the next of `SUN_COLOURS`: the levels' outdoor keys' colours, white (m09_a, mp7, the tutorial),
  cool white (sdm_e34), warm white (e13), pale yellow (m08_a), amber (m04_a), orange (sdm_m07), dusk red
  (e34's key), olive (m01_a), lilac (m14_a), violet (m14_c's slot 1: its slot 0, h_eec4a26b, is a dim blue),
  sky blue (m02_a), moon blue (e34's moon)) and `Back to the sky`. A step goes to a multiple of itself (`step`,
  `turn`, as the light tool's do), so a level's own value isn't come back to: from 141 degrees `Sun turn +`
  gives 180 and `Sun turn -` then 150; a brightness of 0.87 goes to 0.90, then 0.85. A change made to the
  map's own lighting starts from it; a row picked and then changed keeps its row's name, marked edited. Its
  note: `Now: Night; the lamps add on top` (`Now: Night, edited; ...` once a value is changed; the map file
  keeps that, `edited`), then the sun (`Sun moon blue x0.24, from 186 deg, 44 deg up`: its colour's name or
  hex, its brightness, where it is round the map, from +z toward +x, and how high) and the fill and ambient
  (`Fill #80adff x0.11, ambient #ffeddb x0.05`).
* **What it lights** (`map_lighting`, its own schedule `LightingUpdate` after #691's staying effects', which
  come after the lights'): bevy's directional lights, their colour and way (never their illuminance, by which
  the Vengar view puts the level's out: play_vengar.rs `vision_lights`; a light that view puts back as it was is
  set again), which of them casts the characters' shadow, and the ambient light. On the test map those are
  `test_floor`'s key and fill (`FloorLight`); on a level, `spawn_lighting`'s two lights of its outdoor pair by
  their slot, and a light of the demo's for a slot it has none in (`MadeLight`). So the characters, the placed
  scenery and objects (#662's hummer too, drawn on a level by the level's light buffer), the test map's floor,
  the editor's ground and its paint take it, and the light tool's lamps add on top.
  - **The characters' shadow** (`shadow_slot`): the game's lights cast none, and the demo gives one light of
    the pair the characters' shadow (level_scene.rs `shadow_light`: the brighter by its colour's luma). With a
    lighting of the map's own the sun casts it, whichever the level gave it to: m14_c and mp6 give it to their
    fill (slot 1, the brighter there; mp6's from 70 degrees below), which Night or Day would have left casting
    it. The map's own again gives it back to the level's choice (the test map's, its key). `BF_TOOLS_LOG`:
    "map lighting: the characters' shadow now cast by the sun (slot 0)".
  - **The Vengar view**: while it's on (play_vengar.rs `VengarView::on`: the level's lights out, its terrain
    drawn by copies of the layers), the lights' shadows are left as it has them (off), no light is made for an
    empty slot, and the light buffers and the terrain below wait for it to go off. The terrain's layers are
    taken as they're drawn, so taken during the view they would be its copies, and the ground would keep its
    own light once the view went off (#704's review).

  On a level also:
  - the light buffers made from its lights (their pairs `light_buffer`'s: the level's own, the scenery tool's
    pieces', looked for again as level materials come) take the new pair as their outdoor pair
    (level_scene.rs `outdoor_pair_into`), so lamps.wgsl's `indoor_swap` still finds bevy's lights and lights
    the surfaces the level lights from inside by its own indoor pair. A light at 0 is kept at 1/10000 a
    channel (`DARKEST`): `indoor_swap` lights the indoor pair only while an outdoor light it matches is lit;
  - the terrain, which the demo draws by its baked light alone (`spawn_level`: that light holds the level's own
    pair), is scaled by how much the light on a level surface facing up changes (`terrain_factor`: ambient +
    each light's colour x the up of its way, the new over the level's own, a channel each, at most 2; the
    game's terrain takes its own ambient, slot 1 and, through its bump map, slot 0: `0x3d8bf8`), and a layer
    with a bump map takes the sun as its light (`TerrainBump`). A demo's approximation: the game lights each
    terrain vertex by its own normal.
  
  The map's own lighting picked again puts every one back as it was (the same lights, buffers and materials
  as the level made them).
* **What it leaves**: the indoor pair (the surfaces a level lights from inside keep their own; the page's
  indoor light, #705, sets it: "Indoor light and the shade" below), the
  lava's key colour (BF_LavaMaterial's v0, taken as the level loads), the sky (the sky menu's: a map keeps
  the sky it has under Night, and e01's there is a night one with its moon) and the fog (#699: the test map's
  pale blue haze keeps its horizon light at Night). A level with no directional light at all, none of the
  level list's, keeps the made-up sun `spawn_lighting` gives it.
* **Saved** with the map (#188's file): a member of its own, `lighting` ("The file", below), where the map has a
  lighting or an indoor light (#705) of its own, or members of it this demo doesn't read (a later demo's:
  they're the file's, kept whatever row
  is picked after, the map's own too, `FileLighting`, `MapLight::file`); a map at its own with nothing kept
  writes none. A file without one, an older demo's, lights the map as its own (the same frames as before #704).
  One the page couldn't have set (a brightness past 1, a colour past 1, a member missing) is left out with a
  line ("the lighting: its sun's brightness 1.5 isn't from 0 to 1 (left out)"), the map lit as its own, and
  kept as #699's fog is: written back while the map has no lighting of its own. A brightness past 1 by no more
  than 1/10000 (`READ_SLACK`: an earlier build of #704 wrote mp7's 1.0000082) is read as 1.
* **Each map starts at its own lighting**, as it starts: play_editor.rs `start_map` (`OnEnter(Playing)`, after
  testtools.rs `reset` has counted the map in `Session::maps`) calls play_editor_lighting.rs `start_map`, which
  lets go of what the last map set and kept (its file's members too), its light buffers and terrain, and a
  level's lighting still being read for it. That's before a map file's load can set the file's lighting later
  in the frame (play_editor_maps.rs `load_start`, in `MapsUpdate`; the lighting's `LightingUpdate` comes after).
  IMPORT LEVEL's map has its level's lighting, CREATE LEVEL's the test map's, and a level switch (the level
  tool's, BF_TEST_LEVEL) or a restart starts the map at its own too. It's started as the map starts, not by its
  count alone: a new session (the main menu's EDITOR, play_editor.rs `open_from_menu`) counts its maps from 1
  again, and before #704's third review its first map kept the last session's lighting (EDITOR, Night, the
  main menu, EDITOR: the new map opened at Night and Ctrl+S wrote `"lighting": {"from": "night"}` into it).
* **Not done**: the fill's colour and way, and the ambient's colour, are set by the rows alone; the terrain
  isn't lit by the light tool's lamps (#181). The indoor pair is #705's indoor light (below).

## Indoor light and the shade (#705)

`src/bin/play_editor_indoor.rs` (a placed piece's light), the map lighting's indoor light
(`src/bin/play_editor_lighting.rs`) and `src/bin/play_editor_shade.rs` (the ground's Shade). Part 2 of #704's
map lighting: a made map's tunnels and rooms lit as a level lights its own from inside, The Anvil's tunnels
(m14_a) the model. Demo tooling (the game has no editor): the switch, the page, the brush and their words are
the demo's; which pair lights a surface, what the pairs are, and how the ground is darkened are the game's.

* **What the game does**: each placed object has a light-usage (its game-object's h_1eb6a442; the names
  LU_NONE, LU_INDOOR, LU_OUTDOOR and LU_GEOSET at `0x3bf954` for 0 to 3). The wrapper material's draw
  (`0x9f3c0`, the object's +0x44 read at `0x9f3ff`-`0x9f42f`) has FUN_000dcc10 put the pair it names in the
  vertex program's light slots (c16-c19): the level's indoor pair (its lights flagged h_e02aba1c) for
  LU_INDOOR, the outdoor pair (h_1f416687) for LU_OUTDOOR, each geoset's own flag (h_f89cd77d) for LU_GEOSET;
  LU_NONE puts none and keeps the last object's (the demo: the outdoor pair, `level_scene::indoor_lit`). Both
  pairs add to the one ambient the view sets (c14, FUN_000d9f00 at `0xda19b`; vertex program 0x19 at
  `0x3cf840`). Of the levels' 23,670 placed game-objects 22,418 are LU_GEOSET, 428 LU_OUTDOOR, 345 LU_INDOOR
  and 479 have none (decompiled/xml levels-*.xml). m14_a: 96 of its placed parts lit indoors (`BF_LIGHT_LOG`
  as it loads: "96 placed parts lit by the indoor pair"), its tunnels among them, by its indoor pair: the key
  h_03a7075e (slot 0: both its indoor lights are enable-specular, so `file_slots` puts the file's second,
  this one, first; 0.05 0.07 0.11, toward 0.62 -0.52 -0.59) and the fill h_0aa037c8 (0.15 0.06 0.03, toward
  -0.73 0.62 0.27); its object ambient 0.141 0.071 0.204, and its lanterns' lamps (h_ea460e64: 0.94 0.32 0.05,
  9 m).
* **As its level** (what everything is placed with): a scenery piece by the light-usage its level gives its
  type most (bf/pieces.rs `Piece::light_usage`, counted over the type's game-objects in its level file; a
  tie, which 20 of the levels' types have, goes to the higher value, LU_GEOSET each time: the demo's choice),
  and where that's LU_GEOSET by its geosets' own flags, so a piece of m14_a's tunnel is lit indoors where
  m14_a lights it so (play_testscenery.rs, `indoor_lit`). That's new with #705: the demo lit every placed
  piece by the outdoor pair before (see "Saved" below for a map made then). An object of the object tool's as
  the tool draws it, as before: the hummer by its geosets' flags (LU_GEOSET, play_placed_vehicles.rs
  `LIGHT_USAGE`), a pickup, a gun, a breakable and a turret by the outdoor pair. A copy of a level's own object (Ctrl+C, Ctrl+V) takes
  that object's own light-usage where it's LU_INDOOR (indoor) or LU_OUTDOOR or none (outdoor:
  `LightUse::of_usage`); one that's LU_GEOSET is pasted as its level, its type's most common light-usage and
  not its own: 72 of the levels' LU_GEOSET placements are of a type mostly lit otherwise (m14_b's h_fdc73242:
  27 LU_OUTDOOR, 3 LU_GEOSET), and a copy of one is lit as its type mostly is (322 placements in all differ
  from their type's most); a level object pasted as the object tool's thing is lit as the tool lights it. The
  switch has no light of a placement's own geosets beside its type's (a follow-up).
* **Indoor and Outdoor** (the selection's switch, "Its light" in "The selection" above; `relight`): every part
  of the thing by the map's indoor pair, or every part by its outdoor pair, as LU_INDOOR and LU_OUTDOOR light a
  level's. A part drawn by a level material takes its indoor or outdoor copy (`Lamps::indoor`, made once a
  map); one drawn by bevy's standard material (the object tool's models, which the outdoor pair lights) is
  drawn indoors by a level material made from it, with the map's light buffer (a level's lamps of the indoor
  pair light it then, as they light the level's indoor surfaces), and outdoors as it was; back to as its
  level, each part takes its own material again (`OwnLook`). Parts made under the thing later are switched as
  they come: a hummer's wheels cut at its first drive (play_driving.rs `pose_wheels`, which gives them their
  part's `OwnLook`), and a turret's stand, a root of its own (`StandUnder`), with it. What a switched thing
  leaves when it's destroyed, under roots of its own, keeps the light it had (play_editor_indoor.rs `LitAs`):
  a hummer's wreck (play_vehicle_wreck.rs `wreck`) and a breakable's or a turret's debris and remains
  (play_scenery.rs `break_scenery`); nothing selects them, so they keep it.
* **In a ship's room** (#1016): a thing that lies in a placed ship is drawn as one switched indoors is, but with the light
  buffer of the room it's in, the one the room's walls have: that room's lamps, and the ship's weak light in place of the
  map's sun and ambient. So at Night a crate in a lit room is lit. It's so for one as its level and one switched
  indoors; one switched outdoors keeps the map's outdoor pair. Which room it is in goes by where its lowest point is
  (play_ships.rs `Rooms::light_at`, `room_at`, ours): with the ship's floor under it and a ceiling of the ship's over it,
  it's the room of the nearest lamp in clear sight from half way up to that ceiling. That is asked again when it has moved by a
  quarter of a metre, and for everything when a ship comes, moves or goes; in none, it has its own light back in the same
  frame. What it leaves when it's destroyed goes by its own place in the same way.
* **The map's indoor light** (the map lighting page's `Indoor light...`; `BF_EDITOR_LIGHTING=<s>,indoor`): a
  key (slot 0), a fill and an ambient, set as the outdoor ones are, on a page of its own (`Outdoor light...`
  goes back). Its rows: `This map's own (<zone>'s indoor pair)` (a level's indoor pair, `file_slots` of its
  indoor lights, and the ambient the map's lighting gives the view now, which the indoor surfaces take while
  the indoor light is the map's own: the level's object ambient while the map's lighting is its own, Night's
  at Night; a value changed starts from those; the test map has no indoor pair, so its own is `This map's own
  (its outdoor light)`: an indoor surface there is lit as an outdoor one, as before #705), `Dark (the lamps alone)` (`dark`:
  no pair, Night's ambient, so the light tool's lanterns light it) and every level's indoor pair with its object
  ambient (read with its lighting, `read_level`). Its buttons are the outdoor page's, `Key` for `Sun`: both name
  a pair's slot 0, a level's key, which outdoors is its sun (on m14_a the indoor `Key` is h_03a7075e, the light
  Night borrows for its `Fill`). Its note:
  `Indoor: as m14_a; on the indoor parts`, then the key and the fill and ambient as the outdoor page's. On a
  level it goes in the level's light buffers as their indoor pair and indoor ambient (`set_level`,
  level_scene.rs `indoor_pair_into`), the map's own putting back the level's; on the test map in the one buffer
  its placed scenery shares (play_editor_indoor.rs `Indoor::flat_lamps`, `flat_lights`: the floor's key and
  fill as its outdoor pair, by which lamps.wgsl's `indoor_swap` knows bevy's lights, and the indoor light; with
  none set, its pairs empty). The ambient is the demo's: the game's indoor and outdoor surfaces share the
  view's, so a level row's is its object ambient and with the map's own the indoor surfaces take the map's;
  set, an indoor surface takes it in the map's ambient's place (lamps.wgsl: bevy's ambient term, its diffuse
  and specular approximations x the colour x the occlusion, `indoor_ambient` in the light buffer).
* **The Shade** (the ground tool's `Shade` row; `BF_EDITOR_GROUND=<s>,shade`, then `stroke` and `hold` as a
  texture's): darkness painted on the ground, from none to full shade, where a tunnel or a room over it keeps
  the light off: the editor's equivalent of a level's baked terrain light. The game draws its terrain by its
  baked light map alone (level.rs `Level::baked_light`; its pass, vertex program 0x38 at `0x3d8bf8`, takes no
  point light), the demo as the texture x the light to the power 2.2 (`spawn_level`), and the levels' maps go
  from 0 to 255, many down to 0 (the 1st percentile 10 to 60 of 255, the 95th 230 to 255, over the levels'
  terrain-light blocks), so full shade, black, is within the game's own range. The shade is a layer of the
  ground's paint of no texture (`shade_key`), kept after the textures and drawn over them all: black, unlit,
  with the fog over it, blended at 1 - (1 - shade)^2.2 (`shade_alpha`), so what's under it is left at its
  light x (1 - shade)^2.2, the baked light of 1 - shade as `spawn_level` draws one. Its brush adds it as a
  texture's brush adds paint (the strength a second at the full weight), but at a vertex no more than the
  most weight the stroke's brush has had there (`stroke_paint`), so the brush's falloff is the shade's edge,
  fading out as a level's baked shadow does (the product owner's choice in #705's review: shade added up to
  all of it, as paint is, filled the radius to its rim and left a hard step one cell wide on the ground's
  grid); a stroke along a path, or the brush held nearer, shades more, and a falloff of 0 leaves a hard edge.
  It leaves the textures alone, a texture's brush leaves it alone, and Erase takes it off with them, on
  purpose: Erase is back to the floor ("Erase: the paint and the shade taken off, back to the floor"; a brush
  that takes off the shade alone is a follow-up). It isn't one of the 8 textures. A stroke is a step ("Shaded: 15 frames, 0 textures and shade on the ground"; Erase's
  "Erased: ..."). Whatever lights the ground under it is darkened alike, the light tool's lamps too: the lamps
  are added inside the ground's and the paint's own materials (lamps.wgsl), and the shade is drawn over them,
  unlit. The game's terrain takes no lamp, so paint less shade where a lantern's light falls; keeping the lamps
  over the shade would take the shade into those materials, before their lamps (a follow-up).
* **Characters** take the outdoor pair wherever they stand, as on the demo's levels
  ([levels/known-gaps.md](levels/known-gaps.md): the game gives one the indoor pair on ground flagged indoor,
  changing pair at most every 0.8 s; not in this ticket).
* **Saved** with the map ("The file" below): an object's or a piece's `"light": "indoor"` or `"outdoor"` (none
  for as its level), the ground's `shade` (its weights by rows, where any is painted) and the lighting's
  `indoor`. A file without them, every one before #705, loads with every thing as its level, no shade and the
  map's own indoor light, and saves again with the same members. On the test map it looks as it did; on a game
  level (m14_a, sdm_e34) its pieces of indoor types are now lit by the level's indoor pair, where the demo lit
  every placed piece by the outdoor pair before (m14_a's tunnel pieces darker): the product owner kept that new
  look (#705's review).
* **Not done** (out of scope): shadows the scenery casts; a lantern that brings its own lamp and flame (the
  light tool's lights stand in); the lamps' light kept over shaded ground, and a brush that takes off the shade
  alone ("The Shade" above); a placement's own LU_GEOSET, its geosets' light where its type's most is another
  ("As its level" above).

## Saving and loading a map (#188)

`src/bin/play_editor_maps.rs`. The demo's own map file: what the editor made on a level or on the flat test
map, saved as JSON in a folder of the player's and loaded back as it was. Not a game format: the game has no
editor and no map files (its levels are its archives), so no default.xbe function is behind it. The shared
machinery for the later tickets: what they add to a map (#189's lights, the first, #704's lighting, #532's scripts, #652's
tunnels) is a section of its own in the file ("The file", below), and #309's editor menu loads from the same
folder.

* **Saving**: Ctrl+S in edit mode saves under the map's own name (the one it was loaded under or last saved
  as: the level tool's "now:" line reads `now: flat (the map "flat test")`; a map a level switch starts, or
  the first of a new session from the front end's EDITOR, has none, but one CREATE LEVEL named, #690:
  "From the front end"), else `<level> <n>` (`test map <n>` on the
  flat floor) with the first n no saved map has. The level tool's (L) second button, `Save as "<name>"`, saves
  under what's typed in its search box (the box filters the list as well; the button keeps the name), else as
  Ctrl+S does, and says `(Ctrl+S)` after the name when it's Ctrl+S's (#188's review: Ctrl+S had taken the
  typed text too). `BF_EDITOR_SAVE` saves under its name, else as Ctrl+S (in play too). A name is kept
  without control characters (a line break, a tab: each a space) and 200 characters at most (`clean_name`;
  a line break had left the status bar's message without its closing quote). The file is `<name>.json`, the
  name's characters other than letters, digits, spaces, `_` and `-` made `_`, 60 at most (`map` for none; a
  name Windows keeps for a device, `CON`, `PRN`, `AUX`, `NUL`, `COM1`-`9`, `LPT1`-`9`, gets a `_`). Names can
  meet in one file name (`café` and `caf?`, `a/b` and `a_b`, `.` and `_`, names alike in their first 60
  characters, `Mine` and `mine` on Windows). The map's own file, the one it was loaded from or last saved to
  (kept by its canonical path, `MapFiles::own`; a new map has none), is written over without a word: Ctrl+S on
  a loaded or saved map never asks, and the same map saved under a name that makes its own file name doesn't
  either. Any other file there asks first (#188's review, the product owner's call; `target`, `Replace`): a map
  file of another name, and one of the same name too (a fresh map saved as "castle" over yesterday's
  castle.json, a copy loaded from `castle - Copy.json` and saved over its original, a map loaded by its path
  from outside the folder and saved over a map file there of its name; a file of no name is its stem's), or a
  file that isn't a map file: `Replace the saved map "castle"? Y/N` on the status bar (the HUD's message line
  in play), and in the level tool's note with its two buttons turned to `Replace it (Y)` and `Don't save (N)`
  (Enter loads nothing meanwhile). A plain Y or the first button writes over it (`Saved map "Castle" in place
  of the saved map "castle"`); N or the second saves nothing (`Map not saved: the saved map "castle" kept`).
  The keys are taken before anything else reads them (`answer_keys`: Y and N open the sky and NPC tools
  otherwise; Ctrl+Y stays the redo). The question stays up until it's answered, through F5 to play and back,
  in the place of the other messages meanwhile (the product owner's to change if it gets in the way); another
  save asked meanwhile asks its own question and a new map drops it, each unsaved ("map file: "Castle" not
  saved: another save was asked for before the question was answered"). A save writes the whole file beside
  the old one and moves it over it (play_settings.rs `write_atomically`: a crash mid-write leaves the old one). The status bar says `Saved map
  "flat test"`, the console where and what ("map file: saved "flat test" (8 placed, a ground of 64 cells a
  side with 1 texture, 1 pool) to ..."). Not while a load is still making its things ("Map not saved: still
  loading map ...").
* **What a map file holds**: the map as made, not as played:
  - its level;
  - each placed thing (`Placements`): an object by its kind and type (a grenade by its type's name; a turret's
    team; an effect that stays by its effect type or ALE effect, #691), a scenery piece by its level, type and archetype, a ship by its name (#1016), an NPC by its number, type, team, fight or dummy,
    follow, frozen, the level placement it came from and the gun given to it (#629); where it was put, its turn
    and whether it was put in the air. What play did to it (taken, broken, killed) isn't the map's: each is
    saved where it was put;
  - each light (#189, "Lights" above): its number, colour, intensity and range, where it was put (its middle),
    its turn and whether it hangs;
  - the level's own objects the selection moved, turned or deleted (#187, play_editor_select.rs `LevelEdits`):
    each by its place in the level's objects, with its type and name to check it by, and its pose now or
    deleted;
  - the ground, its paint, its holes and its pools (#194, #195, #692, #186; the flat test map's);
  - the sky and the music picked on the map (the sky and music tools, play_testworld.rs `World::picked`), in
    the words of the hooks that pick them (`BF_TEST_SKY`: `none`, `map`, a level; `BF_TEST_MUSIC`: `off`,
    `map`, a level, `bank:<name>`, `track:<level>:<n>`); with none picked, nothing: the map's own;
  - the fog set on the map (#699, "The fog" above): on or off, its colour, where it starts and ends; with none
    set, nothing: the map's own (a level's, the test map's 25-90 m);
  - the squad's four slots, the guns the editor gave them (#302, #629) and the loadouts a predefined
    squad of Reloaded's own nine gave them (`Guns::squad_guns`, the file's `weapons`);
  - the edit camera (a save in edit mode).

  Not in it: the selection's history (a loaded map's undo starts from it) and the session's settings (the
  brush, the camera's speed, invincibility). What later tickets add (#189's lights, scripts, tunnels) is a
  section of its own; an older demo keeps it ("Kept", below).
* **Loading**: the level tool lists the saved maps after the levels, under "saved maps", each with its level
  (play's level menu too); a row picked, Enter or the first button (`Load "flat test" (Enter)`) loads it.
  `BF_EDITOR_LOAD` loads by name or path, and `BF_TEST_MAP_FILE=<path>` at the start (the session's first map
  is the file's level then, and `BF_MAP` is passed over with a line). The file is read whole and checked
  before anything changes; its level is switched to as the level tool's own switch does (what's on the map
  goes; the file's level may be the one already up), then on the new map, a frame at a time:
  1. the file's numbers kept for its things (and for the entries it keeps): a thing placed while they're
     made takes a number after the highest (#188's review: a medkit placed while a piece was built took its
     number 2, and the piece replaced it); a file's thing whose number a thing on the map has already (a
     hook's due on the map's first frame: the hooks run first), or an NPC whose NPC number one has, is made
     under a new one after the highest, with a line ("map file: placed thing 1 is made as 9: a thing on the
     map has its number", "placed thing 9's NPC 1 is spawned as NPC 3: ..."; `keep_numbers`); the ground and
     its pools put in (`Ground::load`), each paint layer
     and pool of a level of the level list (a zone names the archive its texture or liquid is read from: one
     that isn't a level could name a file anywhere, a UNC path among them; #188's review); the edit camera put
     where it was; the fog set (#699: on the camera the frame after; a file without one leaves the map's own);
     the sky, the music and each squad slot that differs asked of their hooks, each checked
     first as its hook would (play_testworld.rs `pick_problem`; a slot's type with its model), so one that
     can't be is one of the load's problems, not a hook's line; the slots' guns given;
  2. the frame after, the ground in the arena, the placed things made by their own tools as the selection's
     undo makes them again (`Asks::remake`): each under its own number (an NPC under its NPC number too; the
     next new one's number comes after the highest), none of it a step of the history; people and things in a ship or by
     one after that ship (#1016, "Ships" above); the level's objects
     moved and deleted (`load_edits`; with `BF_TOOLS_LOG`, "map file: level object 261 (h_09a6856d) moved to
     [-41.37, 28.92, 28.89] turned 45 deg", "level object 262 (h_09a6856d) deleted"). With scenery among the
     things, only the pieces and the lights are asked for here, and the people, pickups, guns, vehicles and
     the rest once every piece is in (`wait_for_pieces`, #1045): a character or a pickup comes down on the
     floor under it as it's made, and a piece is made only once the list of every level's pieces is read and
     its archive loaded, on threads, frames later, so one saved on a rock came down on the ground under it,
     one past the edge of the ground was brought onto it or fell out of the world, and the next save wrote the
     wrong place. A piece that can't be made (not in the list, or its archive can't be read) is given up on
     by the scenery tool and counts as in (`BF_TEST_SCENERY_FAIL` has an archive fail). One neither made nor given up on holds the rest for 60 s after the
     last one came in, then they're made without it, with a line ("map file: "x": 2 of its 3 pieces are in,
     and no more for 60 s: the rest goes down without them"). A ship is of the rest, and what is in or by it waits
     for it in turn. With `BF_TOOLS_LOG`: "map file: "x": 4 placed
     things asked for (2 of them once the scenery is in), 0 level objects", then "map file: "x": its 2 pieces
     are in (or given up on): 2 things asked for". A thing taken off the map while the load waits (the
     selection's Delete, the NPC tool's) counts as made: the others don't wait for it, and it isn't reported or
     kept, so a save doesn't bring it back; one an undo is making again is waited for till it's back. Loading a
     map with no scenery asks for everything here, as before;
  3. once they're made (or their tool gave up on them: a scenery piece whose archive couldn't be loaded,
     `Asks::unmade`, which had kept the load waiting its 60 s), the lists that check them are in (the scenery
     pieces', the ground textures' and the liquids', read on threads) and the sky and the music it asked for
     are taken by their hooks and up (their own messages had come after "Loaded" and replaced it three frames
     on: #188's review), what came of it: `Loaded map "flat test"` on the status bar, or `Loaded map "unknown
     things": 11 problems (on the console)` and a console line each (the first 50, then how many more); a
     release build, which has no console, names its log there instead, `(see logs\latest.log)`, or `(see
     latest.log in AppData)` for an exe whose folder can't be written (play_editor_maps.rs
     `loaded_line`, play_release.rs `said_short`: #833's review, #841). The map's name is cut with "..."
     where the line won't fit the bar's right part (`status_room`: 499 px at 1280 wide), so what comes
     after it stays whole. Before #841 the line named "in logs\latest.log beside bf_play.exe", or a
     %LOCALAPPDATA% log by its whole path, and was cut at its end at 1280 wide, before the exe's name or
     the log's. A load gives up waiting after 60 s of the map's clock and reports what wasn't made.

  The loaded map's name is the level tool's "now:" line's, and Ctrl+S saves it back under it. A capture's
  warm-up holds the map's clock at 0 for its first 69 frames, so a map loaded by `BF_TEST_MAP_FILE` is made
  before the first captured frame, but for a scenery piece, which waits for the pieces' list read on a thread
  (in one of two runs of the flat map's file it came a few frames into the capture: "Loading the scenery of
  sdm_e34" on its first frames), and with scenery on the map for the people and objects held for it (#1045),
  which are made once the last piece is in.
* **Reported and skipped, never a crash**: a file that isn't JSON (`Map file corrupt.json not loaded: it isn't
  JSON at line 71, column 4: an object's member needs a name in quotes`: the status bar has the file's name,
  the console its path), isn't a map file (no `"format": "bf_play map"`), is of a later version (`it's version
  2, newer than this demo's 1`: a later version means a member means something else now; #188's review), names
  no level or one the level list hasn't, or is over 16 MB, isn't loaded, and the map stays as it was. A file
  with no name is named by its file. In a file that is loaded, an entry that can't be read or made is left out
  with a line saying which and why: "placed thing 20: an object of a kind this demo doesn't know ("rocket")
  (skipped)", "placed thing 21: no pickup h_00000001 in the object tool's list (skipped)", "placed thing 22: no
  character type h_00000003 with its model in the loaded data (skipped)", "placed thing 23: no piece
  sdm_e34:h_00000002 in the scenery list (skipped)", "placed thing 4294967295: its number 4294967295 is over
  1000000 (skipped)", "level object 3 (h_e04e5a0e): the level has no object there"; an NPC's level placement
  or gun the data hasn't is left off it (it's spawned without the placement, with its type's own gun); a sky,
  music or squad type it can't pick is left out (`its sky "nosuchsky" isn't one this demo has (left out)`); a
  fog the fog view couldn't have made (play_editor_fog.rs `check`: a colour of three numbers 0 to 1, a start
  from 0 nearer than its end, an end up to 2000 m; #699) is left out; a
  ground the editor couldn't have made (play_editor_ground.rs `check`: 1 to 256 cells a side, a spacing of the
  Spacing button's 0.25, 0.5, 1 or 2 m, on the floor, `(cells + 1)^2` heights in the editor's range, at most 8
  layers, no texture twice, weights 0 to 1; #692: its hole runs on its grid, "its hole run 2 (2, 0, 3) isn't on
  its grid of 4 cells a side") or a pool it couldn't (play_editor_pools.rs `check`, each pool
  named by its own place in the list; #692: one over a hole, "pool 2: A pool needs a bottom: a cell under it is
  cut out (Fill it first) (left out)") is left out; a paint layer or pool whose zone isn't a level of the list
  is left out; a paint layer whose texture the list hasn't (a stale key) is kept and not drawn
  (`Painter::unknown`); a pool whose liquid the list hasn't is taken off (`Ground::drop_pools`: the arena's
  pools would wait for it); a file made on a level has no ground or pools to load (they're the flat test
  map's), and one that has them there is told so. A number used twice keeps the first.
* **Held to what the editor makes** (#188's review): a thing's number and an NPC's number 1 to 1,000,000
  (`MAX_ID`, play_editor.rs: one of u32's last had loaded, and the next thing placed overflowed the count).
  The tools number nothing past it: once a file's thing (or NPC) numbered 1,000,000 is loaded, a thing placed,
  spawned, pasted or duplicated after it isn't, and the status bar says so ("Can't place Medkit h_f5123ace: its
  number would be over 1000000"; such things had been numbered past it, saved, and skipped as over it on the
  next load), and a file's thing whose number a thing on the map has (a test hook's, placed on the map's first
  frame), with no other left, is skipped and kept (a save leaves it out while that thing is on the map). The
  editor numbers from 1, one more a thing, so only a file written by hand gets there. The first 4096
  placed things and 10,000 level objects' changes read (`MAX_PLACED`, `MAX_LEVEL_EDITS`; the rest is one line,
  "3 placed things past the first 4096 (skipped)"); a place (a thing's, a level object's, the camera's) past
  10 km of the map's middle along an axis brought to that edge with a line (`MAX_REACH`: places of 3e38 m had
  loaded), a pool past it left out.
* **Kept** (#188's review): what this demo doesn't load of a file goes back into it when the map is saved, as
  it was: a top-level member it doesn't know (a later ticket's `scripts`; a demo before #189 the `lights`), each
  entry of `placed`, `lights`, `level_objects` and `pools` it skipped (one it couldn't read, one past a cap, a
  thing its tool couldn't make on this data, a light past the 128 a map takes, a level object that isn't in this
  level, a pool of a liquid or a zone the list hasn't), and a
  ground it left out (written back while the map has no ground of its own), and a fog (#699: written back while
  the map has none set). The console says how many ("map
  file: 9 of its entries and sections this demo didn't load are kept with the map: a save writes them back").
  The file's numbers are kept for them too, and a skipped entry whose number a thing on the map has now, or
  whose level object the map has changed, is the map's now and goes. A member of an entry this demo reads
  isn't kept (a thing's unknown member, an NPC's placement or gun the data hasn't).
* **The folder**: `%APPDATA%\BruteForceReloaded\maps` (beside the settings file, play_settings.rs
  `user_folder`), made by the first save; `BF_MAPS_DIR=<folder>` in its place. A run that leaves the player's
  folders alone (play_settings.rs `private_run`, the thumbnails' cache's rule too: a test run, a capture,
  `BF_BACKGROUND`, a `BF_TEST_*` or `BF_EDITOR_*` hook ..., or `BF_SETTINGS` set, as an agent's sound or input
  check sets `BF_SETTINGS=none`; #188's review) has none unless `BF_MAPS_DIR` names one: it lists nothing and
  refuses its saves ("Map not saved: no maps folder: this run saves only into BF_MAPS_DIR"), so an agent's run
  never reads or writes the player's maps. The listing is made again as each map starts and after each save:
  each `.json` file whose first 4 KB say it's a map file and name its level (and the map's name, else the
  file's is shown; the writer puts them first), by name; other files aren't listed, whatever they hold (a name
  with an escape of a character that isn't ASCII, `"\é"`, crashed json.rs's error and with it every editor
  session's start: #188's review). Those members are the file's top level's only (`top_string_span`, #309's
  review): a file with no top-level `name` had been listed under the first `name` in it, a light's or a placed
  thing's (`h_128f3de2`), and the front end's rename, which reads the top level, changed nothing the list showed.

### The file (version 1)

JSON, UTF-8, two-space indents. A name is a hash written `h_` and eight hex digits (a reader takes one to
eight, any case). Places are the world's metres (x, y, z, y up), turns radians counter-clockwise from
above. A number is written as the shortest text that reads back to the same 32-bit float, so a map saved,
loaded and saved again is the same file to the byte, but for its name.

```json
{
  "format": "bf_play map",
  "version": 1,
  "name": "sdm test",
  "level": "sdm_e34",
  "camera": { "at": [-41, 35, 19], "yaw": 3.1415927, "pitch": -0.43633232 },
  "sky": "sdm_e13",
  "music": "sdm_e13",
  "fog": { "on": true, "colour": [0.003921569, 0.015686275, 0.09411765], "start": 100, "end": 700 },
  "lighting": {
    "from": "night",
    "sun": { "colour": [0.41935533, 0.5483873, 1], "brightness": 0.2431375,
             "toward": [-0.07384054, 0.69779164, -0.7124846] },
    "fill": { "colour": [0.5, 0.6785728, 1], "brightness": 0.109804, "toward": [0.61856425, -0.52181417, -0.5874422] },
    "ambient": { "colour": [1, 0.92856365, 0.8571455], "brightness": 0.054902 },
    "indoor": { "from": "dark", "key": { "colour": [1, 1, 1], "brightness": 0, "toward": [0, 1, 0] },
                "fill": { "colour": [1, 1, 1], "brightness": 0, "toward": [0, 1, 0] },
                "ambient": { "colour": [1, 0.92856365, 0.8571455], "brightness": 0.054902 } }
  },
  "squad": {
    "types": ["h_f1da9590", "h_023e2095", "h_1639d89c", "h_fc310d72"],
    "guns": [null, null, null, null]
  },
  "placed": [
    { "id": 2, "kind": "npc", "number": 2, "type": "h_1639d89c", "team": 1, "fight": false, "follow": false,
      "frozen": true, "at": [-46, 29.26, 36], "yaw": 1.9198623, "air": false },
    { "id": 3, "kind": "object", "object": "breakable", "type": "h_09a6856d", "label": "Supply crate",
      "light": "indoor", "at": [-45, 29.17, 31], "yaw": 0, "air": false }
  ],
  "lights": [
    { "id": 4, "colour": [0.847059, 0.427451, 0.176471], "intensity": 1, "range": 15,
      "at": [-44, 31.67, 33], "yaw": 0, "air": true }
  ],
  "level_objects": [
    { "index": 261, "type": "h_09a6856d", "name": "h_e45338bd", "at": [-41.3748, 28.92481, 28.894043],
      "rotation": [0, 0.38268346, 0, 0.9238795] },
    { "index": 262, "type": "h_09a6856d", "name": "h_f65d5991", "deleted": true }
  ],
  "pools": []
}
```

(The writer puts each placed thing's members on lines of their own; the example is folded.)

| Member | What |
|---|---|
| `format` | `"bf_play map"`: what the file is. Without it the file isn't loaded |
| `version` | 1. A later ticket that adds a section or a member an older demo can pass over (and keeps) keeps the version; one that changes what a member means raises it, and an older demo refuses that file, saying so (#188's review). None: an older file's, read as this one |
| `name` | the map's name: the level tool's row |
| `level` | the level it's made on, a zone of the level list (`flat` for the test map) |
| `bare` | `true` on a map the front end's CREATE LEVEL made (#309): the flat test floor bare, without the test map's pillars, weapon rack, pickups and music (play.rs `bare_floor`), and with a ground the map ends at its edge (#674, "The edge of a created map" above). Written only then, after `level`, and read only with `level` `flat`; anything but true or false is a problem, left out. None: false, the test map as it is |
| `camera` | the edit camera: `at`, `yaw`, `pitch` (rad). None: the editor's own place for it |
| `sky`, `music` | the picks, as `BF_TEST_SKY` and `BF_TEST_MUSIC` name them. None: the map's own |
| `fog` | the fog set on the map (#699, "The fog" above): `on` (none: true), `colour` (red, green, blue, 0 to 1 each, sRGB), `start` and `end` (m from the camera, 0 to 2000, the start nearer). Written after `music`, only when a fog is set. None (an older file's too): the map's own, a level's or the test map's grey-blue from 25 to 90 m. One the fog view couldn't have made is a problem, left out and kept |
| `lighting` | the map's lighting (#704, "Map lighting" above), written after `fog` where the map has one of its own or members of it this demo doesn't read: `from` (the row it came from, `own`, `night`, `day` or `level:<zone>`, kept when its values are changed after; none: `own`), `sun` and `fill` (`colour`: the hue, red, green, blue, 0 to 1 each; `brightness`, 0 to 1; `toward`: the way toward the light, x, y, z, not all 0, used normalised), `ambient` (`colour`, `brightness`) and `edited` (`true` where a value was changed after the row was picked; none: false). `own` with no `sun`, `fill` or `ambient` is the map's own lighting, written so when the file has members of it this demo doesn't know and nothing else. A brightness past 1 by no more than 1/10000 (an earlier build's mp7 key, 1.0000082) is read as 1. One the page couldn't have set (a value out of its range, a member missing) is a problem, left out (the map lit as its own) and kept: written back while the map has no lighting of its own. Then `indoor` (#705, "Indoor light and the shade" above), where the map has an indoor light of its own: its `from` (`own`, `outdoors` (the test map's own, its outdoor light), `dark` or `level:<zone>`), `key` (slot 0, as `sun`), `fill`, `ambient` and `edited`; one the page couldn't have set is a problem as the rest. A member it doesn't know (a later demo's) is kept whatever row is picked after and written back after its own. None: the map's own lighting (every file before #704) and indoor light (before #705) |
| `squad` | `types`: the four slots' character types (null: empty), `guns`: the guns given them (null: the type's own), in the roster's order (Brutus, Flint, Hawk, Tex's places); `weapons`: a slot's loadout (a list of gun hashes in the inventory's order, null or an empty list for its type's own), only where a slot has one (a predefined squad's of Reloaded's own nine, 2026-12-18 and 2026-12-19; an older build that saves the map drops it, a member of `squad` it doesn't know) |
| `placed` | the placed things: `id` (the thing's number, from 1), `kind`, what it is (below), then `at` (an object's lowest point, a piece's origin, an NPC's feet), `yaw` and `air` (put in the air: it falls, or hangs where it was put), and `sunk` (#769, "Under the ground" above: how far, m, a piece or an object is set into the ground; written only where it is, so a map with nothing sunk is written as before. Its `at` is where it is, under the ground already: `sunk` says where its ground is, `at` that much up. None: on the ground, as every file before #769; read as none for one in the air, an NPC, a loose object and a hummer, and a light's entry passes it over unchecked; under 0, past 10000 or not a number is a problem, the entry skipped and kept). An older build of Reloaded passes `sunk` over (a member of an entry it reads isn't kept): it makes the thing where it is, under the ground, but takes it as standing there, and its save has no `sunk` |
| `lights` | the lights (#189, "Lights" above): `id` (numbered as the placed things are: a number is one thing's or one light's; a light whose number another entry has is numbered after the file's highest), `colour` (red, green, blue, 0 to 1 each), `intensity` (0.1 to 2; none: 1), `range` (m, 2 to 80), then `at` (its middle), `yaw` and `air` (none: true). One the light tool couldn't have made is skipped and kept, as are those past the first 128 |
| `level_objects` | the level's objects changed: `index` (its place in the level's objects, `BF_EDITOR_EDIT`'s `level:<i>`), `type` and `name` (it's loaded only if the level's object there is of that type and name), then `at` and `rotation` (x, y, z, w: its root's pose), or `deleted: true` |
| `ground` | the editor's ground (none: none): `origin` (x, z: its least corner), `spacing` (m), `cells` (a side), `heights` (`cells + 1` rows of `cells + 1`, the world's heights, each row along x, the rows along z), `paint` (its layers in the order they're drawn: `level` and `material`, the texture's, and `weights`, rows as the heights', 0 to 1), then, only with any, `shade` (#705, the Shade brush's: `weights`, rows as the heights', 0 to 1; a paint layer of the level `shade` is refused, the name being the shade's; none, no shade, as every file before #705) and `holes` (#692, the cells the Cut brush took out: runs along x, `[i, j, n]` for n cells from cell (i, j), cell (0, 0) the one at `origin`; `"holes": [[29, 4, 6], [27, 5, 10]]`). None: no holes, as a file from before #692 has it, so a ground with none is written as before and an older file loads unchanged. An older demo passes the member over (a member of an entry it reads isn't kept, as #629's `gun` before it): it loads the ground whole, its holes the ground at the heights they were cut at, and its save has none. A run off the grid, or not three whole numbers, leaves the ground out (kept, "Kept" above) |
| `pools` | the ground's pools: `level` and `liquid` (the liquid type's level and name), `lo` and `hi` (x, z: its box's corners), `round` (the ellipse in the box), `surface` (its height, the world's) and `depth` (m, to its bed) |

A placed thing is one of:

| `kind` | Members |
|---|---|
| `object` | `object` (`pickup`, `weapon`, `grenade`, `breakable`, `turret`, `stand` or `turret_on_stand`; since #691 `effect` and `ale_effect`, an effect that stays: "Effects that stay" above; since #662 `vehicle`, the drivable hummer, `"type": "h_f624d98a"`, and since #824 the choppers, `"type": "h_f96a4b05"` (the attack chopper) or `"h_f8f66fa8"` (the transport chopper); saved where it was put whatever play did to it: "Vehicles" above), `type` (its type; a grenade's, its type's name, not its place in the map's list; an `effect`'s its effect type, made again as the effects group's entry if that group has it, else as the damage group's; an `ale_effect`'s its ALE effect's name hash), `team` (a turret's), `label` (the object tool's row, for a reader: not read back), `light` (#705: `indoor` or `outdoor`, the selection's switch; none, as its level; another word is a problem, the entry skipped and kept) |
| `scenery` | `level` (the level whose piece it is), `type` (the piece's type) and `archetype`, `light` (#705, as an object's), `lift` (#1001: how far, m, a door's or gate's `at`, its origin, stands over the floor it was put on, under 0 for a sunk one; written only where it isn't 0, so a map of no doors and one from before it are as before, and its doors stay where they were; past 10000 or not a number is a problem, the entry skipped and kept. A build from before passes it over: it puts the piece at `at`, where it stood, and its save has no `lift`), `pose` (#1001: `open` for a door or a gate standing open; `shut` or no member: shut, as every file before #1001 has it, so a map of shut doors is written as before; another word is a problem, the entry skipped and kept. On a piece that can't stand open `open` is kept as read and written back, with no effect. 0.2.1 passes the member over: its list has no sliding doors, whose entries it keeps, it shows the other doors shut, and saving the map with it shuts its doors). A door that works has, before `lift` (#725, "Doors that work" above): `opens` (`automatic` or `manual`; none: it stays shut or, with `pose`, open; with it `pose` isn't read), with `manual` its `switch` (`green`, or none; or `red`, Hawk's) and, for a switch that was moved or deleted, `switch_front` and `switch_back` (the one before the door and the one behind it: `[x, height, z, turn]` in the door's own frame, m and rad, its height over the door's floor, or `"none"`; no member: beside the door, where the game finds a place for it), `leaf` (`left` or `right`: the half that opens alone, with `pose` too; none or `both`: all of it) and `stays_open` (`true`: it stays open once it has opened, whichever way it does; none or `false`: it shuts again; on a door without `opens` it's kept as read and written back, with no effect). Another word or value, or a number that isn't one, is a problem, the entry skipped and kept. A build from before passes these over: the door stays shut there, and its save drops them. One that has them all but `stays_open` (the unreleased builds up to d2916086) passes that one over: the door opens as it's set and shuts again, and its save drops `stays_open` alone |
| `model` | (#1016) one of Reloaded's own ships, in words: `source` (`"reloaded"`) and `name` (`"atlas"` or `"phoenix"`, in any case), `at` the ground under its middle: "Ships" above. No other member: how it leans and how far its ramp comes down is the ground's doing where it's loaded. A source or a name this version doesn't have is a problem, the entry skipped and kept ("placed thing 2: a model this version doesn't have ("reloaded:space_whale") (skipped)"). A version before it doesn't know the kind ("placed thing 1: a thing of a kind this demo doesn't know ("model") (skipped)") and keeps the entry too; but people and things saved in the ship come down to the ground under it there, and a save from there has them there |
| `npc` | `number` (its NPC number), `type` (its character type), `team`, `fight` (false: a dummy), `follow`, `frozen`, and if it has them `placement` (the level placement it came from) and `gun` (the gun the editor gave it) |

A reader passes over members and sections it doesn't know, so a later ticket's section (`scripts`, `tunnels`
...; #189's `lights` the first) is a new member at the top that an older demo leaves alone and writes back after
its own ("Kept", above): `lights` came in at version 1, and so did #699's `fog`, #704's `lighting`, #705's
`light`, `shade` and `indoor`, #769's `sunk`, #1001's `pose` and `lift` and #725's `opens`, `switch`, `switch_front`,
`switch_back`, `leaf` and `stays_open`. A missing optional member is its default (`fight` true, `follow` and `frozen` false, no
team, no placement, no gun). The reader and writer are the crate's own, src/json.rs (no JSON library: a float
written and read back is the same f32 to the bit, a number keeps its text, an object its members' order).

## Test hooks

On the controlled character's clock (the stand-in carries it on), one map's like the other tools'
hooks (`BF_TEST_ON_MAP`, [testtools.md](testtools.md)); on a map the freeze held, that clock plus the time it
held (#192, `editor_freeze::hooks_clock`: "The freeze", above), so a hook's time is still the seconds since the
map began.

| Hook | Does |
|---|---|
| `--edit` (command line) | the test session starts in edit mode (in place of `--test`) |
| `BF_MENU_SCREEN=editor BF_MENU_GO=1` | the front end's EDITOR chosen, then its menu's TEST LEVEL (#309): LOADING, then the editor on the test map ([menu.md](menu.md); with the keys, `BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;a@2.5;down@3.5;down@4.0;down@4.5;a@5.5"`: EDITOR is the main menu's third entry since #310, TEST LEVEL its menu's fourth since #309) |
| `BF_MENU_SCREEN=editor_menu\|editor_create\|editor_name\|editor_load\|editor_delete\|editor_rename\|editor_import`, `BF_MENU_PICK=<n>` | the editor's menu (#309) and its screens: its entry n, CREATE LEVEL on ground n (0 the checker; `editor_name` with its Name row's keyboard open, #690), LOAD LEVEL on saved map n (its delete question up; its rename open), IMPORT LEVEL on level n ([menu.md](menu.md), the hooks); `BF_MENU_PRESS`'s `y`, `n`, `delete`, `erase`, `done` and `type=<text>` drive its question, its rename and CREATE LEVEL's name |
| `BF_TEST_EDIT=<s>[,<x>,<y>,<z>,<yaw>,<pitch>][;...]` | F5 in play: edit mode, the edit camera put there (else where it last was, else where the camera is) |
| `BF_TEST_PLAY=<s>[,start][;...]` | F5 in edit mode: play from the pointer; `start`: Shift+F5, from the map's start |
| `BF_TEST_POINTER=<s>,<x>,<y>` | the edit mode's pointer at that place of the window (0..1 across and down from the top left), as if the mouse were there |
| `BF_TEST_FREECAM=<s>,<x>,<y>,<z>,<yaw>,<pitch>` | in edit mode: the edit camera put there (without a pose: nothing) |
| `BF_TEST_STAYS=<s>[,stays\|once][;...]` | how the object tool puts its effects from then (#691, "Effects that stay" above): `stays` (or `on`, `1`) each a placement that starts again as its emitters end, `once` (or `off`, `0`) as they always were, or with no second word the other of the two (J with an effect picked, or the tool's fifth button). Once at first on each map; in edit mode and in play. Then `BF_TEST_PLACE` puts one as for any object |
| `BF_TEST_FLY=...`, `BF_TEST_HELP`, `BF_TEST_TOOL_CLOSE` | fly the edit camera; H (the editor's help); Esc (a menu closes) |
| `BF_EDITOR_INVINCIBLE=<s>[,on\|off\|1\|0\|toggle][;...]` | the squad's invincibility switch (#618, demo-own; `=1` alone is "flip at 1 s", not "on"; "Invincibility" above): set, or flipped with no second word, at `s`; in edit mode and in play. `0,on` is invincible from the start. The status line says "Squad invincible: on", `BF_COMBAT_LOG` / `BF_TOOLS_LOG` print it |
| `BF_EDITOR_FREEZE=<s>[,on\|off\|1\|0\|toggle][;...]` | the world's freeze (#192, demo-own; `=1` alone is "flip at 1 s", not "on"; "The freeze" above): set, or flipped with no second word, at `s` on the hooks' clock; in edit mode and in play. `0,on` freezes from the start (in play behind the level's start fade: black under the badge until the switch). The hooks the game's own modules read (`BF_TEST_GOTO`, `BF_TEST_THROW`, `BF_TEST_DRIVE` ...) stay on the sim time and wait out the freeze ("The hooks' clock" above). The status line says "World frozen   (F7: unfreeze)" / "World unfrozen", `BF_TOOLS_LOG` prints each switch with the voices it paused or resumed and the time held ("t 6.33: map editor: the world runs again (0 voices resumed; 3.07 s held so far)") |
| `BF_EDITOR_TOOL=<s>,<tool>[;...]` | the screen's toolbar (#520): a click on that tool's entry if it isn't open (`scenery`, `objects`, `npcs`, `squad`, `sky`, `music`, `level`, `gallery`, `select`, `ground`, `lights`, any case, a plural's s optional; open already: a line says so), sound and all; `none`: on the open tool's entry, which closes it |
| `BF_EDITOR_SEARCH=<s>,<text>` | the open tool's search box holds that text (no keys needed; nothing after the comma clears it) |
| `BF_EDITOR_ROW=<s>,<n>` | a click on the n-th row (from 0) of the open tool's list as the search leaves it, in the browser's order, once the list is in: all of it (`ToolList::partial`: the sky's and the music's lists wait for the levels' scan) |
| `BF_EDITOR_OPTION=<s>,<n>` | a click on the open tool's n-th button (from 0; one it hasn't is the error sound and a line) |
| `BF_EDITOR_SCROLL=<s>,<lines>` | the list scrolled that many lines (down for more than 0) |
| `BF_EDITOR_HOVER=<s>,<x>,<y>` (`<s>,off`) | the screen's pointer at that pixel of the window (from its top left), as if the mouse were there, until another or `off`: the hover's marks and tips in a capture (on a grid's tile, the status bar's whole name) |
| `BF_EDITOR_CLICK=<s>,<x>,<y>` | a left click at that pixel, on whatever of the screen is there (an entry, a heading, a row, the scroll bar, a button, the search box), the pointer left there. On the world it does nothing but say so (`BF_TEST_PLACE` and the tools' hooks are the world's clicks) |
| `BF_EDITOR_GRID=<s>[,on\|off]` | a click on the count line's Grid (`on`, or `grid`) or List (`off`, or `list`) of the open tool (#521); with nothing after the time, on the one not shown. The change sound when it changes the view |
| `BF_EDITOR_THUMBS=<s>,<folder>[,<category>]` | the open tool's rows as the search leaves them (only the categories whose name has `<category>` in it, any case), once its list is in, rendered into the folder (#521): `<nnnn>_<label>.png` each, 128 px, and `index.txt` naming what each shows ("0000_h_0513f18c.png  scenery sdm_e40 h_0513f18c", "0082_Vengar_aura__unused_effect_vengar_.png  icon Aura"). A line when the last is written: how long it took, how many were rendered, came from the disk cache, were icons or couldn't be made or had nothing to draw (`missing`: the cross's picture in their place), the cache's size (its PNGs) and the frames' thumbnail work on the main thread (the worst, and how many went over 4 ms and over 8; #522). Edit mode's: in play it waits |
| `BF_EDITOR_EDIT=<s>,<edit>[,<values>][;...]` | the selection's edits (#187), each as its key or button does: `select,<what>` (`placed:<n>`, `npc:<n>`, `switch:<n>[:back]` (placed door n's switch, the one before it or the one behind it, #725), `level:<i>` (its place in the level's objects), a level object's name (`fv_hummer_0`, or as its hash `h_xxxxxxxx`; with none of that name, the first object of that type), `pointer` (what's under the pointer, as a click) or `none`), `move,<dx>,<dz>[,<dy>]` (m, the world's axes), `moveto,<x>,<z>[,<height above the ground>]` (under 0: a placed piece or object set that far into the ground, #769; anything else to the ground), `nudge,<left\|right\|away\|back\|up\|down>[,fast][,alt]` (`alt`: with Alt held, a placed piece or object taken on down under the ground, #769), `drop` (End), `turn,<deg>` (counter-clockwise from above), `turnto,<deg>`, `copy`, `paste[,<x>,<z>]` (else at the pointer), `duplicate`, `delete`, `undo[,<n>]`, `redo[,<n>]`, `snap,<grid m\|off\|next>[,<angle deg\|off\|next>]`, `look`, `weapon,<weapon\|own>` (the NPC selected given that gun, a label in any case or a hash as `BF_TEST_WEAPON` names one, or its type's own again; a step of the history, #629) `weapons[,off]` (its gun list opens, or closes) and `light[,<level\|indoor\|outdoor>]` (the selected piece's or object's light switched to the one named, or the next, as M does; a step of the history, #705: "Indoor light and the shade" above), `door[,<shut\|open\|auto\|green\|red>]` (how the selected placed door opens, or the next way, as C does; a step of the history, #1001, #725: "Doors that work" above), `leaf[,<both\|left\|right>]` (which half of it opens, or the next, as Shift+C does; #725) and `stays[,<on\|off>]` (whether it stays open once it has opened, or the other way, as Alt+C does; #725) |
| `BF_EDITOR_DRAG=<s>,<x0>,<y0>,<x1>,<y1>[,<secs>[,shift][,alt]][;...]` | the left button pressed at (x0, y0) (0..1 across and down the window, as `BF_TEST_POINTER`), the pointer taken to (x1, y1) over `secs` s (0.5 by default, eased) and let go; `shift`: Shift held, up and down; `alt`: Alt held all along (#769: taken down, a placed piece or object goes under the ground, "Under the ground" above). With nothing under the press it lets go of the selection, as a click on nothing does, and says so ("BF_EDITOR_DRAG: nothing under the pointer at its start"). With the Ground tool open (#186) it's the ground tool's button and pointer instead (play_editor_ground.rs `ground_tool`): a stroke along it, a pool of the picked liquid dragged out from its start to its end (its outline drawn as it goes), or with no move and `0` s a click (a pool picked, or "No pool there") |
| `BF_EDITOR_WHEEL=<s>,<notches>[;...]` | the wheel over the world turned that many notches (up for more than 0), as the selection reads it (#769): with the selection open on a thing, a turn a notch, or with Shift held (`BF_TEST_KEYS=<s>,shift` at the same time) a step up or down, and with Alt held too (`<s>,alt`) a placed piece or object taken on down under the ground. Only the selection reads it (the camera's speed and the other tools' wheels don't); with nothing selected, or the selection shut, a line says it's ignored |
| `BF_EDITOR_GROUND=<s>,<word>[,<values>][;...]` | the ground tool's edits (#194, edit mode on the flat test map; "The ground", above), each as its button or the mouse does it: `new[,<size m>[,<spacing m>]]`, `remove`, `brush,<raise\|lower\|smooth\|flatten\|set\|cut\|fill\|carve\|rock>` (`cut` and `fill`: #692, "Cut and Fill" above; `stroke` and `hold` cut or fill with them; `carve` and `rock`: #714's Carve and Fill rock, "Caves: the volume ground" above; `stroke` and `hold` take them along the heights' top there, or at the pointer, which meets the rock), `radius,<m\|+\|->`, `strength,<m/s\|+\|->`, `falloff,<0..1\|next>`, `height,<m over the floor\|+\|->`, `size,<m\|next>`, `spacing,<m\|next>`, `stroke,<x0>,<z0>,<x1>,<z1>[,<secs>]` (the brush held and taken from (x0, z0) to (x1, z1) over `secs` s, 1 by default), `hold[,<x>,<z>][,<secs>]` (held there, or at the pointer), the rock's (#714) `carve,<x>,<y>,<z>,<radius m>,<strength m/s>[,<secs>]` (Carve picked at that radius and strength, the radius held to 0.5-12 m, the rock's cap, and the strength to the buttons' range, and held at that point in the world for `secs` s, 1 by default) and `carve,<x0>,<y0>,<z0>,<x1>,<y1>,<z1>,<radius m>,<strength m/s>[,<secs>]` (taken along that line over `secs` s), `rock,...` the same for Fill rock (the falloff stays the tool's: `falloff` before it), `undo[,<n>]`, `redo[,<n>]`; and the paint's (#195, "Painting the ground" above): `paint,<texture>` (a texture row picked, once the list is in: `<level>:<n>`, the level's n-th from 0, its ground 0; `<level>:h_<texture or material>`; `h_<...>` alone, the first level's with it), `erase` (Erase picked) and `shade` (Shade picked, #705: "Indoor light and the shade" above; `stroke` and `hold` shade then); and the pools' (#186, "Pools" above): `liquid,<liquid>` (a liquid row picked, once the list is in: `<n>`, the list's n-th from 0; `h_<type>`; a kind's words, `lava`, `ocean water`, the first of that kind; `<level>:<kind>`, the first of that kind the level places, `sdm_e13:lava`), `pour,<x0>,<z0>,<x1>,<z1>` (a pool of the picked liquid marked out from (x0, z0) to (x1, z1), as a drag does), `pick,<x>,<z>` (the pool there picked, as a click; none there: none), `surface,<m over the floor\|+\|->`, `depth,<m\|+\|->`, `width,<m\|+\|->`, `length,<m\|+\|->` (the picked pool's; `depth` with none picked the next one's), `round[,<0\|1>]` (the picked pool's shape, or the next one's; flipped with no value), `dig` (Dig its basin) and `drain` (Remove pool). `strength` sets the strength of what's picked (sculpting's m/s, painting's share a second), and `stroke` and `hold` sculpt or paint as it says. A stroke, a pour, a dig, an undo or a redo waits for the stroke under way to end. Without the tool open they still act |
| `BF_GROUND_LOG=1` | the ground's work: each frame of a stroke, the brush and the vertices it moved ("Raise at [0.00, -1.05, 0.00]: 9025 vertices from (81, 81) to (175, 175)"; #692's the cells it cut out or put back, "Cut at [8.00, -1.05, 6.00]: 208 cells from (40, 36) to (55, 51)") and what the arena and the drawing took ("arena 0.15 ms, 16 pieces drawn again, 0.38 ms in all"; with holes changed, "the holes of cells (40, 36) to (55, 51)" before it), a ground made anew ("64 pieces, 89.6 ms"), and each thing `reseat` kept on it ("placed thing 1 kept on the ground: +0.266 m") or couldn't; the paint's frames (#195: "paint layer 2 at [0.00, -1.05, 0.00]: 36481 vertices from (33, 33) to (223, 223)") and what its drawing made and took ("paint changed: 216 pieces drawn again (288 drawn), 3.20 ms", "paint made anew: ..."); the pools' arena and drawing (#186: "pools: 8 (in the arena): arena 2.51 ms, 7 surfaces, 2.54 ms in all", "pools: 8 (drawn): ..."); the rock's (#714): each frame of Carve or Fill rock, the samples it changed, the box of cells it took over or gave back and the brush's time ("t 3.67: ground: Carve at [-18.22, 6.00, 0.00]: 1701 samples from Some([25, 58, 56]) to Some([36, 73, 72]), cells Some(((26, 55), (36, 72))): 0.12 ms"), and what its arena and drawing took ("ground: rock: 172 chunks made again (1128 faces), 12 changed in the arena (14 chunks, 1128 faces there): 2.59 ms (faces 1.91, arena 0.52)": the chunks looked at, the faces they have, the chunks whose faces changed, the arena's count of chunks with faces and of faces, the time in all, making the faces, and putting them and the taken cells in the arena) |
| `BF_EDGE_LOG=1` | the edge of a created map's work (#674, "The edge of a created map" above), and a hole's (#692: "over a hole", "fell through a hole"; "Cut and Fill" above): a place past it brought onto the ground ("edge: (0.00, -20.00) is past the edge: brought onto the ground at [0.00, -1.05, -7.00]"; "edge: (-0.56, -12.76) is over a hole: brought onto the ground at [-0.75, -1.05, -15.25]"; a respawn from deep under the ground round a hole, by where its feet were: "edge: [-0.50, -22.21, -14.76] is under the ground round a hole: brought onto the ground at [-0.75, -1.05, -15.25]"), one the AI steers put back on it ("t 0.53: edge: hawk stood past the edge at (20.00, -0.00), -1.05 m, with nothing under it: put on the ground at [7.00, -1.05, -0.00]"), a death under it ("t 3.73: edge: tex fell past the edge to [-0.55, -22.21, -16.76], 20 m under the floor: dead"), a body taken out ("t 8.00: edge: tex's body fell past the edge to [-1.03, -101.60, -24.79], 100 m under the floor: taken out"; its clock the latest of the squad's, a dead one's own stopping at its death), a grenade ("t 12.53: edge: Frag fell out of the world at [-0.31, -503.08, -286.99]: taken out") and a loose pickup or gun ("t 13.80: edge: loose body 447v1 fell out of the world at [-0.23, -500.71, -17.11]: taken out"); and a hole's own (#692): a squad member over one as a map file's ground comes ("t 0.00: edge: tex stood over a hole as the map file's ground came: put on the ground at [2.25, -1.05, -0.25]"), the ground's last hole gone ("t 3.20: edge: the ground's last hole is gone: what fell through is taken out") and what it took out ("t 2.73: edge: hawk was down at [6.49, -11.29, 6.00] under the ground as its last hole went: taken out", "edge: loose body 124v3 was under the ground at [8.00, -12.50, 8.50] as its last hole went: taken out", a grenade's "Frag was under the ground as its last hole went at [..]: taken out") |
| `BF_EDITOR_LIGHT=<s>,<word>[,<values>][;...]` | the light tool's edits (#189, "Lights" above), each as its row, its button or a click does it: `row,<n>` (its list's n-th row from 0, as the browser shows it unsearched: the palette's 25, then the level's lamps), `colour,<r>,<g>,<b>` (the next light's, 0 to 1 each), `intensity,<x>` (0.1 to 2), `range,<m>` (2 to 80), `height,<m>` (over the ground, 0 to 20), `place[,<x>,<z>[,<height>]]` (a light placed: at the pointer as a click, or over the floor under x, z, the tool's height or that many m up) and `lamps,<x>,<z>,<radius>` (a light placed where each of the level's lit lamps within `radius` m of x, z across is, with its colour and range at intensity 1: with `BF_NO_LAMPS=1`, which puts the level's own out, a placed light against a level light of the same values). In edit mode and in play, the tool open or not |
| `BF_EDITOR_LIGHTING=<s>,<word>[,<values>][;...]` | the map's lighting (#704, "Map lighting" above), each as its row or its button does it: `open` (its page, the sky tool's: edit mode's; in play a line says so), `row,<n>` (its list's n-th row from 0: 0 the map's own, 1 Night, 2 Day, then the levels), `own`, `night`, `day`, `level,<zone or title>` (a level's lighting, as its row: `level,sdm_e34`, `level,bulgar`), `sun,<b>`, `fill,<b>`, `ambient,<b>` (a brightness, 0 to 1), `colour,<r>,<g>,<b>` (the sun's colour, as a hue: its brightness stays), `turn,<deg>` (where the sun is round the map, from +z toward +x) and `height,<deg>` (how high, -85 to 85); `indoor,<word>[,<values>]` the same to the map's indoor light (#705, "Indoor light and the shade" above: `row` (0 its own, 1 Dark, then the levels), `own`, `dark`, `level`, `key` or `sun`, `fill`, `ambient`, `colour`, `turn`, `height`), `indoor` alone its page and `outdoor` the outdoor light's. In edit mode and in play, the page open or not; `BF_TOOLS_LOG` prints each edit and what it lit ("t 0.20: map lighting: edit Night", "map lighting: now Night: 2 light buffers, 4 terrain layers", "now this map's own, edited: ...", "map lighting: the characters' shadow now cast by the sun (slot 0)") |
| `BF_EDITOR_FOG=<s>,<word>[,<values>][;...]` | the map's fog (#699, "The fog" above), each as the fog view's row or button does it: `on`, `off`, `toggle`; `own` (the map's own again); `as,<level>` (that level's whole fog from its data: its zone, or a word of its title); `colour,<r>,<g>,<b>` (0 to 1 each, or 0 to 255 when one is over 1, as a level's `<color>`); `palette,<n\|name>` (a colour preset: its place from 0, the quick picks first (0 Grey, 1 Dark), then 2 Grey-blue, then the nine of the levels' groups; or its name, any case, else the first with the word in its name: `palette,grey` is Grey, `palette,dark` Dark); `sky` (the colour of the chosen sky's level's fog); `red\|green\|blue,<+\|->`; `start\|end,<m\|+\|->` (a value is taken as it is, 0 to 2000 m, the other moved to the next step past it if it must be; `+` and `-` the buttons' steps); `view[,off]` (edit mode: the Sky tool opened on the fog view, or turned back to the skies). In edit mode and in play, the view open or not |
| `BF_EDITOR_SAVE=<s>[,<name>][;...]` | the map saved to a map file (#188, "Saving and loading a map" above): under that name (as the level tool's Save as button does with the name typed), else as Ctrl+S does, under the map's own (the one it was loaded under or last saved as), else `<level> <n>`; over a file that isn't the map's own (another map's, one of the same name too, or a file that isn't a map file) only once its question is answered yes: `BF_TEST_KEYS=<s>,y` (or `n`) answers it as the keyboard does, and with the level tool open `BF_EDITOR_OPTION=<s>,0` (or `1`) as its buttons do. In edit mode and in play (the camera is saved in edit mode only). A run that leaves the player's folders alone (every hooked run) saves only into `BF_MAPS_DIR`; without it: "Map not saved: no maps folder ..." |
| `BF_EDITOR_LOAD=<s>,<name or path>[;...]` | a map file loaded (#188), as a saved map's row and the Load button do: a saved map by its name (as it is, else any case), else a file at that path, else `<name>.json` in the folder; its level switched to, then what it holds made. In edit mode and in play |
| `BF_TEST_MAP_FILE=<path>` | the session starts on the map file's level and loads it (#188; `BF_MAP` is passed over, with a line). One that can't be loaded is reported (the console at once, the status bar as the map starts) and the map is `BF_MAP`'s, or the test map |
| `BF_MAPS_DIR=<folder>` | the maps folder (#188) in place of the player's (`%APPDATA%\BruteForceReloaded\maps`), in any run; made by the first save. A run that leaves the player's folders alone (play_settings.rs `private_run`: a test run, a `BF_EDITOR_*` hook, or `BF_SETTINGS` set, `none` too) has none without it: nothing listed, nothing saved |
| `BF_THUMB_DIR=<folder>` (`none`) | the thumbnails' disk cache in that folder (its `v1-<stamp>` folder made in it), in any run; `none`: no disk cache. Unset, a test run (`BF_SETTINGS` set counts) has none and any other run the user's (`%LOCALAPPDATA%\BruteForceReloaded\thumbs`) |
| `BF_THUMB_LOG=1` | the thumbnails' work: the cache's folder, each model built (how long from the request, how much of it the main thread's, prepared and imported, and a worker's, how many meshes and points), each picture rendered (in how many frames), read back (how many frames after, and whether blank) or loaded from the cache (or its mark of nothing to draw), each scenery archive read, held and let go, the icons drawn, and any frame whose thumbnail work took over 4 ms (how long, how many jobs it started, how long the whole frame took, and the run's worst frame with how many were over 4 ms and over 8) |
| `BF_THUMB_FAIL=<archive>[,<archive>...]` | those scenery archives' reads fail (any case), to try a piece whose archive can't be read: its rows show the cross, and a `BF_EDITOR_THUMBS` dump still ends |
| `BF_TOOLS_LOG=1` | each switch (who leaves and comes, where, the edit camera) with every placement and where it is now, each placement as it's added and as it changes; each turret made from a placement (#538: its type, team, hit points, object and breakable numbers, collision and wreck, "Turrets" above; `BF_TURRET_LOG` too); each hummer made from one (#662: its name, type, place, hit points, object and breakable numbers, collision and blocker, the light usage it's drawn by, "Vehicles" above; `BF_VEHICLE_LOG` too); each `BF_EDITOR_*` step and what it did ("t 2.53: editor screen: row 5 of 140 shown: Confed Marine (m01_a)", "button 0 (Team: enemy (J)) pressed", "pickups folded", "a click on the gallery's pictures: nothing there"); the selection's edits and what each did with the history's depth ("t 2.07: selection: Moved Radiation barrel: 11.00, -1.05, 18.00 turned 0 deg (undo 5 / redo 0)"), the steps it takes from the tools ("selection: step 2: placing 2 (object Supply crate ...)") and its rows' count by category each time what's on the map changes ("selection: 226 rows: level: breakables 38, level: scenery and objects 188"); the ground tool's edits and messages (#194: "t 2.13: ground: Sculpted: 23 frames, the ground there now +0.00 to +12.27 m (undo 2 / redo 0)"; #714: "t 9.60: ground: Carved: 91 frames, 36 chunks of the rock changed, 876 cells of rock (undo 3 / redo 0)", "Filled with rock: ..."; #195: "ground: Paint: e34 h_1b752b97 (layer 3, a repeat every 15.4 m)", "ground: Painted: 75 frames, 1 texture on the ground (undo 2 / redo 0)"), the ground textures' list as it comes in (#195: each texture, "ground texture 126: e34:3 material h_100ab313 texture h_1b752b97 (layer 3), a repeat every 15.38 m, u [0.0650, 0.0021, 0.1595] v [0.0032, 0.0667, -0.0714], its plane misses by 0.984"), each archive read for them ("ground textures: e34 read in 0.07 s (8.4 MB of textures)") and each texture's look made; the pools' (#186): the liquids' list as it comes in, each with its type and what of its effects and sounds the test map has ("liquid 4: sdm_e13 h_17f999f3 lava (2 placed; also ["e13"]): material h_e46b0c7e texture h_18d2f627, model height 5.47, damage [50.0, 50.0, 30.0], effects [...] (4 of 4 in the test map's), sounds [...] (4 of 4 playable)"), each liquid's look made ("liquids: sdm_e13 h_17f999f3's look made in 2.4 ms: 1 pass, lava's class"), each pool's edit ("ground: Pool 1 poured: lava of sdm_e13, 6.0 x 6.0 m, surface +0.00, 1.50 m deep, its basin dug (undo 2 / redo 0)"); the light tool's edits and messages and each light made (#189: "t 0.27: lights: edit Row(8)", "lights: Orange: Next light: #d86d2d, 15 m, 2.50 m up", "lights: light 1 #d86d2d, 15 m made at [9.00, 1.45, 12.00] (hangs)"; a light refused past the cap is a line without it); the effects that stay (#691): the object tool's switch ("t 0.40: object tool: effects stay"), each one placed ("t 0.60: effects: placed 2 boss_mutant_molotov (flame 78/s 7 m) (Effect(438658370)) at [-4.00, -1.05, -12.00] turned 0 deg: it stays") and each run started ("t 3.60: effects: placement 2 boss_mutant_molotov (flame 78/s 7 m) starts again, after 3.00 s (run 2): boss_mutant_molotov, light light_hound_fire"; "(no end)" after an effect that lives on); the fog's edits and messages, each change of the camera's fog and of the band over the horizon (#699: "t 0.00: fog: edit Level("m14_c")", "t 0.00: fog: Fog as m14_c: #010418, 100 to 700 m", "t 0.00: fog: the camera's fog is now #010418, 100 to 700 m", "t 0.00: fog: the band over the horizon shows: #010418, to 10 degrees up, 735 m out", "t 6.13: fog: the band over the horizon is #627588 now", "t 9.13: fog: the band over the horizon is hidden"; a fog turned off: "the camera's fog is now off (a fog that never reaches)"). Without it the lists' arrivals are still a line each (the fog view's: "test tools: fogs of 53 levels, 53 with a fog, listed in 1.2 s"): "test tools: ground textures of 50 levels, 139 textures, listed in 0.9 s", "test tools: liquids of 36 levels, 83 liquid types, 15 to pour, listed in 0.7 s"; a map file's load as it goes (#188: "t 0.00: map file: "flat test": its ground, camera, fog, lighting, sky, music and squad", "t 0.00: map file: "flat test": 8 placed things asked for, 0 level objects"; what it made and its problems are printed without it) |

The `BF_EDITOR_*` hooks are edit mode's: in play each is ignored with a line, but `BF_EDITOR_INVINCIBLE`,
`BF_EDITOR_FREEZE` (#192), `BF_EDITOR_SAVE` and `BF_EDITOR_LOAD` (#188), `BF_EDITOR_LIGHT` (#189),
`BF_EDITOR_FOG` (#699; but its `view`) and `BF_EDITOR_LIGHTING` (#704; but its `open`), which work in play too. So a recipe that plays (`BF_TEST_PLAY`) times its edits before the play: an edit due
after it is ignored ("test tools: EditorEdit("delete", []) ignored: the selection is edit mode's"; a recheck of
#624's sconce run that played at 1.5 s never deleted it). `BF_TEST_KEYS`
([testtools/test-hooks.md](testtools/test-hooks.md)) presses the keys the screen reads after the
tools' hooks: `up`, `down`, `pageup`, `pagedown` move its pick. With the selection open they're its keys, with
`shift`, `ctrl`, `alt` (#769: `"2.0,alt;2.0,pagedown"`, a step under the ground) and `end` (#769: End) pressed
together with the keys due at the same time.

`BF_TEST_GOTO`'s autopilot drives the leader in play as always: from wherever F5 put them, with
its own camera heading (a goal equal to the start looks down -z). Leave it out to watch a play
from here as it starts.

## Verified

Captures at 15 fps (`BF_MUTE=1 BF_BACKGROUND=1`, `BF_TOOLS_LOG=1`), frames looked at:

* **Edit, play, edit** on the flat floor (`--edit BF_TEST_FULL_SQUAD=1 BF_TEST_FREECAM=0.3,4.5,10,40,0,-30
  BF_TEST_POINTER=0.3,0.5,0.65 BF_TEST_SCENERY_PLACE="0.5,sdm_e34:h_ebace085,-14,-4,0"
  BF_TEST_PLACE="0.5,supply crate,9,20,0;0.5,radiation barrel,11,20,0;0.5,medkit,2,22,0"
  BF_TEST_NPC="0.5,brutus,enemy,fight,4.5,10;0.5,flint,enemy,dummy,0,14;0.5,hawk,friend,dummy,10,12"
  BF_TEST_PLAY=3 BF_TEST_EDIT=9 BF_COMBAT_LOG=1`): from the first frame no squad, HUD or
  controls panel; the help panel, the ring and arrow at the pointer's ground and the cross; the
  silo, the crate, the barrel, the medkit and the three NPCs; the enemy Brutus, set to fight, holds
  fire (his only others are dummies). At 3.13 s "play from [4.50, -1.05, 25.38] facing 0 deg"
  (the ray through (0.5, 0.65) of the window from that pose meets the floor at z 25.38: 14.62 m
  out at 37.1 degrees down, worked by hand), the squad there, the camera flying down to Tex over
  frames 47-58 and the HUD on at the end. The squad and Brutus fight, Brutus dies at 6.87 s
  ("placement 1 ... Dead"). At 9.13 s "edit mode: tex and the squad (3) out of the world, 3 NPCs
  stay; the edit camera at [4.50, 10.00, 40.00]": the HUD gone at once, the camera flying back up
  to the pose it left, Brutus's body and blood where he fell, the seven placements listed the same
  either side of each switch ("7 placed: 1 scenery, 3 objects, 3 NPCs (0 gone, 1 dead)").
* **On a level** (`BF_MAP=sdm_e34 --edit BF_TEST_NPC="0.8,brutus,enemy,fight"
  BF_TEST_PLAY="2,start;7" BF_TEST_EDIT="5;9.5" BF_TEST_POINTER="6.5,0.5,0.7"
  BF_TEST_LEVEL="10.5,flat"`): the NPC spawned under the crosshair's place; play from the map's
  start ("tex leads at [5.47, 37.19, 35.95]", the start point), back to the same edit camera, play
  from the pointer, Brutus killed, back again; the level switch from edit mode starts the flat
  floor in edit mode ("edit mode from the start ... [0.00, 3.95, 9.00]"). The map's audit in edit
  mode reads "squad 0 (0 NPCs)". The first build put the start camera 9 m behind and 5 m up, inside
  the canyon's rock there: the start views above came of it, and sdm_e34 now starts from 6 m back
  and 9 m up over the canyon floor.
* **The tools at the pointer** (sdm_e34, `--edit BF_TEST_HELP=1.0 BF_TEST_PLACER="1.2,medkit"
  BF_TEST_POINTER="1.6,0.35,0.6" BF_TEST_PLACE=1.9`): H folds the help to one line; the object
  menu's see-through medkit hangs 4 m along the crosshair's place, then moves with the pointer
  ("along the pointer" in the panel); placed there it drops in edit mode ("5.55 m up (drops)").
* **From play** (`--test BF_TEST_GOTO=0,10,0,10 BF_TEST_EDIT="1;7" BF_TEST_FLY=1.5,3.0,0,0.5,-1
  BF_TEST_SCENERY=3.2,sdm_e34:h_f455bbb6 BF_TEST_TOOL_CLOSE=4.5 BF_TEST_PLAY=5`): edit mode from the follow
  camera's pose, the flight back and up, the scenery menu, Esc closing it and edit mode staying,
  play 72 m out along the crosshair's place (the flight down covers it in 0.75 s), and back to the
  flown pose ([0.00, 7.49, 22.54]).
* **With Hawk's Stealth** (after #123 merged; the first run's hooks with `BF_TEST_FULL_SQUAD=1`, `BF_CHARACTER=2
  BF_TEST_SKILL=4.5 BF_TEST_PLAY="3;10.5" BF_TEST_EDIT=9 BF_SKILL_LOG=1`): Hawk leads, her Stealth
  comes on in play and she fades; F5 takes her and the squad out with it on; the second play brings
  her back fresh, visible, her stamina full, from the same pointer ("hawk leads at [4.50, -1.05,
  25.38]"). The stand-in has no body, so the Stealth's fade and its skill input pass it over.
* **Play mode unchanged**, against the branch's base build, the same hooks: the NPC run
  ([testtools.md](testtools.md) "NPCs", to 9 s): the same combat log (119 lines); the frames the
  same but for the free camera's panel (its up / down line now names E / Q) and a tracer's streak
  (effects' seeds follow entity numbers, and the editor adds its entities). The breakable scenery
  run with the object menu open (`BF_TEST_GOTO=6,30,6,29.5 BF_TEST_FIRE=1 BF_CAMERA_PITCH=-0.12
  BF_TEST_PLACE=... BF_TEST_PLACER=0.5,medkit`, 4 s): 58 of 60 frames identical, the other two a few
  pixels of the first frames' noise.
* **The squad menu in edit mode** (#302; `--edit BF_TEST_SQUAD_MENU=0.5
  BF_TEST_SQUAD_SLOT="1.0,1,shrike soldier@m09_a;1.5,me,hawk;1.8,me,empty" BF_TEST_PLAY=2.5,start
  BF_TEST_EDIT=5.0`, 110 frames): the roster alone changes ("squad slot 2 (Flint's place): Shrike
  Soldier (m09_a, 73 hp) (h_fcec1024), was empty (the roster, for play)", the leader's slot to
  Hawk, its emptying refused: "The leader's slot can't be emptied"); Shift+F5 plays from the map's
  start with Hawk leading in Tex's place (her face at the top of the radar, her camera) and the
  Shrike Soldier in Flint's ("1 more in the squad"; a "?" at its place), and F5 takes them both
  out again.
* **From the front end** (#193; `BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;a@2.5"
  BF_TEST_POINTER=0.5,0.5,0.65 BF_TEST_PLAY=2 BF_TEST_EDIT=5 BF_CAPTURE_FRAMES=120`, the third
  `down` of #193's main menu dropped since #310 grouped DEATHMATCH and SQUAD DEATHMATCH under
  MULTIPLAYER, so EDITOR is the third entry, not the fourth): EDITOR,
  LOADING, then the same log as `--edit` with those hooks, line for line ("edit mode from the
  start: the edit camera at [0.00, 3.95, 9.00]", "play from [0.00, -1.05, 1.28] ... tex leads",
  back to edit at 5.13 s), the frames the same views: edit mode with its help, Tex and the HUD
  after F5, edit mode again. With `BF_TEST_BACK` the menu came back on EDITOR, and DEATHMATCH
  (through MULTIPLAYER since #310) and the campaign path after it started their maps with no
  test-map state ([menu.md](menu.md); #310 reran the DEATHMATCH one).
  `--edit` with the same hooks against the branch's base build: the same log; 84 of 90 frames
  identical, the other 6 the moment Tex's body appears after F5, which differs as much between
  two runs of the base build. `--test BF_TEST_GOTO=0,10,0,0` (45 frames): identical.
  **#309 put the editor's menu between** (that recipe's EDITOR now opens it; with `down@3.5;down@4.0;
  down@4.5;a@5.5` after it, TEST LEVEL runs the same): each of its four entries was run into the
  editor and back out to the menu on that entry ([menu.md](menu.md), "The map editor's menu was
  checked that way"), with `BF_MAPS_DIR` on a scratch folder: CREATE LEVEL's map in edit mode on a
  128 m ground laid with sdm_e40's layer 1, "A new map: ..." on the status bar; LOAD LEVEL's "flat
  test" with "8 of 8 placed things made"; IMPORT LEVEL's mp1 alone in edit mode; TEST LEVEL's test
  map. `--edit` and `--test BF_TEST_GOTO=0,0,0,-10` (120 frames each) against main's build before it
  (dddb517): identical. After #309's review CREATE LEVEL's map is bare: at 16 m on sdm_e40's first
  texture (`BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;a@2.5;a@3.5;left@4.5;left@5.0;a@6.5"`,
  `BF_EDITOR_SAVE="3,Bare sixteen"`) the ground on the checker plane alone, no rack, pickups or
  pillars, "test map: a bare floor (#309): ..." in the log and no music loaded, the file saved with
  `"bare": true` after its level; that file at the start (`--edit BF_TEST_MAP_FILE=<it>
  BF_TEST_PLAY="3,start"`) bare again, Shift+F5 putting Tex at the map's middle on the ground ("play
  from the map's start: tex leads at [0.00, -1.05, 0.00]"); and by the level tool's Load from the
  test map (`--edit BF_EDITOR_LOAD="1,Bare sixteen" BF_TOOLS_LOG=1`, 150 frames): the rack and the
  pillars in frames 0-10 ("27 weapons on the rack, 44 pickups", its music), the switch, then the bare
  floor ("test map: a bare floor") with the 16 m ground from frame 20. `--edit` and `--test
  BF_TEST_GOTO=0,0,0,-10` against main's build then (94e906a, with #189's lights): identical.
* **A follower in the editor** (#364; `--test BF_TEST_GOTO=-20,30,-20,30
  BF_TEST_NPC="0.3,hawk,friend,dummy+follow,-20,-40" BF_TEST_NPC_TEAM="2,1;3.5,1" BF_TEST_EDIT=5.5
  BF_TEST_PLAY=8,start BF_FOLLOW_LOG=2`, 300 frames): the listing "placement 1 NPC 1 (type h_1639d89c,
  team 0, dummy, follow) at [-20.00, -1.05, -40.00] turned 180 deg: Here" at the spawn and at both
  switches, the follow kept through J's two switches of team (an enemy: "idle: only a friend
  follows", the rows say "(idle)", she stands 60 m out; a friend again: she chases); edit mode, whose
  stand-in leads nobody, has her stand ("no longer follows"); Shift+F5 ("play from the map's start: tex
  leads at [-20.00, -1.05, 30.00]") has her chase him again and stop 9.0 m off.
* **The screen** (#520; `--edit` on the flat floor with `BF_MUTE=1 BF_BACKGROUND=1
  BF_SETTINGS=none BF_TOOLS_LOG=1`, 40-200 frames a run):
  * each tool by `BF_EDITOR_TOOL`: the objects (223 rows; pickups open at the top, the unnamed
    ones by their hash), the scenery ("(the list isn't in yet)" while it's read, then 2,412 rows,
    sdm_e40's 25 open and each size at the right), the NPCs (140: the four, then by where they're
    defined, the HP at the right), the squad (149: the four, the nine predefined squads, the
    types), the sky (53), the music (57), the level (54, the test map first) and the gallery (7
    pages; its picture panel right of the browser, under the toolbar);
  * `BF_EDITOR_SEARCH`: "shrike" on the squad, "19 of 149 rows match" under every category it's
    in; "bulgar" on the level, 1 of 54; "crate" on the scenery, 0 of 2,412 (its rows are hashes);
  * `BF_EDITOR_ROW` and `BF_EDITOR_OPTION`: NPC row 5 Confed Marine (m01_a) picked and the team
    button switched; the squad's slot 2 button, then Tex into it and then the Shrike Raiders into
    all four ("slot 2 (Flint's place): Shrike Heavy"); the sky's row 6, sdm_e34's sky shown (the
    background its sand colour, "now: sdm_e34"); the music's sdm_e13 bank played, "Its tracks
    (Shift+Enter)" (a whole row) listing its two, the second played alone, "Back to the banks";
    the level's sdm_e34 loaded by its button, the screen back with the help on the new map;
  * `BF_EDITOR_CLICK` on Help (the help folds, then opens), Objects, a row (picked), the pickups
    heading ("+ pickups", folded), the scroll bar (the list jumps), Turn +15 ("turned 15 deg"), the
    search box (its caret) and the world (the box left, "not on the screen");
  * `BF_TEST_KEYS` Page Down twice, Down, Up and Page Up on the scenery: the pick to sdm_e10's
    first row, then sdm_e13's (each heading opening as the pick comes in, the list scrolling only
    when the pick is pushed past its edge), the next row, back, and sdm_e10's first again;
    `BF_EDITOR_SCROLL=6.5,30` then scrolls without moving the pick;
  * `BF_EDITOR_HOVER`: a hovered row's band fainter than the pick's (the first build pulsed the
    pick's band as the pause menu's row, which at its trough read as the hover's: now steady);
    over a toolbar entry its tip in the toolbar ("O   pickups, weapons, grenades, breakables" after
    the tools, "H   the editor's keys" against Play), what's placed there otherwise ("1 placed: 0
    scenery, 1 object, 0 NPCs" after `BF_TEST_PLACE` put a medkit down). The first build put the
    tip in a black box under the entry, over the browser's title;
  * `BF_SOUND_LOG=1`, one sound an action (the review's round 2: a toolbar click played the
    select and the move sound, Back to the banks the change and the move): `BF_EDITOR_TOOL` npcs,
    select (0.65) alone; npcs again, nothing ("open already"); a row, select alone; `none`,
    nothing; O (`BF_TEST_KEYS`), the move sound (0.75) alone; a click on the open Objects entry,
    nothing; on Help with the help up (it folds), nothing; on Help again, select; the music's "Its
    tracks" and "Back to the banks", the change sound (0.85) alone each;
  * round 2's fixes: on the music, `e13` typed over the banks, sdm_e13's row clicked (the row
    asked for at 1.2 s waited for the levels' scan, in at 2.0 s: "1 of 7 rows matches" while it
    ran, then "row 0 of 3 shown"), "Its tracks" lists both of its tracks under an empty search
    ("2 rows"; it showed "0 of 2"), and back on the banks the search is still `e13` ("3 of 57 rows
    match") with sdm_e13 picked; the picked row's detail bright ("23 hp" on Confed Marine's band);
    `BF_EDITOR_CLICK` on the gallery's pictures, "nothing there", and right of them, "not on the
    screen"; the line under the toolbar to the window's right edge; from the front end's EDITOR
    (`BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;a@2.5"`) `BF_EDITOR_TOOL=0,objects BF_EDITOR_ROW=0,3`
    taken on the map's first frame (t 0.00: Objects, row 3 h_0ec68173 picked);
  * play unchanged, against main's build (round 2: 08cef6d): `BF_MAP=tutorial` and `BF_MAP=sdm_e34`, 90
    frames each, and `--test` on the flat floor with the tools' panels opened by `BF_TEST_KEYS`
    (`1,o;1.5,down;2.5,y;3.5,t;4.2,down;5,n;5.5,down`, 90 frames): 0 frames differ
    (`tools/capture_diff.py frames`). The gallery in play (`1,bracketleft;2,down;3,u;3.5,down`, 60
    frames; round 1, against c221ce6) matched main's second and third runs; main's first differed
    from those at frames 17-20 (the gallery's pictures are read on a thread, and the page showed up
    to four frames sooner);
  * unit tests (`cargo test --bin bf_play editor_screen`, 15): the hit boxes at 1280 x 720 (the
    entries, the search box and its x, the slots, the scroll bar, the buttons, the title bar, the
    gallery's pictures, the toolbar's middle; right of the body and between the bars the world),
    the search by every word, the categories and the folds, the keys' order and the list's window,
    wide buttons, the notes' wrap and the cut, the hook's tool names, a list published once, a view
    a list (the banks' search and scroll not the tracks'; a search typed before the list came in
    kept), typing back to the top (each change to the text, not a Backspace in an empty box), the
    count line's plurals, the wheel by the notch (and a touchpad's pixels, the rest carried), and
    the key gate twice: by hand, and with bevy_input reading real keyboard events where the plugin
    puts it (W and P hidden while typing, W let go while typing let go after it, P pressed while
    typing no fresh press after). The whole `cargo test`: 127 (the library) and 699 (bf_play) passed.
* **Thumbnails, the grid and the NPC copy** (#521; `--edit` on the flat floor with `BF_MUTE=1
  BF_BACKGROUND=1 BF_SETTINGS=none BF_TOOLS_LOG=1 BF_THUMB_LOG=1`, the disk cache off
  (`BF_THUMB_DIR=none`) or in a scratch folder, never the user's; 30-105 frames a run):
  * each tool's rows as a list and as a grid (`BF_EDITOR_TOOL`, `BF_EDITOR_GRID`): the objects'
    pickups with their pictures, and their grid with `BF_EDITOR_HOVER=1.0,150,300` (three to a
    line, the hovered picture's band, Grid lit; 75 frames); the NPCs' grid (Brutus, Flint, Hawk and
    Tex with their guns, then m01_a's types, the picked Confed Marine's band); sdm_e40's scenery (the
    temple, the courtyard, the rocks) in the list and the grid; the squad's, sky's, music's, level's
    and gallery's types and icons in both (105 frames); the effects' icons
    (`BF_EDITOR_SEARCH=0.5,effect`) with `BF_DETERMINISTIC=0`, so drawn on their thread as in live
    use (33 ms; in place a few frames after they were first asked for);
  * the NPC copy (`BF_EDITOR_TOOL=0.3,npcs BF_EDITOR_ROW=0.5,5 BF_TEST_POINTER=0.8,0.62,0.62
    BF_EDITOR_OPTION="1.2,4;1.4,4" BF_TEST_KEYS=2.0,enter BF_TEST_POINTER=2.6,0.35,0.7`, 60
    frames): the Confed Marine's copy under the pointer facing 165 degrees, turned twice by Turn +15
    ("t 1.40: NPC copy h_ff66c6c2 at [2.15, -1.05, 0.73] facing -165 deg"), Enter spawning him there
    ("t 2.00: NPC 1: enemy Confed Marine (dummy) at [2.15, -1.05, 0.73] facing -165 deg"): frames 28
    (the copy) and 45 (the NPC) laid over each other, the same place, pose and facing; then the copy
    moves on to the pointer's next place. With Hawk picked and `BF_EDITOR_HOVER="1.0,150,300;1.6,off"`
    the copy hides over the browser (frame 20) and comes back (28); `BF_EDITOR_TOOL=2.2,none` closes
    the tool and it's gone (40). The tool's note says "turned 15 deg" after one Turn +15;
  * the disk cache (the first build, before the blank check): the scenery's 2,412 rows dumped by `BF_EDITOR_THUMBS` (three runs: 11.5-12.5 s,
    the longest frame's work 13.6-14.1 ms, 10-12 frames over 8 ms; "What it costs", above), every
    picture rendered in the cache (2,389 files, 27.3 MB; the first build's summary counted the files
    before the last readbacks were in, and said 2,388), and the same pictures before and after the
    branch's last changes (0 of 2,389 differ). Started again with that cache, the scenery grid's 21
    pictures came from it, none rendered and no archive read, in before the scenery tool's own
    archive was;
  * captures repeat: the tools' run and the objects' grid run captured again after the last changes
    (the icons moved to a thread, the slot cameras' ambient to their second frame): 0 of 105 and 0 of
    75 frames differ; the objects' dump again, its 223 pictures the same. The first build's cameras
    made bevy warn "has a `Camera` component, but it doesn't have a render graph configured" once a
    camera (bevy 0.16 copies a camera's `AmbientLight` into the render world, where it requires a
    `Camera` and made one before the `Camera3d`'s render graph was there): none now;
  * play and edit mode unchanged, against main's build (98553ee): `BF_MAP=tutorial` and
    `BF_MAP=sdm_e34`, 90 frames each; `--test` on the flat floor with the tools' panels opened and an
    NPC spawned by `BF_TEST_KEYS` (`1,o;1.5,down;2.5,y;3.5,t;4.2,down;5,n;5.5,down;5.8,enter`, 105
    frames); `--edit` with no hook (45 frames): 0 frames differ;
  * unit tests: a readback's rows unpadded, the frame fitting a model's points, every icon drawn at
    both sizes, the small picture as the big one's average, the data stamp, the grid's lines
    (headings, three to a line, how many fit, the last top, keeping a line in view) and its cells.
    The whole `cargo test`: 127 (the library) and 720 (bf_play) passed.
* **#521's review round** (the same runs' settings; m01_a's 51 scenery rows, 6 of them blank, by
  `BF_EDITOR_TOOL=0.3,scenery BF_EDITOR_SEARCH=<s>,m01_a BF_EDITOR_GRID=<s>,on
  BF_EDITOR_THUMBS=<s>,<folder>,m01_a`):
  * nothing to draw: in a capture the dump made 45 pictures and 6 crosses (h_0834c24b, h_fda9208e,
    h_f29724a8, h_1e289c90, h_e1455889, h_ff297df3: the cross's picture, the same file each), every
    readback 3 frames after its job; the grid scrolled to them (`BF_EDITOR_SCROLL="6.0,4;8.0,5"`,
    frames 85, 115 and 145) shows h_0834c24b and h_f29724a8 as the cross. The whole scenery in a live
    run into a scratch cache (25 s): 2,354 rendered, 38 missing (35 blank: the review's 8 pieces,
    35 rows; 3 with no vertices), 2,354 PNGs (27.3 MB) and 38 marks; 2,377 readbacks in 3 frames,
    12 in 4; the longest frame's work 16.4 ms (sdm_e40's h_0513f18c), 17 frames over 8 ms;
  * the marks: m01_a's dump in a live run into a scratch cache wrote 45 PNGs and 6 `.none`; a capture
    on that cache rendered none (45 from it, 6 missing, m01_a never read), its grid showing the 6 as
    the cross (frames 100, 140: h_0834c24b, h_1e289c90, h_e1455889, h_ff297df3), and its dump the
    same 51 pictures as the rendered one;
  * an archive that can't be read (`BF_THUMB_FAIL=m01_a`): the dump ends, live and in a capture
    (51 missing, each the cross); with the grid's asks failing the archive first and the dump started
    2 s later (the case that waited for ever before), the dump ends too, and the grid is all crosses
    (frame 110);
  * edit mode only: a capture switched to play during the dump (`BF_TEST_PLAY=4.4 BF_TEST_EDIT=7.0`):
    no model built from "t 4.53: play from" to "t 7.13: edit mode", the jobs under way rendered and
    read back; the rest after, and the dump ended (45 rendered, 6 missing);
  * a map change during the dump (`BF_TEST_LEVEL=4.3,flat`): the two pictures under way are made
    again on the new map and the dump ends with the same 51 pictures as without the switch (each file
    the same); the readbacks in the new map's first frames took 4 or 5 frames (`DET_CHECK` 10);
  * the grid's hover: the objects' effects (`BF_EDITOR_SEARCH=0.4,effect BF_EDITOR_GRID=0.5,on
    BF_EDITOR_HOVER="1.5,150,300;3.0,60,190;4.0,off"`, 75 frames): the status bar reads
    "bio_bullet_shrap (ALE effects (unused in the game))" (frame 40), "Vengar aura (unused effect
    vengar) (effects (unspawned types))" (55), then the pick and the pointer's ground again (70);
    two runs: 0 of 75 frames differ;
  * a blank picture in sight in a capture (`BF_EDITOR_SEARCH=4.0,0834c24b`: its 4 rows, a speck
    each): the speck shows as its job ends (frame 70) and the cross 10 frames later (from frame 77 on
    the first tile; frame 80 all of them). The same with `BF_DETERMINISTIC=0`, as live use runs: the
    first tile is the bare slate from frame 62 and the cross from frame 75, the speck never shown;
  * captures repeat: two captures of m01_a's grid and dump started at 4.0 s (scrolled at 7 and 9 s,
    165 frames) on the last build: 0 frames differ. On the build before, frames 27-57 differed (and
    so did 27-56 of the speck's two runs): the scenery tool's own list and archive (its threads, which
    a capture doesn't wait for) came in a frame apart, before any of the thumbnails' work; from frame
    58 on, the same. Main's two runs of the tool alone (60 frames) matched;
  * play and edit mode unchanged, against main's build (98553ee), the same four runs as above: 0
    frames differ;
  * unit tests: `blank` (the slate, 163 and 164 inked texels, 8 and 9 levels off, an icon),
    `evict`'s order (the least recently asked for, then the first made, never this frame's), and
    the cache's markers (`own_markers`: `BF_SETTINGS` none or a file, a `BF_EDITOR_*` hook). The
    whole `cargo test`: 127 (the library) and 723 (bf_play) passed.
* **#522, models built off the main thread** (`--edit` on sdm_e40 or the flat floor, `BF_MUTE=1
  BF_BACKGROUND=1 BF_SETTINGS=none`, `BF_THUMB_LOG=1` for the timings, the disk cache in a scratch folder
  or off, the machine quiet; main's build 1b715ba against this one; the numbers are in "What it costs"):
  * the main thread's work a frame, live, with an empty cache, two or three runs each: no frame over
    4 ms in the scenery's grid and dump, the NPCs' grid and dump, the squad's dump or the objects'
    dump (the worst, 3.6 ms), where main's build had frames of 17 ms (the scenery dump) and 24-25 ms
    (the NPCs' and the squad's), 92-125 of them over 4 ms in the dumps and 36-38 in the NPCs' grid
    (the scenery grid's first page and the objects' dump: 1-2 frames, 9 and 5.5 ms). The first
    scenery piece, h_0513f18c, took 9.1 ms of a frame before, 0.1-0.2 ms now;
  * the pictures the same: dumps in a repeating run (`BF_DETERMINISTIC=1`, `BF_EDITOR_THUMBS`) against
    main's: the NPCs' 140, the squad's 149 and the objects' 223 files identical, the scenery's 2,412
    too but for 2-3 files a pixel off (h_f2cab93d, h_16266e1d, h_fb02c895: the files main's own runs
    differ in, 1-4 of them, by that pixel). Live dumps aren't pixel-repeatable in either build
    (main's two live NPC dumps: 102 of 140 files differ, a few thousand edge pixels of a file by 1-3
    levels on average; new against main: 108; the scenery's, new against new: 62 of 2,412, main
    against main: 2), so the tiles were looked at side by side (a plant, a crate, a rock, a Feral
    Meancast: the same). The new build's live pictures differ among themselves more than main's,
    probably (a guess) because the free slot a job takes (its stage a thousand metres a slot along)
    follows how soon the builds come back;
  * captures repeat and match main's: the NPCs' grid (120 frames, `BF_EDITOR_TOOL=0.3,npcs
    BF_EDITOR_GRID=0.5,on BF_EDITOR_SCROLL="3.5,3;5,3"` on sdm_e40) and the objects' grid with the hover
    (75 frames): 0 frames differ between two runs, or from main's. The scenery grid (120 frames, the same
    with `scenery` and `"3.5,2;5,2"`), the tools' run (105 frames, seven tools in turn, the scenery's last)
    and m01_a's dump with the grid scrolled (165 frames, dump from 4.0 s) have the scenery tool's own
    threads in them (`testtools/captures.md`): main's runs differ among themselves there (the scenery
    grid: 9 to 33 frames between its four runs, the tools' run 15 to 23 between three, m01_a's 0 to 12
    between three), and this build's runs are identical to one of main's whenever the threads land the
    same way: the scenery grid, 0 frames from main's fourth run for three of this build's four runs
    and from main's third for the other; the tools' run 0 from main's first; m01_a's 0 from main's
    second and third. The ghost copy of the picked piece comes in at frame 29-33 in both builds'
    runs (main's three times at 18-20). The 51 files of m01_a's dump in each of those captures are
    main's, 0 differ;
  * play and edit mode unchanged, against main's build (1b715ba): `BF_MAP=tutorial` and `BF_MAP=sdm_e34`,
    90 frames each; `--test` on the flat floor with the tools' panels opened and an NPC spawned by
    `BF_TEST_KEYS` (`1,o;1.5,down;2.5,y;3.5,t;4.2,down;5,n;5.5,down;5.8,enter`, 105 frames); `--edit` with
    no hook (45 frames): 0 frames differ;
  * the dump's edges, m01_a's 51 scenery rows, live: from a cold cache 26 rendered, 19 from the cache
    (the grid's pictures made before the dump began), 6 missing; the same dump on that cache 0 rendered,
    45 from the cache, 6 missing (the marks), the worst frame's work 1.0 ms, the same 51 files (0 differ),
    and main's counts the same. An archive that can't be read (`BF_THUMB_FAIL=m01_a`): the dump ends in 0.1
    s, live and in a repeating run, 51 missing, each the cross. In captures (dump from 4.0 s): a switch to
    play and back during the dump (`BF_TEST_PLAY=4.4 BF_TEST_EDIT=7.0`) and a map change
    (`BF_TEST_LEVEL=4.3,flat`) end it with 45 rendered and 6 missing, the files main's (0 differ; the map
    change's those of a dump with none);
  * unit tests (`cargo test`: the library and bf_play): the grid finds what the scan finds (random
    points, a far one, non-finite ones, a lattice's ties near the origin and 4,096 to 100,000 away,
    clouds up to 10 million away, a box too wide to measure), a subset game makes a material as the
    whole does, a model built on a worker's stores is shipped as the main thread would have made it
    (meshes, materials, points, the frame), a panic is an error, every image slot of a material is
    found, a material is shipped with the first piece that wears it, a job with no thread is answered,
    the cost's counts, the budget's rules (without a clock, so a paused test thread can't change them),
    a slot's keeping, a write sent counting as in the cache, and an archive read waiting for the held
    one's pieces. The whole `cargo test`: 134 (the library, and one more, ignored: the check over the
    data) and 746 (bf_play) passed.
* **#522's review round** (the same settings; the final build against main's 1b715ba; a "scratch build"
  below is a copy of the code with a sleep or a switch added for one check, and not kept):
  * the scenery dump's archive reads: 54, main's number, in every run of this build and in all the 27
    unslowed dump logs kept (main's and this build's, live and repeating): the race needs the pieces
    slower than the read. With each piece's build slowed by 12 ms, 66 reads and 17 pieces dropped
    when the switch isn't held back (a scratch build) and 54 and none when it is, the dump 32.3 s and
    31.5 s;
  * the main thread's work a frame, live, empty cache: the scenery grid and the NPCs' grid (two runs
    each) no frame over 4 ms; the scenery dump (nine runs) worst 2.2-3.5 ms and none over 4 ms in seven,
    two with long frames ("What it costs"); the NPCs' dump 3.5 ms (two runs), the squad's 3.5-3.6, the
    objects' 1.1;
  * the pictures: the repeating dumps against main's again: the NPCs' 140, the squad's 149 and the
    objects' 223 files identical, the scenery's 2,412 too but for h_f2cab93d, a pixel off as in main's
    own runs. Five repeating dumps of the scenery with a cache folder, this round's build and the
    one committed before: 0-5 files a pixel off against the first run's in each (that noise); five of
    the NPCs' in each: none;
  * the writes sent (`in_cache`): the repeating NPC dump with a cache folder and the writer slowed by 40
    ms a file (a scratch build) rendered 104 pictures and took 36 from the cache, as an unslowed one
    does, its 140 files the unslowed run's (0 differ); with the sent files not counted (the old rule,
    a switch in the scratch build) 130 rendered, 10 from the cache, and 130 files differed;
  * captures: play and edit (`BF_MAP=tutorial`, `sdm_e34`, the tools' run, `--edit`: 90, 90, 105 and 45
    frames) 0 frames differ from main's; the NPCs' and the objects' grids (120 and 75 frames) repeat, 0
    differ, and are main's and the first build's;
  * `NearestGrid`: the unit tests above; and the check over the data, every character type and
    character the test map loads (125 and 17), 6,976 rigid vertices, each compared with the scan's
    pick in a test build of `attach_rigid` (`cargo test --lib -- --ignored every_character
    --nocapture`): none different. The slack is a safety margin: no query went wrong without it in the
    tests (27,000 random ones 1,000 to 1,000,000 from the origin, the lattices), as the points and the
    edges sit on the same grid of floats there, so those tests don't show it needed.
* **Turrets** (#538; `--edit` on the flat floor, `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_TOOLS_LOG=1`, frames
  looked at; the take-over, the fire, Y, the AI and the wreck, and the regressions against main, are in
  [play/turrets.md](play/turrets.md), "Turrets 10"):
  * the group (`BF_EDITOR_TOOL=0.3,objects BF_EDITOR_SEARCH=0.5,turret BF_EDITOR_GRID=0.9,on
    BF_EDITOR_THUMBS=1.2,<folder>`, 75 frames): "4 of 227 rows match", the category "turrets" 4, the grid's four
    pictures (two human turrets, two Shrike turrets), the dump "4 pictures of the objects tool's rows ... 4
    rendered, 0 from the disk cache, 0 icons, 0 missing";
  * the team (`BF_TEST_FREECAM=0.4,0,4.5,16,0,-12 BF_TEST_POINTER=0.5,0.5,0.62 BF_EDITOR_TOOL=0.3,objects
    BF_EDITOR_SEARCH=0.5,turret BF_EDITOR_ROW=0.9,2 BF_TEST_KEYS="2.0,j" BF_TEST_PLACE=3.0 BF_EDITOR_OPTION=3.5,4`,
    76 frames): the Shrike
    turret (m09) picked, its panel with the fifth button "Team: enemy (J)" and "team: enemy (hostile to the
    squad: it fires at it)"; J makes both "friend"; the click: "placed Shrike turret (m09) (Turret(3803958213)) at
    [0.00, 3.19, 12.22] 4.24 m up (hangs) turned 0 deg, friend team (0)" and "placement 1 object Shrike turret
    (m09) (Turret(3803958213), team 0) ... (in the air) turned 0 deg: Here"; the button at 3.5 s: "button 4
    (Team: friend (J)) pressed" (the team back to enemy). The key is `BF_TEST_KEYS`' in-app press, not a real one;
  * edit, play, edit (`--edit BF_TEST_FULL_SQUAD=1 BF_TEST_FREECAM=0.3,4.5,10,40,0,-30 BF_TEST_POINTER=0.3,0.5,0.65
    BF_TEST_PLACE="0.5,Human turret (e05),4.5,12,0,0,enemy" BF_TEST_PLAY=3 BF_TEST_EDIT=9`, 170 frames): the
    turret put down in edit mode (a hostile one, `placed turret h_06aaf5b1 (placed:0) ... team 1, 50 hp,
    collision 188 triangles`), the squad played in front of it ("play from [4.50, -1.05, 26.33] facing 0 deg: tex
    leads ... 3 more in the squad"), the turret takes Hawk as its target at 6.67 s and fires, and in edit mode
    again (9.13 s: "tex and the squad (3) out of the world") it stands, listed "Here" in the placements;
  * a map without turrets is unchanged: the editor scene of "Edit, play, edit" above with a missile rack in
    place of the scenery piece, 150 frames against main's 7806133: 0 frames differ (with the piece, read on a
    worker thread, 8 to 12 frames differ, as they do between two runs of main's).
* **The turret's stand** (#614; `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_TOOLS_LOG=1`, the slot-1 build, frames looked at;
  the take-over, the fire, the death and the regressions are in [play/turrets.md](play/turrets.md), "Turrets 10"):
  * the rows (`--edit BF_EDITOR_TOOL=0.3,objects BF_EDITOR_SEARCH=0.5,turret BF_EDITOR_ROW=1.0,5`, 60 frames): "6 of 229 rows
    match", the categories "scenery" 1 ("Turret stand (the levels' base)") and "turrets" 5, the last "Human turret on its
    stand"; with it picked the note reads "turned 0 deg - the demo's own pairing", the team line and the fifth button "Team:
    enemy (J)" (the note has room for three lines, so the pairing is said on the first). The grid
    (`BF_EDITOR_SEARCH=0.5,stand BF_EDITOR_GRID=0.9,on BF_EDITOR_THUMBS=1.2,<folder>`): two pictures, the tower alone and
    the tower with the turret on it; the see-through copy is the whole pair;
  * against e05's own (`BF_MAP=e05 --edit BF_TEST_FREECAM=0.3,45,54,-48,0,-14 BF_TEST_PLACE="1.0,Human turret on its
    stand,48,-58.9,0"`, 80 frames): the placed pair beside the level's turret on its tower, 6 m from it: the same tower and
    the same turret on it, the foot on the roof's floor (47.78) and the turret at 50.78 (the level's is 50.76); the first
    run without the lift put the tower under the floor and showed the turret on the ground, which is how the model hangs
    below its origin was found;
  * the log: "placed stand h_f6dcd7b4 (stand:0): type h_1b0b40ec, model h_1b0b40ec, at [48.00, 50.78, -58.90], 40 hp, object
    2579, breakable 672, collision 96 triangles" then "placed turret h_06aaf5b1 (placed:0): ... at [48.00, 50.78, -58.90],
    team 1, 50 hp, object 2580, breakable 673, collision 188 triangles, wreck 72 in 1 bodies": the stand is made first (the
    chain's order), the two numbered past e05's 2579 objects and 672 breakables;
  * a scene without them is unchanged: against the b6784f7 build (the same source before the change), 0 frames differ in the
    editor with a crate, a barrel and a medkit (60), e05's start with `BF_TEST_FIRE=1` (75), sdm_e34's (75) and a hostile
    plain "Human turret (e05)" against the full squad (150).
* **NPCs and a placed turret** (#619; `--test` on the flat floor, `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, the placed turret
  `BF_TEST_PLACE="0.3,Human turret (e05),4.5,-30,0,0,enemy"` and the NPC `BF_TEST_NPC="0.5,hawk,friend,fight,4.5,-6"`, the first
  build (slot 5) against main's cc8d081 and the review's (slot 3, aebea12) against main's e68eb75): the friend takes the turret
  at 2.47 s and breaks it at 14.00 s, the multiplayer `confed marine` (a squad type, whose FREEWILL personality has no entry for
  the event) takes it by its FOLLOW personality, a dummy and a following dummy hold fire (the turret keeps its 50 hit points), an
  enemy Red Hand set to fight does the same against a friendly turret and dodges a near miss over the goal; the runs, the logs
  and the regressions (0 frames differ) are in [play/turrets.md](play/turrets.md), "Turrets 8".
* Not tested in a capture: the keys and the mouse themselves (F5, Shift+F5, the right button's
  look and the cursor put back, the wheel's speed, H, Esc, Backspace's second press, a click on the
  panel): agents run with `BF_BACKGROUND`, whose mouse events are dropped and whose window has no
  keyboard focus. The hooks drive the same code from the switch on (`edit_input`'s request). For
  the screen (#520) that's the real cursor's hover and clicks, the scroll bar's drag, the wheel
  over the list, over the gallery's pictures and over the world, the right button over a panel,
  and typing in the search box (its text, Backspace, Enter with and without text, Esc, the keys
  held from the other readers): the hooks drive the same code from the hit test on, and the key
  gate, a key's effect on the text and the scroll (`type_key`) and the wheel's lines a notch
  (`wheel_lines`) are unit-tested, but they need a check by hand. For #521 that's the real cursor
  over the grid's pictures and on List and Grid, the wheel over the grid, and the wheel over the
  world turning the NPC copy (the hooks and the Turn buttons drive the same code); the user's own
  cache folder (`%LOCALAPPDATA%`), which no test run wrote (only scratch folders); a window of another
  size or a display scale other than 1 (the grid is laid out in screen pixels); and how the first
  browse of the scenery feels by hand (#522 counts the main thread's work, 4 ms a frame at most; the
  frames' wall time and the render world's own work aren't measured); a thread that can't be started
  (the pool's answers with no thread are unit-tested; the archive thread's failure isn't). Nor a capture whose readback
  came later than `DET_CHECK`'s 10 frames (none seen: at most 5), where the cross would come in a frame
  that varies.
* **A level's exit or zone end in the editor** (#616; `--test`, `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none
  BF_MISSION_LOG=1 BF_TOOLS_LOG=1 BF_TRIGGER_LOG=1`, main's build 18fa20f against this one; the level-over
  and zone triggers have to be enabled first, which `BF_TRIGGER_FIRE` does with PICKUP_OBJECT (15); the
  signals that operate them come from the trigger's entries):
  * a zone's end in play (`BF_MAP=m01_a`, `BF_TRIGGER_FIRE="h_fd436c00,15,1.5;h_fd436c00,0,2;trigger_level_over315,15,2.5;trigger_level_over315,8,3"`,
    240 frames): main's build logs "the zone's end: a 0.5 s fade" at 3.13 s, "the zone's post-movies, then
    m01_b" at 3.67 s and loads m01_b (its frames show m01_b's tutorial panel); this branch logs "the
    zone's end in the map editor (next: m01_b): no zone loaded, the level goes on" at 3.13 s and stays on
    m01_a to frame 240 with the banner "Zone end (next: m01_b) - the editor stays on this map" shown;
  * a zone-end fade under way at F5 (the same fires, `BF_TEST_EDIT=3.1 BF_TEST_PLAY=8`, a second
    `trigger_level_over315,8,6` fired in edit mode): main's build starts the fade at 3.13 s, F5 follows at
    3.20 s and the fade finishes in edit mode, 3.67 s, and loads m01_b. This branch starts no fade, stays in
    edit mode (the editor's panels in the frames) with the 3.13 s banner still shown over them; the held
    6.0 s fire's banner is shown at 8.20 s once play is back, and the session is still in the editor
    at frame 240;
  * a level-over in play (`BF_MAP=e05`, `trigger_level_over251,8,6`, a Brutus placed with `BF_TEST_NPC`,
    `BF_TEST_EDIT=8 BF_TEST_PLAY=9`, 240 frames): the line "the level-over in the map editor:
    "MISSION FAILED" shown, the level goes on" (main's build, the same run without the editor's play, opens
    the end screen "MISSION FAILED (selector 1): objectives 0 / 2" at 3.67 s), then edit mode and play again
    with "1 placed: 0 scenery, 0 objects, 1 NPC" in both switches' logs and no "left for the front end";
  * outside the editor (no `--test`): `BF_MAP=m01_a` with the zone's end above and `BF_MAP=e05` with
    `trigger_level_over251,8,3`, 240 frames each, logs the same lines as main's build, and `tools/capture_diff.py
    frames` over the two captures: e05 0 of 240 differ; m01_a 1 of 240 (frame 80, one pixel by 1 in the
    zone change's loading; main's build against its own second run differs by one pixel too, frame 100).
* **The exit script and the banners** (#616's review; `BF_MAP=e05 BF_SCRIPT=e05_farcast_out,1 BF_SCRIPT_LOG=1
  BF_MISSION_LOG=1`, `--test`, 330 frames): the script holds the squad and brings the bars in from 1.00 s; its
  trigger_level_over251 fires at 9.67 s and the log reads "e05_farcast_out ends: releases tex_1, brutus_1,
  hawk_1", "a level's end in the map editor: the scripts stopped, the squad let go, the letterbox out" and the
  status line's "MISSION FAILED - the editor stays on this map". Frames 100 and 135 have the bars and no HUD;
  from 148 no bars, the HUD (health, gun, radar, grenade) up, and the same after an edit round trip
  (`BF_TEST_EDIT=11 BF_TEST_PLAY=12`, `BF_TEST_LSTICK="14,0,1,2"`: the squad walks at 14 s). Four zone-end
  requests on m01_a (3.13, 3.60, 4.13, 5.13 s) queue one banner. Outside the editor e05's level-over: 0 of
  240 frames differ from main's build; m01_a's zone end: 1 of 240 (a pixel, the same noise as above).
  Not run: the banner's clearing at the level tool's next map and at the front end's return (code only).
  After the second review (8429c29): `BF_MAP=m14_d BF_SCRIPT=m14_d_kill_HL,1 --test`, 340 frames: the script's 122
  has the cutscene bit on, its fade to white starts at 10.93 s together with the level-over, "a level's end in the
  map editor" is logged at 10.93 s, and the picture's mean luma goes 48 (frame 150) to 60 (the world, no bars, the
  HUD up) from frame 165 on and stays 59-60 to frame 339 (22.6 s), no white (4a09e48 stayed at 255 from frame
  180). e05_farcast_out again: bars (top row 0) in frames 100 and 135, none from 160 to 320. m01_a's zone end at
  3 s cuts its opening (the cutscene bit is up: expected), and the same zone end at 60 s, no cutscene up, shows
  its banner and logs no "a level's end": nothing is stopped.
* **The selection** (#187; `--edit`, `BF_TOOLS_LOG=1`, the flat floor's things from
  `BF_TEST_NPC="0.5,hawk,friend,dummy,6,24" BF_TEST_PLACE="0.5,supply crate,9,20,0;0.5,radiation
  barrel,11,20,0;0.5,medkit,2,22,0"`, the edit camera at `BF_TEST_FREECAM=0.3,6,4,32,0,-20`; frames
  looked at):
  * the edits (`BF_TEST_POINTER=1.0,0.709,0.509 BF_EDITOR_EDIT="1.5,select,pointer;2.0,move,0,-2;2.5,turn,45;
    3.0,select,npc:1;3.2,delete;3.8,undo;4.5,select,placed:4;4.7,moveto,4,22,1.5;5.5,copy;5.7,paste,12,24;
    6.3,duplicate;7.0,undo,3;8.0,redo,3"`, 150 frames): the barrel under the pointer outlined white at frame
    20 and yellow once selected; moved to 11.00, 18.00 and turned 45 deg; Hawk gone at frames 50-52 ("removed
    1 NPCs, 0 left") and back, selected, at frame 60 under the same number ("NPC 1: friend Hawk ... at [5.99,
    -1.05, 24.00]"); the medkit put 1.5 m up falls over frames 72-84 and lies on the floor, its outline and
    ring with it; the paste and the duplicate made by the object tool at (12, 24) and (13, 24), "6 placed";
    `undo,3` takes both off and the move back, `redo,3` makes them again one at a time ("Redid the placing
    (undo 9 / redo 0)"), back to 6 rows;
  * 60 snapped steps and back (the crate selected, `snap,0.5,15`, then `nudge,right`, `nudge,away`, `turn,15`,
    `nudge,left`, `nudge,away`, `turn,-30` ten times at 0.07 s, then `undo,60`, `redo,60`, `undo,30`; 135 frames):
    the notes read "9.00, -1.05, 20.00  0 deg ... undo 3 / redo 0" before, "9.00, -1.05, 10.00  -150 deg ...
    undo 63 / redo 0" after the steps and after the redo, "9.00, -1.05, 20.00  0 deg ... undo 3 / redo 60"
    after the undo and "9.00, -1.05, 15.00  -75 deg ... undo 33 / redo 30" after the last (the first build
    printed "-0 deg" after the undo: `degrees` now);
  * drags (`BF_EDITOR_DRAG`, the first build): across the floor, up with Shift, an NPC dragged; the panel's
    buttons (turn, the angle snap, to the ground, undo and redo); a moved medkit taken in play at its new place
    (F5); a moved crate broken in play by a test hit;
  * sdm_e10's hummer `fv_hummer_0` (level object 131), the first build: moved to x 57.6 (`moveto,57.6,-31.5`),
    Tex runs into it in play and is held at z -29.36 to -29.38 by body 274 (object 131's blocker); left at its
    place he runs on to -35.20 (object 52); not moved at all he's held at -29.48; deleted he runs through, and
    after the deletion's undo he's held at -29.48 again;
  * the same hummer after #554 (the hummers' prompt, [play/vehicles.md](play/vehicles.md); `Usables::has` left a hummer's usable
    out, so it wasn't refused as "a console or a panel"; since #624 nothing refuses a console, and `Usables::level_moved` passes a
    hummer's usable by): `--edit`, `BF_MAP=sdm_e10 BF_EDITOR_EDIT="0.5,select,fv_hummer_0;1.0,moveto,57.6,-31.5"
    BF_TEST_PLAY=2.0,start BF_TEST_GOTO=57.6,-22,57.6,-40`, 100 frames, main's build (e68eb75) against the merged one: "Moved h_f624d98a (level object 131, h_e48c8f5d):
    57.60, 16.87, -31.50" in both, and the pictures are the same but for the prompt's text row and its ring on the moved hummer (58 of 100 differ, from the first with Tex in reach, 7,200 to
    11,600 pixels each, nothing else in the difference images); Tex is at z -29.41 when the ride's log reads him at t 4.0 (`BF_TEST_VEHICLE_ENTER=4.0`; #187's own run read -29.36 to -29.38: the two builds' pictures are the same, so it is the same stop). Deleted, no prompt; undone, the prompt again;
  * e34 (`BF_EDITOR_EDIT="0.5,select,h_09da26aa;0.6,look;0.9,move,1,0;1.5,select,h_e7fb17bb;1.6,look;
    1.9,move,1,0;2.5,select,h_f5123ace;2.6,look;3.0,move,0,1.5;3.5,turn,90;4.0,delete;4.5,undo"`): the console
    h_09da26aa (level object 448, selected by its name) and the door (65: `select` by a hash takes a name, else
    the first object of that type, and h_e7fb17bb is the type of e34's doors) selected and looked at, their
    moves refused ("can't move: a console or a panel (its use point)" and "a door (its opening and sounds)" in
    the notes); the level's medkit (20)
    moved, turned, deleted (513 rows) and back (514); the iKhan-GPL (528) found with the search `weapons` and
    row 0 and moved (the first build);
  * sdm_e34 (`BF_EDITOR_EDIT="0.5,select,h_e45338bd;0.8,move,1,0;1.1,turn,45;1.4,copy;1.7,paste,-39,26;
    2.2,duplicate;3.3,select,h_128f3de2;3.6,move,1,0;4.0,look;4.5,undo,10"`): the crate (level object 261)
    moved and turned, pasted as "Supply crate" and duplicated, the missile rack (233) moved and looked at, and
    `undo,10` runs the five steps back ("0 placed", the crate where the level put it); a breakable broken by
    `BF_TEST_HIT` can't be selected (the first build);
  * the notes keep to three lines (the first build's ran over: a level object's "-0.12 m over the terrain"
    wrapped, and the snap and undo line went), and the status bar's hints fit (the first build's "click:
    select ..." with no tool open lost its "H: help" to "..."): tests `the_notes_fit` and `the_hints_fit`;
  * no change with the editor off, against main's build (fff532b), two runs of each: sdm_e34
    (`BF_TEST_GOTO=14.7,84,14.7,112 BF_TEST_FIRE=hip`, 120 frames) and e34 (`BF_SCRIPT=off
    BF_TEST_GOTO=-83.39,-82.79,-43,-80,27 BF_TEST_FIRE=hip`, 120 frames): 0 of 120 pictures differ, and
    `capture_diff.py state` differs only in entity ids and in the groups of the level's roots, whose
    components now include `LevelObject` (the same count, places and order on every line). The first
    build differed in `vis` too (19 and 30 of the 143 lines), from its systems in `Update` and
    `OnEnter(Playing)`: `BF_SCHEDULE_DUMP=1` now lists every schedule in main's order, with `SelectUpdate`'s
    three systems added. A test session in play (`--test`, the flat floor's things placed, an NPC removed,
    `BF_TEST_FIRE=hip`): 0 of 120 differ. Edit mode on e34 with no edit: every frame differs from main's in
    the toolbar's "Select", the help's "V select" and the status bar's hint, and nowhere else.
  * after the review and the tester's run of 850f63f, the panel (the flat floor's things, `BF_EDITOR_ROW=1.3,1`,
    `BF_EDITOR_OPTION` 7, 11, 11, 10, 6, 0, 1, 5, 0, 8, 9, 2, 4 and 3, then `BF_EDITOR_CLICK` on the row "3:
    Radiation barrel" at (120, 193) and on "Turn +15 (R)" at (230, 606); 130 frames): each reaches the
    selection. The crate is selected by its row, turned +15, the angle snap goes 5 then 15 and the grid 0.25 m,
    it's turned back to 0, the turn is undone and redone, the crate is deleted and the deletion undone (made
    again and selected), To the ground says "is there already", F looks at it, Copy, Duplicate (5) and Paste
    (6) make their copies, and the clicks select the barrel and turn it 15 deg (frames 22-106). 850f63f's
    screen dropped them all (the tester's find);
  * paste, paste, delete (`BF_EDITOR_EDIT="3.5,select,placed:3;3.6,copy;3.7,paste,14,26;3.7,paste,15,27;
    3.7,delete"`): placements 6 and 7 are made and the delete takes 7, the second paste, off the map, not the
    barrel (3). After a duplicate the edits are the copy's too;
  * a placed turret (`BF_TEST_PLACE` "Human turret (e05)") and a placed piece (`BF_TEST_SCENERY_PLACE=0.6,
    sdm_e34:h_f455bbb6,4,18,0`): Duplicate and Copy say "Can't copy Human turret (e05): a turret (its aim, use point
    and stand)" and "Can't copy sdm_e34 h_f455bbb6: a placed piece (its collision)", and nothing is made (both are
    copied since: the piece by #622, the turret by #623);
  * a level object on another's top (sdm_e34, `BF_TEST_FREECAM=0.3,-36.3,33.5,13,0,-30`): the crate 261
    (h_e45338bd) put 3 m up over the crate 263 (h_1239cc32) by `moveto,-36.8,6.2,3` has its ring on 263's top
    and "1.67 m up" in the notes. End stands it on 263's top (y 30.28; the terrain under it is at 28.96, where
    850f63f's End put it, inside 263). Ctrl+D makes its copy, a placed Supply crate, at [-35.80, 30.28, 6.20],
    on 263's top beside it. `move,2.5,0` takes it off 263's edge, down to the terrain at 28.99. A drag
    (`BF_EDITOR_DRAG=3.0,0.44,0.31,0.75,0.31,1.0`) from 263's top goes down off its edge in frames 51-53 and
    ends at [-31.11, 29.02, 6.20];
  * `cargo test`, the whole suite: 1078 tests pass, 2 ignored (the library's 152, with
    `an_object_is_no_floor_to_itself` new; bf_play's 926, with `a_press_reaches_the_selection` new). With the
    editor off there's no change against main's build: sdm_e34, e34 and the test session (`BF_TEST_GOTO=4.5,14,
    4.5,30`) each have 0 of 120 pictures differing, and their state logs differ from the first round's build in
    entity ids alone. `BF_SCHEDULE_DUMP=1` gives the first round's order.
* **Under the ground** (#769, "Under the ground" above; `--edit BF_MAP=flat BF_MUTE=1 BF_BACKGROUND=1 BF_TOOLS_LOG=1`,
  `BF_MAPS_DIR` a scratch folder, the slot-3 build, frames looked at; the camera `BF_TEST_FREECAM=0.1,0,1.5,2,0,-18`,
  sdm_e34's rock `BF_TEST_SCENERY_PLACE="0.3,sdm_e34:h_f5270370,0,-6,0"` and a crate `BF_TEST_PLACE="0.4,supply crate,3,-6,0"`
  (placed 1; the rock is placed 2 once the scenery list is in, about 2 s), `BF_EDITOR_TOOL=1.0,select`; frame n is at
  n / 15 s):
  * **Shift + Alt + the wheel, the arrows, End, undo** (`BF_EDITOR_EDIT=2.2,select,placed:2
    BF_TEST_KEYS="2.6,alt;2.6,shift;3.0,alt;3.0,shift;3.4,alt;3.4,shift;3.8,alt;3.8,shift;4.4,right;4.8,right;5.4,end;6.0,ctrl;6.0,z;6.6,ctrl;6.6,y;7.2,ctrl;7.2,z"
    BF_EDITOR_WHEEL="2.6,-1;3.0,-1;3.4,-1;3.8,-1"`, 150 frames): the rock 0.10, 0.20, 0.30 and "Moved sdm_e34
    h_f5270370: 0.00, -1.45, -6.00 turned 0 deg, 0.40 m under the ground", its line "-0.40 m up", half sunk into the
    floor (frame 62 against 36); two steps right, "0.20, -1.45, -6.00 ..., 0.40 m under the ground"; End "Dropped
    ...: 0.20, -1.05, -6.00", "on the ground" (86); the undo, the redo and the undo again: sunk, on the ground, sunk
    (115: "-0.40 m up");
  * **Page Down with and without Alt** (the crate selected, `BF_TEST_KEYS="2.0,pagedown;2.4,alt;2.4,shift;2.4,pagedown;2.8,pagedown;3.2,alt;3.2,pagedown;3.6,pageup;4.4,ctrl;4.4,z;4.8,ctrl;4.8,y"`,
    165 frames): without Alt "Supply crate is there already"; Alt + Shift: "3.00, -2.05, -6.00 ..., 1.00 m under the
    ground", only its lid showing (38); Page Down again without Alt: "is there already", no further down and not up;
    Alt: 1.10 m (51); Page Up: 1.00 m (57); the undo 1.10, the redo 1.00 (69, 75);
  * **A Shift-drag** (`BF_EDITOR_DRAG="2.5,0.703,0.42,0.703,0.52,1.0,shift;4.5,0.703,0.42,0.703,0.52,1.0,shift,alt"`, 135
    frames): without Alt the crate stays on the ground all along (48, 56); with Alt it goes down with the pointer
    (76) and is let go at "3.00, -1.94, -6.00, 0.89 m under the ground", "-0.89 m up" (86); Ctrl+Z puts it back on
    the ground (105);
  * **What keeps to the ground**: an NPC (`BF_TEST_NPC="0.5,hawk,friend,dummy,-3,-6"`), a medkit and a light at 0 m
    (`BF_EDITOR_LIGHT="0.7,place,3,-6,0"`), each selected with Alt + Shift + Page Down: the NPC and the light "is
    there already"; the medkit "Moved ...: 0.00, -1.05, -6.00" (its origin to the ground as without Alt, where it
    lies down again); the light taken 1 m up with Alt + Shift + Page Up and down again stops at -1.05;
  * **Copies and the undo of a deletion** (the rock 0.40 m and the crate 0.50 m in by `moveto,<x>,<z>,-0.4` and
    `-0.5`, then `duplicate`, `copy`, `paste,-3,-8`, the crate's `delete` and `undo`, 130 frames): "placement 3 ... at
    [1.00, -1.45, -6.00] (0.40 m under the ground)", "placement 4 ... at [-3.00, -1.45, -8.00] (0.40 m under the
    ground)", the crate made again "at [3.00, -1.55, -6.00] (0.50 m under the ground)"; three rocks and the crate as
    deep (115);
  * **Saved, loaded, played**: the rock 0.40 m in by four notches of Shift + Alt + the wheel and the crate 0.50 m by
    `moveto,3,-6,-0.5`, saved (`BF_EDITOR_SAVE="6.0,sunk test"`): the file's crate `"at": [3, -1.55, -6]`, `"sunk":
    0.5`, the rock's `"at": [0, -1.4499999, -6]`, `"sunk": 0.4000001`; played from the start
    (`BF_TEST_PLAY=7.5,start`): "placement 1 ... at [3.00, -1.55, -6.00] (0.50 m under the ground)", the crate half in
    the floor beside Tex (125, 149). Loaded alone (`BF_TEST_MAP_FILE=<it>`): "2 of 2 placed things made", each listed
    as deep; selected, "-0.40 m up" and "-0.50 m up" (52, 66); End stands the crate on the floor (72) and Ctrl+Z
    sets it back (80); F5 from a point in front of them (`BF_TEST_POINTER="2.0,0.62,0.92" BF_TEST_PLAY=3.0`): the
    rock and the crate as deep in play (80, 120, 159);
  * **The ground sculpted under them** (`BF_EDITOR_GROUND="0.2,new,32,0.5;4.5,brush,raise;4.5,strength,2;4.5,radius,5;4.6,hold,1.5,-6,1.5"`,
    the camera at `0.1,1.5,6,4,0,-32`, 165 frames): both "kept on the ground" 23 times (+0.133 m a frame,
    `BF_GROUND_LOG`), on the 3.07 m hill's top at "0.00, 1.62, -6.00 ... -0.40 m up" and "3.00, 1.52, -6.00 ... -0.50 m
    up" (110, 125); End "Dropped Supply crate: 3.00, 2.02, -6.00", on the hill's top (140); the undo, 0.50 m in again
    (160);
  * **Without Alt, against main's 19c1ae6** (`bf_play_19c1ae6.exe`, the same hooks): a crate, a medkit, a turret, an
    NPC and a light, each moved by Page Down, Shift + Page Up / Down, Ctrl+Z, `drop`, two Shift-drags, `move`, a copy,
    a paste and a duplicate, saved and played (225 frames): `capture_diff.py frames` 0 of 225 differ, the saved files
    the same to the byte, the logs' lines the same but the edits' own words (`Nudge(..., false)` is `Nudge(..., false,
    false)` now). The rock's recipe the same way (Page Down, Shift + Page Up / Down, `move`, `drop`, a copy, a paste, a
    duplicate, the undo and the redo, saved; 125 frames): 10 differ, frames 27 to 38 only, where the rock came in
    (its scenery list is read on a thread a capture doesn't wait for, [testtools/captures.md](testtools/captures.md):
    "placed scenery" at t 2.20 on main's build, 2.00 on this one, and 2.07 on main's again, whose two runs differ in 16);
    the saved files the same to the byte. The wheel can't be compared so (the mouse's wheel is dropped under
    `BF_BACKGROUND`, and main's build has no `BF_EDITOR_WHEEL`). `BF_SCHEDULE_DUMP=1`: every schedule's order as
    main's (745 lines, sorted). After the review's fixes, with main's 681dae0 merged in: the first recipe again
    against `bf_play_681dae0.exe`, 0 of 225 differ and the saved files the same to the byte;
  * `cargo test`: 196 in the library and 1411 in the bin, with play_editor_select.rs's
    `alt_takes_it_under_the_ground` (`UpDown`: the stop as before, Alt past it, no further down nor up onto the
    ground without, what doesn't sink stopping with Alt, a level object's none, Alt going up under a walkway
    stopping on it; `Lie::same_as`'s 1e-4 m; `depth_under`'s rounding; `Clip::sunk`; a hummer not sinking), play_editor_maps.rs's `a_sunk_piece_round_trips` (written only where there's a depth, read back
    to the bit, none in the air, a bad one skipped and kept) and play_editor.rs's
    `a_remake_keeps_its_depth_in_the_ground` (`sink_next` and `add_as` once, a 0 forgetting it, `moved`).
* **The squad's death in the editor** (#615; `BF_MAP=e05 --test`, `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none
  BF_MISSION_LOG=1 BF_TOOLS_LOG=1`; e05 opens with a cutscene in which the squad can't die, so the hurts are at
  40 s: `BF_TEST_HURT="0,9999,40;2,9999,40"` kills Brutus and Hawk, Tex lives on):
  * edit mode with the squad mates dead (`BF_TEST_EDIT=42`): main's build (ef258a4) logs "the squad is
    dead: a 3 s countdown" at 42.13 s, the level's end at 45.13 s and "end screen: SQUAD KILLED"; this
    branch logs nothing of the mission flow after "edit mode", and edit mode is still up when
    `BF_TEST_PLAY=55` plays 13 s later (frames show the edit view with its help, no end screen);
  * play mode with the whole squad dead (the same run, `BF_TEST_HURT` adding `0,9999,60;2,9999,60;3,9999,60`
    after the play; 1700 frames): no countdown line; at 64.13 s "tex died with its squad: respawned after 4 s at
    the level's start, [65.44, 17.95, 98.26] ... (the whole squad: 2 members made fresh from the level's
    spawns, 2 NPCs kept)". [65.44, 17.95, 98.26] is where `BF_TEST_PLAY=5,start` puts Tex. The log's loadout and
    sight lines of the squad's three bodies are the same at the level's start, at F5's play and at the
    respawn (Tex RVG50 Minigun + Bower 20, sight 80 m; Brutus Feral Cutter + Bower 20, 80 m; Hawk Confed
    LZR-10 + L-Shot-50, 90 m); the first build, which made each member afresh where it died, gave Tex
    Confed LZR-23 + Minigun and Hawk Foley 356 + LZR-23 at 80 m. The chips the three dropped lie where they
    died ([45.02, 23.61, 97.60] and the others), 20 m from the respawn, and none is picked up after it
    (`BF_PICKUP_LOG`; the first build's members landed on them: "Memory Chip Recovered!" three times).
    Frames: the radar's three portraits and their health channels again, "Respawned", the level's two NPCs
    still there;
  * F5 unchanged by the `fresh_squad` extraction (`BF_TEST_EDIT=3 BF_TEST_PLAY=6`, 300 frames, no deaths):
    main's build and this one, 0 of 300 pictures differ;
  * a mission outside the editor (`BF_MAP=e05`, no `--test`, `BF_TEST_HURT="0,9999,40;2,9999,40;3,9999,40"`,
    900 frames): main's build and this one log the same lines (the countdown at 40.07 s, the end at
    43.07 s, "end screen: SQUAD KILLED (selector 3) ... operatives lost 3") and `tools/capture_diff.py
    frames` over the two captures: 900 pictures, 0 differ.
* **Giving an NPC or a squad mate a weapon** (#629; `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_TOOLS_LOG=1
  BF_COMBAT_LOG=1`, the flat floor, 15 fps frames looked at, the build against main's e68eb75):
  * **A placed NPC** (`--edit BF_TEST_FULL_SQUAD=1 BF_TEST_HEALTH=5000 BF_TEST_FREECAM="0.2,4.5,8,28,0,-22"
    BF_TEST_NPC="0.4,shrike soldier,enemy,fight,4.5,-12" BF_EDITOR_TOOL="0.8,select"
    BF_EDITOR_EDIT="1.0,select,npc:1;3.4,undo;4.0,redo;4.6,delete;5.2,undo" BF_EDITOR_OPTION="1.6,12"
    BF_EDITOR_SEARCH="2.2,minigun" BF_EDITOR_ROW="2.8,0" BF_TEST_POINTER="5.6,0.5,0.5" BF_TEST_PLAY=6.0`, 210
    frames): the panel shows its thirteen buttons and "NPC 1 (Shrike Soldier), MK-ASLT"; "Give a weapon..."
    swaps the list for the 28 rows (the type's own and 27 guns: pistols 6, rifles 12, cannons 9), the search
    "minigun" leaves "RVG50 Minigun 80 rds", the row gives "NPC 1 (Shrike Soldier): RVG50 Minigun in slot 1
    (was MK-ASLT), 80 rounds" and the panel is back with the Minigun in the note and in the NPC's hands (a crop
    of the frames before and after: the MK-ASLT, then the long Minigun held across the chest). The undo (3.53 s)
    puts "MK-ASLT in slot 1 (was RVG50 Minigun), 48 rounds" back, the redo the Minigun, the deletion and its undo
    make the NPC again with "gun h_0629d0df" in its listing and the Minigun in its hands. After F5 (6.13 s) with
    the NPC 17.6 m in front of the squad, it fires the Minigun's rounds at Hawk from 7.60 s (every 0.067 s, 0.5
    to 1.3 a hit, "by ammo type 2"; on a run of its own `BF_SOUND_LOG=1` has the Minigun's spin sound loop and
    stop as the Minigun's does for Tex);
    `BF_TEST_NPC`'s ninth value (`...,4.5,-12,,,Jax-iC`) has it hit Brutus 9.0 a round "by ammo type 3" with the
    Jax-iC's; an L-Shot-50 (clip 6) on a survivor (`BF_TEST_NPC_HP`) reloads: "Shrike Soldier reloads
    L-Shot-50: 6 rounds" at 13.40 s, from the endless reserve as before.
  * **Copies and refusals** (`BF_EDITOR_EDIT="1.0,select,npc:1;1.4,copy;1.6,paste,8,-12;2.0,duplicate;
    2.6,weapon,own;3.0,weapon,own;3.4,weapon,bower 20;3.8,weapon,zzz;4.2,undo,2"` on an NPC spawned with the
    Jax-iC): the paste and the duplicate are listed "gun h_13961ba4" and hold the Jax-iC; `own` gives
    "MK-ASLT in slot 1 (was Jax-iC)", a second `own` says "holds its own already", "zzz" says "no weapon zzz in the
    loaded data", `undo,2` brings the Jax-iC back; with nothing selected "Nothing selected"; a crate is "Supply
    crate is no NPC: select one to give it a weapon"; an NPC the squad killed (F5 and back, its listing
    "Dead") says "Can't give NPC 1 (Shrike Soldier) a weapon: a dead NPC's body isn't given one".
    The list's keys: in the grid view (`BF_EDITOR_GRID=2.4,on`) three Downs and an Enter
    (`BF_TEST_KEYS="3.0,down;3.2,down;3.4,down;3.6,enter"`) give the Jax-iP, and nothing is nudged.
  * **The NPC tool** (`BF_EDITOR_TOOL="0.5,npcs" BF_EDITOR_OPTION="1.0,5" BF_EDITOR_SEARCH="1.6,bower"
    BF_EDITOR_ROW="2.2,0" BF_TEST_POINTER="2.6,0.5,0.55" BF_TEST_KEYS="3.0,enter"`): the sixth button "Gun: its
    own" opens the list (the note: "the next NPCs hold: its own", "a row picks their gun"), the row makes it
    "Gun: Bower 20", and Enter spawns "NPC 1: enemy Brutus (dummy) ... gun Bower 20", "placement 1 ... gun
    h_fa9e169d", with its placing a step of the selection. **The Squad tool** (`BF_EDITOR_TOOL="0.5,squad"
    BF_EDITOR_OPTION="1.2,5" BF_EDITOR_SEARCH="1.6,jax-ic" BF_EDITOR_ROW="2.2,0"`): "Gun: its own" opens the list,
    the row gives "Slot 1 (Brutus's place): Jax-iC when play starts".
  * **A squad mate** (`--edit BF_TEST_NPC_WEAPON="1.0,tex,Jax-iC;1.0,hawk,RVG50 Minigun;1.0,brutus,Bower 20;
    1.2,flint,nonexistent gun" BF_TEST_PLAY=11.0`): the four lines "Slot 4 (Tex's place): Jax-iC when play
    starts" ..., the last "no weapon nonexistent gun in the loaded data"; the squad F5 makes (11.13 s) is Tex
    [Jax-iC, RVG50 Minigun], Brutus [Bower 20, Bower 20], Hawk [RVG50 Minigun, Confed LZR-23], Flint as always
    [L-Shot-50, Confed LZR-10], and the squad fights the enemy NPC with them (Hawk's Minigun rounds, ammo type 2,
    Brutus's Bower 20 pellets, type 6). In play (`--edit BF_TEST_PLAY="1.0;6.0"
    BF_TEST_EDIT=4.0 BF_TEST_NPC_WEAPON="2.5,me,Jax-iC;2.6,1,RVG50 Minigun;2.7,hawk,Bower 20"`): "Tex: Jax-iC in
    slot 1 (was Confed LZR-23), 36 rounds", "NPC 1 ...: RVG50 Minigun in slot 1", "Hawk: Bower 20 ... 12 rounds"
    (the HUD reads "Jax-iC 33 / 200" after Tex's shots, `--test BF_TEST_GOTO=4.5,30,4.5,30
    BF_TEST_NPC="0.3,shrike soldier,enemy,dummy,4.5,12" BF_TEST_NPC_WEAPON="1.0,me,Jax-iC" BF_TEST_FIRE=2.0
    BF_TEST_AIM=1`), the edit at 4.13 s lists the NPC with "gun h_0629d0df", and the second F5 (6.13 s) makes Tex
    [Jax-iC, RVG50 Minigun] and Hawk [Bower 20, Confed LZR-23]; `BF_TEST_PLAY="2.0,start"` does the same from the
    map's start. On the tutorial (a campaign map, `BF_TEST_NPC_WEAPON="1.0,me,Jax-iC"`) the reserve holds none
    of the Jax-iC's Sonic ammo (`reserve: type 1 0, type 2 500, type 3 0 ...`), so after its 36 rounds it can't
    be reloaded.
  * **Types** (`--test BF_TEST_NPC=...,friend,dummy,...,,,<gun>` ninth value): a Shrike Soldier (Minigun, Jax-iC,
    Bower 20), a Confed Marine (Minigun, Jax-iC), a Feral Outcast (Minigun) and a Filthy Mutant (Jax-iC) each hold
    the gun given them; the Mutant's arm hangs by its side with the gun in its hand (the guess above), the
    others hold it up as their own gun's stance does. An enemy Mutant with the Minigun fires it at the squad
    from 2.5 m.
  * **The review's fixes** (the build of the branch merged with main's e19fecd, `BF_MUTE=1 BF_BACKGROUND=1
    BF_SETTINGS=none BF_TOOLS_LOG=1`, 15 fps frames looked at):
    * *A give during a weapon switch waits* (`--test BF_TEST_SWITCH=2.0 BF_TEST_NPC_WEAPON="2.15,me,Jax-iC"
      BF_WEAPON_LOG=1`, 100 frames): Tex's switch drops the gun at 2.53 s and grabs the Minigun at 3.13 s (the
      switch clip is 1.83 s), the hook's give is made when it ends, 3.87 s: "Tex: Jax-iC in slot 2 (was RVG50
      Minigun), 36 rounds", and at 3.93 s the Jax-iC is in the hand with the Confed LZR-23 stowed; the frames
      show the Minigun held up at 3.3 s and the Jax-iC at 4.0 s with the message. Not run: an NPC (they don't
      switch on their own) or a pickup's clip mid-give, which take the same `busy` branch.
    * *A failed give leaves no step and no listing* (`--edit BF_TEST_NPC="0.4,shrike soldier,enemy,dummy,4.5,-12"
      BF_EDITOR_TOOL="0.8,select" BF_EDITOR_EDIT="1.0,select,npc:1;1.4,weapon,h_01f142eb;1.8,weapon,Frag;2.2,
      delete;2.8,undo;3.4,weapon,H_FA9E169D;4.0,delete;4.6,undo;5.2,undo;5.8,undo"`: h_01f142eb is one of the 13
      definitions with a clip and no model, mesh-name ""): "Can't give NPC 1 (Shrike Soldier) a weapon:
      h_01f142eb's model doesn't load (weapon archetype h_00000000 not found)" and "Frag isn't a hand gun"; the
      deletion's line says "undo 2 / redo 0" (the placing and itself: the two refusals pushed nothing), the NPC
      made again by its undo has no gun in its spawn line or its listing, `H_FA9E169D` gives "Bower 20 ... (undo
      2 / redo 0)" and the remake after it is "gun Bower 20" / "gun h_fa9e169d", and the undos say "Undid the
      deletion", "Undid the weapon" (MK-ASLT back) and "Undid the placing".
    * *The hooks* (`--test`, no BF_TOOLS_LOG): `BF_TEST_NPC_WEAPON="1.0,1,Frag;1.2,1,h_01f142eb;1.4,aim,Jax-iC;
      1.6,9,Jax-iC;1.8,all,Sonic"` prints "Frag isn't a hand gun (...)", "NPC 1 (Shrike Soldier) can't be given
      h_01f142eb: h_01f142eb's model doesn't load (...)", "No NPC under the crosshair: Jax-iC not given", "No NPC
      9 on the map: Jax-iC not given" and the same for Sonic and Sentry; `H_FA9E169D` and `bower 20` give;
      `BF_TEST_NPC`'s ninth value takes `H_FA9E169D` ("gun Bower 20") and says "spawned with its own" for Sentry
      and the modelless one. The squad F5 makes (`BF_TEST_PLAY=3.0`) still has Tex's Jax-iC in slot 1; "nonexistent
      gun" and "Frag" are refused.
    * *The NPC tool's copy* (`--edit BF_EDITOR_TOOL="0.5,npcs" BF_TEST_POINTER="0.6,0.5,0.55"
      BF_EDITOR_OPTION="1.0,5" BF_EDITOR_SEARCH="1.6,minigun" BF_EDITOR_ROW="2.2,0"`): the copy is made at 0.60 s
      and again at 2.27 s, when the row chooses the RVG50 Minigun; the frames before and after (a crop of the
      copy) show another gun held across the body in the cannon class's stance.
    * *The Squad tool* (`--edit BF_TEST_FULL_SQUAD=1 BF_EDITOR_TOOL="0.5,squad" BF_TEST_SQUAD_PICK="0.8,hawk,hawk"
      BF_EDITOR_OPTION="1.2,5;2.4,0" BF_TEST_KEYS="1.8,delete;3.0,delete"`): Delete with the gun list open (1.8 s)
      leaves "slot 3 (Hawk's place): Hawk"; Back closes the list, and the Delete at 3.0 s empties it ("squad slot 3
      (Hawk's place): empty, was Hawk"; the frames show the note). The wheel's gate isn't driven by any hook: the
      code only.
  * `cargo test`: 954 bf_play and 152 library tests pass (the selection's `every_button_has_its_edit` is 13 buttons now and
    `Op::read` has the weapon words; play_gun_choice.rs's tests are the list's order and rows, the hook names (an
    `H_` prefix, the grenades and natural weapons refused), the wait for a swap, the dressed squad, the list's
    open pick and its click, move, Enter and Back).
  * **No change with the editor off or no new hook**, main's e68eb75 against this build, each
    `tools/capture_diff.py frames`: the tutorial (`BF_MAP=tutorial BF_TEST_GOTO=46,-20,40,-10`, 150 frames),
    sdm_e34 as a test session (`--test BF_TEST_GOTO=0,10,0,10`, 240) and as the plain demo
    (`BF_TEST_GOTO=5.5,37,5.5,20`, 300), e34 (240) and the flat floor in a fight (`--test BF_TEST_FULL_SQUAD=1
    BF_TEST_NPC="0.3,shrike soldier,enemy,fight,4.5,-12;0.6,h_0b5f6e21,enemy,fight,2,-15"`, 240): 0 of every run's
    pictures differ. The #187 edit, play, edit run (the first verified bullet's hooks, 210 frames): 7 pictures
    differ, frames 16-22, the corner's message of the scenery piece loading (`Loading the scenery of sdm_e34`
    or `Placed ...`) and the piece's arrival; main's build against itself differs in the same frames (the
    scenery's archive is read off the main thread), and the other 203 are the same. After the review's fixes and
    the merge of main's e19fecd (#554, #619), against main's e19fecd: the tutorial (150 frames), sdm_e34 as a
    test session (240) and the flat floor in a fight (240): 0 of every run's pictures differ.
* **Invincibility** (#618; `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_COMBAT_LOG=1`, the slot-3 build; hit points are
  read from `BF_COMBAT_LOG`'s lines, the frames looked at):
  * a hostile turret (`--edit BF_TEST_FULL_SQUAD=1 BF_TEST_FREECAM=0.3,4.5,10,40,0,-30 BF_TEST_POINTER=0.3,0.5,0.65
    BF_TEST_PLACE="0.5,Human turret (e05),4.5,12,0,0,enemy" BF_TEST_PLAY=3`, 170 frames): off, Hawk's hits take him
    "57.0, 47.8, 45.0, ... 13.0 hp" (19 hits); with `BF_EDITOR_INVINCIBLE=0,on` its 18 hits (the run differs a little: the squad lives and fights differently) all read "-> 65.0 hp"
    (his full health), the hit reactions and blood drawn as before (the squad then kills the turret, its blast in the
    frames), the toolbar's button lit; with two hostile Shrike soldiers (fight) as well, the Shrikes' hits still count
    (placed NPCs are hurt as before) and Hawk's 15 read 65.0;
  * a fall, a blast, fire and gas (`--test BF_MAP=sdm_e34 BF_TEST_FULL_SQUAD=1 BF_TEST_GOTO=0,8,0,7.9`): `BF_TEST_FALL=30`:
    Tex's "hit tex for 100.0 -> 15.0 hp" off, "-> 115.0 hp" on; `BF_TEST_GRENADE_TYPE=Frag BF_TEST_DROP=1.0` at his feet:
    "Frag blast at 1.0 m: tex takes 21.0 -> 94.0 / 115" off, "-> 115.0 / 115" on; Molotov (the burning area's ticks
    of 4.36, "-> 25.6 / 115" at 2.0 s off, "-> 115.0 / 115" on); Gas (`BF_GRENADE_LOG=1`: "tex poisoned from +0.13 to
    +4.00 s: 115.7 HP (29.9 HP/s), health 0.0 / 115" off, a cloud that lasts to +5.60 s and "health 115.0 / 115" on);
  * F5 both ways (`--edit ... BF_TEST_PLACE="0.5,Human turret (e05),4.5,13,0,0,enemy;8.6,Human turret (e05),4.5,13,0,0,enemy"
    BF_TEST_PLAY="3;10" BF_TEST_EDIT=8 BF_EDITOR_INVINCIBLE=0,on`, 330 frames): the squad of the first play (3.13 s) and the
    fresh one of the second (10.13 s) both take the turret's hits at "-> 65.0 hp"; the respawn of #615 makes its squad
    through the same `fresh_squad` and the flag isn't the squad's, so it isn't separately run (killing the squad takes
    the switch off);
  * the key and the button (`--edit BF_TEST_KEYS="0.3,f6" BF_EDITOR_CLICK="0.8,985,10;1.3,985,10"`, 60 frames; x 1080
    before #192, whose Freeze button is there now: #192's review ran it at x 985, "Invincible (F6) clicked"): "t 0.33:
    squad invincible: on", the button's click at 0.80 "off" and at 1.33 "on", the button lit while on and the status
    bar saying "Squad invincible: on" / "off" for 2 s, the hover tip "F6 the squad takes no damage (now on); effects
    still play" (#192 cut it to "... (now on)" to fit beside the Freeze button);
  * the end: the front end's EDITOR with F6 at 3.0 s and Backspace twice at 6.0 s ("squad invincible: on", then "map editor:
    left for the front end" and "squad invincible: off (the editor session ended)");
  * outside the editor: `BF_MAP=sdm_e34 BF_TEST_GOTO=0,8,0,7.9 BF_TEST_FALL=20 BF_TEST_GRENADE_TYPE=Frag BF_TEST_DROP=3.0`,
    with and without `--test`, 120 frames each, main's cc8d081 build and this one: `tools/capture_diff.py frames` 0 of 120
    differ both times, the same two "hit" lines. Edit mode's frames differ from main's by the toolbar's new button and the
    help's F6 line only;
  * the review's fixes (slot-2 build): the toolbar at `BF_WINDOW_SIZE=640x480` has no Invincible box (Level and Gallery clear,
    Play and Help at the right margin) and at 1280x720 is as before, F6 working at both ("squad invincible: on");
    `the_invincible_button_gives_way_on_a_narrow_bar` checks 640 to 1920 px for overlaps and hits; with
    `BF_EDITOR_INVINCIBLE=0,on`, `BF_TEST_SUICIDE=1`, `BF_TEST_DIE=1` and X (`BF_TEST_KEYS="1.0,x"`) each log "hit tex for 115.0 -> 0.0 hp"
    (they kill), and the e34 fall of 100 still reads "-> 115.0 hp";
  * after merging main (#187's select tool, a ninth tool on the bar): the 640 px bar overlapped even without Invincible (Select ran
    into Play), so the word padding now shrinks to fit (7 px at 640); the narrow-bar test (640 to 1920 px) passes, the crops at 640x480
    and 1280x720 show every entry clear with F6 toggling at both ("squad invincible: on");
  * the schedule (`BF_MAP=sdm_e34 BF_TEST_GOTO=0,0,0,-20 BF_TEST_FIRE=1 BF_STATE_LOG=1 BF_SCHEDULE_DUMP=1`, 100 frames, main's e68eb75
    against this build): every schedule's systems are main's, in order, `Update`'s 318 included; the one addition is
    `InvincibleUpdate` with `switch`; `capture_diff.py state` exits 0 with the 123 lines the same but the entity ids, and `frames`
    gives 0 of 100 pictures different. (The first build had `switch` in `Update` and a `SystemSet` on `screen_input`: 299 of 318
    moved, the reviewer's count. With `switch` already in its own schedule, the set alone still left 270 of `Update`'s positions
    different in my dump: an `in_set` on an existing system re-sorts `Update` by itself. Both gone.) F6, the button and `BF_EDITOR_INVINCIBLE` toggle as before, the fall on sdm_e34 with
    the switch on reads "-> 115.0 hp", X kills ("115.0 -> 0.0 hp"), and the session's end prints in the EDITOR run and in `--edit`
    (Backspace twice);
  * `cargo test`: 928 tests in the bin (the new one: the rule, and `lose_health` with the switch off; the toolbar's layout
    test counts the new entry).
* **The scenery tool's pieces in the selection** (#622; `--edit` on the flat floor, `BF_MUTE=1 BF_BACKGROUND=1
  BF_SETTINGS=none BF_TOOLS_LOG=1 BF_MOVE_LOG=1`, the Kingman silo put down by `BF_TEST_SCENERY_PLACE="0.3,sdm_e34:h_ebace085,4.5,-30,0"`
  (h_ebace085), `BF_TEST_PLAY=4.0,start`, 230 frames; frames looked at):
  * moved 30 m east (`BF_EDITOR_EDIT="3.0,select,placed:1;3.3,move,30,0"`: "Moved sdm_e34 h_ebace085: 34.50,
    -1.05, -30.00"): Tex run through its old place (`BF_TEST_GOTO=4.5,10,4.5,-60`) reaches his goal, z -59.71;
    run through the new (`BF_TEST_GOTO=34.5,10,34.5,-60`) he's held at z -22.51 against its side and slides along
    it to stop at (27.45, -26.90). The silo put at (34.5, -30) by the tool and not moved holds him the same way:
    his positions are the same to the hundredth, and from the play on (frames 62-229) the two captures are the
    same picture for picture (`capture_diff.py frames`: the 31 that differ are frames 28-61, the selection's
    outline and panel before the play);
  * at x 4.5: not moved, he's held at z -22.51 and slides round it (on to (2.38, -52.57)); deleted (`3.3,delete`)
    he reaches his goal; deleted and undone (`3.6,undo`: "Undid the deletion") or moved and undone ("Undid the
    move"), held as before; its placing undone (`3.0,undo`: "Undid the placing (undo 0 / redo 1)"), he reaches
    his goal;
  * copied and pasted on the new place, the paste undone and redone (`3.0,select,placed:1;3.1,copy;
    3.2,paste,34.5,-30;3.8,undo;4.2,redo`, the play at 5.0): "Pasted scenery sdm_e34 h_ebace085", "Redid the
    placing (undo 2 / redo 0)", and Tex at x 34.5 held by the copy, stopping at (27.45, -26.90) as before;
  * sdm_e34's own silo (level object 268; `BF_MAP=sdm_e34`, `BF_TEST_GOTO=-60,46.9,-10,46.9`,
    `BF_TEST_PLAY=6.0,start`): copied, deleted and its copy pasted where it stood (`1.0,select,h_ebace085;1.2,copy;
    1.4,delete;1.6,paste,-33.1,46.9`: "Copied h_ebace085 (level object 268, h_0c9b0612)", "Pasted scenery
    sdm_e34 h_ebace085"): Tex is held at x -40.54 by the copy as at -40.49 by the level's silo (no edits), and
    with the silo deleted alone he runs on through its place (x -33.51 at 9.5 s);
  * sdm_e10's hummer, #554's check above (`select,fv_hummer_0;1.0,moveto,57.6,-31.5`, 100 frames): "Moved
    h_f624d98a (level object 131, h_e48c8f5d): 57.60, 16.87, -31.50", Tex held at z -29.9 to -30.0, and 0 of 100
    pictures differ from main's build (e19fecd);
  * no change with the editor off, against main's build (e19fecd): tutorial, sdm_e34 (`BF_TEST_GOTO=14.7,84,14.7,112
    BF_TEST_FIRE=hip`) and e34 (`BF_SCRIPT=off BF_TEST_GOTO=-83.39,-82.79,-43,-80,27 BF_TEST_FIRE=hip`), 120 frames
    each, and e05 (150 frames): 0 pictures differ, and `capture_diff.py state` differs in entity ids alone.
    `BF_SCHEDULE_DUMP=1` lists the same systems in every schedule (sorted: the dump prints the schedules in
    another order from run to run);
  * `cargo test`: `a_placed_piece_moves_and_goes` (the arena: a piece and a turret take the numbers past the
    level's, the piece's floor isn't its own, it holds a character where it's moved and not where it was, and
    once taken out it's met nowhere and can't be made movable), and the placed turrets' and stands' own
    numbers (`a_placed_turret_has_its_own_name`, `a_stand_has_its_own_name`).
* **Turrets in the selection** (#623; `--edit`, `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_TOOLS_LOG=1
  BF_TURRET_LOG=1`, frames looked at). On the flat floor, a turret put down by `BF_TEST_PLACE="0.3,<entry>,<x>,<z>,<yaw>,0,<team>"`
  and edited by `BF_EDITOR_EDIT="1.0,select,placed:1;1.3,move,<dx>,0[;1.6,turn,<deg>]"`, the play at 2.0
  (`BF_TEST_PLAY=2.0,start`):
  * a hostile "Human turret (e05)" at (0, -14) moved 30 m east ("Moved Human turret (e05): 30.00, -1.05, -14.00
    turned -180 deg (undo 2 / redo 0)": its placing is step 1), Tex standing at (30, 0): "takes tex as its target,
    14.1 m away", and it fires at him from its new place (muzzles at x 29.59 and 30.41, z -12.16);
  * a friendly one at (0, -6) moved 20 m east and turned 90 degrees, Tex 1.5 m from it, X held (`BF_TEST_USE`),
    the trigger (`BF_TEST_RT`) and A (`BF_TEST_VB=36,8`): "use target console h_06aaf5b1 ("Turret") at [20.00,
    -0.05, -6.00]", taken over at 3.87 s, the view's pivot [20.000, -0.050, -6.000] looking [1, 0, 0] (east, as
    turned), its shots from (21.85, -0.08, -5.59 and -6.41), left at 8.13 s;
  * one moved 30 m east and hit twice there (`BF_TEST_HIT=4.0,4.2 BF_TEST_HIT_NEAR=30,-14 BF_SCENERY_LOG=1`): "test
    hit on breakable 0 (h_06aaf5b1), 10.0 m away" (from Tex at (30, -4): the record moved), "destroyed by nobody",
    its fireball, debris and blast (h_fd65ed4e, h_fe4ae5f9, h_fbb764a6) and its wreck at the new place, the
    placement "Gone" at [30.00, -1.05, -14.00];
  * "Human turret on its stand" at (0, -14) moved 30 m east and turned 45 degrees, Tex run south from (30, 0)
    (`BF_MOVE_LOG=1`): turned aside at (30.64, -13.28), past it at (31.40, -15.67), to his goal (30.03, -30.22),
    the same positions as with the pair put at (30, -14) turned 45 by the tool; run south from (0, 0) through its
    old place, the positions of a run with no turret on the map (both held at z -17.8 by what stands there).
    Its use point moved with it ("use target console h_06aaf5b1 ("Turret") at [30.00, -0.05, -14.00]", 1 m over
    the stand's foot), Tex beside it holding X: taken over at 3.40 s, the view's pivot [30.000, 2.951, -14.000]
    looking [0.707, 0, 0.707], its shots at y 2.92;
  * the pair deleted (`1.3,delete`): Tex runs through its place and there's no use target; deleted and undone
    (`1.6,undo`: "Undid the deletion", "placed turret h_0fadc527 (placed:1) ... at [30.00, 1.95, -14.00]"): its
    usable back and Tex turned aside as before; its placing undone (`1.0,undo`: "Undid the placing (undo 0 / redo
    1)"), Tex runs through.
  On the levels (`BF_EDITOR_EDIT` on the level's turret by its name):
  * e05: its stand picked by name (`select,h_06bc85b3`, level object 61) selects the turret ("Selected h_13e090b2
    (level object 731, h_e6c32f56)"), and the two move and turn together; moved 2.5 m west on the roof
    (`2.0,move,-2.5,0`: "39.71, 50.95, -58.90"), played from the map's start (`BF_TEST_PLAY=3.0,start`) with Tex
    standing at take20's place (42.21, -66.90), no squad (`BF_NO_SQUAD=1 BF_TEST_HEALTH=99999`): "takes tex as its
    target, 8.6 m away", shots from its new place (x 39.4 to 40.6, z -60.7), the tower drawn there; moved so,
    turned 90 and hit there (`BF_TEST_HIT=13.0,13.2 BF_TEST_HIT_NEAR=39.71,-58.9`): breakable 671 destroyed, its
    blast kills the stand (breakable 1, h_06bc85b3: "dies (no debris list): it stays"), both at the new place. Deleted (`2.0,delete`):
    no turret line in the log, the selection's rows 689 to 687, turret and tower gone from the frames; deleted and
    undone: "takes tex as its target, 8.2 m away", from its own place. Copied and pasted (`1.2,copy;1.5,paste,46,-68`):
    "Pasted object Human turret on its stand (OnStand(333484210), team 1)", the pair on the roof at (46, 47.78, -68)
    turned -71 as the level's;
  * m09_b's h_19d7e8fa (level object 778, no stand) moved 3 m along z and turned 45 (`2.0,move,0,3;2.5,turn,45`:
    "-291.22, 50.56, -150.44 turned 45 deg", 1.84 m lower on the dome's slope), played from the map's start
    (`BF_TEST_PLAY=3.0,start`) and taken over after the level's 12 s opening (`BF_TEST_TURRET_TAKE=17.0,h_19d7e8fa`;
    taken during the opening, the cutscene's camera has the screen): the view's pivot [-291.219, 51.561, -150.445]
    looking [0.707, 0, 0.707], shots from (-289.92, 51.53, -148.65) and (-289.42, 51.53, -149.15); hit six times in
    edit mode (`BF_TEST_HIT=4.0,...,5.0 BF_TEST_HIT_NEAR=-291.22,-150.44`): breakable 631 destroyed, its fireball and
    debris at the new place, the panel's "level: turrets" 5 to 4 and "Level(778) is gone";
  * m03_b's h_17ffb9f3 (on an unturned stand): moved 2 m and turned 45 with the stand, and its copy refused ("no
    tool makes a h_fb6e2a46 on its stand");
  * sdm_e10's hummer, #554's check (`select,fv_hummer_0;1.0,moveto,57.6,-31.5`, 100 frames): 0 of 100 pictures
    differ from main's build (e19fecd);
  * no change with the editor off, against main's build (e19fecd): tutorial, sdm_e34, e34 and e05, as #622's: 0
    pictures differ, `capture_diff.py state` differs in entity ids alone, and `BF_SCHEDULE_DUMP=1` lists the same
    systems (sorted);
  * `cargo test`: `a_level_turret_and_its_stand_are_a_pair` (the pairing both ways: a Shrike turret has no stand, a
    stand 2 cm off isn't the turret's), `a_placed_turrets_usable_moves_and_goes_with_it` (play_usables.rs), and the
    arena's `floor_below_except` with several objects left out.
* **What goes with a level object** (#624; `--edit`, `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_TOOLS_LOG=1`,
  frames looked at; on the branch after main's #629 and #618 were merged in):
  * **A door**, sdm_e34's h_196659f4 (level object 60; `BF_TEST_PLAY=2.0,start BF_DOOR_LOG=1 BF_TRIGGER_LOG=1
    BF_SOUND_LOG=1 BF_MOVE_LOG=1`). Moved out onto the hill (`1.0,select,h_196659f4;1.3,moveto,14.7,98`: "with level
    object 60 (h_196659f4): its triggers h_11f5c617 h_f4fa5e07 h_15c7ee32", "Moved ...: 14.70, 38.15, 98.00") and Tex
    run past it (`BF_TEST_GOTO=10.95,90.94,18.45,105.06`): its doorway plate (detector_plate271) meets him there at
    2.73 s, the door opens (trigger_anim273) with its opening sound at [15.0, 39.9, 98.4] (the level's at [-79.5,
    30.8, -3.6]), closes as he leaves at 3.80 s with metal_gate_05_close (trigger_sound334) at [15.5, 39.9, 97.3],
    and opens and closes again at 4.47 and 4.93; the frames show it shut and then open out there. Moved 4.5 m along
    its own room (`1.3,move,2.11,3.97`) and run through (`BF_TEST_GOTO=-76.08,3.03,-79.13,-2.71`): it opens at 2.20 s,
    its sound at [-77.4, 30.8, 0.3], and Tex goes through its new doorway to his goal (-79.09, -2.56). Run through
    its old doorway with it moved away (`BF_TEST_GOTO=-76.08,3.03,-81.7,-7.56`): no plate event and no sound, a
    straight run (yaw 28) to (-81.64, -7.55); deleted (`1.3,delete`) the same; not moved, it opens at 2.67 s at its
    place and Tex is turned (yaw 41) to (-81.79, -7.58); deleted and undone (`1.6,undo`), the unmoved run's
    events and positions to the hundredth. (Moved onto the 30 degree slope the door stands on its drawn box's
    lowest corner, the uphill one, so its sill is a metre over the ground on the downhill side: the selection's
    ground rule, #187's.)
  * **A console**, m09_b's Shrike console h_1b2a7b46 (level object 151; `BF_CHARACTER=tex BF_TEST_PLAY=1.5,start
    BF_TEST_GO_AT=99 BF_TEST_USE=3.0,0.6 BF_TRIGGER_FIRE=trigger_letterbox468,11,0.05 BF_TURRET_LOG=1 BF_DOOR_LOG=1`,
    play/turrets.md's take-over recipe with Tex 0.95 m in front of the use point). Moved 3 m along z
    (`0.5,select,h_1b2a7b46;0.7,move,0,3`: "its use point"; the ground rule put it 4 m higher, -6.61) and Tex in
    front of its new use point (`BF_TEST_GOTO=-349.85,210.82,-350.5,212.4,-5.0`): "use target console h_1b2a7b46
    ("Shrike console") at [-350.50, -4.19, 212.36]", "Hold [X] to activate Shrike console." on screen, used at
    3.33 s and turret h_0bd989d6 taken over at 3.47 s (its view on screen). Tex at the old use point
    (`BF_TEST_GOTO=-349.9,207.8,-350.5,209.4,-6.0`): no use target, no prompt, nothing used. Turned 180 degrees in
    place (`0.7,turn,180`) and Tex on its other side (`BF_TEST_GOTO=-351.37,211.37,-350.7,209.8,-6.0`): the target at
    [-350.69, -8.23, 209.84], used and taken over as before. Deleted: no target at the old place; deleted and
    undone: the target back at [-350.50, -8.23, 209.36], used and taken over.
  * **A wall panel**, sdm_e34's h_14643319 (level object 291): moved 2 m along its wall (`0.7,move,-1.86,-0.74`) and Tex
    in front of it (`BF_TEST_GOTO=-25.01,78.68,-25.56,80.06,31 BF_TEST_USE=3.0,0.8`): "use target panel h_14643319
    ("panel") at [-25.57, 29.99, 80.09]", the prompt and the ring on its button, used at 3.53 s, and the gate
    h_14690535 opens (both clips).
  * **Lamps and effects**, m01_a's sconce h_0b35bbce (level object 583, h_ff23484f), in edit mode throughout, with no
    `BF_TEST_PLAY` (the edits after a play would be ignored: "Test hooks"): `BF_MAP=m01_a BF_NO_SQUAD=1 BF_LINK_LOG=1
    BF_LINK_AT=41.3,37.6` (the old place; `45.3,37.6` the new) `BF_TOOLS_LOG=1
    BF_EDITOR_EDIT="0.5,select,h_0b35bbce;0.6,look;1.5,move,4,0;1.6,look;3.0,delete;4.0,undo" -- --edit`, 80 frames.
    Moved 4 m east: "with level object 583 (h_0b35bbce): lamp h_eec3373e at 45.86, 91.40, 36.49, 2 effects"; its
    flame's light (`BF_LINK_AT`, within 3 m across) goes from 1 to 0 at the old place and from 0 to 1 at the new at
    1.73 s, and the flame burns on the moved sconce (frame 30). Deleted at 3.0 s: the sconce goes, the flame's last
    particles die down where they were over 0.6 s (frames 47-56), and the undo at 4.0 s brings both back. (The new
    place's count stays 1 through the deletion: the lamp and the flame are parked under it, "lamp h_eec3373e at 45.86,
    -908.60, 36.49", and `BF_LINK_AT` counts across the ground alone.) The level lamp alone (`BF_NO_PLACED_FX=1`, the
    camera still): against the run with no edit, frame 40 of the moved run is darker on the floor by the old place
    and lighter on the floor and the trunk by the new (the lamp's range seen as a disc on the trunk); deleted, the
    old place's light is gone (132,771 pixels darker); moved and undone, the frame is the unedited run's to the
    pixel.
  * #622's and #623's checks again on this build: the silo moved 30 m east holds Tex at z -22.51 and lets him
    through its old place (to z -51.62 at 15.5 s), the copy pasted, undone and redone holds him as before (27.45,
    -26.90), sdm_e34's silo copy holds him at the same places as before; the turret on its stand moved and turned,
    taken over at 3.40 s with the same view and shots; deleted and undone, its use target back; e05's moved
    turret "takes tex as its target, 8.6 m away" and fires from (39.89, 51.35, -60.68): every line as before
    the merge;
  * sdm_e10's hummer, #554's check: 0 of 100 pictures differ from main's build (1c3c3ca);
  * no change with the editor off, against main's build (1c3c3ca): tutorial, sdm_e34, e34 and e05, as #622's: 0
    pictures differ, `capture_diff.py state` differs in entity ids alone, and `BF_SCHEDULE_DUMP=1` lists the same
    systems (sorted, 686 lines);
  * `cargo test`: `a_doors_own_triggers` (play_editor_follow.rs: the doorway's plates through a router and straight,
    its sounds with no object; not a trip plate 10 m off, a plate that reaches another door, a sound with an object
    of its own; a sphere by its radius across), `the_move_leaves_the_scale_out`, `a_level_consoles_use_point_moves_with_it`
    (play_usables.rs: a second move goes from the level's places; a placed turret's usable doesn't move),
    `a_moved_lamp_is_kept_and_touched` (play_lamps.rs) and `a_lamp_moved_changes_only_its_place` (level_scene.rs).
* **Liquids in the selection** (#625; `--edit`, `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_TOOLS_LOG=1
  BF_LIQUID_LOG=1 BF_MOVE_LOG=1`, frames looked at; on the branch after main's #555 was merged in):
  * **The tutorial's east lava pit**, h_ea243aea (level object 955, x 22 to 62, z -47 to 3; `BF_MAP=tutorial
    BF_NO_SQUAD=1 BF_TEST_PLAY=1.5,start`). Moved onto the start valley (`0.5,select,level:955;0.8,moveto,-40,-80`:
    "Moved h_ea243aea (level object 955, h_e1ae8899): -40.00, 11.15, -80.00") and Tex run west from the start
    (`BF_TEST_GOTO=-15.6,-87.4,-60,-75`): at 2.13 s his parts go into liquid 0 (type 2) at its east edge, the entry
    hits take him to 97, 79 and 61 hp, and they splash at its surface, 16.62 ("a big splash at [-20.02, 16.62,
    -86.38]"); the frames show the lava sheet over the valley's grass ahead of him (frames 25-40). Selected and
    not moved, the same run meets no liquid. (From 2.53 s both runs have him idle at (-16.26, -85.24), facing 150:
    the tutorial's opening, not the editor. Main's build (c6b9baa) with no selection, `BF_TEST_PLAY=1.5,start` and
    the run alone, puts him there at 2.53 s, and with the editor off at 1.0 s, (-16.20, -85.32).) #28's take08
    run across the pit (`BF_TEST_GOTO=46.26,-25.92,45.96,-34`): not moved, his parts go in at 2.00 s, splashing at
    14.40, and the hits take him to 0 hp at 2.27 s (frame 40); moved, no liquid, and he crosses the empty pit to
    (45.91, -34.11) at full health (frames 15-40: no lava drawn there); deleted (`0.8,delete`), the same; deleted
    and undone (`1.1,undo`), the unmoved run's lines, and its frames from play's start the same to the pixel.
  * **sdm_e10's pond** (water, h_f38b6198, level object 659; levels/what-a-liquid-plays.md's wading recipe,
    `BF_TEST_PLAY=1.0,start BF_TEST_WALK=1 BF_TEST_GOTO=74,5,74,-30 BF_STEP_LOG=1`): selected alone, Tex wades,
    his steps 0.68 to 0.72 m under the surface (fa93070a), rings round his legs (frame 40); lowered 1 m
    (`0.7,move,0,0,-1`: 14.22) he walks dry, no part in, no ring; raised 1 m (`0.7,move,0,0,1`: 16.22) his steps
    are 1.68 to 1.72 m under it, up to 9 parts in, and the frames show him in it to the shoulders.
  * #622's, #623's and #624's checks again on this build: the silo moved 30 m east holds Tex (33.91, -22.51 at
    12.53 s) and lets him through its old place (to z -51.62 at 15.5 s), the copy pasted, undone and redone holds
    him (27.45, -26.90), sdm_e34's silo copy holds him at the same places as before; the turret on its stand moved
    and turned is taken over at 3.40 s with the same view; deleted and undone, its use target is back; e05's moved
    turret "takes tex as its target, 8.6 m away" and fires from (39.89, 51.35, -60.68); the door moved onto the
    hill and run past, its old doorway run through, the console moved and used and the wall panel moved and used
    give #624's runs' pictures (0 differ) and lines; the sconce moved 4 m puts the old place's light from 1 to 0
    and the new place's from 0 to 1 at 1.73 s, as before. (That recheck played at 1.5 s, so its deletion and undo
    were ignored, the tester found; the review round below runs #624's recipe again, in edit mode throughout.)
  * sdm_e10's hummer, #554's check: 0 of 100 pictures differ from main's build (4e68e67);
  * no change with the editor off, against main's build (4e68e67): tutorial, sdm_e34, e34 and e05, as #622's: 0
    pictures differ, `capture_diff.py state` differs in entity ids alone, and `BF_SCHEDULE_DUMP=1` lists the same
    systems (sorted, 689 lines);
  * `cargo test`: `a_moved_liquid_is_waded_where_it_is` (arena.rs: a liquid box made movable is found as before;
    moved 10 m, `liquid_inside`, `liquid_at` and `liquid_below` find it there and not where it was, its twins
    counted once, and its top is no floor; moved back, it's as the level had it; turned 90 degrees about its
    origin, a box beside the origin is found where it swung to and not where it stood). A pool turned in the
    game wasn't tried.
* **The review of #622 to #625** (round 1; `--edit`, `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, frames looked at; on
  the branch after main's c6b9baa was merged in, against the branch before these fixes, 315aae6):
  * **What the editor put in a hummer's bed** (#622, #623): on sdm_m03, a scenery piece (sdm_e13's h_014c59c8, 1.2 x 0.5
    x 0.9 m) put in `fv_hummer_0`'s bed and nudged (`BF_TEST_SCENERY_PLACE="0.3,sdm_e13:h_014c59c8,6.57,85.87,84.6"
    BF_EDITOR_EDIT="3.0,select,placed:1;3.3,move,0.05,0"`), the hummer boarded and driven off (`BF_TEST_PLAY=4.0,start
    BF_TEST_VEHICLE_ENTER=4.5,fv_hummer_0 BF_TEST_DRIVE=5.0,1,0`), and Tex let out at 10.5 s and run back along the
    bridge through the piece's place (`BF_TEST_VEHICLE_LEAVE=10.5 BF_TEST_GO_AT=11.0 BF_TEST_GOTO=-12.2,87.7,14.58,85.10
    BF_VEHICLE_LOG=1 BF_MOVE_LOG=1`, 255 frames): "has 2 objects inside it [339, 1214]: carries 1 (339 at [-0.23, 1.33,
    1.92])", the barrel alone. The hummer drives off as before (its 94 lines the same as 315aae6's, up to 9.78 m/s and
    onto the rock face at the bridge's end; the two runs' pictures are the same from frame 47 to 199, the drive, the
    leave and the run up to the piece), and the piece stays where it was put, over the bridge with its collision: Tex
    is held against it at (6.39, 85.93) at 13.53 s and goes round it (frames 200 to 214: the piece sticks out at his
    right shoulder as he slides round it). 315aae6 carried the piece's collision ("carries 2 (339 ..., 1214 at [0.45,
    1.48, 2.55])"), and Tex ran through its drawn copy: (7.34, 86.00) at 13.53 s (frame 203).
  * **A door's shared triggers** (#624): `a_doors_own_triggers` has a plate in the doorway whose signal reaches the
    door's anim-trigger and another door's through a router, and a sound with no object that both anim-triggers play:
    neither is the door's now (the second round keeps the sound's rule and narrows the plate's: below). sdm_e34's
    door h_196659f4 keeps its three ("its triggers h_11f5c617 h_f4fa5e07 h_15c7ee32"), and #624's door runs (onto the
    hill and run past, its old doorway run through) give the #625 build's pictures (0 of 200 and of 150 differ).
  * **A level turret's stand** (#623): e05's turret deleted and undone in edit mode (`1.0,select,h_e6c32f56;1.2,look;
    2.0,delete;2.6,undo`, the play at 3.0, 120 frames): the pair goes and comes back on its tower (frames 28, 35, 42 and
    70), 315aae6's pictures (0 of 120 differ). A stand hidden when its turret is deleted, or with no root, the two cases
    the change is for, wasn't made: no level's stand hides or goes (a stand has no debris list).
  * #622's, #623's and #624's checks again on this build: the silo runs (moved 30 m, run past old and new; copied,
    pasted, undone and redone; sdm_e34's own silo's copy) give the #625 build's positions to the hundredth, and their
    pictures differ only where the scenery tool's list and archive come in (its placing logged at 2.00 to 2.47 s from
    run to run: a thread a capture doesn't wait for, [testtools/captures.md](testtools/captures.md)); the turret runs
    on the flat floor and on e05, the door's, the wall panel's (0 differ against the #625 build) and the console's
    (0 differ against 315aae6: main's merge changes m09_b's pictures) give the same pictures; #624's sconce run, in
    edit mode throughout as its entry now gives it, deletes at 3.13 s and undoes at 4.13 s, and its lines and
    pictures are #624's (0 of 80 differ, at both places);
  * sdm_e10's hummer, #554's check: 0 of 100 pictures differ from main's build (c6b9baa); a drive with the editor off
    (`BF_TEST_GOTO=47.2,-27.8,60,-27.8 BF_TEST_GO_AT=100 BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE="1.5,1,0"`, 90
    frames): 0 of 90;
  * no change with the editor off, against main's build (c6b9baa): tutorial, sdm_e34, e34 and e05, as #622's: 0
    pictures differ, `capture_diff.py state` differs in entity ids alone, and `BF_SCHEDULE_DUMP=1` lists the same
    systems (sorted, 689 lines);
  * `cargo build --bins` with no warnings; `cargo test`: 156 (the library) and 987 (bf_play) passed.
* **The review of #622 to #625, round 2** (`--edit`, `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, frames looked at; on
  the branch after main's 30592cb was merged in, against round 1's build):
  * **A doorway plate that also opens a door farther off** (#624): e10's door h_fa29ecfd (level object 36) moved 10 m
    out onto the grass (`BF_MAP=e10 BF_NO_SQUAD=1 BF_TEST_HEALTH=99999
    BF_EDITOR_EDIT="1.0,select,h_fa29ecfd;1.2,move,0,10" BF_TEST_PLAY=2.0,start BF_TOOLS_LOG=1 BF_DOOR_LOG=1
    BF_TRIGGER_LOG=1 BF_MOVE_LOG=1`, 120 frames): "its triggers h_f5f5e199" again (round 1 listed none). Tex run at
    its new place (`BF_TEST_GOTO=39,0,39,-16`): its plate (detector_plate107) meets him there at 3.07 s,
    trigger_anim108 opens it, and he goes through to (39.03, -15.74) (frames 46 to 58: the leaves part, the doorway
    open); round 1's build holds him against the shut door at z -10.5 (frames 50 and 58). Run through its old doorway
    (`BF_TEST_GOTO=39,-14.5,39,-26`): no event of detector_plate107 and the door stays shut; round 1's opened it from
    there at 2.53 s. (Both builds' runs through the old doorway open h_fd12266b at 2.87 s: the level's 160 m plate
    h_e4687527 along the building's front reaches it.)
  * sdm_e34's door h_196659f4 keeps its three triggers, and #624's two runs give round 1's pictures (0 of 200 and of
    150 differ); the hummer's cargo run (sdm_m03, above) gives its lines on this build, "carries 1 (339 ...)" and Tex
    held at (6.39, 85.93), the pictures differing only in frames 24 to 28, where the scenery tool's list comes in;
    e05's turret deleted and undone gives round 1's pictures (0 of 120 differ).
  * **The doorway survey again**, with each detector's frame as `doorway` turns it (bf/level.rs `transform`: a level
    transform's columns are the object's axes): of the 75 detectors whose signal reaches an object an anim-trigger
    plays, 67 reach one (39 hold its origin, four miss it by 0.61 to 2.37 m, the rest by 3.8 to 81 m) and eight reach
    several, of which e10's h_f5f5e199 alone holds one's origin; no detector's doorway holds two. The demo agrees
    (round 1's build, whose `doorway` is this one's; `select,<door>;move,1,0`): "with level object 30 (h_06537687):
    its triggers h_eefcb023" (the tutorial's gate and yard plate), "its triggers h_15eaa2d3 h_f2308e03 h_ecb335c3"
    (m01_a's hatch), "its triggers h_08b49656" (m09_c's h_028fb555), and none for m09_b's h_028fb555 and m09_a's
    h_1081d479.
  * no change with the editor off, against main's build (30592cb): tutorial, sdm_e34, e34 and e05, as #622's: 0
    pictures differ, `capture_diff.py state` differs in entity ids alone; sdm_e10's hummer, #554's check (the
    selection's move) 0 of 100 and a drive with the editor off 0 of 90; `BF_SCHEDULE_DUMP=1` lists the same systems
    (sorted, 689 lines);
  * `cargo build --bins` with no warnings; `cargo test`: 156 (the library) and 988 (bf_play) passed.
* **The review of #622 to #625, round 3** (`DOORWAY` 5 m; `--edit`, `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`,
  frames looked at):
  * **Each surveyed door's own triggers** (`BF_TOOLS_LOG=1 BF_EDITOR_EDIT="0.5,select,<door>;0.8,move,1,0"`, 20
    frames): m09_b's h_028fb555 lists "its triggers h_1afe1968" and m09_a's h_1081d479 "its triggers h_ed74a433"
    (round 2's 3 m listed none for either); the tutorial's gate h_06537687 (h_eefcb023), m01_a's hatch h_fa445160
    (h_15eaa2d3 h_f2308e03 h_ecb335c3) and m09_c's h_028fb555 (h_08b49656) list what they listed in round 2, and
    m14_b's h_028fb555 lists its 8 m sphere h_1e415857. Neither m09 door was run to: both plates start off
    (`enabled="false"`), and a calculator-trigger turns each on (its CALCULATOR signal, which the plate takes as
    ENABLE) once enough of the objects it counts are destroyed (m09_b's h_125550eb at 3, m09_a's h_10288151 at 7).
  * e10's door (round 2's two runs) and sdm_e34's door h_196659f4 (#624's two runs, its three triggers) give round
    2's pictures: 0 of 120, 120, 200 and 150 differ.
  * no change with the editor off, against main's build (30592cb): tutorial, sdm_e34, e34 and e05: 0 pictures
    differ, `capture_diff.py state` differs in entity ids alone;
  * `cargo build --bins` with no warnings; `cargo test`: 156 (the library) and 988 (bf_play) passed
    (`a_doors_own_triggers`' sphere case now goes by `DOORWAY`, not 3 m).
* **The ground** (#194; `--edit BF_MAP=flat`, `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_TOOLS_LOG=1`, the slot-4 build
  of the branch with main's 1c3c3ca merged, frames looked at):
  * a hill, a pit and a smoothing stroke (`BF_EDITOR_TOOL=0.3,ground BF_EDITOR_GROUND="0.5,radius,6;0.5,strength,4;0.6,hold,-7,-4,2;
    2.8,brush,lower;2.9,hold,7,-4,2;5.2,brush,smooth;5.3,stroke,-12,-4,12,-4,2" BF_TEST_FREECAM=0.1,0,16,22,0,-35 BF_GROUND_LOG=1`,
    130 frames): "New ground 64 m at 0.5 m, 128 cells a side", "+0.00 to +8.00 m", "-8.00 to +0.00 m", "-7.99 to +7.97 m"; the
    ground meets the floor with no seam, its checks running on from the floor's, shaded by its slopes and shadowed, the pillars
    inside it gone, the rings lying on it (frames 8, 39, 74, 119); a stroke frame took 0.05-0.14 ms of the ground's own work (2 or
    4 pieces drawn again), making it 22 ms;
  * walking it (the same edits with `falloff,1;radius,8;strength,1.5;hold,-10,-10,2;2.8,strength,8;2.9,hold,10,-10,1.75`, then
    `BF_TEST_PLAY=5.5,start` and `BF_TEST_GOTO=-10,4,-10,-22` or `10,4,10,-22`, `BF_MOVE_LOG=frame`, 230 frames): over the 3 m
    hill (30.5 degrees at its steepest) Tex's feet go -1.05, -0.22, 1.95 at the crest, down and on to the goal (-10.08, -21.99),
    within 0.01 m of the hill's surface throughout; at the 14.4 m one (70.5 degrees at its steepest) he's held from 6.8 s to the
    end at z -3.60, feet at 0.34 (1.39 m up, where the slope ahead passes 65 degrees);
  * shots (`BF_EDITOR_GROUND="0.5,falloff,1;0.5,radius,10;0.5,strength,8;0.6,hold,0,-20,1.5" BF_TEST_PLAY=2.6,start
    BF_TEST_GOTO=0,0,0,0 BF_CAMERA_PITCH=0.0 BF_TEST_FIRE=1 BF_SHOT_LOG=1`, 110 frames): a 12.3 m hill 20 m ahead; every shot
    "hit on world material 0 at [0.05, 2.84, -13.80]" and the like, 3.9 m up its face where the hill's formula has it, the
    sparks and holes on the face (frames 55-105);
  * a grenade (the same hill 8 m high, `BF_TEST_GOTO=0,-2,0,-2 BF_CAMERA_PITCH=-0.05 BF_TEST_THROW=3.5,0.5 BF_GRENADE_LOG=1`,
    120 frames): down 12.3 m out on the hill's face, rolled back to its foot and off at (-0.87, -0.77, -11.22) (frames 76-112);
    the build before `into_terrain` let it through the hill, down 29.2 m out behind it;
  * what stands on it and the undo (`BF_TEST_NPC="0.5,shrike soldier,enemy,dummy,3,-12,,200" BF_TEST_PLACE="0.6,Supply
    crate,-3,-12;0.7,medkit,0,-8" BF_EDITOR_GROUND="1.0,radius,9;1.0,strength,4;1.0,falloff,0.5;1.1,hold,0,-12,2;3.5,brush,lower;
    3.6,hold,0,-12,3;7.0,undo;7.5,undo;8.0,redo" BF_TEST_FREECAM=0.1,16,7,4,45,-17 BF_GROUND_LOG=1`, 150 frames): the NPC, the
    crate, the medkit and the pickup grid's things near the middle ride the hill up 8 m and the pit down to -4.27, the undo puts the
    hill back and then the flat, the redo the hill again ("Undid the sculpting (undo 5 / redo 1)", "(undo 4 / redo 2)", "Redid
    the sculpting (undo 5 / redo 1)"), each placed thing "kept on the ground" 79 times. The first build left a tall pickup (its
    origin 1 m over its lowest point) up in the air when the ground went down: it was lifted only once the ground came within a
    step of its origin, and its lift then put it a metre too high; loose pickups are now taken by their lowest point (frames 80,
    100 and 118 show none left in the air);
  * the size limit's frame time ("The ground", above), and the toolbar at 640 px (`the_invincible_button_gives_way_on_a_narrow_bar`:
    the ten tools, Play and Help clear of each other from 640 to 1920 px; the pad 5 px at 640);
  * with the editor off, against main's 1c3c3ca build (`bf_play_1c3c3ca.exe`, the same hooks): the tutorial (`BF_TEST_GOTO=44,91,34.4,94.3
    BF_TEST_FIRE=hip`, 90 frames), sdm_e34 (`BF_TEST_GOTO=14.7,84,14.7,112 BF_TEST_FIRE=hip`, 120), e34 (`BF_SCRIPT=off
    BF_TEST_GOTO=-83.39,-82.79,-43,-80,27 BF_TEST_FIRE=hip`, 120) and the flat floor in play (`--test BF_TEST_GOTO=0,10,0,-10
    BF_TEST_FIRE=hip BF_TEST_THROW=3,0.5`, 120): `capture_diff.py frames` 0 differ in each. Edit mode on the flat floor (45
    frames, the selection opened at 1.0 s) differs only in the toolbar's Ground entry and the help's "B ground" line.
    `BF_SCHEDULE_DUMP=1` (`--test`) lists main's systems in main's order and `GroundUpdate`'s five besides;
  * `cargo test`: 155 in the library (the arena's three ground tests) and 964 in the bin (the ground module's eight: the brush's
    rim, the brushes' rules, a stroke's undo and redo, what stands on it, the drawing's triangles the collision's, the plane's
    hole, the hook words, every size fitting the limit).
* **Painting the ground** (#195; `--edit BF_MAP=flat`, `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_TOOLS_LOG=1`, the slot-4
  build, frames looked at):
  * the list (`BF_EDITOR_TOOL=0.3,ground BF_EDITOR_SEARCH=0.6,ripe BF_EDITOR_GRID=1.2,on BF_EDITOR_ROW=1.8,3`, 40 frames):
    "ground textures of 50 levels, 139 textures, listed in 0.9 s", "5 of 145 rows match", e34's five with their pictures in the
    list and at 128 px in the grid, the row picked "Paint: e34 h_1b752b97 (layer 3, a repeat every 15.4 m)";
  * four of e34's textures blended (`BF_TEST_FREECAM=0.1,0,16,0,0,-89 BF_EDITOR_GROUND="0.5,new,64,0.5;0.6,paint,e34:0;
    0.6,strength,8;0.6,radius,14;0.7,hold,0,0,0.5;1.4,paint,e34:1;1.4,strength,1.5;1.4,radius,6;1.5,hold,-5,-2,1;2.7,paint,e34:3;
    2.8,hold,5,-2,1;4.0,paint,e34:4;4.0,strength,0.8;4.1,hold,0,4,1"`, 90 frames): the sand, the dark rock, the rippled sand and
    the grey crust run into each other over the brush's falloff and into the checker at the edge, as e34's own layers run into its
    sand seen from the same height (`BF_MAP=e34 BF_SCRIPT=off --test BF_TEST_FREECAM=0.3,12,52,-4,0,-89`); e34's are darker and
    greener, by its baked light and terrain hue, which the flat map hasn't. e34's ground painted round e34's start spot
    (192 m at 1 m, radius 16 at (-83.4, -82.8)) shows e34's pattern at the same scale, turn and place as e34 there;
  * the undo (`paint,e34:1;hold`, `undo`, `redo`, `erase;hold`, `brush,raise;hold`, `undo`, `redo`): "Undid the painting
    (undo 2 / redo 1)", the paint back, erased to the checker, a hill raised under it carrying it, the hill undone and redone;
  * play on it (`BF_TEST_PLAY=4.2,start BF_TEST_GOTO=0,0,0,0 BF_CAMERA_PITCH=-0.62 BF_TEST_FIRE=1`, 170 frames, four
    layers painted round the start): Tex's boots on the painted sand with nothing drawn over them (the first build lifted each
    layer 0.02 m over the last, as `spawn_level` does: eight would stand 0.16 m up), the bullet holes 4.7 m ahead on the
    painted sand ("hit on world material 0 at [0.00, -1.05, -4.76]"), the pickups' shadows on the paint (frame 165);
  * the frame time ("Painting the ground", above): the first build drew each layer's pieces anew every frame of a stroke,
    23 ms a frame painting the eighth layer; this one updates the colours and triangles alone;
  * `BF_SCHEDULE_DUMP=1` (`--test`): every schedule as main's 1c3c3ca but `GroundUpdate`'s eight lines (its five systems and
    three sync points);
  * with the editor off, against main's 1c3c3ca build, the same five captures as the ground's (above): `capture_diff.py frames` 0 differ in the tutorial, sdm_e34, e34 and the flat floor in play; edit mode differs from main's as the ground's did and not at all from #194's build (0 of 45);
  * `cargo test`: 157 in the library (bf/grounds.rs's two: a planar uv fitted exactly and a bent one's miss, a picture from the
    128-texel level; its ignored third reads every level, `cargo test --lib -- --ignored every_level --nocapture`) and 969 in
    the bin (the paint's five: the brush's rule and the layers it changed, a stroke's step undone and redone, the rows and
    buttons by the pick, a layer's mesh over its painted cells, a texture found by its words; the hook words' test has `paint`
    and `erase`).
* **Pools** (#186; `--edit BF_MAP=flat`, `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_TOOLS_LOG=1`, the slot-4 build, frames
  looked at):
  * the list (`BF_EDITOR_TOOL=0.3,ground`): "liquids of 36 levels, 83 liquid types, 15 to pour, listed in 0.7 s", the 15 rows
    under "Liquids" with their pictures; every liquid's effects and sounds in the test map's libraries ("4 of 4 in the test
    map's", "4 of 4 playable"; chloride's data has none);
  * every edit (`BF_TEST_FREECAM=0.1,0,9,12,0,-38 BF_EDITOR_GROUND="0.5,liquid,sdm_e13:lava;0.6,pour,-9,-8,-3,-2;0.9,liquid,
    sdm_e10:swamp water;0.95,pick,100,100;1.0,round,1;1.1,pour,2,-8,9,-1;2.0,pick,-6,-5;2.1,width,+;2.2,length,+;3.0,dig;
    3.5,surface,+;3.9,surface,-;4.0,pick,5,-4;4.1,drain;4.6,undo;5.0,redo;5.3,undo"`, 90 frames): the ground made for the first
    pour, sdm_e13's lava square and sdm_e10's round swamp water poured with their basins dug, the lava picked (its yellow
    outline), widened and lengthened and its basin dug again ("Its basin dug to its bed, -1.50 m"), the water removed (its round
    basin left), its removal undone, redone and undone again ("Undid the pool's removal (undo 8 / redo 1)");
  * Surface and Depth (`0.6,pour,-9,-8,-3,-2;1.0,pick,100,100;1.3,pick,-6,-5;1.6,surface,+;1.9,surface,+;2.2,depth,-`, 40
    frames): "surface +0.25, 1.75 m deep", "surface +0.50, 2.00 m deep" (the bed kept), then "surface +0.50, 1.75 m deep" (the
    surface kept); the notes a line each, with a pool picked and with none (frames 14, 18, 27, 38). The first build moved the
    bed with the surface, and its notes wrapped and were cut;
  * eight pools of the six kinds (`BF_GROUND_LOG=1`, 45 frames): each look made in 0.9-8.4 ms ("water, opaque" for the swamp
    and ocean waters), the arena 1.3-2.7 ms each time the pools change;
  * play through them (`BF_EDITOR_GROUND="0.5,liquid,sdm_e13:lava;0.6,pour,-4,-10,4,-6;0.9,liquid,sdm_e10:swamp water;
    1.0,pour,-4,-18,4,-13" BF_TEST_PLAY=2.5,start BF_TEST_GOTO=0,0,0,-26 BF_LIQUID_LOG=1 BF_SOUND_LOG=1`, 150 frames): Tex runs
    down the lava's bank, five parts in, two without a splash (their spheres short of the surface, as at sdm_e13) and three
    big splashes (h_e5902324, sound ef2c3bf6 0.7-1.3 m off), a hit of 18 for each (115 to 23.8 hp), the burn while in, a ring
    (h_0ec89485) and a wading step (188ca605), out up the far bank at 19 hp; then the swamp water to his waist, ten parts in,
    five big splashes (h_1bdcff6e, 0d339af9), rings (h_f08448cf), wading steps (fa93070a, 0.52 and 0.30 m under the surface),
    no damage, and out on to the goal (frames 50-53 the lava round his legs and its splash, 66-71 the opaque water at his waist
    and its ring). sdm_e13's own lava the same way (`BF_MAP=sdm_e13 BF_TEST_GOTO=-19.97,-122.80,-22.6,-102.0
    BF_LIQUID_LOG=1`): its first part in without a splash, then the same big splashes and hits. Both lavas lose their glow while
    the player is being hurt and get it back after (frames 53-58 here; main's c6b9baa at sdm_e13, frames 31-34, back at his death
    in 40): `BF_GLARE_DEBUG=1` shows no glare key anywhere in the view from the first hurt (main's too, not the pools': not
    traced, a separate issue);
  * `BF_SCHEDULE_DUMP=1` (`--test`): every schedule as main's 4e68e67 but `GroundUpdate`'s eleven lines (its seven systems and
    four sync points);
  * the mouse's drag and click, by `BF_EDITOR_DRAG` (the follow-up build, after main's 30592cb merged; `BF_TEST_FREECAM=0.1,0,9,12,0,-38
    BF_EDITOR_TOOL=0.3,ground BF_EDITOR_GROUND="0.5,liquid,sdm_e13:lava;3.5,brush,raise" BF_EDITOR_DRAG="1.0,0.263,0.445,0.474,0.286,1.0;
    2.5,0.681,0.674,0.681,0.674,0;3.0,0.382,0.355,0.382,0.355,0;4.0,0.681,0.674,0.862,0.674,1.0"`, 90 frames): the pool's cyan
    outline grows with the pointer (frames 16-28), let go it's poured ("New ground 64 m at 0.5 m", "Pool 1 poured: lava of
    sdm_e13, 6.7 x 6.7 m, surface +0.00, 1.50 m deep, its basin dug (undo 2 / redo 0)", frame 32, picked); a click beside it
    "No pool there" (frame 40, nothing picked), a click on it "Pool 1 of 1" (frame 48, its yellow outline); Raise picked, a drag
    a stroke under the pointer ("Sculpted: 16 frames, the ground there now +0.00 to +2.13 m", frames 62-89). The selection's
    own drag (a placed crate dragged, then up with Shift, 60 frames) the same as the build before (0 differ); the ground's five
    regression captures (the four in play and edit mode's) 0 differ from that build's, the four in play 0 from main's 30592cb;
    `cargo test` 159 and 999 (main's merged tests among them);
  * with the editor off, against main's 4e68e67 build (the branch's base), the five captures of the ground's (above):
    `capture_diff.py frames` 0 differ in the tutorial, sdm_e34, e34 and the flat floor in play; edit mode differs from main's
    as the ground's did and not at all from #195's build (0 of 45);
  * `cargo test`: 159 in the library (the arena's pools: inside and out, the surface ray, rays through them, kept over the
    ground's rebuild and its reshaping, taken off) and 990 in the bin (the pools' four: the outline and what it holds, the
    dig's banks and a pit filled to its brim, the picked pool by a ray, the surface's mesh facing up with a water's ramp coordinate; the hook words' test has
    the pools' words).
* **#194, #195 and #186's review** (round 2; `--edit BF_MAP=flat`, `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none
  BF_TOOLS_LOG=1`, the slot-4 build of the branch with main's 3e520f8 merged, frames looked at; "the build before" is the
  one the review had, from before 3e520f8):
  * the squad's start on a hill (`BF_EDITOR_GROUND="0.5,radius,10;0.5,strength,8;0.6,hold,0,0,1.0" BF_TEST_PLAY=2.2,start`,
    an 8 m hill over the map's start, 75 frames): "play from the map's start: tex leads at [0.00, 6.95, 0.00]", on the
    hill's top, the camera behind him and over it (frame 74); the build before had "[0.00, -1.05, 0.00]", inside the hill,
    the camera in it too (`player_at_start` and `place_in_formation` looked for a floor under the flat floor's height, and
    the editor's ground has no plane there; play.rs `stand_y` looks from over its terrain). With `BF_TEST_FULL_SQUAD=1` and
    the free camera looking straight down (`BF_TEST_FREECAM=2.9,0,26,-5,0,-89`, frame 49) the three others stand on the
    hill's sides in their places, where the build before had them inside it;
  * F5 on a face too steep to stand on (the same hill; `BF_TEST_FREECAM=0.1,0,4,20,0,-8 BF_TEST_POINTER=1.5,0.5368,0.51
    BF_TEST_PLAY=2.5`, 80 frames): "play from [0.85, 2.15, 7.77] facing 0 deg: tex leads at [0.86, 1.74, 7.94]", on the
    face, sliding down to its foot (frames 42, 79), the camera outside; the build before "play from [0.85, -1.05, 7.77]",
    3.2 m under the face, the camera inside the ground by frame 79 (play_testtools.rs `ground_point` and `player_at` take
    the terrain's surface now);
  * placed pieces and a turret on a hill (the skip for them in `reseat` gone; `BF_TEST_FREECAM=0.1,0,12,16,0,-30
    BF_EDITOR_TOOL=0.6,ground BF_EDITOR_GROUND="1.0,radius,14;1.0,strength,2;1.0,falloff,0.6;1.1,hold,0,-14,1.5"
    BF_TEST_PLAY=3.0,start BF_MOVE_LOG=1`, a 3.07 m hill at (0, -14), 150 frames; each run again with no hill to compare):
    * sdm_e34's rock (`BF_TEST_SCENERY_PLACE="0.3,sdm_e34:h_f5270370,0,-14,0" BF_TEST_GOTO=0,0,0,-30`): "kept on the ground" 23
      times (+0.133 m a frame) to "at [0.00, 2.02, -14.00]", on the hill's top (frame 44); Tex runs up the hill, meets
      the rock at z -13.5, goes round it (out to x -1.16) and on to (-0.06, -29.99), every logged position the same as on
      the flat floor to the hundredth (frames 70, 82 the same picture as the flat floor's but for its pillars, which the
      hill hides); the build before left the rock at the floor's height, buried, and Tex ran over it in a straight line
      to (0.02, -30.10);
    * a turret on its stand (`BF_TEST_PLACE="0.4,Human turret on its stand,-5,-14,0,0,friend"`, placed in the same runs
      as the silo below, `BF_TEST_GOTO=-5,0,-5,-30`): kept on the ground to "at [-5.00, 2.02, -14.00]"; Tex goes round it (out to x -3.52)
      and ends at (-4.98, -30.22), every logged position as on the flat floor; the build before left it at the floor's
      height, its stand in the hill and its gun out of it, and held Tex at z -12.8 against it (frame 80);
    * sdm_e34's silo (`BF_TEST_SCENERY_PLACE="0.3,sdm_e34:h_ebace085,6,-14,0" BF_TEST_GOTO=6,0,6,-30`, about 14 m across, at the
      edge of the hill's top): kept on the ground to "at [6.00, 2.02, -14.00]" with the ground under its origin, its side
      beyond the hill's top floating over the hill's falling side (its edge at about Tex's head where he stands, frames
      90-149); Tex, run at it there, is held at its edge at (7.87, -6.78), where
      on the flat floor, and with the build before (the silo left buried 3 m), he slides round its side (x 13.6 at z
      -14.5 to -15.9 by 10.5 s). The selection's Drop seats a piece so too ("What stands on it", above);
  * the arena's test of a piece moved by #622 kept over a ground made anew (`a_moved_piece_holds_over_a_ground_made_anew`:
    its moving copy holds where it was moved and not at its old place, its top a floor, moved on from there), the pools'
    undo and redo with the dig (`a_pools_step_goes_with_its_dig`: undone, the pools put back and the basin filled; redone,
    dug and put again; on another ground, an error and nothing changed) and a grid of no cells
    (`a_ground_of_no_cells_has_no_surface`: no height on it, the flat floor's plane kept, its reshaping passed by); the
    stale paint key (`Painter::unknown`) by reading alone, as no map file loads one yet (#188);
  * `BF_SCHEDULE_DUMP=1` (`--test`): every schedule as main's 3e520f8 but `GroundUpdate`'s eleven lines;
  * with the editor off, against main's 3e520f8 build (`bf_play_3e520f8.exe`), the ground's five regression captures:
    `capture_diff.py frames` 0 differ in the tutorial (90), sdm_e34 (120), e34 (120) and the flat floor in play (120);
    edit mode (45) differs only in the toolbar's Ground entry and the help's "B ground" line (frame 0 side by side: the
    lines under it one lower);
  * `cargo test`: 164 in the library and 1006 in the bin, main's merged tests among them.
* **Saving and loading a map** (#188; `BF_MUTE=1 BF_BACKGROUND=1 BF_TOOLS_LOG=1 BF_MAPS_DIR=<a scratch folder>`, the
  slot-3 build, frames looked at). A map built by hooks and the same map loaded from its file are compared with
  `capture_diff.py frames`; the hooks act at 0 s, as the load does: the capture's warm-up holds the map's clock at
  0 for its first 69 frames (`BF_STATE_LOG`), and a load makes its things in those frames, so hooks due later
  would start their NPCs' animations later than the load and the runs would never meet:
  * **the flat floor** (`--edit BF_TEST_FREECAM="0,0,18,24,0,-40" BF_TEST_SKY="0,none" BF_TEST_MUSIC="0,sdm_e34"
    BF_TEST_SQUAD_SLOT="0,3,brutus" BF_TEST_NPC_WEAPON="0,tex,Saryl-45" BF_TEST_PLACE="0,supply crate,2,2,0;0,Human
    turret (e05),-3,3,30,0,enemy;0,medkit h_f5123ace,0,6,0;0,Saryl-45,3,6,30;0,sentry,-1,9,0"
    BF_TEST_NPC="0,brutus,enemy,dummy,-12,12,,90,Saryl-45;0,hawk,enemy,frozen,13,-6,,180"
    BF_TEST_SCENERY_PLACE="0,sdm_e34:h_f5270370,-2,-24,0" BF_EDITOR_GROUND="0,new,32,0.5;0,brush,raise;0,strength,4;0,radius,4;
    0,hold,8,8,1.0;1.5,paint,e34:1;1.5,strength,8;1.5,radius,5;1.6,hold,-6,6,0.5;2.5,liquid,sdm_e13:lava;
    2.6,pour,-12,2,-7,7" BF_EDITOR_SAVE="12.0,flat test"`, 200 frames): "saved "flat test" (8 placed, a ground of 64
    cells a side with 1 texture, 1 pool)"; the file loaded alone (`--edit BF_TEST_MAP_FILE=<it>`, 200 frames): "8 of
    8 placed things made", and frames 69-181 the same in both (0 differ): the raised hill and its painted texture,
    the lava pool, the crate, the turret, the medkit, the gun, the Sentry, the sdm_e34 piece, the two NPCs (Brutus
    with his Saryl-45), the sky off, the camera. The first 69 differ (the first run's strokes, paint and pour still
    under way, the second's "Loaded map" message), and from frame 182 the first's "Saved map". The same recipe on
    the final build wrote the same file to the byte;
  * **a level** (`BF_MAP=sdm_e34 --edit BF_TEST_FREECAM="0,-41,35,19,180,-25" BF_TEST_SKY="0,sdm_e13"
    BF_TEST_MUSIC="0,sdm_e13" BF_EDITOR_EDIT="0,select,h_128f3de2;0,move,2,0;0,select,h_e45338bd;0,move,1,0;0,turn,45;
    0,select,none;0.6,select,pointer;0.7,delete" BF_TEST_POINTER="0.5,0.711,0.264" BF_EDITOR_TOOL="1.0,none"
    BF_TEST_PLACE="0,supply crate,-45,31,0;0,medkit h_f5123ace,-38,30,0" BF_TEST_NPC="0,brutus,enemy,dummy,-36,34,,200;
    0,hawk,enemy,frozen,-46,36,,160" BF_EDITOR_SAVE="3.0,sdm test"`, 135 frames): the missile rack (level object 233)
    moved, the crate (261) moved and turned, the crate behind it (262) deleted, two objects and two NPCs placed,
    sdm_e13's sky and music; loaded (the same `BF_TEST_POINTER`, `BF_TEST_MAP_FILE=<it>`): "level object 261
    (h_09a6856d) moved to [-41.37, 28.92, 28.89] turned 45 deg", "level object 262 (h_09a6856d) deleted", "4 of 4
    placed things made", and frames 76-134 the same (0 differ; before, the first's Select panel and both runs'
    messages). (A `look` at 0 s puts the camera too low: the crate's bounds aren't in yet, main's build the same;
    0.5 s is fine);
  * **a turret on its stand and a stand** (`--edit BF_TEST_FREECAM="0,0,8,16,0,-30" BF_TEST_PLACE="0,Human turret on
    its stand,-3,4,0,0,friend;0,Turret stand (the levels' base),3,4,45" BF_EDITOR_SAVE="3.0,stand test"`, 120 frames):
    saved as `turret_on_stand` (team 0) and `stand`; loaded, "2 of 2 placed things made" and only the status bar's
    messages differ (frames 0-75), 76-119 the same. Loaded in play (`--test BF_EDITOR_LOAD="1.0,stand test"
    BF_TEST_GOTO=0,-12,0,-11.9`): "switching from flat to flat", the two in front of Tex and "Loaded map "stand
    test"" on the HUD's message line (frame 74);
  * **saved again**: the loaded flat map saved by `BF_EDITOR_SAVE="3.0,flat test resaved"`, and by Ctrl+S with the
    level tool's search box naming it (`BF_EDITOR_TOOL=4.0,level BF_EDITOR_SEARCH=4.3,keyed save
    BF_TEST_KEYS="5.0,ctrl;5.0,s"`): the three files the same to the byte but their names; the level tool lists
    "keyed save (flat)" under "saved maps" (frames 74, 90). Loaded from the level tool (`BF_EDITOR_TOOL=0.5,level
    BF_EDITOR_SEARCH=0.8,resaved BF_EDITOR_ROW=1.0,0 BF_EDITOR_OPTION=1.3,0`): "switching from flat to flat", "8 of 8
    placed things made";
  * **files it can't load**: one with a member's name out of quotes at line 71 (`BF_TEST_MAP_FILE`): "Map file
    corrupt.json not loaded: it isn't JSON at line 71, column 4: an object's member needs..." on the status bar, the
    path on the console, the test map as without it; one of version 2: "not loaded: it's version 2, newer than this
    demo's 1" (the review's build; the first loaded it with a note). One of things it doesn't know or can't read, of
    version 1 (an object `rocket`, a kind `lamp`, pickup h_00000001, NPC type h_00000003, scenery pieces
    sdm_e34:h_00000002 and nosuchlevel:h_f455bbb6, an NPC's placement h_00000004 and gun h_00000005, grenade type
    h_00000006, a team of 300, a number and an NPC number used twice, a number 0 and two with none, places of two
    numbers, a `fight` that isn't true or false, a type that isn't a hash, a deleted level object 3 (the flat map has
    none) and one turned by a quaternion that isn't a turn, paint e34 h_00000006, a pool of sdm_e13 h_00000007 and one
    -1 m a side, the sky "nosuchsky", the music "bank:nosuchbank", squad type h_00000009 and gun h_0000000a; the
    review's build): `Loaded map "unknown things": 28 problems (on the console)` (frame 10), a line each, the sky's,
    the music's and the squad slot's among them, the pool by its own place in the list ("pool 3: it's -1.00 x -1.00 m
    (0.5 to 192 m a side) (left out)"), "22 of its entries and sections this demo didn't load are kept with the map",
    the 2 things it could make made, no crash. The stale paint key is the `Painter::unknown` case #194's review could
    only check by reading;
  * **two sessions from the front end** (`BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;a@2.5;a@19" BF_TEST_BACK=110
    BF_EDITOR_SAVE=1.0 BF_MENU_FRAMES=900`): EDITOR, a save with no name ("test map 1"), back to the main menu,
    EDITOR again, the same hook: "test map 2". The new session counts its maps from 1 again, so the build before
    `forget` (the maps' state cleared as the front end opens) would have kept the first session's name and
    saved over "test map 1" (read in the code, not run);
  * **a test run without `BF_MAPS_DIR`** (`--edit BF_EDITOR_SAVE="0.5,should not save"`, the review's build): "map
    files: no maps folder: BF_CAPTURE is set, so the player's is left alone (BF_MAPS_DIR names one)", "Map not saved:
    no maps folder: this run saves only into BF_MAPS_DIR", and the player's folder untouched (`settings.toml` alone in
    it, its time as before). `BF_SETTINGS=none` alone (no capture or hook) is the same rule, checked by
    `the_folder_rule` and `the_private_runs`, not run (it opens a window with focus);
  * **no change without a map file**, against main's 5682563 build (`bf_play_5682563.exe`): the flat floor's recipe
    above without the save, with `BF_EDITOR_EDIT="5.0,select,placed:1;5.2,move,1,0;5.4,turn,30"` (120 frames): the
    build before the help's new line differed in 11 frames, in the status bar's "Sculpted: 84 frames" against "83
    frames" alone; a second run of it read 83 (0 differ against main) and main's two runs 83, so that's the count's
    noise (it counts the app's frames from the stroke's start, the warm-up's among them), not the change. The final
    build: 77 frames differ, all in the help (x 18-244, y 385-462: its new line "Ctrl+S: save the map (L: load one)"
    and the three under it, one lower; the other 43 show the Select panel). `--test BF_TEST_GOTO=0,0,0,20
    BF_TEST_FIRE=hip` (90 frames) and `BF_MAP=sdm_e34 BF_TEST_GOTO=14.7,84,14.7,112 BF_TEST_FIRE=hip` (120): 0 differ.
    The review's build against main's 405e5c7 (`bf_play_405e5c7.exe`): the same 77 frames, in the help alone (a run
    before the save's question also differed in the sculpt count, "83 frames" against main's "84", frames 14-24:
    the count's noise; the final build read 84), and 0 differ in the other two;
  * **the review's round** (the slot-3 build, after main's 405e5c7 was merged): the flat floor's recipe saved the same
    file to the byte as the first build, and its load gave the same frames 69-181 (0 differ against the hooks' run);
    the level's recipe the same frames 76-134. The tester's e34 file (4 placed, 2 level objects moved and 2 deleted)
    loaded by `BF_TEST_MAP_FILE` and by `BF_EDITOR_LOAD`: "4 of 4 placed things made", and on the status bar "Loading
    map" (frame 16), "Music off" (17), "Sky: sdm_e40" (21), then `Loaded map "e34 t188"` from frame 22 to 81 (the
    first build's was replaced by the sky's after 3 frames). The tester's file of numbers 4294967295 and 4294967294
    (`BF_TEST_MAP_FILE`, then `BF_TEST_PLACE` and `BF_TEST_NPC` and `BF_EDITOR_SAVE`): both skipped, "its number
    4294967295 is over 1000000", "2 of its entries ... are kept"; the next things placed numbered 1 and 2 (NPC 1),
    no crash (the first build's count overflowed); saved again, its two entries written back as they were after the
    map's two. The flat file loaded with a medkit and an NPC placed by hooks at 0 s (`BF_TEST_PLACE="0,medkit
    h_f5123ace,5,5,0" BF_TEST_NPC="0,hawk,enemy,dummy,6,8"`, 100 frames): before, the hooks' were things 1 and 2 (NPC
    1) and the file's things 1 and 2 were listed in their places (the hooks' left on the map unlisted, two NPCs
    numbered 1); now "map file: placed thing 1 is made as 9: a thing on the map has its number", "placed thing 9's NPC
    1 is spawned as NPC 3", "placed thing 2 is made as 10", "8 of 8 placed things made", the bar "10 placed: 1
    scenery, 6 objects, 3 NPCs" (frame 80), and a save after it 10 things of different numbers and NPC numbers;
  * **the question before replacing another map** (the product owner's call; the build of round 1's review, whose
    rule took a file of the save's own name as free: round 2 frees the map's own file alone, so in the first run
    below "Castle" after "castle" now goes over its own file without a question; a fresh folder):
    `--edit BF_TEST_PLACE="0,supply crate,0,4,0" BF_EDITOR_SAVE="0.5,castle;1.5,Castle;3.0,Castle"
    BF_TEST_KEYS="2.5,n;4.0,y"` (160 frames): the status bar `Saved map "castle"` (frame 15), `Replace the saved map
    "castle"? Y/N` (30), `Map not saved: the saved map "castle" kept` (40), the question again (55), `Saved map
    "Castle" in place of the saved map "castle"` (64); the file then holds "Castle"; no tool opened on N or Y (frames
    36 and 44, 59 and 67 differ only in the objects animating far off). The level tool (`BF_EDITOR_TOOL="0.3,level"
    BF_EDITOR_SEARCH="0.6,castle" BF_EDITOR_OPTION="1.0,1;1.6,1;2.2,1;3.0,0"`, 75 frames): Save as "castle" asked,
    the note `Replace the saved map "Castle"? Y/N` over the buttons `Replace it (Y)` and `Don't save (N)` (frame
    20), the second button "not saved: the answer was no", asked again, the first "saved "castle" ... in place of
    the saved map "Castle"". Ctrl+S (`BF_TEST_KEYS="1.0,ctrl;1.0,s"`) on `castle.json` loaded, and on a map file of
    no name (`plain.json`) loaded: saved over each with no question. In play (`--test BF_EDITOR_SAVE="0.5,Castle"
    BF_TEST_KEYS="1.5,y"`, 60 frames): the question on the HUD's message line (frame 15), the save after Y (26), no
    sky menu. The flat floor's recipe saved over its own file without a question, the same file to the byte;
  * **the review's round 2** (the slot-3 build; a fresh folder; frames of the status bar): the map's own file is
    the only one a save writes over without asking. A fresh map saved as "castle" with yesterday's `castle.json`
    there (`--edit BF_TEST_PLACE="0,medkit h_f5123ace,2,4,0" BF_EDITOR_SAVE="0.5,castle;1.0,castle;2.0,castle"
    BF_TEST_KEYS="1.5,n;3.0,y;4.0,ctrl;4.0,s"`, 80 frames): asked (frame 10); the second save before the answer
    drops the first ("map file: "castle" not saved: another save was asked for before the question was
    answered") and asks again (17); N keeps yesterday's (25); asked again (33), Y replaces it (47, `Saved map
    "castle" in place of the saved map "castle"`), and Ctrl+S after it is the map's own file (62, `Saved map
    "castle"`, no question). A copy of it (`castle - Copy.json`, named "castle") loaded by `BF_TEST_MAP_FILE` and
    saved with Ctrl+S asks (17) and N keeps the original (32); `castle.json` loaded and saved with Ctrl+S doesn't
    ask (17); `castle.json` copied out of the folder and loaded by its path asks (17). The level tool's Save as
    "castle" on a fresh map: the note and its buttons `Replace it (Y)` and `Don't save (N)` (20), the first
    replaces (33). A file whose level has a line break: `Map file badlevel.json not loaded: no level e3 4`, one
    line. **Nothing numbered past 1,000,000**: the tester's case, a file of a crate numbered 1000000 and an NPC
    numbered 1000000 (`BF_TEST_MAP_FILE`, 190 frames), then a medkit placed (`BF_TEST_PLACE` at 1.0 s), an NPC
    spawned (`BF_TEST_NPC`, 1.5 s), a scenery piece placed (`BF_TEST_SCENERY_PLACE`, 2.0 s), the crate copied,
    pasted and duplicated (`BF_EDITOR_EDIT`, 3.0-3.8 s): each refused, `Can't place Medkit h_f5123ace: its number
    would be over 1000000` (frame 17), `Can't spawn Brutus: ...` (25), `Can't place sdm_e34 h_f5270370: ...` (57),
    `Can't duplicate Supply crate: ...` (61), the paste's on the console (the bar had the piece's loading then);
    saved (93), the file holds the two things it had (2 and 1000000) and loads again with no problem ("2 of 2
    placed things made"). With the NPC numbers alone at the cap (a crate 1, an NPC 2 numbered 1000000): a medkit
    placed as thing 3, an NPC refused, the save the three. The first build of the refusal said `...: no number is
    left for it (numbers go up to 1000000)`, which the status bar cut; now it's whole;
  * `cargo test`: 179 in the library and 1115 in the bin; new: json.rs's (`floats_read_back_to_the_bit`,
    `values_round_trip`, `the_layout`, `broken_texts_are_errors`: `"\é"` among them, a panic in the first build;
    `number_readers`, `a_member_changes_in_place`) and play_editor_maps.rs's (`a_map_round_trips`: every section, to
    the bit; `what_it_doesnt_know_is_passed_over`, `unknown_kinds_are_reported_and_skipped`, `broken_files_are_refused`,
    `a_bad_ground_is_left_out`, `pools_are_named_by_their_place`, `numbers_past_the_cap_are_refused` (the tester's
    file), `taken_numbers_are_given_new_ones`, `nothing_is_numbered_past_the_cap` (the counts give 1000000, then
    none; a load's thing whose number a thing on the map has, with none left, kept), `far_places_are_brought_in`,
    `long_lists_are_cut`, `what_isnt_loaded_is_kept`, `names_are_cleaned`, `the_folder_rule`, `the_listing_takes_any_file`,
    `names_make_file_names`, `saves_ask_before_replacing`: case, `a/b`, `a\b`, `a_b`, `.` and `_`, names alike in
    their first 60 characters, a file of no name by its stem in the folder's case, a file that isn't a map file,
    the question's words; `the_answer_keys`: Y and N taken only while a save asks, not with Ctrl;
    `the_listing_peeks`, `save_names`) and play_settings.rs's `the_private_runs`. `cargo build --bins`: no errors
    or warnings.
* **Not done** (#188): the scenery pieces of a load are read on threads, which have no `BF_DETERMINISTIC` path that
  makes them in line, so a piece can come a few frames into a capture (once in two runs of the flat file); an NPC's
  level placement or gun that a load leaves off it isn't kept, nor are a loaded entry's members this demo doesn't
  read, nor a paint layer left out for its zone (the pool of one is). `MAX_REACH` (10 km) is a bound picked well
  past the largest level, not a number from the game. A save's question has no sound of its own, and Esc doesn't
  answer it (in play Esc opens the pause menu before the question could take it).
* **The freeze** (#192; `BF_MUTE=1 BF_BACKGROUND=1 BF_TOOLS_LOG=1`, the slot-2 build, frames looked at; "the battle" is
  `--edit BF_TEST_FREECAM=0.1,15,5,11,90,-14 BF_TEST_POINTER=0.1,0.5,0.5 BF_TEST_HELP=0.1 BF_TEST_NPC="0.2,brutus,friend,fight,0,0,,180;0.2,hawk,friend,fight,-4,2,,180,Sweeper V;0.2,shrike soldier,enemy,fight,0,22,,0;0.2,shrike soldier,enemy,fight,-4,21,,0"
  BF_COMBAT_LOG=1 BF_STATE_LOG=1`, two friends and two Shrikes 20 m apart facing each other, who fight):
  * set up while frozen (the battle's NPCs at 0.5 and 1.0 s, `BF_EDITOR_FREEZE="0,on;4,off"`, 150 frames): the badge and the
    lit button from the first frame; frames 8 and 15 put the friends and the Shrikes down, each in its pose with its gun
    (not the bind pose), and nobody moves to frame 60; "t 4.13: map editor: the world runs again (0 voices resumed; 4.13 s
    held so far)", and the fight from frame 61 (shots and a blast by frame 100);
  * frozen mid-fight (the battle, `BF_EDITOR_FREEZE="3.15,on;6.2,off"`, 160 frames): "t 3.27: map editor: the world frozen
    (0 voices paused; 0.00 s held so far)", "t 6.33: ... runs again (0 voices resumed; 3.07 s held so far)". Frames 49-94 are
    one picture but the status message's end (frame 78); the first frozen one differs from the last that ran by the badge,
    the message and the effects' lights catching up (241 px). Against the battle never frozen (160 frames), 46 frames
    later: frames 124-159 the same pictures, 95-123 the status line's "World unfrozen" and 1 or 2 px of particles in four;
    `BF_COMBAT_LOG`'s 14 hits and the deaths the same; `capture_diff.py state`: the world's lines the same but the particles'
    (`ale.hash`, their quads and the draw order `vis` with them) for 11 lines (0.73 s) after the unfreeze, and the screen's
    (the badge's group, the messages' glyphs). The first build ran the AI at dt 0 while frozen: NPC 3's death and his
    dropped gun came at another time (5.67 s), from his aim's random draws while frozen; the AI's gate in `update_player`
    made the two runs one;
  * a grenade frozen in the air (`--test BF_TEST_GOTO=0,4,0,4 BF_CAMERA_PITCH=-0.35 BF_TEST_THROW=1.5,0.5
    BF_EDITOR_FREEZE="2.9,on;5.9,off" BF_STATE_LOG=1`, 180 frames; the Frag leaves Tex's hand at 2.6 s): frames 45-89 the
    grenade and its smoke hang over the rack and Tex stands in his throw's end, the badge at the window's top over the HUD
    and "World frozen   (F7: unfreeze)" on the HUD's line (its fade, frames 67-74, the only change); the first frozen
    frame differs from the last that ran by the badge and the message alone. Against the same throw never frozen (135
    frames), 45 frames later: frames 123-179 the same pictures (the blast included), 90-118 the message and the trail's
    particles (a 20 x 30 px patch, 35 levels at most in the first frame after the freeze and 3 or less by frame 110), 119-122
    a few px of them;
  * play while frozen (the battle's NPCs at 0.5 and 1.0 s, `BF_EDITOR_CLICK="0.3,1092,10"` on the button,
    `BF_TEST_PLAY=2.5 BF_TEST_KEYS="6.5,f7"`, 170 frames): "t 0.33: editor screen: Freeze (F7) clicked", frozen at 0.40;
    F5 at 2.53 puts the squad down and the camera flies down behind Tex (frames 39-50) with the world still, the badge in
    play's place, "Playing: F5 goes back to editing"; frames 51-98 one picture but the message's fade; the key at 6.53:
    "t 6.60: map editor: the world runs again (0 voices resumed; 6.20 s held so far)", and the fight from frame 99 (Tex hit
    by frame 145);
  * the sounds (the sound on at master volume 0 through a settings file of the test's own, `BF_SETTINGS=<file>
    BF_SOUND_LOG=1`): the battle frozen at 4.5 s for 2 s, "7 voices paused" and "7 voices resumed"; the tutorial in play
    frozen from the start (`BF_MAP=tutorial --test BF_EDITOR_FREEZE="0,on;3,off"`), "1 voices paused" (the lava lake's
    loop, the ambient class) while its ambience bed and its music (`LevelMusic`) play on; the music tool's tracks started
    while frozen (`BF_TEST_MUSIC="1.0,track:m03_b:amb_casp_01;2.0,track:m03_b:1"`, an ambience and a music track) play,
    and the unfreeze resumes 0 voices; the button's click (the menu class) plays. No world sound started while frozen in
    these runs, so `hold_new` holding one is untested;
  * the toolbar at 1280 x 720 (`BF_EDITOR_HOVER` over Invincible, Freeze and Play): each tip whole;
  * the same run twice, and the frozen battle on the final build against the build before the tips' change: 0 of 160 pictures
    differ, the state lines the same but the entity ids;
  * with the freeze off, against main's 6c1cf45 build (`bf_play_6c1cf45.exe`): `capture_diff.py frames` 0 differ in a test
    session's fight (`--test BF_TEST_GOTO=0,0,10,20 BF_TEST_NPC="0.5,shrike soldier,enemy,fight,5,25,,0;0.5,brutus,friend,fight,-3,2,,180"`,
    120) and e34 (`BF_MAP=e34 BF_TEST_GOTO=-103,-96,-70,-96`, 240); the battle in edit mode (160) differs in the toolbar alone
    (the new entry, the summary moved left: x 627-1126, y 7-24) but frames 0 and 1 (the help's F7 line), and its state lines
    by the screen's groups and the entity ids; `BF_SCHEDULE_DUMP=1` (`--test`): every schedule as main's but the new
    `FreezeStart` (`apply`) and `FreezeUpdate` (`hold_new`, `switch`, `badge`);
  * `cargo test --bin bf_play`: 1113 pass (1 ignored), the new `the_freeze_button_gives_way_first`,
    `the_right_tips_fit_at_1280`, `the_world_voices_are_all_but_the_music_and_the_menus` and
    `the_badge_sits_in_the_middle_under_the_toolbar` among them.
  * **the review's round** (the slot-5 build, after main's 569587d was merged in, #188 with it; the same hooks):
    * a grenade charging at F7 (`--test BF_TEST_GOTO=0,4,0,4 BF_TEST_THROW=1.5,1.0 BF_EDITOR_FREEZE="1.8,on;3.8,off"
      BF_GRENADE_LOG=1`, 180 frames): frozen at 1.87 for 2.00 s with the meter up (frames 28-57), and the Frag leaves the
      hand at the sim's 3.13 at 25.6 m/s and lands 0.73 s later 21.5 m away, as the same throw never frozen (150 frames);
      against it, 30 frames later, the pictures the same but the "World unfrozen" message (frames 58-86), then 87-179 the
      same. Round 1's build let the charge go at F7: the Frag left at 2.47 at 18.6 m/s and landed 16.0 m away;
    * the horn (`--edit BF_MAP=sdm_e10 BF_TEST_PLAY=0.5,start BF_TEST_VEHICLE_ENTER=1.0,fv_hummer_0 BF_TEST_HORN="2.0,3.0"
      BF_EDITOR_FREEZE="2.5,on;4.5,off" BF_SOUND_LOG=1`, the sound on at master volume 0 through a settings file of the
      test's own, 150 frames): "3 voices paused" and "3 voices resumed", the toot's rounds at the sim's 3.07 and 4.13 and
      its release at 5.00 after 3.00 s, as under the pause menu. Round 1's build: "stops (the hummer's horn, a menu holds
      the game's clock, 0.60 s after its press ...)" at the freeze, and "2 voices resumed";
    * a map file loaded during a freeze (#188, `BF_MAPS_DIR=<a scratch folder>`): the battle's four NPCs and a crate saved
      (`BF_TEST_PLACE="0.2,supply crate,4,10,0" BF_EDITOR_SAVE="2.0,t192 battle"`: "saved "t192 battle" (5 placed)"), then
      loaded frozen from the start (`--edit BF_TEST_MAP_FILE=<it> BF_EDITOR_FREEZE="0,on;5,off" BF_COMBAT_LOG=1
      BF_STATE_LOG=1`, 200 frames): "5 placed things asked for" and "5 of 5 placed things made" while frozen, frames 0-75
      one picture (the badge, "Loaded map "t192 battle"", the NPCs in their poses) but the status bar's message, and "t 5.13:
      ... runs again (0 voices resumed; 5.13 s held so far)". Against the same load with the freeze held over the capture's
      warm-up alone (`"0,on;0.01,off"`, 130 frames), 75 frames later: frames 140-199 the same pictures and the 42 hit lines
      the same. A load never frozen fights another way (its first hit at the sim's 1.40, not 2.60): its NPCs' AI ran at dt 0
      through the capture's warm-up, which a freeze from 0 holds, as `update_player`'s gate does;
    * Escape in play while frozen (`--test BF_EDITOR_FREEZE=1,on BF_TEST_KEYS=2,esc BF_SCRIPT_LOG=1`): "t 1.07: Escape:
      the mouse freed (it was free)" at the hooks' 2.00, the sim time standing at 1.07; round 1's build: no line;
    * the frozen battle again (`BF_EDITOR_FREEZE="3.15,on;6.2,off"`, 160 frames, against it never frozen, 46 frames later):
      frames 124-159 the same, 95-123 the "World unfrozen" message and 1 px of particles in four; the 16 hit lines the same,
      times and all;
    * #618's click recipe at x 985: "Invincible (F6) clicked" at 0.80 and 1.33, "squad invincible: off", then "on";
    * with the freeze off, against main's 169881c (`bf_play_169881c.exe`; main's 569587d after it changed docs alone):
      `capture_diff.py frames` 0 differ in `--test BF_TEST_GOTO=0,0,0,20 BF_TEST_FIRE=hip` (120), `BF_MAP=sdm_e34
      BF_TEST_GOTO=14.7,84,14.7,112 BF_TEST_FIRE=hip` (240), round 1's test session's fight (120, its 20 hit lines the same)
      and e34 (240), the grenade's throw without the freeze (120) and the horn's garage recipe (100, its 103 sound lines the
      same); the battle in edit mode (115) in the toolbar alone (x 627-1126, y under 26) but frames 0 and 1 (the help's F7
      line), its 34 timed lines the same; the state lines of the fight and e34 the same but the entity ids;
      `BF_SCHEDULE_DUMP=1`: every schedule as main's but `FreezeStart` and `FreezeUpdate`;
    * `cargo test`: 179 in the library (2 ignored) and 1133 in the bin (1 ignored), the horn's clocks with the freeze's bit
      (`the_clocks_decide_what_a_frame_does`) among them.
* **Lights** (#189, "Lights" above), captures at 15 fps (`BF_MUTE=1 BF_BACKGROUND=1 BF_TOOLS_LOG=1`, the maps
  folder a scratch one), frames looked at:
  * **Placed, selected, saved, played** (`--edit BF_TEST_FREECAM=0.1,10,7,26,0,-20 BF_TEST_POINTER=0.1,0.62,0.66
    BF_TEST_NPC="0.5,brutus,enemy,dummy,14,11" BF_TEST_PLACE="0.5,supply crate,6,13,0"
    BF_TEST_SCENERY_PLACE="0.5,sdm_e34:h_ebace085,3,3,0"
    BF_EDITOR_LIGHT="0.2,row,8;0.2,place,9,12;0.3,row,15;0.3,place,15,13,1.5;0.4,row,0;0.4,place,5,8"
    BF_EDITOR_TOOL="1.0,lights;3.0,none;3.5,select" BF_EDITOR_EDIT="4.0,select,placed:1;4.5,move,3,0;5.0,turn,45;5.5,delete;6.0,undo;6.5,redo;7.0,undo;7.5,copy;8.0,paste,8,17;8.5,duplicate"
    BF_EDITOR_SAVE="9.5,lights test" BF_TEST_PLAY=10.5 BF_TEST_EDIT=13.5`, 225 frames): an orange (15 m), a blue
    (8 m, 1.5 m up) and a white light (7 m) as lights 1-3; the tool's list, note and buttons, its see-through bulb
    with its line and ring at the pointer (frame 22); the sdm_e34 tank lit orange on the side facing light 1, the
    crate and the floor round it warm, the NPC and the floor at its feet blue (52; the run without the lights:
    the tank grey, frame 62); light 1 selected (its box, the hang line and ring, "1: Light #d86d2d,
    15 m" with its colour's picture in the list, 63), moved 3 m (72: the tank's orange moves with it), deleted (86:
    the tank's orange gone), back (94), pasted and duplicated (126, 132: two more, the tank brighter); saved, the
    file's `lights` the five, "3 placed, 5 lights" (the first round's words; "8 placed, 5 of them lights" since
    the review's); in play the bulbs hidden and the lights still lighting the
    tank and the leader (175, 200); back in edit the bulbs again (222). The file loaded in a fresh session
    (`BF_TEST_MAP_FILE`, "8 of 8 placed things made", the lights at t 0.00) draws the same picture as the map it
    was saved from: 1,576 pixels of 640,200 differ, all at the NPC, which turns to face the edit camera.
  * **Its buttons, rows and keys**: Intensity +, Range +, Higher, a light at the pointer, its Undo and Redo
    buttons (`BF_EDITOR_OPTION`), a row (Red), the grid of the rows' pictures (`BF_EDITOR_GRID`); the I key opens
    the tool, Ctrl+Z and Ctrl+Y with it open undo and redo the placing, Esc closes it (`BF_TEST_KEYS`). On sdm_m07
    the list ends with "lamps of sdm_m07" (`#8c8d65 10 m, 21 lamps`, `#4a4a4a 40 m, 1 lamp`).
  * **Against a level's lamps** (`--test BF_MAP=sdm_m07`, the squad at its start in a lamp-lit cave, 30 frames):
    the level's four lit lamps within 40 m put out (`BF_NO_LAMPS=1`) and placed in their places with their
    colours and ranges (`BF_EDITOR_LIGHT=0.05,lamps,-170,60,40`). Over the 299,591 pixels of the level the lamps
    brighten (frame 29, outside the characters and the message line), the copies add 99.8 % of the lamps' light
    and differ from them by 0.06 of 765 a pixel (RGB summed): a placed light lights the level's objects as its
    lamp does. The characters differ, by the demo's two ways of lighting them ("On a character" above): with the
    copies they're lit on their sides facing the lamps (their backs, toward the camera, darker).
  * **128 lights** (`BF_EDITOR_LIGHT` placing 130 over the flat floor, 5 m apart): 128 made, two refused ("Can't
    place a light: the map has 128, the most it takes"), and with them a copy's paste and duplicate ("Can't paste
    a light: ..."); the frame time above.
  * **Regressions** against main's build (169881c, `tools/capture_diff.py frames`): a play of sdm_e34
    (`BF_MAP=sdm_e34 BF_TEST_GOTO=-51.7,82.1,-40,70`, 90 frames) and a test session on sdm_m07 (30 frames)
    identical to the pixel; the editor's recipe above without the lights and the tank (the tank's archive is
    read on a thread: main's own build differs from itself from frame 25 with it), 225 frames, differs only in
    the toolbar (the Lights entry) and the help's "I lights" line, its play frames identical.
  * **With #192's freeze** (main dddb517 merged into the branch: #192, #558, #329): against main's dddb517 build
    the same three runs give the same results (the two plays identical to the pixel, the editor's recipe
    different only in the toolbar and the help's "I lights" line, at y under 262 px); the lights' recipe against
    the branch's build before the merge, 225 frames: the world the same in every frame looked at (the lights,
    the tank, the NPC, the plays), only the toolbar and the help's lines (#192's F7 line) changed. The toolbar
    at 1280 x 720 (`BF_WINDOW_SIZE=1280x720`, `BF_EDITOR_HOVER` over Lights, Invincible, Freeze and Play): the
    eleven tools, the summary, Invincible, Freeze, Play and Help, 8 px a side (`ENTRY_PAD`), each tip whole;
    without the narrower padding Freeze would have given way there (the middle 236 px with it). At 640 x 480
    the eleven tools, Play and Help clear of each other (3 px a side).
  * **The review's round** (the slot-3 build of the branch after the merge, against main's dddb517):
    * a light moved onto an 8 m hill and off it (`--edit BF_GROUND_LOG=1 BF_TEST_FREECAM=0.1,9,12,30,0,-22
      BF_EDITOR_GROUND="0.5,brush,set;0.5,height,8;0.5,radius,6;0.5,strength,8;0.5,falloff,0.25;0.6,hold,4,10,1.5"
      BF_EDITOR_TOOL="2.4,lights;3.0,select" BF_EDITOR_LIGHT="2.5,row,8;2.6,place,14,10"
      BF_EDITOR_EDIT="3.5,select,placed:1;4.0,move,-10,0;5.0,move,10,0;6.0,moveto,4,10;7.0,duplicate;8.0,select,placed:1;8.2,copy;8.5,paste,14,4"`,
      150 frames): the hill "+0.00 to +8.00 m", its top at 6.95; light 1 made at [14.00, 1.45, 10.00] (frame 45),
      moved onto the hill "4.00, 9.45, 10.00" (70: 2.5 m over its top; the first round's build left it at 1.45,
      5.5 m inside it), back "14.00, 1.45, 10.00" (85), moved to (4, 10) "4.00, 9.45" (100), duplicated beside it
      as light 2 at [5.00, 9.45, 10.00] (115), copied and pasted at (14, 4) as light 3 at [14.00, 1.45, 4.00]
      (145); each 2.5 m over the ground under it;
    * the same light dragged up the hill's side onto its top and back (`BF_EDITOR_EDIT=3.2,select,none
      BF_EDITOR_DRAG="3.5,0.6192,0.5978,0.381,0.5978,1.5;6.0,0.3619,0.2492,0.6372,0.2492,1.5"`, 135 frames):
      "Moved ...: 4.01, 9.45, 10.00", then "14.07, 1.45, 10.00"; on the way 2.5 m over the slope (frames 64 and
      104: "9.84, 2.46, 10.00" and "9.54, 4.26, 10.00"), the selection's line "2.50 m up" all along (before
      `Things::base` took a light's height from where it is: "-5.50 m up" on the top in mid-drag, its listing's
      height left at the foot);
    * a map file whose light has a placed thing's number (a supply crate and a light both numbered 2, written
      by hand; `BF_TEST_MAP_FILE` with `BF_EDITOR_SAVE="2.0,renumber saved" BF_EDITOR_LOAD="3.0,renumber saved"`,
      200 frames): "light 2: its number is used twice (numbered 3)" on the console and "Loaded map "renumber": 1
      problem (on the console)" on the message line (frame 3); the selection's rows "2: Supply crate" and "3:
      Light #d86d2d, 15 m" (20); saved, "2 placed, 1 of them a light", the file's placed [2] and lights [3];
      loaded again with no problem, the crate and light 3 made (199);
    * the toolbar at 1280 x 720 in the recipe above: "5 placed: 1 object, 1 NPC, 3 lights" (frame 20), "8 placed:
      1 scenery, 1 object, 1 NPC, 5 lights" (229), whole, beside Invincible, Freeze, Play and Help;
    * the tool's note with white at x1.5: "#ffffff x1.5 (held to 1), 7 m, 2.50 m up" on one line; the orange
      at x1.1 (0.85 x 1.1 under 1) "#d86d2d x1.1, 15 m, 2.50 m up";
    * regressions against main's dddb517: the sdm_e34 play and the sdm_m07 session identical to the pixel; the
      editor's recipe without the lights and the tank, 230 frames: 185 differ, all at y under 262 px (the
      toolbar: the Lights entry and the summary's words, "Nothing placed" for "0 placed: 0 scenery, 0 objects,
      0 NPCs" and "2 placed: 1 object, 1 NPC" for "2 placed: 0 scenery, 1 object, 1 NPC"; the help's "I lights"
      line), its 45 frames in play identical.
  * **The second review's round** (the slot-3 build, against the first review's build kept as an exe):
    * a light hung under a ledge (a map file written by hand, `BF_TEST_MAP_FILE`: the sdm_e34 hangar piece
      `h_0baf091a` on the flat map at [0, -1.05, -20] and light 2 at [0.5, 2.56, -19.5], 0.25 m under the
      ledge's underside at 2.81, a face the floor search takes for a floor, the ledge's top at 3.54; `--edit
      BF_TEST_FREECAM="0.1,8.5,1.4,-19.5,90,10;2.2,8.5,-48.5,-19.5,90,10;2.6,8.5,1.4,-19.5,90,10"
      BF_EDITOR_LIGHT="2.4,place,0.5,-21.5,3.83;2.4,place,6,-17,0" BF_EDITOR_TOOL="2.8,select"
      BF_EDITOR_EDIT="3.0,select,placed:3;3.2,select,placed:2;3.6,duplicate;4.4,select,placed:2;4.5,drop;5.2,undo;5.8,nudge,up;6.1,nudge,up;6.4,nudge,up;6.8,nudge,up,fast;7.6,undo,4;8.2,move,2.5,0;9.0,undo;10.4,select,placed:5;10.5,drop;11.0,move,0,0,3.5"
      BF_EDITOR_DRAG="9.4,0.5,0.528,0.5,0.515,0.5,shift"`, 190 frames; the camera is 47 m under the floor while
      the light tool's hook places its two, so the floor it finds is the one under the ledge). Each step in
      this build, and in the build before it:
      * the tool's light 3, 3 cm under the ledge's face: "made at [0.50, 2.78, -21.50] (hangs)", its line
        "3.83 m up" (frame 48); before: not hung, "on the ground". Its light 4 at 0 m on the floor: at the
        ground in both;
      * light 2 selected: "0.50, 2.56, -19.50  0 deg  3.61 m up", its line down to the floor (52); before:
        "-0.25 m up";
      * Ctrl+D: light 5 "made at [0.50, 2.56, -20.50] (hangs)", beside it under the ledge, "3.61 m up" (58);
        before: at 2.81, in the ledge's lower edge;
      * End: "Dropped ...: 0.50, -1.05, -19.50", "on the ground" (72); before: "0.50, 2.81, -19.50", up onto
        the ledge's face;
      * Page Up three times: 2.66, 2.76, 2.86 (100: "on the ground", 5 cm over the ledge's face, its bulb in
        the ledge's lower edge), Shift + Page Up: 3.86, "0.32 m up" over the ledge's top (106); before: 2.81 at
        the first step, then 2.91, 3.01, 4.01;
      * moved 2.5 m east, out from under the ledge: "3.00, 2.56, -19.50 ..., in the air", "3.61 m up" (128);
        before: "3.00, -1.30, -19.50", 0.25 m under the floor;
      * a Shift-drag up 9 px: "0.50, 2.67, -19.50, in the air", "3.72 m up" (155); before: "0.50, 2.81,
        -19.50", on the ledge's face;
      * light 5 dropped to the floor (End: "0.50, -1.05, -20.50", 162), then taken up 3.5 m from the ground
        (`move,0,0,3.5`): "0.50, 2.45, -20.50 ..., in the air", "3.50 m up", under the ledge (170; `raised`:
        looked for with a step's reach from where it was going, the ledge's face 0.36 m over that would be
        its ground. Not run on a build without it: the build before put this light on the ledge's face at
        its End, so its 3.5 m start from there).
      The two builds' frames are the same up to the first selection (0 to 6 and 13 to 46; 7 to 12 differ by
      when the piece came in, its archive read on a thread: "placed scenery" at t 0.60 and t 0.80).
    * the hill's two recipes above (the moves, 150 frames; the drags, 135 frames) against the first review's
      build: the frames identical to the pixel (`tools/capture_diff.py frames`: 0 of 150 and 0 of 135 differ),
      the logs' lines the same;
    * a light at the ground on the hill (the moves' recipe with `BF_EDITOR_LIGHT="2.5,row,8;2.6,place,14,10,0"`
      and, after its edits, `9.0,select,placed:1;9.2,nudge,up;9.5,nudge,up;9.8,nudge,down;10.1,nudge,down;10.4,move,-3,0;10.8,drop`,
      175 frames) against the first review's build: the frames identical to the pixel, the logs' lines the
      same. It rides the hill: made at [14.00, -1.05, 10.00], moved onto the top "4.00, 6.95, 10.00" and back
      "14.00, -1.05, 10.00", its copies at [5.00, 6.95, 10.00] and [14.00, -1.05, 4.00], Page Up twice 7.05
      and 7.15 ("in the air"), Page Down twice 7.05 and 6.95 (at the ground again), 3 m across the top "1.00,
      6.95, 10.00", End: "is there already";
    * the message of a light placed (`BF_EDITOR_LIGHT="0.3,row,0;0.3,intensity,1.5;0.5,place,5,8;0.7,intensity,1;0.8,place,7,8"`,
      the log): "Placed light #ffffff x1.5 (held to 1), 7 m (1 of 128)", then "Placed light #ffffff, 7 m (2
      of 128)".
  * `cargo test`: 179 in the library and 1161 in the bin (after the second review's round; 1160 after the
    first's, 1156 after the merge, 1134 before it); the second round's:
    play_editor_select.rs's `a_lights_ground_is_the_floor_under_its_middle` (`reach` and `raised`), and
    `lights_are_read_checked_and_kept` with a light past the cap whose number a placed thing has (kept under
    a new number, read back the same). The first rounds' new ones: play_editor_lights.rs's
    `a_lights_colour_and_words` (with `held`), `the_steps`,
    `the_palette_and_the_checks`, `a_rows_picture`, `the_notes_next_light_keeps_to_a_line`;
    play_editor_maps.rs's `lights_are_read_checked_and_kept` (a bad colour, range or intensity, no colour:
    skipped, reported and kept in the lights' list; a number a placed thing has: numbered anew; the cap; a load
    keeps the kept lights' numbers) and `a_light_whose_number_is_taken_is_numbered_anew` (a placed thing and a
    light both 2: the light made and saved as 3; numbered past kept entries; none left at `MAX_ID`: skipped and
    kept); play_editor.rs's `the_summary_counts_the_lights_and_leaves_out_what_isnt_there`;
    play_editor_screen.rs's `what_is_placed_fits_at_1280`. `a_map_round_trips` has a light now. `cargo build
    --bins`: no errors or warnings.
* **Not done** (#189): a placed light's values can't be edited after it's placed; the wheel's steps were
  checked through the buttons that share them, not with a wheel.
* **The edge of a created map** (#674, "The edge of a created map" above; `BF_MUTE=1 BF_BACKGROUND=1
  BF_EDGE_LOG=1`, `BF_MAPS_DIR` a scratch folder, the slot-1 build against its base, main's d3afc41, frames
  looked at). The maps: CREATE LEVEL's 64 m ground on sdm_e40's texture
  (`BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;a@2.5;a@3.5;a@6.5"`, saved with `BF_EDITOR_SAVE` as "Edge
  sixtyfour"), its 16 m one (`...;a@3.5;left@4.5;left@5.0;a@6.5`, "Edge sixteen") and that one with Brutus,
  Flint and Hawk in the squad's slots ("Edge sixteen squad"), each started with `BF_TEST_MAP_FILE`.
  * At eye level (`--test`, the 64 m map, `BF_TEST_GOTO=0,-20,0,-20`, 40 frames): the base build's checker
    plane runs on past the ground to the horizon; the new one's ground ends 12 m ahead, black beyond. From
    above (`--edit BF_TEST_FREECAM=0.5,0,70,62,0,-52`, 30 frames): the base's 200 m plane round the ground,
    the new one's ground alone.
  * Running off (`--test`, the 64 m map, `BF_TEST_GOTO=0,-26,0,-60`, 180 frames): "tex walks off a ledge",
    the follow camera going down with him, "t 3.53: edge: tex fell past the edge to [-0.51, -22.21, -43.32],
    20 m under the floor: dead", the death camera on the empty dark, "Respawned" 4 s on at the edge (brought
    onto the ground 1 m in) and the hook running him off again; his two dropped guns "fell out of the world"
    at -500 m about 10 s after his death.
  * The squad (`--test`, the 16 m squad map, `BF_TEST_GOTO=0,0,0,-30 BF_ORDER_LOG=1 BF_FOLLOW_LOG=1`, 900
    frames with `BF_CAPTURE_EVERY=15`; 135 frames with `BF_VIEW_AT=0,4,-9,0,-72`, looking down past the edge):
    Tex dies at 3.73 s, control goes to Brutus at 7.67 s, whom the hook runs off in turn (dead at 9.40 s),
    then Flint (15.00 s), then Hawk (20.67 s), who, alone, respawns on the ground 1 m in ("(-0.55, -17.06) is
    past the edge: brought onto the ground at [-0.55, -1.05, -7.00]"). Each hand-over is the near case, with
    no "order:" line: Flint and Hawk follow the one taken ("t 7.67: flint: follow state 0 -> 4 (within d2 of
    a leader who isn't running; its leader 4.1 m off)"). The first build measured the hand-over from the
    places, Tex's at the void floor's height: "the hand-over from tex to brutus is 999.0 m: over 50 m", Flint
    and Hawk sent to MOVE_OUT to (-0.6, -999, -16.8), held at the edge, then GUARD, and the far case's lines
    (`BF_CHATTER_LOG`: "flint ed05c0d7 (hand-over, moving out) ... 999 m", none in the new build). With a
    switch during the fall (`BF_TEST_SELECT=0,2.4`, 150 frames) control goes to Brutus at 2.87 s while Tex
    falls, and Flint and Hawk follow Brutus. Each body falls on and is taken out 100 m down about 4.2 s after
    its death ("t 8.00: edge: tex's body fell past the edge to [-1.03, -101.60, -24.79], 100 m under the
    floor: taken out"): looking down, Tex's falling speck is there to frame 118 and gone from 119, his guns
    falling on. The first build took bodies out at -500 m too, and none had gone a minute on
    (`BF_RAGDOLL_LOG`: Tex's root at -342 m 58 s after his death, falling at 1.6 m/s): hence `BODY_DEPTH`.
    No thud at a death in the fall (`BF_SOUND_LOG=1`, the 16 m map: Tex's death cry at 3.73 s and no land
    sound). No death splash either (`--test`, the 64 m map, `BF_TEST_GOTO=0,-26,0,-60`, 75 frames, against
    the build before `died_falling`): the red burst that showed over the void in the death camera there,
    frames 52 to 57 (once `settle_body` put the place where the body went down, the splash came with it), is
    gone; frames 52 to 58 are the only ones that differ (58 by 6 pixels).
  * A body thrown over the edge (`--test`, the 16 m map, `BF_TEST_GOTO=0,-4,0,-30 BF_TEST_DIE=1.2
    BF_SOUND_LOG=1`, 75 frames): Tex dies running at the edge, his body tumbles over it and falls out of view
    by frame 36. No land sound; the first build made the thud at 2.00 s in the air past the edge ("sound
    f171dd0e vol 0.90", the ragdoll's floor the ground's height there), with the same frames (0 differ).
  * A grenade (`--test`, the 64 m map, `BF_TEST_GOTO=0,-24,0,-24 BF_TEST_THROW=1.0 BF_GRENADE_LOG=1`, 200
    frames): the Frag thrown 8 m from the edge at 25.6 m/s goes over it, meets nothing, so never goes off, and
    "t 12.53: edge: Frag fell out of the world at [-0.31, -503.08, -286.99]: taken out".
  * The AI (`--test`, the 64 m map, `BF_TEST_GOTO=0,-22,0,-60
    BF_TEST_NPC="0.3,hawk,friend,dummy+follow,-3,-12;0.3,shrike hound,enemy,fight,3,-6"
    BF_EDITOR_INVINCIBLE=0,on BF_AI_STOP_LOG=1 BF_VIEW_AT=7,2.5,-23,35,-14`, 150 frames): Tex runs off; Hawk
    following him and the Shrike Hound chasing him stop at the edge ("hawk AI stop (a drop ahead)" 104 times,
    the hound's 10 and "no floor under it" 3), Hawk running in place there.
  * Where the squad is put (`--edit`, the 16 m map, `BF_TEST_FREECAM=0.5,0,6,-20,0,-10 BF_TEST_PLAY=1.5`): F5
    with the pointer out over the void plays from the ground ("(0.00, -20.00) is past the edge: brought onto
    the ground at [0.00, -1.05, -7.00]", "tex leads at [0.00, -1.05, -7.00]"), and the formation's places past
    the edge are brought on too. A ground made smaller in edit mode (`--edit`, the 64 m map,
    `BF_TEST_NPC="0.5,hawk,friend,dummy,20,0" BF_TEST_PLACE="0.6,medkit,20,4" BF_EDITOR_GROUND="1.0,new,16"`):
    Hawk put on the ground ("hawk stood past the edge at (20.00, -0.00) ... put on the ground at [7.00, -1.05,
    -0.00]"); saved ("Edge shrunk") and loaded (`--test`): the NPC made at (7, 0), the medkit put at the
    void's floor by the load and taken out at once (t 0.07). With F5 after the edit (`BF_TEST_PLAY=1.5,start`)
    the medkit lying past the new edge falls from -0.9 m and is taken out at 11.2 s.
  * Saving and loading: the 64 m map made from the menu and the same map from its file (`--edit
    BF_TEST_FREECAM=1.0,0,30,48,0,-40 BF_TEST_HELP=0`): the frames above the status bar identical.
  * With a sky (`--test`, the 64 m map, `BF_TEST_SKY=0.3,sdm_e34`; at eye level `BF_TEST_GOTO=0,-20,0,-20`,
    60 frames, and from above `BF_TEST_FREECAM=0.5,0,70,62,0,-52`, 45): under the sky's mountains the void
    is a flat tan band to the bottom of the view past the ground's edge, and from above the ground sits on
    that tan all round ("Where", above; the product owner's choice to leave it).
  * Nothing else changed (`tools/capture_diff.py frames` against the base build, the same hooks):
    `BF_MAP=flat BF_TEST_GOTO=0,0,0,-30 BF_TEST_THROW=2.0` (90 frames), `BF_MAP=sdm_e34
    BF_TEST_GOTO=20,40,30,10 BF_TEST_THROW=2.0` (90) and TEST LEVEL with a ground, saved as a map file
    (`--edit BF_EDITOR_GROUND="0.5,new,32" BF_EDITOR_SAVE="1.5,Test ground"`, 40 frames) and loaded with
    `--test` (`BF_TEST_GOTO=4.5,0,4.5,-34`, 120 frames: Tex runs past the 32 m ground's edge at z -16 onto
    the checker plane round it, which a TEST LEVEL map keeps): 0 frames differ in each. (The first round's
    TEST LEVEL recipe, `--edit ... BF_TEST_PLAY=1.5 BF_TEST_GOTO=0,0,0,-30`, left Tex standing still, 160
    frames in the tester's run, so it never crossed the edge: replaced by this one.)
  * A hand-over after a death in the air on a level (the tester's: `BF_MAP=sdm_e34 BF_TEST_FULL_SQUAD=1
    BF_TEST_GOTO=0,8,0,7.9 BF_TEST_FALL=70 BF_TEST_DIE=1.0 BF_ORDER_LOG=1 BF_FOLLOW_LOG=1`, 200 frames with
    `BF_CAPTURE_EVERY=5`): 0 frames differ from main's, and the order and follow lines are main's. The build
    that measured the dead from where they died in the air ("the hand-over from tex to brutus is 68.0 m: over
    50 m", Flint sent to MOVE_OUT to (14.2, 39.8, 8.9): Tex's height frozen at his death 33.4 m up) differed
    in 24 of the 40 frames from frame 80, in the tester's run of it. The edge's hand-over recipes above give
    the same lines as before.
  * `cargo test`: 182 in the library (180 run, 2 ignored; arena.rs
    `a_map_that_ends_at_its_ground_has_nothing_past_it`: no floor, terrain, ray or face past the edge, the
    ground's floor inside it, `edge` and `past_edge`, kept by `duplicate`) and 1230 in the bin (1229 run, 1
    ignored; play_orders.rs `the_hand_over_measures_where_the_bodies_are`: a living leader falling 20 m under
    the floor, 20.6 m from the one taken, is the near case, and 72.8 m off the far case;
    `a_dead_leader_is_measured_from_its_place`: one dead 33.4 m up, 40 m from the one taken, the near case,
    and 60 m off the far case, its follower sent to its place). `cargo build --bins`: no errors or warnings.
* **Cut and Fill** (#692, "Cut and Fill" above; `BF_MUTE=1 BF_BACKGROUND=1`, `BF_MAPS_DIR` a scratch folder,
  the slot-1 build against its base, main's b3da792, and the last regression round against main's 17a42f6,
  frames looked at). The map: TEST LEVEL's 32 m ground with a hole cut at (0, -9), radius 5, no falloff
  (`--edit BF_MAP=flat BF_GROUND_LOG=1 BF_TEST_HELP=0 BF_TEST_FREECAM=0.3,0,24,12,0,-55
  BF_EDITOR_GROUND="0.5,new,32;0.6,brush,cut;0.6,falloff,0;0.6,radius,5;0.7,hold,0,-9,0.2"
  BF_EDITOR_SAVE=1.6,holeflat`, 130 frames: "Cut at [0.00, -1.05, -9.00]: 316 cells from (22, 4) to (41, 23)",
  "Cut: 3 frames, 316 cells taken out (undo 2 / redo 0)"), and the same file with `"bare": true` (a created
  map with the hole), each started with `BF_TEST_MAP_FILE`.
  * From above: the hole black, its rim stepped by the half-metre cells and clean; the rack's floating guns
    over it stay, the grid's pickups over it fall in as it's cut (the world runs in edit mode); "pointer: no
    ground" over it. With a sky (`BF_TEST_SKY=0.3,sdm_e34`, from above and at eye level with `--test
    BF_TEST_GOTO=0,2,0,2`, 50 frames each) the hole is the sky dome's tan.
  * Running in (`--test BF_TEST_GOTO=0,4,0,-30 BF_EDGE_LOG=1`, 240 frames): Tex runs off the near rim, the
    follow camera going down with him: "t 3.73: edge: tex fell through a hole to [-0.56, -22.21, -12.76], 20 m
    under the floor: dead"; respawned beside it ("(-0.56, -12.76) is over a hole: brought onto the ground at
    [-0.75, -1.05, -15.25]"); the ten grid pickups over the hole taken out at -504 m at 10.20 s, his two dropped
    guns at -500 m at 13.87 s. On the created map (130 frames) the same fall, the respawn at [-2.25, -1.05,
    -14.75], and the hook runs him on off the far edge ("t 9.60: edge: tex fell past the edge").
  * The ledge's grace at the rim (the created map, the near rim at z -4; `BF_TEST_GOTO=0,0,0,-4.25` and
    `0,0,0,-4.45`, 75 frames): sent 0.25 m past the rim Tex stands at it; sent 0.45 m past it he walks off
    and falls through ("t 3.27: edge: tex fell through a hole to [0.61, -22.21, -11.11]").
  * A grenade (`BF_TEST_GOTO=0,13,0,13 BF_TEST_THROW=1.0 BF_GRENADE_LOG=1`, 200 frames): the Frag thrown 17 m
    from the near rim at 25.6 m/s crosses the hole, goes under the far rim and falls on, with no blast: "t
    12.53: edge: Frag fell out of the world at [-0.31, -503.08, -249.99]: taken out". The first build put it
    back up on the ground there (the flat floor's GROUND under the rim: "Frag down 1.00 s after leaving the
    hand, 28.3 m from the thrower", its blast at z -20.29), and laid Tex's blood on the ground beside the hole
    (the run in's frames 115-125, at his respawn): hence `void_below`. The second, with the void under the
    ground wherever on a map with a hole, sank the test map's tall pickup (474v1, at rest at [3.50, -0.05,
    -14.82] at 0.27 s on main) into the floor, its top at the floor's and never at rest (the run in's frames
    0-45 differed in its box alone): hence `UNDER_GROUND`. The final build rests it as main does; its run
    in is the first build's but for frames 115-125 (no blood) and the second's but for frames 0-45.
  * The product owner's rule (`--edit BF_MAP=flat BF_GROUND_LOG=1 BF_EDGE_LOG=1 BF_TEST_FREECAM=0.2,8,8,19,0,-32`,
    100 frames): at 0.5 s a 32 m ground, a rock 3.5 m high (`BF_TEST_SCENERY_PLACE=0.5,sdm_e34:h_f5270370,8.5,6,0`), a
    supply crate, a Human turret (e05), a medkit, an LZR-10, a light 2 m up and Hawk (a dummy), then a hole cut
    under them at 3.3 s ("Cut at [8.00, -1.05, 6.00]: 208 cells from (40, 36) to (55, 51)"): the rock, the crate,
    the turret, the light and the placed gun stay exactly where they were, the rock standing over the hole
    (frames 45-99, zoomed); Hawk falls through ("t 4.40: edge: hawk fell through a hole to [6.48, -22.21, 6.00],
    20 m under the floor: dead") and so does the medkit; no "kept on the ground" line.
  * The AI (`--test`, the hole map, `BF_TEST_GOTO=0,4,0,-30
    BF_TEST_NPC="0.3,hawk,friend,dummy+follow,-3,8;0.3,shrike hound,enemy,fight,3,10" BF_EDITOR_INVINCIBLE=0,on
    BF_AI_STOP_LOG=1 BF_VIEW_AT=10,3,2,55,-18`, 150 frames): Tex runs in; Hawk following him and the Shrike
    Hound chasing him stop at the near rim ("hawk AI stop (a drop ahead)" 104 times and "no floor under it" 8,
    the hound's "a drop ahead" 25), held there from frame 50 to the end.
  * Fill and undo (`--edit BF_MAP=flat BF_TEST_FREECAM=0.2,0,14,4,0,-50
    BF_EDITOR_GROUND="0.3,new,32;0.4,brush,raise;0.4,radius,8;0.4,strength,2;0.5,hold,0,-9,1.0;1.8,paint,e34:3;1.8,radius,5;1.9,stroke,-6,-9,6,-9,0.8;3.0,brush,cut;3.0,radius,3;3.0,falloff,0;3.1,hold,2.5,-9,0.2;4.0,brush,fill;4.0,radius,4;4.1,hold,2.5,-9,0.2;5.0,undo;5.8,redo;6.5,undo,2"`,
    115 frames): a hill raised and painted, a hole cut in its side ("Cut: 3 frames, 112 cells taken out (undo 4 /
    redo 0)"), filled ("Filled: 3 frames, 112 cells put back (undo 5 / redo 0)"), "Undid the filling", "Redid
    the filling", then "Undid the filling" and "Undid the cut (undo 3 / redo 2)": frame 110 against frame 44
    (the painted hill before the cut) differs at the rack's turning guns and the grid's pickups alone, not on
    the hill; the filled hill against the hill before the cut, a mean of 1.0 over the hole's box (391 pixels
    over 24: the checker's lines a pixel off).
  * Painting and sculpting over a hole (the hole map, `--edit BF_TEST_FREECAM=0.2,0,24,12,0,-55
    BF_EDITOR_GROUND="0.5,paint,e34:3;0.5,radius,4;0.6,stroke,-10,-9,10,-9,1.0;2.0,brush,raise;2.0,radius,6;2.0,strength,2;2.1,hold,0,-9,0.6;3.2,brush,fill;3.2,radius,6;3.2,falloff,0;3.3,hold,0,-9,0.2"`,
    75 frames): the stroke across the hole paints the ground either side and nothing in it (faint from that
    height: up to 8 levels against the frame before, none inside the hole); Raise over it lifts its rim
    ("Sculpted: 9 frames, the ground there now +0.00 to +0.46 m"), and Fill puts its 316 cells back on the
    raised ground (the pointer's ground at its middle -0.70, 0.35 m up).
  * Saving and loading: the hole map made and saved (above) and loaded in the same view (`--edit
    BF_TEST_MAP_FILE=...`): from frame 38 the frames above the status bar are the same (before it the made
    map's pickups over the hole fall from the cut at 0.8 s, the loaded one's from the start). Main's build
    loads the file without its hole.
  * Nothing else changed (`tools/capture_diff.py frames` against main's b3da792, and the final build again
    against 17a42f6, the same hooks): `BF_MAP=flat BF_TEST_GOTO=0,0,0,-30 BF_TEST_THROW=2.0` (90 frames),
    `BF_MAP=sdm_e34 BF_TEST_GOTO=20,40,30,10 BF_TEST_THROW=2.0` (90), a ground raised, painted, a lava pool
    poured, smoothed, undone and redone (`--edit`, 120), TEST LEVEL's ground saved (`--edit
    BF_EDITOR_GROUND="0.5,new,32;0.6,brush,raise;0.7,hold,4,-8,0.5" BF_EDITOR_SAVE="1.5,Test ground"`, 40; the
    two builds' files the same byte for byte) and loaded (`--test BF_TEST_GOTO=4.5,0,4.5,-34`, 120), and #674's
    16 m created map run off (`--test BF_TEST_GOTO=0,-6,0,-60`, 180; the edge's lines the same) and a Frag
    thrown off it (`BF_TEST_GOTO=0,-8,0,-8 BF_TEST_THROW=1.0`, 200; "t 12.53: edge: Frag fell out of the world
    at [-0.31, -503.07, -270.99]: taken out" in both): 0 frames differ in each.
  * The review's round (the first build's results after each): **the squad at a map file's start** (a file with
    2 m holes at the leader's start (0, 0) and the formation's places (-3, -6.5) and (3.5, -8); `--test
    BF_TEST_FULL_SQUAD=1 BF_EDGE_LOG=1`, no `BF_TEST_GOTO`, 75 frames): "t 0.00: edge: tex stood over a hole as
    the map file's ground came: put on the ground at [2.25, -1.05, -0.25]", Brutus and Flint the same, the squad
    standing beside the holes in frames 3 to 74, on TEST LEVEL's ground and on a created map (all three fell
    through, "dead" at 1.53 s).
  * **The rim's shading** (`--edit BF_MAP=flat BF_TEST_FREECAM=0.2,0,6,6,0,-35
    BF_EDITOR_GROUND="0.3,new,32;0.4,brush,cut;0.4,falloff,0;0.4,radius,1.5;0.5,hold,0,-6,0.2;1.0,brush,set;1.0,height,3;1.0,radius,5;1.0,falloff,0.5;1.0,strength,6;1.1,hold,0,-6,1.5"`,
    75 frames: a 32-cell hole, then the ground round it set 3 m up): its rim cells are shaded as the plateau
    round them (a dark band on the far rim and a light one on the near, a bevel down into the hole); the
    difference of the two builds' last frames is the ring of rim cells alone.
  * **The far rim** (the hole map, `--test BF_TEST_GOTO=0,-3,0,-30`, 75 frames): "t 2.87: edge: tex fell through a
    hole to [-0.50, -22.21, -14.76], 20 m under the floor: dead" (held at the far rim's side under the ground,
    "t 3.13 ... [-0.47, -30.21, -14.00]"). His respawn 4 s on (120 frames, `BF_TOOLS_LOG=1`): "edge: [-0.50,
    -22.21, -14.76] is under the ground round a hole: brought onto the ground at [-0.75, -1.05, -15.25]", "t 6.93:
    tex died alone: respawned after 4 s at [-0.75, -1.05, -15.25]"; frames 100 to 119 have him standing on the
    ground past the far rim and running on. The second review's build respawned him at [-0.50, -1000.00,
    -14.76], where he stayed (the tester's find).
  * **The last hole** (`--edit BF_MAP=flat BF_EDGE_LOG=1 BF_PICKUP_LOG=1 BF_TEST_FREECAM=0.2,8,6,16,0,-30
    BF_TEST_PLACE=0.5,medkit,8,8.5,0,0 BF_EDITOR_GROUND="0.3,new,32;1.5,brush,cut;1.5,falloff,0;1.5,radius,4;1.6,hold,8,6,0.2;3.0,undo"`,
    100 frames): "t 3.20: edge: the ground's last hole is gone: what fell through is taken out", "loose body
    124v3 was under the ground at [8.00, -12.50, 8.50] as its last hole went: taken out" (it came to rest at
    [10.27, -1.00, 9.09], on its side beside the filled hole). With Hawk (`BF_TEST_NPC=0.5,hawk,friend,dummy,6.5,6`)
    falling in too and the undo at 2.6 s: "hawk was down at [6.49, -11.29, 6.00] under the ground as its last
    hole went: taken out", the editor's bar "(1 gone, 1 dead)", and the ground clean in frames 41 to 99 (the
    first fix left his two guns and his death's splats on it).
  * **The hummer** (#662): a 64 m TEST LEVEL ground with a 10 by 12 m hole over x -5..5, z -28..-16 (`--test
    BF_TEST_FULL_SQUAD=1 BF_TEST_PLACE=0.5,hummer,0,-4,0 BF_TEST_VEHICLE_ENTER=1.5,vehicle:0 BF_TEST_DRIVE=4.0,1,0
    BF_EDGE_LOG=1 BF_VEHICLE_LOG=1`, 300 frames): Brutus, Flint and Hawk board at 1.53 s; driven into the hole the
    hummer noses over at 6.73 s and throws them out "beside its seat in the air" 7 to 9 m down; "t 7.20: edge:
    brutus fell through a hole to [3.37, -21.47, -33.18], 20 m under the floor: dead", Flint and Hawk at 7.27 s,
    Tex, the driver's body gone down beside it, at 7.47 s ([0.01, -22.02, -36.11]), "the player leaves vehicle:0
    ... the body is dead"; the follow view goes down into the hole with it (frames 90 to 112), then the death
    camera, and the test map's respawn: "edge: [0.01, -22.02, -36.11] is under the ground round a hole: brought
    onto the ground at [0.01, -1.05, -36.11]", "t 11.53: tex died alone: respawned after 4 s at [0.01, -1.05,
    -36.11]" (frames 172 to 299: Tex on the floor facing the hole; the second review's build put him at -1000 m).
    The same drive off a created map's edge with no hole: 0
    of 300 frames differ from main's (f04b2e4), the four deaths the same (8.53 to 8.80 s), the riders' lines
    but for their words ("gone over the edge or into a hole (#662 on #674, #692)").
  * **Let go of on its feet** (the second review: the hummer recipe with `BF_TOOLS_LOG=1`, 200 frames):
    * A Move To as it falls into the 10 m hole (`BF_TEST_ORDER=all,move,0,0@6.2`): "t 6.33: brutus gets out of
      vehicle:0's front passenger's seat: ordered to Move To; beside its seat in the air, [2.43, -3.81, -21.74]",
      Flint and Hawk at [-2.42, -1.77, -20.76] and [2.43, -1.77, -20.77], all three falling in the jump's fall
      from there (frames 95 to 99); "t 7.73: edge: brutus fell through a hole to [2.43, -21.45, -21.74], 20 m
      under the floor: dead", Flint and Hawk at 7.80 s (-21.13). The second review's build: "20 m under where
      its fall began", at -24.97 and -22.93.
    * The same into a 4 m hole (x -2..2; the spots beside the seats 0.42 m past its side rims, under the
      ground): the same lines and deaths. The second review's build left all three alive under the ground,
      held there, and at the death camera's end control passed to one of them down there (frame 199).
    * The driver's body dead first (`BF_TEST_DIE=6.55`, the 4 m hole): "t 6.60: the player leaves vehicle:0
      ... the body is dead", each rider out "with the player (Dead) beside its seat in the air" ([2.43, -7.20,
      -24.51], [-2.42, -4.94, -24.44], [2.43, -4.94, -24.45]: under the ground past the rims) and dead "20 m
      under the floor" at 7.93 and 8.07 s (-21.64, -22.58). At 6.2 s the hummer was still shallow and they got
      out at door spots on the rims, alive, as on any ground.
    * Off a created map's edge (the order at 7.4 s), against main's f04b2e4: main put all three back "on the
      ground at [2.43, -1.05, -31.00]" at 7.60 s ("stood past the edge ... with nothing under it"), alive
      (#662's own); this build's fell and died 20 m under the floor at 9.00 and 9.07 s (-21.82, -22.04).
    * A hand-over to a rider, then its death in its seat (`BF_TEST_COMMAND=5.7:brutus BF_TEST_DIE=6.55`, the
      4 m hole): "t 6.40: the player takes brutus in the front passenger's seat ... tex at the wheel", at 6.60 s
      Brutus "comes out on the driver's side at [-0.01, -6.13, -19.01]", where Tex's body is in the air
      (`feet_of` counts its height: without it the spot was the void's floor), "tex (the AI at the wheel)
      gets out where his body stands, at [-0.01, -6.13, -19.01]" and "t 8.00: edge: tex fell through a hole to
      [-0.02, -22.13, -19.01], 20 m under the floor: dead"; before his body was let go there (`control`), "20 m
      under where its fall began", at -27.29, and the line said -1000.00.
  * Nothing else changed (`tools/capture_diff.py frames` against main's f04b2e4, with #662 and #699, run again
    on the second review's fixes): the
    recipes above (flat, sdm_e34, the ground's, its save and load, #674's run off and Frag), the hummer off the
    edge and sdm_e10's hummer driven (`BF_TEST_GOTO=47.2,-27.8,60,-27.8 BF_TEST_GO_AT=100
    BF_TEST_VEHICLE_ENTER=1.0 BF_TEST_DRIVE=1.5,1,0`, 90): 0 frames differ in each, the edge's lines the same.
  * Not run: a rider dying in its seat (the hummer noses over first and throws them out, as off the edge;
    `a_body_the_hummer_carries_dies_under_the_floor` has the line, its `fall_from` set as the ride's teleport
    sets it each frame), and a Frag at a lowered pit's far rim (`deep_under_the_ground_is_the_void` has it).
  * `cargo test`: 185 in the library (183 run, 2 ignored; arena.rs `a_hole_in_the_ground_is_nothing`) and 1287
    in the bin (1286 run, 1 ignored; play_editor_ground.rs `cut_and_fill_take_whole_cells`,
    `fill_puts_the_slope_back`, `the_brushes_leave_a_hole_alone`, `holes_are_undone_and_redone`,
    `what_is_over_a_hole_stays_there`, `a_pool_keeps_its_bottom`, `a_hole_is_not_drawn`,
    `the_pointer_finds_a_hole`; play_editor_maps.rs `a_grounds_holes_round_trip`; play_editor_edge.rs
    `deep_under_the_ground_is_the_void`, `a_body_the_hummer_carries_dies_under_the_floor`,
    `a_rider_let_go_under_the_ground_falls`, `one_dead_under_the_ground_comes_back_on_it`). `cargo build
    --bins`: no errors or warnings.
* **The brush's measure** (#716, "The brush's measure" above; `BF_MUTE=1 BF_BACKGROUND=1 BF_GROUND_LOG=1`,
  `BF_MAPS_DIR` a scratch folder, frames compared with `tools/capture_diff.py frames` and looked at; the counts
  are the logs' "Cut"/"Fill ... cells" lines):
  * The maps: a 10 m cliff (`--edit BF_MAP=flat BF_EDITOR_GROUND="0.3,new,32;0.4,brush,set;0.4,height,10;0.4,radius,8;0.4,falloff,0.5;0.4,strength,8;0.5,hold,0,-8,3"`
    then `BF_EDITOR_SAVE`, its face near upright, 10 m over a cell or two), a 70-degree slope (`brush,raise`,
    radius 8, falloff 0.75, strength 5, `hold,0,-8,2`), the cliff's face at z -8 made sheer (10 m over the
    cell from x 7 to 7.5) and a cliff on a 2 m grid, made once and loaded in every build (`BF_TEST_MAP_FILE`).
  * **Cut on a wall** from the side (`BF_TEST_FREECAM=0.2,20,5,-8,90,-5 BF_TEST_POINTER=0.2,0.5,0.5
    BF_EDITOR_GROUND="0.3,brush,cut;0.3,radius,3;0.3,falloff,0;1.6,hold,0.3"`): main's ring is a tall band from
    the floor to the top and its Cut a slot as tall (114 cells); this build's ring is a circle 6 m across on
    the face round the pointer and the Cut 18 cells, the facets whose middles are in it. The 70-degree slope:
    116 against 42; aimed at the floor at the cliff's foot (pointer 0.5, 0.75) a half circle on the floor and
    an arc up the face, 56 (main's 116); on its top from above (`BF_TEST_FREECAM=0.2,18,14,-8,90,-25`) 62 (116);
    held 0.4 s on the floor 1 m from the foot (`hold,9,-8,0.4`) 100 (112), 1 m in on the top 88 (112), on the
    face 18 (112); dragged along the foot (`stroke,9,-10,9,-6,1.0`) 104 then 3 to 8 a frame (main's 112 then 4
    to 8).
  * **Fill**: the steep raised rim (a 3 m hole, Raise of 6 m at 4 m/s held 3 s over it, Fill of 3 m at
    (3.25, 0) and (3.75, 0)): 36 and 26, as main's; the tester's Fill recipes the same counts as main's in
    every one (#692's rim map from the side 19 cells, at its middle 112, at the pointer 28 and with 6 m 89; the
    7.07 m rim 37 and 63; 36, 36, 35 and 62; a Cut then a Fill on the 70-degree slope 39 and 39); a Fill held
    over a wall's own hole puts back that hole alone (`a_fill_held_over_a_wall_keeps_its_footprint`).
  * **The rounds** (#716's reviews and tests, kept short): the first build measured every brush in 3D; the
    second kept a hole's leftovers out of the measure (a Raise over a hole had stalled on its rim); the third
    gave Cut the line's slope always and decided Fill's footprint as its stroke begins; the fourth and fifth
    gave the sculpting brushes and paint a facet measure for brushes smaller than a wall's facets. The
    tester's run on that found the sculpting ring popping, serrated edges and a fin on a wall's top after a
    drag, a small brush's paint and Shade a facet past its ring and a 24 m brush's frame 3 ms longer on a
    steep face, and the product owner put the sculpting brushes, paint and Shade back on main's plan circle
    (the sixth round).
  * **The sixth round** (against main's 981d907 and the fifth round's build): the sculpting brushes, paint
    and Shade as main's: 0 frames differ and the saved maps the same byte for byte in every recipe, flat and
    steep (Raise, Lower, Smooth, Flatten, Set height and paint of 3 m at the 70-degree slope's and the cliff's
    pointer, paint from an oblique camera; Raise and paint of 1.25 m half way up the cliff; Raise of 4 and 6 m
    and paint of 1.25 m on the sheer wall; a 6 m Raise on the 2 m grid; a 3 m Raise dragged down the cliff;
    Shade of 3 m on the slope and the cliff, of 1.25 m on the cliff, dragged along the sheer wall, and a Shade
    stroke, held and erased, on flat ground); the regressions (flat ground's brushes, Cut, Fill, undo and redo
    at 0.5, 0.25 and 2 m, Tex falling into a hole, the cliff loaded in play, sdm_e34, a saved map): 0 frames
    differ; a gentle hill whose bump passes 45 degrees, 27 of 120 frames a mean of 0.0057 at most (Cut's and
    Fill's ring a few pixels off there), #692's hole map 40 of 80 at 0.0034 (the Cut ring's notch where it
    crosses the raised rim). Cut and Fill against the fifth round's: the same counts in every recipe above,
    the frames the same but for the two before Cut or Fill is picked (the sculpting ring there is main's
    again), and where a Raise comes first (its plan circle's).
  * **The cost** (the tester's recipe: a saved 64 m ground at 0.25 m with a steep face, loaded with
    `BF_TEST_MAP_FILE`, `BF_TEST_FREECAM=0.2,20,5,-8,90,-5 BF_TEST_POINTER=0.2,0.5,0.5`, a 24 m Raise, falloff
    50%, 1 m/s, held 5 s at the pointer on the face, `BF_FRAME_TIME_LOG=1`, `BF_TEST_SETTINGS=vsync=false`,
    no capture, 30 s): the main thread 7.12 ms a frame (median) during the stroke
    against main's 7.11, 36,672 vertices a frame in both (the fifth round's: 10.4 against 7.2 in the
    tester's run); a second pair of runs alongside other work, 12.0 against 12.8.
  * **The rings' cost** (#716's fourth round, whose rings walked as Cut's still do; a 64 m ground at 0.25 m,
    the 24 m brush's rings at the pointer, `BF_FRAME_TIME_LOG=1` with no capture, 25 s, a timer round the
    two `ring` calls for this measurement only): the rings 0.74 ms a frame (median; 95% 1.24), about 19,000
    heights; the whole frame 5.7 ms median against main's 5.2 to 5.8 in runs on the same busy machine. Now
    only Cut's rings and a Fill's begun over a hole walk; a Fill's begun on the ground is the radius at once
    (`rim`, the same to the bit).
  * **With #714's caves** (main 35f835e merged, against main's 35f835e): flat ground's brushes, Cut, Fill,
    undo and redo, Raise, Smooth and paint of 3 m on the cliff and the 70-degree slope, Shade on the slope, a
    6 m Raise on the sheer wall, Fill from the steep raised rim (36 and 26) and #714's hill, tunnel and
    chamber carved (`carve` hooks; 876 then 944 rock cells in both): 0 frames differ, the saved maps the
    same; Cut of 3 m on the cliff's face 16 cells (main's 113), on the slope 39 (113), at the foot 100 (112).
    Cut aimed into the tunnel (#714's recipe, `BF_EDITOR_GROUND="0.5,new,64,0.5;0.5,brush,set;0.5,height,8;0.5,radius,14;0.5,falloff,0.6;0.5,strength,8;0.6,hold,0,-16,2.5;3.5,carve,-16,0.85,-16,16,0.85,-16,1.9,8,6;9.7,carve,0,1.95,-16,3,8,1.5;11.6,brush,cut;11.6,radius,5;11.6,falloff,0;12.2,hold,0.3"`,
    `BF_TEST_FREECAM` at 11.5 s to (-24, 1.2, -16) looking east 10 degrees down for the floor by the mouth,
    (-9, 1.2, -16) 35 down for the floor further in, (-24, 1.2, -16) 4 up for the chamber's wall and
    (-24, 3.5, -16) level for the face over the mouth, then at 13 s over the hill; `BF_EDITOR_SAVE` before
    and after for the cells taken): the counts in "Aimed at the rock" above, the frames looked at (the
    ring the arc over the mouth on the flank, the holes either side of the tunnel from above).
  * **A dragged Fill** (the seventh round, the tester's recipes on its maps: a Cut stroke then a Fill stroke
    along the same path, `BF_EDITOR_GROUND="0.3,brush,cut;0.3,radius,2;0.3,falloff,0;1.6,stroke,7,-12,7,-4,1.0;3.0,brush,fill;3.0,radius,2;3.1,stroke,7,-12,7,-4,1.0"`
    on the 10 m cliff from the side, and the like; the holes counted in maps saved before the Cut and after
    the Fill): along x 7 with 2 m, 2 m slower (1.5 s), 3 m, and a 2 m Cut with a 3 m Fill, every cell put
    back (102, 102, 191 and 102; the build before left 13, 8, 5 and 1); along the foot, the top, the
    70-degree slope and down the face, and three Cut and Fill drags with the mouse (`BF_EDITOR_DRAG`), every
    cell back and the same totals as the build before. The other Fill recipes the same counts as the build
    before, frame by frame: #692's rim map 112, 28, 89 and 19; the steep raised rim 36 and 26; the raised
    rims held (37 then 63, 90 and 22, 36, 36, 35 and 62); the two holes 6 (4 aimed at the upper), the
    other hole left as it was; the nine held Cut and Fill recipes (16, 56, 60, 39, 12, 6, 26, 169, 18), each Fill all of
    its Cut. The ring while the Fill is dragged is the further of the two measures each way, a notch where
    they cross.
  * `cargo test`: 187 in the library (185 run, 2 ignored) and 1343 in the bin (1342 run, 1 ignored;
    play_editor_ground.rs `the_brush_measures_a_wall_in_3d`, `a_cut_on_a_wall_takes_what_is_round_it`,
    `a_heights_brush_on_a_wall_measures_in_plan` (Raise, paint and Shade on the test cliff the same as on
    flat ground), `the_ring_is_where_the_sphere_meets_the_ground`, `a_hole_measures_as_the_ground_was`,
    `a_fill_held_over_a_wall_keeps_its_footprint`, `a_cut_held_beside_a_wall_keeps_to_its_sphere`,
    `fill_from_a_steep_rim_takes_its_plan_circle`, `a_cut_aimed_at_the_rock_measures_from_the_top`,
    `a_fill_dragged_over_a_cut_puts_it_all_back` (a Cut and a Fill dragged up the test cliff's face by its
    foot, on its top by its edge, 2 and 3 m: all put back; from the ground now alone 8 of 84, 2 of 116 and
    5 of 94 left); #714's
    `the_brushes_leave_the_rock_alone` with its Cut aimed on the ground; #692's Cut and Fill tests aimed at the leftovers they put
    in the hole, as the pointer and the hooks aim). `cargo build --bins`: no errors or warnings.
* **Effects that stay** (#691, "Effects that stay" above; `BF_MUTE=1 BF_BACKGROUND=1 BF_TOOLS_LOG=1 BF_MAPS_DIR=<a
  scratch folder>`, the slot-1 build, 15 fps captures, frames looked at):
  * The loop (`--edit BF_MAP=flat BF_TEST_FREECAM=0.3,0,6,4,0,-25 BF_TEST_STAYS=0.4,stays
    BF_TEST_PLACE="0.5,exp_gasmain,-8,-12,0;0.5,boss_mutant_molotov,-4,-12,0;0.5,exp-gascan,0,-12,0;0.5,pshield,4,-12,0;0.5,firehound_bdy,8,-12,0"
    BF_TEST_PLAY=12,start BF_TEST_EDIT=20`, 400 frames, 26.7 s): "test tools: 43 effect types with damage
    areas". On this first build, which waited for the last run's particles (the review round's loop is
    below), each starts again as its run ends, at a steady period: the gas main every 11.87 s (3 runs), the
    Molotov cloud every 3.00 s (10 runs, its light light_hound_fire with each), exp-gascan every 1.73 s (16),
    pshield every 1.20 s (23); the firehound's body ("(no end)") runs on from its one start. In play (12.13 to
    20.07 s) the effects run on with no markers; back in edit mode the markers are back. A lower camera (120
    frames, the help hidden) shows each effect on its marker.
  * It hurts (`--test BF_MAP=flat BF_COMBAT_LOG=1 BF_DAMAGE_LOG=1 BF_TEST_HEALTH=1000 BF_TEST_STAYS=0.3,stays
    BF_TEST_PLACE="0.5,boss_mutant_molotov,0,-12,0" BF_TEST_GOTO=0,0,0,-12`, 300 frames): Tex runs into a
    staying Molotov cloud and stands in it. 7 runs, each area starting a frame (0.067 s) after its run; Tex
    takes 2.59 a tick at 1.19 m (share 0.830, x0.60 the step) for each run's second of area from run 2 on (t
    3.67 to 19.60): 90 ticks, 1000 -> 767.0 (6 x 38.8).
  * The selection (`--edit BF_MAP=flat BF_TEST_STAYS=0.4,stays
    BF_TEST_PLACE="0.5,exp-gascan,0,-12,0;0.5,boss_mutant_molotov,-4,-12,0,3"
    BF_EDITOR_EDIT="1.5,select,placed:1;2.0,move,3,0;3.0,turn,45;3.5,copy;4.0,paste,-6,-14;5.0,duplicate;6.0,delete;7.0,undo;8.0,select,placed:2;8.5,nudge,up,fast;9.0,delete;10.0,undo"`,
    170 frames): the gascan moved to (3, -1.05, -12) and turned 45 degrees, its effect with it, starting again
    there; pasted as placement 3 at (-6, -14) and duplicated as 4 at (-5, -14), each running from its first
    run; 4 deleted (its effect gone at once, particles and all) and undone (made again from run 1); the
    Molotov hung 3 m up (y 1.95) nudged to 2.95, deleted and undone, made again in the air. The rows and the
    yellow box on the marker as for a breakable.
  * Saving and loading (`--edit`: the gas main, the Molotov cloud hung 3 m up, exp-gascan turned 45 degrees,
    pshield, the firehound's body and the `tornado` ALE effect, all with Stays, `BF_EDITOR_SAVE=1.0,"t691
    stays"`, 150 frames): the file has five `effect` entries and one `ale_effect`. Loaded twice
    (`BF_TEST_MAP_FILE`, 150 frames each): "6 of 6 placed things made"; the two loads give the same frames (0
    of 150 differ, `tools/capture_diff.py frames`), and against the run that saved, 60 of 150 differ, in the
    status bar alone (y 701-718): the world's pixels are the same.
  * Old and new files: main's build (b3da792) loading that file says "an object of a kind this demo doesn't
    know ("effect")" (and "ale_effect") for the six, "skipped", keeps them, and its save writes them back
    beside a medkit it placed (id 7); this build loads that file: "7 of 7 placed things made".
  * The other groups (`BF_TEST_PLACE` with `singeflame`, `tornado`, `splash_med`, `powerup` and the Vengar aura,
    all with Stays, 300 frames): `splash_med` starts again every 1.40 s (the first build: 0.67 s in the
    review round); `tornado`, `powerup` and the Vengar
    aura are "(no end)" and run on; `singeflame` burns on through the 20 s (its long run, uncut); the flame's
    column and the tornado's dust are seen.
  * The tool's screen (`--edit BF_MAP=flat BF_TEST_HELP=0 BF_TEST_POINTER=0.2,0.6,0.6
    BF_EDITOR_TOOL=0.3,objects BF_EDITOR_SEARCH=0.5,flame BF_EDITOR_ROW=1.0,0 BF_TEST_KEYS=2.0,j
    BF_EDITOR_OPTION=3.0,4`, 60 frames): the browser's group lists its rows with their details ("3 s", "2 s",
    "1 s", "0.5 s", "no end"); the button reads "Once (J)", the notes "a click: started once at the pointer"
    and "once: as it always was (J: stays)"; after J "Stays (J)", lit, "a click: placed 4.0 m along the
    pointer (hangs)" and "stays: starts again as it ends (J: once)"; the button switches it back ("effects
    play once"). (The first build's second line ended ", stays (hangs)", which a unit test found cut at the
    most air with "the crosshair": the line is a breakable's now, and only frames 30 to 45, Stays on, differ
    from that build's.)
  * Picked by its marker (`--edit BF_MAP=flat BF_TEST_FREECAM=0.3,0,1.15,-8,0,-26.57 BF_TEST_STAYS=0.4,stays
    BF_TEST_PLACE="0.5,boss_mutant_molotov,0,-12,0" BF_TEST_POINTER=1.0,0.5,0.5
    BF_EDITOR_EDIT="1.5,select,pointer"`, 45 frames): the pointer on the marker shows the hover's marks, and
    the pick selects it ("Selected boss_mutant_molotov (flame 78/s 7 m)", the yellow box on the marker, "0.00,
    -1.05, -12.00 0 deg on the ground").
  * The later runs' user parameter (`--test BF_MAP=flat BF_TEST_STAYS=0.3,stays
    BF_TEST_PLACE="0.5,exp_ionbeam (laser 300/s 5 m +1),0,-16,0;0.5,boss_mutant_molotov,-8,-16,0"`, 240
    frames): the Orbital Beam's h_ff8e79d6, whose own is 0, runs "at user parameter 0.00" first and "1.00"
    from run 2 on (every 5.07 s), its beam and blast seen again with each; the Molotov cloud at 1.00 throughout.
    None of the beam's ALE effects is one the triggers' copies hold at 0, so no "(at 0.00)".
  * Once is as it was (`--test BF_MAP=flat BF_DAMAGE_LOG=1
    BF_TEST_PLACE="1.0,tornado,0,-8,0;1.5,pshield,0,0;2.0,splash_med,3,-6,0" BF_TEST_EFFECT=2.5,h_1a256542,-3,-8`,
    105 frames, main's build against this one): 0 frames differ, and the 12 timed log lines are main's.
  * Nothing else changed (main's build against this one, the same hooks): `--test BF_MAP=flat
    BF_TEST_GOTO=0,0,6,-12 BF_TEST_FIRE=1` (150 frames) and `BF_MAP=sdm_e34 BF_TEST_GOTO=-53.96,24.6,-45,30
    BF_TEST_HIT=2.0 BF_COMBAT_LOG=1` (150, the barrel's area h_1aee9c6b in both): 0 frames differ in each.
    These two and Once were run on the first build and again on the last: the same each time.
  * The loop, the hurt, the selection, the save and load and the other groups were captured on the build
    before the later runs' user parameter (`RESTART_USER`) and its words in the log: every type in them has 1
    for its own but the Vengar aura, which never starts again, so they stand.
  * `cargo test`: 182 in the library (180 run, 2 ignored) and 1240 in the bin (1239 run, 1 ignored;
    play_editor_maps.rs `effects_that_stay_round_trip`: the three effect kinds saved by their words and keys
    and read back as the tool's kinds, in the air and on the ground, turned; play_testtools.rs
    `an_effect_is_put_once_or_stays`: the fifth button's two faces, a file's effect type as the effects
    group's or one with damage areas, an effect that doesn't drop, and each line of the note at its longest
    within the panel). `cargo build --bins`: no errors or warnings.
  * The review round (the product owner's continuous loop, the carried effects' particles, the waiting
    sounds, the placed budget, `tornado_master`; the slot-3 build, against the first build's and main's):
    * No gap across a restart (`--edit BF_MAP=flat BF_TEST_FREECAM=0.3,0,5,2,0,-20 BF_TEST_STAYS=0.4,stays
      BF_TEST_PLACE="0.5,fire_short,-6,-12,0;0.5,exp_gasmain,6,-12,0"`, 240 frames, every frame around the
      restarts looked at, this build and the first): fire_short starts again every 10.07 s and the gas main
      every 10.27 s (13.40 s and 11.87 s on the first build), each flame seen in every frame across its
      restart, its glow over the ground never down to the bare ground's; on the first build fire_short showed
      the bare ground for 2.1 s before each start and the gas main for 0.6 s.
    * The loop (the gas main, the Molotov cloud, the Vengar aura, pshield, fire_short and ferix_fire at z -12,
      `BF_TEST_PLAY=22,start BF_TEST_EDIT=46`, 780 frames, every 15th; at the 0.5 s guard, before the
      product owner's 2 s, below): pshield every 0.53 s, the Molotov
      cloud every 3.00 s (11 runs by 30.6 s, light_hound_fire with each), fire_short every 10.07 s, the gas
      main every 10.27 s, the Vengar aura and ferix_fire "(no end)", all running on into play and back. The
      other groups (`exp-gascan`, `splash_med`, `singeflame`, `tornado`, `powerup`, the Vengar aura and the
      firehound's body, 300 frames): exp-gascan every 0.53 s, splash_med every 0.67 s (at the 0.5 s guard,
      before the product owner's 2 s, below), singeflame one run in the 20 s, the other four "(no end)".
    * A delete takes it all (two Molotov clouds, one hung 2 m up, each deleted just after the restart at 3.60
      s: `BF_EDITOR_EDIT="3.67,select,placed:1;3.73,delete;3.87,select,placed:2;3.93,delete"`, 80 frames,
      every frame): each cloud is gone in the frame of its delete (3.80 s and 4.00 s), with the last run's
      low fire_short flames, and the ground is bare after; the first build left those flames to about 4.33 s.
    * A waiting sound goes with it (`BF_SOUND_LOG=1`, the Air Strike's blast h_007aa97d with Stays, its boom
      at 2 s: `BF_TEST_PLACE="0.5,exp-air-add,0,-12,0" BF_EDITOR_EDIT="1.0,select,placed:1;1.5,delete"`, 75
      frames): no boom after the delete (1.60 s); the first build plays it at 2.60 s after the same delete,
      and this build with no delete plays it at 2.60 s and 5.00 s, the blast starting again every 2.40 s.
    * `tornado_master` with Stays (`--test`, 600 frames, every 15th): one start, "(no end)", its dust column
      and debris seen at every second to 39 s; the first build started it again every 5.80 s (its carrier
      particle cut to its tornado's length).
    * Once is as it was (the Once recipe above, against main's b3da792): 0 of 105 frames differ, the 12 timed
      log lines main's. It hurts (the recipe above): 7 runs, 3.00 s apart, each area a frame after its run's
      start, 2.59 a tick at 1.19 m, 90 ticks, 1000 -> 767.0, as on the first build.
    * `cargo test`: 183 in the library (181 run, 2 ignored; ale_fx.rs
      `an_emitter_is_done_when_its_rate_ends_for_good`: the gas main's jet done at 10.17 s of its 11 s,
      fire_short's repeating rate at its 10 s lifespan, an emitter of counts alone at its last count) and 1241
      in the bin (1240 run, 1 ignored; play_effects.rs `a_waiting_sound_follows_its_holder`: kept at its
      holder as it moves, dropped as it goes). `cargo build --bins`: no errors or warnings.
  * The second review round (the product owner's 2 s least gap, `MIN_CYCLE`; a run held while its last
    start's areas, shakes and waiting sounds run, `EffectsAtWork::holds`; the slot-2 build):
    * The short blasts (the other groups' recipe above with pshield too, 300 frames, every 15th): pshield,
      exp-gascan and splash_med each start again every 2.00 s (10 times each); singeflame one run, the other
      four "(no end)", as before.
    * Their areas in full (`--test BF_MAP=flat BF_COMBAT_LOG=1 BF_DAMAGE_LOG=1 BF_TEST_HEALTH=1000
      BF_TEST_STAYS=0.3,stays BF_TEST_PLACE="0.5,breakup_outridebase,0,-20,0;0.5,exp_hbomb,30,-20,0;0.5,exp_ionbeam
      (laser 300/s 5 m +1),-30,-20,0;0.5,breakup_pylon_flash,0,-45,0" BF_TEST_GOTO=0,0,0,0`, 330 frames):
      exp_hbomb and the Orbital Beam start again every 3.00 s, breakup_outridebase every 3.07 s, the pylon
      flash every 2.53 s; each run's area runs its length ("area h_1e72e858 over (30 x 1 s ...)", "area
      h_ff8e79d6 over (15 x 1 s ...)"), and Tex, 20 m from breakup_outridebase, is hurt by every run of it
      for its whole second, 7.5 HP each (7 of 7). The round above's build (1340aa51), the same hooks with
      breakup_outridebase alone (150 frames): it started again every 1.93 s, before its area's 2 s, which
      never burned (not one hit).
    * No gap across a restart (the recipe of the round above): fire_short every 10.07 s, the gas main every
      10.27 s, the flames in every frame; the glow over the ground the same, frame by frame, as the round
      above's (its least 7.1 and 15.7). Once against main's b3da792: 0 of 105 frames differ, the 12 timed
      log lines main's.
    * Runs that overlap (`--edit BF_TEST_HELP=0 BF_TEST_FREECAM=0.3,0,4,2,0,-8`, x_spore and
      breakup_outridebase with Stays, 330 frames): x_spore starts again every 2.00 s, and as its smoke
      outlives a run, several runs' smoke is out at once: at 20 s the cloud is far thicker than the first
      run's at 2 s. A look for the product owner to judge.
    * `cargo test`: 183 in the library (181 run, 2 ignored) and 1242 in the bin (1241 run, 1 ignored;
      play_effects.rs `a_holder_is_held_while_its_last_start_runs`: held by its own area, shake or waiting
      sound, not by another holder's or an unheld one). `cargo build --bins`: no errors or warnings.
  * The product owner's two-run cap (`Staying::old`, one earlier run at most; the slot-2 build, the same
    recipes as above):
    * x_spore and breakup_outridebase (the overlap recipe, 330 frames, every 15th): x_spore starts again
      2.00 s, then 14.60 s, then 2.00 s after; at 20 s its smoke is the puffs of its last two runs, about a
      blast's, where the round above's build showed one cloud over half the view; between the pairs it thins
      but is never gone. breakup_outridebase runs 3.07 s and 3.33 s apart in turn.
    * The others: pshield, exp-gascan and splash_med every 2.00 s; the pylon flash every 2.53 s; exp_hbomb and
      the Orbital Beam every 3.00 s; fire_short every 10.07 s and the gas main every 10.27 s, their glow
      over the ground frame for frame the round above's (no dark frame); the Air Strike's blast 2.40 s and
      2.73 s apart in turn, the Molotov cloud 3.00 s and 4.07 s.
    * They hurt every run: Tex 20 m from breakup_outridebase 7.5 HP from each (7 of 7); in the Molotov cloud
      38.8 HP from each run he stood in (5 of 5), 1000 -> 805.8 by 20 s.
    * Once against main's b3da792: 0 of 105 frames differ, the 12 timed log lines main's. `cargo test`: 183
      in the library (181 run, 2 ignored) and 1242 in the bin (1241 run, 1 ignored). `cargo build --bins`:
      no errors or warnings.

* **The fog** (#699, "The fog" above; `BF_MUTE=1 BF_BACKGROUND=1 BF_TOOLS_LOG=1 BF_MAPS_DIR=<a scratch folder>`, the
  slot-4 build against main's b3da792, frames looked at):
  * Nothing else changed (`tools/capture_diff.py frames` against main's build, the same hooks, 45 frames each):
    `--test BF_MAP=flat BF_TEST_GOTO=0,0,0,-40`, `--test BF_MAP=sdm_e34`, `--test BF_MAP=m14_c`, `--edit
    BF_MAP=flat` and `BF_MAP=e05` (no test session), and an older file, CREATE LEVEL's 192 m map saved without a
    fog and loaded at the start (`--test BF_TEST_MAP_FILE=... BF_TEST_GOTO=0,0,0,-60`, 60 frames): 0 frames
    differ in each.
  * Off (`--test BF_MAP=flat BF_TEST_GOTO=0,0,0,-40 BF_EDITOR_FOG=0,off`): the checker runs sharp to the floor's
    edge under the black sky, the pillars clear, where the floor's own fog fades it into grey-blue past 25 m.
  * Out to 500 m on a created map (CREATE LEVEL's 192 m ground of sdm_e40, made from the menu,
    `BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;a@2.5;a@3.5;right@4.5;right@5.0;a@6.5"`, saved with `BF_EDITOR_SAVE`
    and loaded with `BF_TEST_MAP_FILE`): from 70 m up and 120 m back (`--edit BF_TEST_FREECAM=0.5,0,70,120,0,-35`)
    its own fog hides the whole ground in grey-blue and `BF_EDITOR_FOG=0,end,500` ("Fog: #788ca8, 25 to 500 m")
    shows it all, texture to its edges; at eye level (`--test BF_TEST_GOTO=0,0,0,-60`) the band at the horizon
    goes from grey-blue to the ground's own colour.
  * As m14_c (`BF_EDITOR_FOG=0,as,m14_c`): "Fog as m14_c: #010418, 100 to 700 m", the flat floor's far half
    darkening toward navy past 100 m. On m14_c itself (`--test BF_MAP=m14_c`) the same hook leaves the camera's
    fog as `setup` made it (no "camera's fog" line): against main's build only the message's box differs (x 455 to
    826, y 438 to 461, frames 0 to 28), so a level's fog read for the preset (`Level::fog_of`) is the one its
    load gives, to the bit.
  * Saved and loaded: the map with m14_c's fog saved (`BF_EDITOR_SAVE="1,Fog m14"`: its `fog` after `music`, `{
    "on": true, "colour": [0.003921569, 0.015686275, 0.09411765], "start": 100, "end": 700 }`) and loaded at the
    start (`--test BF_TEST_MAP_FILE=<it> BF_TEST_GOTO=0,0,0,-40`, 45 frames): against the run that set it by the
    hook, only the message's box differs ("Loaded map" against "Fog as m14_c"), from frame 0.
  * The view (`--edit BF_MAP=flat BF_TEST_FREECAM=0.2,0,6,30,0,-10 BF_EDITOR_FOG=0.5,view BF_EDITOR_ROW=2,6
    BF_EDITOR_OPTION="3,11;3.5,11;4,0;5,0;6,1"`, 120 frames): the 14 rows and "(listing the levels' fogs...)"
    first, 67 once the list is in (1.4 s); End farther twice (25 to 100, then 120 m), Fog: on pressed (off), the
    row Night blue taken once the list was in (`BF_EDITOR_ROW` waits for it: "row 6 of 67 shown: Night blue
    (colours)", the fog on again, #010418 from 25 to 120 m, the floor's distance navy), off again, then Back: the
    sky list with "fog: #010418, 25 to 120 m (off)" over its Fog... button. Esc and Backspace (`BF_TEST_KEYS="1.5,esc;3.5,backspace"` with the view opened at
    0.5 and 2.5 s) each turn it back to the skies with the tool still open and the session kept. On e05
    (`--edit BF_MAP=e05 BF_EDITOR_FOG="0.5,view;3,end,+"`) its own row "1-350 m" and the note "#627588, 1 to
    350 m (this map's own)", then 1 to 400 m.
  * Grey and Dark (`--test BF_MAP=flat BF_TEST_GOTO=0,0,0,-40 BF_EDITOR_FOG=0,palette,grey`, then `palette,dark`,
    45 frames, frame 40 beside the test map's own): "Fog Grey: #627588, 25 to 90 m", the floor's distance a
    plain grey, a shade darker and less blue than the test map's own; "Fog Dark: #040302, 25 to 90 m", the
    floor going to near-black by 90 m and meeting the black over the horizon without a seam. With a level's sky
    chosen (`BF_TEST_SKY=0.2,sdm_e34` and Dark) the ground still went black but the sky stayed bright behind it:
    sdm_e34's beige background band over the black horizon (the fog isn't drawn on the sky; round 2's band
    over the horizon, below, is for this). In the view
    (`--edit BF_MAP=flat BF_TEST_FREECAM=0.2,0,6,30,0,-10 BF_EDITOR_FOG=0.5,view BF_EDITOR_ROW="2,2;7,3"`, 150
    frames) the rows Grey "#627588, e05's" and Dark "#040302, mp6's" under the sky's level's, each taken in turn
    ("Fog: #627588, 25 to 90 m", then "Fog: #040302, 25 to 90 m"): the distance grey, then black.
  * A level switch (`--test BF_MAP=flat BF_EDITOR_FOG=0,off BF_TEST_LEVEL=1,sdm_e34`): sdm_e34 starts with its
    own fog, the camera untouched.
  * `cargo test`: 180 in the library (2 more ignored) and 1244 in the bin (1 more ignored): play_editor_fog.rs's
    six (the test floor's fog to the bit, the distances' steps and the start kept nearer than the end, the
    channels' 255ths, the JSON's round trip and refusals, the hook's words: Grey, Dark and the rest by place
    and by name) and play_editor_maps.rs's
    `the_fog_is_saved_and_an_older_file_has_none`; `a_map_round_trips` has a fog now. `cargo build --bins`: no
    errors or warnings.
  * **Round 2** (the review's: Off blanked the world on a live run, and the product owner's band over the
    horizon; the slot-4 build rebased on main's 9a0224a, against main's build of it; frames looked at):
    * **Off keeps the camera's fog** (`BF_DETERMINISTIC=0`, pipelines built on worker threads as a live run
      builds them; `BF_EDITOR_FOG="3,off;6,on;9,off;11,on"`, 180 frames, each frame's mean and share of near-black
      pixels over the view's middle): m14_c in edit mode and in play and the flat map in edit mode, no frame
      black or showing the sky alone at any toggle, where round 1's build went black on m14_c at frame 46 and
      showed its sky alone to 69. On the flat map the far floor clears and fogs again in the frame each toggle
      lands (the mean 84.1 to 80.4 and back); m14_c starts in a tunnel nearer than its fog's 100 m, where the
      toggles change nothing on screen (the play run's first nine dark frames are the start's fade-in). A map
      file saved on m14_c with its fog off (`BF_EDITOR_FOG=0.5,off BF_EDITOR_SAVE="1,M14 off"`: its `fog` `{ "on":
      false, "colour": [0.003921569, 0.015686275, 0.09411765], "start": 100, "end": 700 }`, m14_c's own distances,
      not the never-reaching ones the camera is given) and loaded at the
      start (`BF_TEST_MAP_FILE`: "the camera's fog is now off (a fog that never reaches)" at its first frame), then
      on at 4 s, off at 7, on at 9: no blank frame either.
    * **The band over the horizon**, frame 40 against round 1's build with the same hooks: Dark under sdm_e34's
      sky on the flat map, in play (`--test BF_TEST_GOTO=0,0,0,-40 BF_EDITOR_FOG=0,palette,dark
      BF_TEST_SKY=0.2,sdm_e34`) and from the edit camera 4 m up (`--edit BF_TEST_FREECAM=0.2,0,4,30,0,-4`): the
      beige band from the floor's edge to 3.3 degrees up is gone, the black running from the ground up into the
      panorama's foot and out by 10 degrees, no line where they meet; Grey the same in grey, a haze over the
      panorama's foot. Grey on the flat map with no sky (black): the hard line between the grey floor and the
      black is a grey band fading up into it. On sdm_e34 itself with Dark, 80 m up over its edge
      (`BF_TEST_FREECAM=0.2,3.7,80,37.8,0,-12`): the void past the map, beige before (the sky's background), is
      black, fading into the panorama. e05 in play with Dark: its horizon and the sky's foot darkened (the smoke
      over the arch, not in round 1's frame, is main's since #691: e05 in play matches main's build). With
      nothing set (the sky picked, the map's own fog) there's no band: against main, the frames match but the
      two where the sky's thread comes in, 2 frames apart (a thread's timing, testtools/captures.md).
    * **Live** (`BF_DETERMINISTIC=0`, the flat map under sdm_e34's sky, `BF_EDITOR_FOG="3,palette,dark;6,palette,
      grey;9,own;11,palette,dark"`): the frame Dark lands (46) the ground goes dark with the beige still over
      it, the band showing the frame after (its pipeline built); Grey, the map's own (the band hidden) and Dark
      again each show in the frame they land; no frame blank.
    * **Tuned by eye** (a hook for it in a build not kept): solid to 0.5 or 1.5 degrees, fading to 8, 10 or 12,
      left a brown line under Dark and a pale one under Grey where sdm_e34's background meets its panorama;
      solid to 3, fading to 10, left none.
    * **The status bar** (`--edit BF_MAP=flat BF_EDITOR_FOG="0.5,view;4,view,off"`): "Fog: this map's own" with
      "a row: take it   Esc: the skies" while the view shows, "Sky: ..." again once it's turned back.
    * **The start's farther step at the far end** (`BF_EDITOR_FOG="0.5,end,2000;0.7,start,1500;0.9,start,+;1.1,
      end,+"`): "The fog starts as far as it can", then "The fog ends as far as it can".
    * **Nothing else changed** (`tools/capture_diff.py frames` against main's build, the same hooks): round 1's
      set (`--test` on flat, sdm_e34 and m14_c, `--edit` on flat, e05 without a test session, the older 192 m
      file loaded) and e05 in play: 0 frames differ in each.
    * `cargo test`: 181 in the library (2 more ignored) and 1266 in the bin (1 more ignored): play_editor_fog.rs's
      nine (round 1's six, `a_fog_that_is_off_never_reaches`, `the_band_is_for_a_fog_set_that_isnt_the_maps_own`
      and `the_band_fades_over_the_horizon`). `cargo build --bins`: no errors or warnings.
  * Not checked by a capture: a new session from the front end starting with its map's own fog again (the
    session's hooks run again on its first map, so a recipe can't set one in the first session alone); the
    decals' fade (`fog_at` reads the camera's fog each frame, as before); the band under the skies of levels
    other than sdm_e34 and e05, and where a solid sky layer keeps it short of the fog's end (mp2, e01 and
    sdm_e01 with a fog ending past 1.5 or 2.3 km).
* **Vehicles** (#662, "Vehicles" above; `BF_MUTE=1 BF_BACKGROUND=1 BF_TOOLS_LOG=1 BF_VEHICLE_LOG=1 BF_MAPS_DIR=<a scratch
  folder>`, the slot-3 build, frames looked at). What play does with it (the ride, the sounds, the damage and the wreck, the
  blocker, the mates, the edge) is on [play/vehicles.md](play/vehicles.md), "A hummer the map editor puts down"; here, the
  editor's side.
  * Move, turn, delete, undo (`--edit BF_TEST_PLACE=1.0,hummer,0,-8,0
    BF_EDITOR_EDIT="1.5,select,placed:1;2.0,moveto,6,-8;2.5,turn,90;3.0,delete;3.5,undo" BF_TEST_PLAY=4.5,start
    BF_TEST_VEHICLE_ENTER=8.5,vehicle:1 BF_TEST_DRIVE=9.5,1,0`, 180 frames): "Moved Hummer: 6.00, -1.05, -8.00 turned 0 deg",
    "Turned Hummer: ... turned 90 deg", "placement 1 taken off the map" ("Nothing placed" on the bar, the hummer gone),
    "Undid the deletion": made again as `vehicle:1` at (6, -8) turned 90, which Tex got into ("the hummer's front is yaw 90.0")
    and drove.
  * Copy, paste, duplicate (`--edit BF_MAP=sdm_e10 BF_EDITOR_EDIT="0.5,select,fv_hummer_0;0.8,copy;1.0,paste,57.6,-31.5;1.6,duplicate"
    BF_TEST_PLAY=2.5,start BF_TEST_VEHICLE_ENTER=3.5,vehicle:1 BF_TEST_DRIVE=4.5,0.6,0`): "Selected Hummer (level object 131,
    h_e48c8f5d)", the rows "level: vehicles 1"; "Pasted object Hummer (Vehicle(4129610122))" at [57.60, 27.70, -31.50] (the
    garage's roof: a paste's floor is found from 50 m over the controlled character); "Duplicated Hummer" at [50.60, 27.96,
    -31.50], 7 m off, as `vehicle:1`, driven off the roof. The first build put the duplicate 1 m off, inside the first, and the
    driven one climbed onto it: hence `Things::clearance`.
  * Saved and loaded: run A (`--edit BF_TEST_PLACE=1.0,hummer,3,-8,45 BF_TEST_PLAY=2.0,start BF_TEST_VEHICLE_ENTER=3.0,vehicle:0
    BF_TEST_DRIVE=3.5,1,0 BF_EDITOR_SAVE=6.5,t662a`, 120 frames) drove it off and saved in play: `"object": "vehicle"`, `"type":
    "h_f624d98a"`, `"at": [3, -1.05, -8]`, `"yaw": 0.7853982`, where it was put. Run B (`BF_TEST_MAP_FILE=<t662a.json>
    BF_EDITOR_SAVE=2.0,t662b BF_TEST_VEHICLE_ENTER=3.0,vehicle:0 BF_TEST_DRIVE=3.5,1,0`): "1 of 1 placed things made", the hummer
    entered ("the hummer's front is yaw 45.0") and driven, and t662b.json the same as t662a.json but for the name. Run C (`--edit`,
    a hummer put at (-6, -8), then `BF_EDITOR_LOAD=2.0,t662a`): "Loaded map "t662a"", the one hummer at (3, -8) turned 45, the
    first gone with the map it was put on.
  * `cargo test` on main 9a0224a: 182 library tests and 1263 of the demo's pass, the new ones among them
    (`a_hummer_round_trips_as_a_vehicle`, play_testtools.rs `the_hummer_is_an_entry_of_its_own_that_drops`,
    play_placed_vehicles.rs's three, play_editor_edge.rs `a_rider_thrown_over_the_edge_falls_and_dies` and
    `a_hummer_gone_over_the_edge_takes_its_riders_down`, arena.rs `a_placed_vehicle_has_its_blocker`). `cargo build --bins`:
    no errors or warnings.

* **Ships** (#1016, "Ships" above; `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_TOOLS_LOG=1`, `BF_MAPS_DIR` and `BF_SAVES_DIR` scratch
  folders, the slot-3 build, frames looked at; `--edit BF_MAP=flat BF_EDITOR_FOG=0.1,off` where nothing else is said). What the ships
  themselves were checked with is on their pages; here is the editor's side.
  * **Move, turn, copy, paste, duplicate, delete, undo, redo** (`BF_TEST_PLACE="0.5,phoenix,0,-30,0;0.5,atlas,60,-30,180"
    BF_EDITOR_EDIT="1.5,select,placed:1;1.7,move,-20,10;2.7,turn,90;3.7,copy;3.9,paste,-60,-40;4.9,duplicate;5.9,delete;6.7,undo;7.5,select,placed:2;7.7,delete;8.5,undo;9.3,undo;10.0,redo;10.8,undo,20;11.8,redo,20"`,
    198 frames, seen from above): each ship is drawn where its line of the log has it. The arena's count of triangles goes up by a
    ship's own with each one that comes (13,240 a Phoenix, 23,692 an Atlas, counted anew since the Phoenix has its guns) and down by as many
    with each that goes, stays as it is through a move and a turn, and ends at the 39,720 of the three Phoenixes that are left after the last
    redo. By the mouse (`BF_EDITOR_DRAG`) the ship goes with the pointer and stands anew once it is let go of.
  * **The guns, the engines and the wreck of placed ships** (a map made with CREATE LEVEL, 200 m square, its ground a slope of 2 degrees, two
    Phoenixes and an Atlas in its file). Parked, the guns turned (`BF_TEST_SHIP_TURRET=40,-25`): nothing of the jets is seen, and Tex's shots
    from 11 m in front of the second one end on its guns. Hovering (`BF_TEST_SHIP_STATE=0.1,0,6`), in edit mode and in play: each Phoenix has
    its flames and its dust under it, the Atlas none. One moved 45 m, one copied and pasted, one deleted, that undone and the pasting too
    (`BF_EDITOR_EDIT="6.0,select,placed:1;6.3,moveto,-40,35;8.0,select,placed:2;8.2,copy;8.4,paste,0,45;10.0,select,placed:2;10.2,delete;12.0,undo;13.5,undo"`):
    the jets are at once where each ship is, and nowhere else. All three deleted while they hover, then `BF_TEST_PLAY=6.0,start`: from the play's first frame
    on no picture differs from those of the same map without a ship. `BF_TEST_SHIP_WRECK=6,1`: the wreck lies on the slope where the first one was, the
    second goes on hovering as before. The ship of `BF_PHOENIX` beside the build of its own branch, parked with its guns turned, hovering and brought
    down: the same but for 3 dots and for the dust, whose puffs come at other places.
  * **Nothing is left of one** (`BF_MAP=sdm_e40 BF_START=6 --edit`: a Phoenix put by the start and deleted, an Atlas on the same spot and
    deleted, then `BF_TEST_PLAY=6.0,start` with shots and a jump there): from the play's first frame on (88 of them) no picture differs from
    those of a run in which no ship was put there.
  * **Saved and loaded**: a map file with a Phoenix, an Atlas, three people and two things in their rooms and one far off, loaded in edit
    mode and in play and saved again: all eight to a centimetre where they were. The same on a made map whose ground is a plateau 6 m high
    there. With four ships in the file, two of each, then sdm_e34 and the file again in the same run (`BF_TEST_LEVEL=3.0,sdm_e34
    BF_TEST_ON_MAP=2 BF_EDITOR_LOAD=3.0,four`): the same places and the same counts (67,128 triangles in the arena before the Phoenix had its guns, 422 meshes, 322 level
    materials), and between the maps no level material left.
  * **The ground**: 8 m raised under a Phoenix and more beside it, it leans 25 degrees; an Atlas moved to the hill's foot and beside it
    stands level; both undone. On ground too steep for them the panel says so before the click, the status bar after it and the
    selection's notes as long as one is selected ("too steep: it leans 24 degrees, 6 at most"). On mp6's landing pad (h_0a1bba03) a Phoenix
    stands on the deck, one leg 0.6 m over the ground beside it, which is said; with the pad deleted it stays in the air, as other placed
    things do. The hooks' ships, which stand before a made map's own ground is there, stand on that 20 frames later (6 m higher on the
    plateau).
  * **What is in a ship that is moved** stays where it is, and the undo brings the ship back round it.
  * **The light**: with Night on the lighting page (`BF_EDITOR_LIGHTING="3.0,night;5.0,own"`) the hulls go dark in the same frame as the
    ground, and are as bright as before again in the frame the ground is.
  * **Its lamps go with it** (`--edit BF_MAP=sdm_e40 BF_START=6 BF_EDITOR_LIGHTING=0.2,night BF_TEST_PLACE=0.5,phoenix,-8,148,180
    BF_TEST_SCENERY_PLACE="0.8,sdm_e34:h_f5270370,-30,120,0;13.0,sdm_e34:h_1b908804,-8,146,0;13.0,sdm_e34:h_1b908804,-9.5,151,0;13.0,sdm_e34:h_e4c13302,-14,148,90"
    BF_TEST_PLAY=15.0,start BF_VIEW_AT=5,35,137,130,-4`: a rock, the first piece built, while the ship stands there; the ship deleted at 11.5 s,
    or dragged 52 m off by the mouse; two masts and a tower where its rooms were). In the build before, the pieces' one light buffer had the ship's
    lamps in it, and the tower shone where the cabin had been: 108,000 of a picture's 921,600 dots were others than without the ship, by up to 79
    of 255. Now none is, deleted or dragged. The light tool copies none of a ship's lamps (`BF_EDITOR_LIGHT=3.0,lamps,-8,148,60` beside it: 11 before).
    The people are lit as they were: 200 pictures of a walk through each ship at that place are the same in both builds, and so is Tex, put down by F5 in
    a Phoenix that had been moved. On e34, which has no lamp of its own, Hawk stands in the cabin at Night as the ship is deleted: she is dark
    from then on, where the build before left the cabin's light on her.
  * **The ships of the hooks** (`BF_PHOENIX`, `BF_TROOP_SHIP`), which stand by the same code now, against the builds of their own branches, 200 pictures
    each of a walk through one on the flat floor: 27 of the Phoenix's differ, in 1 to 17 dots each by 70 of 255 at most, and 12 of the Atlas's, in 1 or
    2 dots by 51. Tex is at the same places at the same times: in the state logs nothing differs but the entities' numbers, the order in which the
    meshes are drawn and the parts that a ship itself is made of.
  * **Without some archives** (a data folder without e06, e40, e10 and sdm_e10): "Can't place the Phoenix: can't read e06.tgz", "Can't place
    the Atlas: can't read sdm_e10.tgz"; a map file with both is loaded without them, says so, and has them again when it is saved. Without
    e34 alone the Phoenix goes without its generator.
  * **In version 0.2.1** the same file is loaded without the ships ("a thing of a kind this demo doesn't know ("model") (skipped)") and saved
    with their entries word for word. The people who were in them are on the ground there, and in that save.
  * **A placed ship beside the hook's** (`--test`, a map file with two of each kind, `BF_TEST_SHIP_WALK` in the first): the Phoenix's 22
    places (15.73 s, and in first person) and the Atlas's 60 (42.80 s) are reached at the same times and places as in the hook's ship that
    stands alone, with as many frames with a wall before the camera; 144 shots in the one and 120 in the other hit within 6 cm of where they
    do there, and 32 Frags go off at the same places. The second of each kind, turned by 115 degrees, is walked through in the same time.
  * **On made maps** (copies of the product owner's, `BF_TEST_MAP_FILE=<the copy> BF_TEST_PLACE=5.0,atlas,-25,200,0;5.6,phoenix,-46,149,20`;
    pictures in `todo/1016-placed-ships/`): on Long Array the Atlas stands level on the landing pad of a base, its feet within 0.1 m of
    it, and a Phoenix on the ground in front, its feet within 0.2 m; on Temple Bay a Phoenix on a hill, on Shrike Landing both in a
    valley, leaning 1 degree. On the temple in the middle of Temple Bay, which is too small for them, they lean 37 and 30 degrees, and that
    is said.
  * **Without a ship**: sdm_e40 and the flat floor, and e06, e40, sdm_e10 and e10 by the game's own wreck and troop ship, 90 frames each,
    against the build before it: no picture differs, and in the state logs nothing but the entities' numbers, which are others in two runs
    of one build too. The schedules (`BF_SCHEDULE_DUMP=1`; the flat floor, the editor on it and sdm_e40) have one more, `ShipsUpdate`, with
    this ticket's systems, 792 in 38 for 781 in 37; the others are in the order they were in.
  * **Times** (no capture, `BF_FRAME_TIME_LOG=1 BF_TEST_SETTINGS=vsync=false`, other builds and games running beside it): the main thread's middle
    frame is 4.8 ms. The frame in which a first Phoenix comes to stand takes 9.7 ms, 0.14 s after it was asked for; the second one's 12.7. A
    first Atlas's takes 16.7 ms, 0.40 s after; the second one's 31.7. A deletion takes 12.6 ms, its undo 26.1, and a turned Phoenix 29.2 as
    it stands anew. Longer frames came in that run too with nothing going on, and in one without a ship. With twelve ships on the map, six
    of each kind, the middle frame is as long as with none (7.0 and 7.9 ms with the drawing, what else ran on the PC being the difference).
  * `cargo test`: 396 library tests (6 more ignored) and 1,955 of bf_play's (4 more ignored) pass, for the lamps `a_ships_lamps_go_with_it` and
    `the_ships_lamps_light_a_body_beside_the_levels` among them. `cargo build --bins`: no errors or warnings.
* **Map lighting** (#704, "Map lighting" above), captures at 15 fps (`BF_MUTE=1 BF_BACKGROUND=1 BF_TOOLS_LOG=1`, the
  maps folder a scratch one, the slot-5 build), frames looked at. No footage: the game has no editor, so the
  checks are the levels' own lighting and m14_a's tunnel.
  * **The page** (`--edit BF_MAP=m14_a BF_EDITOR_TOOL=0.5,sky BF_EDITOR_OPTION="1.0,1;2.5,1;3.0,11"
    BF_EDITOR_ROW=2.0,1`, 60 frames; run as `1.0,0` in round 1, before #699's `Fog...` took the sky menu's first
    button): the sky menu's last button `Map lighting: sun, fill, ambient` opens the
    page, titled `MAP LIGHTING   (Y: the sky / Esc: close)` with the toolbar's Sky entry lit; 56 rows (`This
    map's own (m14_a)`, `Night`, `Day (the test map's)`, the 53 levels under the level list's groups), its own
    row picked and its note `Now: this map's own; the lamps add on top`, `Sun lilac x0.87, from 23 deg, 33 deg
    up`, `Fill #ff33ec x0.47, ambient #b158ff x0.20` (m14_a's outdoor pair and object ambient), the 12 buttons
    and the hint "a row: that lighting   buttons: sun, fill, ambient"; Night's row darkens the scene ("now
    Night: 2 light buffers, 2 terrain layers"), Sun + makes the moon x0.30 and Back to the sky shows the sky
    menu again, the map still at Night. On the test map (`--edit BF_EDITOR_LIGHTING=0.5,open
    BF_TEST_KEYS="1.0,y;1.5,y;2.0,y;2.5,esc"`): Y goes from the page to the sky menu, Y again closes it, Y opens
    it, Esc closes it; and Esc on the page closes it (`BF_TEST_KEYS=1.0,esc`: the editor's help in its place).
  * **Night with the light tool's lanterns, against m14_a's tunnel**: the test map (`--test
    BF_TEST_GOTO=0,-6,0,-5.5 BF_EDITOR_LIGHTING=0.1,night BF_EDITOR_LIGHT="0.1,row,9;0.1,range,6;0.1,place,-5,3;
    0.1,place,5,3;0.1,place,0,12"`, 40 frames) goes dark blue, three Fire orange pools on the floor, Tex and the
    rack dark: the floor outside the pools at luma 7.7 to 9.1 of 255 (frame 39), 37 in a pool. m14_a's tunnel
    (`BF_MAP=m14_a BF_TEST_GOTO=-190,-88,-190,-88,14`, main's build, frame 39) has its walls at 1.2 to 3.7: Night
    is a night whose ground can be seen (`NIGHT_SHARE`, the demo's choice), and the page's values go darker. At
    `night;0.1,sun,0.1;0.1,fill,0.05;0.1,ambient,0.02` with e01's night sky (`BF_TEST_SKY=0.1,e01`, 45 frames)
    the floor outside the pools is 2.2 to 2.6 (m14_a's tunnel's) and 25 to 32 in them: a lantern lights its pool
    and nothing past it. The test map's pale blue fog keeps its horizon light (#699's).
  * **A level at Night** (`--test BF_MAP=sdm_e34 BF_EDITOR_LIGHTING=0.1,night`, 45 frames): "now Night: 2 light
    buffers, 4 terrain layers"; the hills, the grass, the squad and the drums dark, the sky its own (a day
    sky). Edit mode to play (`--edit BF_MAP=sdm_e34 BF_EDITOR_LIGHTING=0.5,night BF_TEST_PLAY=1.5`): the play
    from there is at Night. A scenery piece placed at the crosshair (`BF_TEST_SCENERY_PLACE=0.5,sdm_e34:h_ebace085`, an
    e34 bunker's roof built at 2.4 s) with Night set before it ("Night put in 1 more light buffers") and after
    it (`2.2,night`: "now Night: 3 light buffers") is the same picture from frame 35 (only the message and a
    few pixels on the roof's edge differ); the roof's underside, lit by Night's fill from below, goes from luma
    51 to 35 and bluer, the rock round it from 61 to 3. On the test map in edit mode (`--edit
    BF_TEST_FREECAM=0.1,0,6,14,0,-25 BF_EDITOR_GROUND=0.2,new,32 BF_TEST_PLACE="0.5,supply crate,-3,4,0"
    BF_TEST_NPC="0.5,brutus,enemy,dummy,0,6"`) the editor's ground, the crate, the NPC and the pillars go dark
    with the floor.
  * **The map's own again** (`--test BF_MAP=sdm_e34 BF_EDITOR_LIGHTING="0.1,night;1.0,own"`): from frame 15 on
    the same picture as the run without the hook (`tools/capture_diff.py frames`: only the message line
    differs): its lights, ambient, light buffers and terrain put back as the level made them. mp2, which has
    no outdoor pair (`--test BF_MAP=mp2`): Night makes its two lights ("now Night: 2 light buffers, 0 terrain
    layers"), Tex dark blue in its lamp-lit tube, the walls lit from inside as before; its own again is the
    run without the hook from frame 15 on, the two lights gone.
  * **As a level**: the test map as sdm_e34 (`BF_EDITOR_LIGHTING=0.1,level,sdm_e34`: "as sdm_e34 (reading its
    level file...)", read in the same frame in a capture, a bright day with sdm_e34's cool white sun); sdm_e34
    as m14_a (`0.1,level,m14_a`: m14_a's lilac sun, its magenta fill from below and its violet ambient over
    sdm_e34's hills). sdm_e34 as itself (`--test BF_MAP=sdm_e34 BF_EDITOR_LIGHTING=0.1,level,sdm_e34`, its
    level file read again by level.rs `lighting_of`) is the run without the hook but the message line and 2 to
    6 pixels a frame off by 1 of 255 (its colours split into a hue and a brightness and multiplied back).
  * **Saved and loaded**: the test map at Night (`0.1,night;0.2,sun,0.3;0.2,turn,200`, the three lanterns,
    `BF_EDITOR_SAVE=0.6,night704`) writes `"lighting": { "from": "night", "sun": { "colour": [0.41935533,
    0.5483873, 1], "brightness": 0.3, "toward": [-0.24498929, 0.6977917, -0.6731025] }, ... }` after `level`;
    loaded in a fresh session (`BF_TEST_MAP_FILE`: "now Night" at t 0.00) it draws the same picture as the map
    it was saved from from frame 3 on (only the message line differs). sdm_e34 as m14_a saved and loaded the
    same (`"from": "level:m14_a"`, the same picture but the message line).
  * **An older file**: a map saved by main's build (b3da792: the three lanterns, `BF_EDITOR_SAVE=0.5,old704`, no
    `lighting`) loaded by main's build and by this one (`BF_TEST_MAP_FILE`, 45 frames): 0 frames differ. Saved
    again by this one (`BF_EDITOR_SAVE=1,old704b`) it's the same file but its name: no `lighting` written.
  * **Nothing else changed** (`tools/capture_diff.py frames` against main's b3da792, the same hooks): the test
    map (`--test BF_TEST_GOTO=0,-6,0,-5.5`, 40 frames), sdm_e34 in play (`BF_MAP=sdm_e34`, 45) and in a test
    session (`--test BF_MAP=sdm_e34`, 45), m14_a and m01_a in play (45 each), mp2 in a test session (45), the
    editor with the light tool open (`--edit BF_EDITOR_TOOL=0.5,lights`, 40): 0 frames differ in each.
  * `cargo test`: 181 pass in the library (2 ignored), among them `an_outdoor_pair_takes_only_its_bytes`
    (level_scene.rs: only the outdoor pair's 64 bytes change, laid out as `light_buffer`'s), and 1243 in the
    bin (1 ignored), among them play_editor_lighting.rs's six (a lighting round trips through the map file to
    the bit with a member it doesn't know kept, bad ones refused; the presets; the steps; the terrain's factor;
    the hooks' words; the note and the buttons fit the panel) and play_editor_maps.rs's round trip with a
    `lighting`. `cargo build --bins`: no errors or warnings.
  * **Round 2** (the review's: a level's light a hair over 1 refused when loaded, the shadow under Night or Day,
    a click from the frame the page closed, the ground after the Vengar view, #705's members, a level read
    twice; the slot-5 build merged with main's 9299f40, #699's fog, then f04b2e4, #662's hummer, against main's
    builds of them and round 1's; frames looked at):
    * **mp7's sun** (`--edit BF_MAP=mp7 BF_EDITOR_LIGHTING=0.5,open BF_EDITOR_OPTION=1.0,5
      BF_EDITOR_SAVE=1.5,mp7amb`: Ambient + on its own lighting, saved, then `BF_TEST_MAP_FILE`): round 1's
      build wrote the sun's `"brightness": 1.0000082` and refused it when loaded ("the lighting: its sun's
      brightness 1.0000082 isn't from 0 to 1 (left out)"); this one writes 1 and `"edited": true` and loads it
      ("now this map's own, edited"), and reads round 1's file with the sun at 1 (the two loads differ in the
      message's box alone). `level,mp7` on mp7 saved (`"from": "level:mp7"`, the sun at 1, the ambient
      0.019608) and loaded: "now as mp7".
    * **The shadow** (`--test BF_MAP=m14_c BF_EDITOR_LIGHTING="0.1,day;1.0,own"`, and mp6 with `night`): "the
      characters' shadow now cast by the sun (slot 0)", then "... by the fill (slot 1)" at its own. At Day on
      m14_c, against round 1's build, only Tex and the tube's floor to his right differ: his shadow on the floor,
      from the sun now. Back at its own, each is the run without the hook from frame 15 on but the message. On
      mp6 only Tex's own shading changes: its terrain is drawn by its baked light and takes no shadow.
    * **A click from the frame the page closed** (`--edit BF_EDITOR_LIGHTING="0.5,open;2.0,open"
      BF_EDITOR_ROW=1.0,1 BF_TEST_KEYS=1.0,esc`: Night's row clicked in the frame Esc closes the page): round 1's
      build put the map at Night when the page opened again (2.13 s); this one doesn't.
    * **Night during the Vengar view** (`--test BF_MAP=sdm_e34 BF_CHARACTER=brutus BF_TEST_SKILL=0.5,2.5
      BF_EDITOR_LIGHTING=1.0,night`, the view on from 0.6 to 2.6 s, 75 frames): after the view, round 1's build
      left the hills in their own light round a dark Brutus (frame 70 against the run without the view: a mean
      of 30.5 of 255). This one sets Night as the view goes off ("now Night: 2 light buffers, 4 terrain layers"
      at 2.60), and from frame 47, the view's fade done, its frames are the run without the view's but the HUD's
      skill bar (x 270-530, y 93-101: the energy the view spent).
    * **#705's members**: a map file at Night with an `indoor` member it doesn't read
      (`BF_EDITOR_LIGHTING="0.5,day;0.7,own" BF_EDITOR_SAVE=1.0,kept704b`) is saved as `{ "from": "own", "indoor":
      { ... } }` and loads again with no line. One with its sun at 1.5: "the lighting: its sun's brightness 1.5
      isn't from 0 to 1 (left out)", and saved again it's written back as it was.
    * **A level asked twice in a frame** (`--test BF_MAP=sdm_e34 BF_EDITOR_LIGHTING="0.5,level,m14_a;0.5,level,
      m14_a"`): "as m14_a (reading its level file...)", "as m14_a (still reading its level file...)", one read:
      "now as m14_a: 2 light buffers, 4 terrain layers".
    * **Edited** (`--edit BF_EDITOR_LIGHTING="0.5,open;1.0,night" BF_EDITOR_OPTION=1.5,1`): Sun + after Night,
      the note `Now: Night, edited; the lamps add on top` over `Sun moon blue x0.30`.
    * **The sky menu with #699's fog** (`--edit BF_EDITOR_TOOL=0.5,sky`): its buttons `Fog...` and `Map
      lighting: sun, fill, ambient`; the second opens the page and Back to the sky shows the list of skies
      (`BF_EDITOR_OPTION="1.0,1;2.0,11"`). The page opened by its hook with the fog view on
      (`BF_EDITOR_FOG=1.0,view BF_EDITOR_LIGHTING=1.5,open BF_EDITOR_OPTION=2.5,11`): its Back lands on the list
      of skies, not the fog view. The fog view's own Back (`BF_EDITOR_FOG=1.0,view
      BF_EDITOR_OPTION="2.0,1;3.0,1"`) lands there too, and its second button then opens the page.
    * **#662's hummer** (`--edit BF_TEST_FREECAM=0.1,0,4,6,0,-12 BF_TEST_PLACE=0.5,hummer,0,-8,0`, 45 frames;
      on sdm_e34 where #662's recipe puts it, `BF_TEST_FREECAM=0.1,-35,46,60,0,-15
      BF_TEST_PLACE=1.0,hummer,-35,46.9,90`, 60): one put down goes dark at Night with the floor (on sdm_e34 with
      the tank it stands on: it's drawn by the level's light buffer), the same picture whether Night was set
      before it was put down or after (from the frame Night lands, only the status bar differs), and the map's
      own again is the run without the hook, but the status bar, from the frame after.
    * **Nothing else changed** (`tools/capture_diff.py frames` against main's 9299f40, the same hooks): round 1's
      set (the test map, sdm_e34 in play and in a test session, m14_a and m01_a in play, mp2 in a test session,
      the light tool open, round 1's older file), m14_c in a test session, #699's Dark fog on sdm_e34
      (`BF_EDITOR_FOG=0.2,palette,dark`) and the Vengar view there (brutus, `BF_TEST_SKILL=0.5,2.5`, 60
      frames): 0 frames differ in each of the 11. Merged with f04b2e4, against main's build of it: those 11 and
      #662's hummer put down, on the flat map and on sdm_e34 (the recipes above without the lighting, 45 and 60
      frames): 0 frames differ in each.
    * `cargo test` (merged with f04b2e4): 183 in the library (2 more ignored) and 1283 in the bin (1 more
      ignored): play_editor_lighting.rs's nine (round 1's six, with the slack, `edited` and the kept members in
      them; `a_level_light_over_1_is_held_to_1`, `kept_members_stay_whatever_is_picked` and
      `the_shadow_goes_to_the_sun`) and play_editor_maps.rs's `the_lighting_is_saved_and_one_not_read_is_kept`.
      `cargo build --bins`: no errors or warnings.
  * **Round 3** (the review's: a new EDITOR session's first map kept the last session's lighting; the slot-5
    build, against round 2's build and main's f04b2e4; frames looked at):
    * **Two sessions from the front end**, driven by `BF_MENU_PRESS`, `BF_TEST_BACK=90` (back to the editor's
      menu after 90 map frames) and `BF_MENU_FRAMES=1400`, 80 frames (the first session's 0 to 29, the second's
      30 to 79), with no lighting hook (a hook runs again on the second session's first map). The first session
      loads a map at Night from LOAD LEVEL, the second starts from the main menu's EDITOR. The maps, in each run's
      own maps folder: "A night 704" (the flat map at Night with three lamps), "B lit 704"
      (sdm_e34 as m14_a), "C night e34" (sdm_e34 at Night) and "D own e34" (sdm_e34, with no `lighting`):
      * TEST LEVEL after "A night 704" (`BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;a@2.5;down@3.5;a@4.5;a@5.5;
        b@20;b@21;a@22;down@23;down@23.5;down@24;a@25"`, with `BF_EDITOR_SAVE=1.5`): round 2's build opened the
        test map at Night (frames 30 to 79 dark) and its Ctrl+S wrote `"from": "night"` into "test map 1"; this
        one opens it at its own light and writes no `lighting`. Frames 0 to 29 are the same in the two builds.
      * LOAD LEVEL "B lit 704" after "A night 704" (`...;a@5.5;b@20;b@22;a@24;down@26;a@28;down@30;a@32`, with
        `BF_EDITOR_SAVE=1.5`): the file's lighting stays ("now as m14_a: 2 light buffers, 4 terrain layers" at
        0.00; sdm_e34 lit lilac), and its Ctrl+S keeps `"from": "level:m14_a"`. Round 2's build first put the
        carried Night in sdm_e34's light buffers ("Night put in 2 more light buffers"), then the file's lighting
        over it (both at 0.00): the frames are the same in the two builds.
      * IMPORT LEVEL after "C night e34" (`...;a@5.5;b@20;b@22;a@24;down@26;down@27;a@28;a@30`: sdm_e40, the
        list's first): round 2's build put the carried Night in sdm_e40's two light buffers and left the rest
        at its own (the water dark beside the lit shore: frames 30 to 79 differ from main's within x 0-605, y
        67-473); this one's frames 30 to 79 are main's.
      * LOAD LEVEL "D own e34" after "C night e34" (run B's presses; in this build's first run the A on EDITOR
        was lost as the main menu came in and the run ended on OPTIONS, so it was run again with them 3 s apart,
        `...;a@5.5;b@20;b@23;a@26;down@29;a@31;down@33;a@35`): frames 30 to 79 are main's. Round 2's build put
        the carried Night in the light buffers and then the map's own, and gives the same frames.
      * The second session's Ctrl+S (TEST LEVEL's, above) writes a file of its own, "test map 1", in both
        builds, and "A night 704" keeps what the first session saved: play_editor_maps.rs `forget` lets the
        last session's map file go as the front end opens (the review asked whether its `seen` kept it).
    * **Nothing else changed** (`tools/capture_diff.py frames` against main's f04b2e4, the same hooks): round 2's
      14 and a level switch in a test session (`--test BF_MAP=flat BF_TEST_LEVEL=1,sdm_e34`, 75 frames): 0
      frames differ in each. With Night set on the flat map before the switch (`BF_EDITOR_LIGHTING=0.2,night`),
      frames 3 to 15 differ (the flat map at Night) and sdm_e34's, 16 to 74, are main's.
    * `cargo test`: 183 in the library (2 more ignored) and 1284 in the bin (1 more ignored), with
      `each_map_starts_at_its_own_lighting` (Night, a kept member, the buffers set and a level being read on map
      1; started again as map 1, it's at its own with nothing held, and a map file's lighting loaded after is
      kept). A read let go as the next map starts isn't seen in a capture, which waits for a read in the frame
      it's asked: the test holds one. `cargo build --bins`: no errors or warnings.

* **Big grounds** (#693, "Big grounds" above; `BF_MUTE=1 BF_BACKGROUND=1 BF_TOOLS_LOG=1 BF_GROUND_LOG=1`, `BF_MAPS_DIR`
  a scratch folder, the slot-4 build against main's 829b89d, frames looked at):
  * **CREATE LEVEL at 1024 m** (`BF_MENU_PRESS="a@0.5;down@1.0;down@1.5;a@2.5;a@3.5;right@4.5;right@4.8;right@5.1;
    right@5.4;right@5.7;right@6.0;right@6.3;down@6.8;right@7.3;a@8.5" BF_MENU_FRAMES=700 BF_EDITOR_SAVE="2,Big 1024"`):
    the Map size row steps from 64 m to "1024 x 1024 m", between its arrows, the line under the rows "1024 m a
    side, its points 4 m apart"; "editor menu: CREATE LEVEL: the test map with a 1024 m ground of sdm_e40 layer 1
    (4 m apart)", "t 0.00: fog: the map's own fog is now #788ca8, 400 to 1500 m (its ground's size)", saved as a
    666 KB file. 512 m on the checker likewise (`...;right@5.7;down@6.2;left@6.7;a@8.0`): 2 m apart, 200 to 800 m,
    465 KB. The 1024 m map from 420 m up, 248 m past its south edge (`--edit BF_TEST_MAP_FILE=<it>
    BF_TEST_FREECAM=0.5,0,420,760,0,-32`): all of the ground, its texture near, grey-blue toward the far edge,
    the void round it; with the fog set off (`BF_EDITOR_FOG=0.5,off`: "the camera's fog is now off") the whole
    ground in its texture to the far edge, 1340 m off, the camera still reaching the map's own fog's 1500 m.
  * **The ground tool at 1024 m** (`--edit BF_MAP=flat BF_EDITOR_TOOL=0.3,ground BF_EDITOR_GROUND="0.5,size,1024;
    1.0,new"`): Size steps the spacing to 4 m with it; "Size 1024 m" and "Spacing 4 m" fit their buttons, the
    panel's note says "Ground 1024 m at 4 m (256 cells a side)" and the status bar "New ground 1024 m at 4 m, 256
    cells a side (undo 1 / redo 0)".
  * **Edge to edge** (`--test`, a scratch copy of that map with Brutus, Flint and Hawk in its squad's slots,
    `BF_TEST_WARP` putting them beside Tex 12 m inside the west edge, `BF_TEST_GOTO=-500,10,530,10 BF_EDGE_LOG=1
    BF_ORDER_LOG=1 BF_FOLLOW_LOG=1`, 4500 frames, every 30th captured): Tex runs the 1010 m in 132 s with the
    squad's blips round the radar's middle all the way; "t 132.27: edge: tex fell past the edge to [523.38, -22.21,
    10.46], 20 m under the floor: dead", control to Brutus beside him (Flint "within d2 of a leader who isn't
    running; its leader 0.8 m off" at 136.20), whom the hook runs off in turn (137.93), then Flint (143.53), then
    Hawk (149.20), who alone respawns at the edge ("brought onto the ground at [511.00, -1.05, 10.75]"): #674's
    sequence at the far edge. (`BF_TEST_FULL_SQUAD=1` on a map file whose squad is Tex alone gives mates that
    `BF_TEST_WARP` doesn't move: hence the copy.)
  * **The hummer** (the same map, `BF_TEST_PLACE=0.5,hummer,10,490,0 BF_TEST_VEHICLE_ENTER=1.5,vehicle:0
    BF_TEST_DRIVE=4.0,1,0 BF_VEHICLE_LOG=1`, the squad warped beside it, 1500 frames): Brutus, Flint and Hawk board
    at 1.53 s; it drives straight down the map at 15 m/s (heading 0.00 from z 490 to the edge), goes over the south
    edge at about 72 s ("the hummer has gone over the edge or into a hole"), the four dead 20 m under the floor at
    73.53 to 73.73 s, and Tex respawns at the edge.
  * **A fight in the far corner** (Tex at (470, 470) with the squad, `BF_TEST_NPC="1.0,ugly mutant@e23,enemy,fight,
    470,420" BF_COMBAT_LOG=1`, 360 frames, every 3rd): its red blip on the radar, Flint shoots it from 51 m at
    1.53 s, Brutus at 2.27 s, dead at 3.20 s at (470, 434). The flat test map has no world points, so the squad's
    follow and an enemy's fight walk straight ([nav/squad-on-routes.md](nav/squad-on-routes.md)): nothing
    route-shaped is there to check past these. The radar is drawn round the controlled character (60 m, 120 m
    at most: [play/radar.md](play/radar.md)), nothing of the map's size in it; the demo has no map screen.
  * **TEST LEVEL with a 1024 m ground** (`--edit BF_MAP=flat BF_EDITOR_GROUND="0.5,new,1024,4;0.6,radius,24;
    0.7,strength,8;1.0,hold,0,-30,2" BF_EDITOR_SAVE="4,Test 1024" BF_TEST_FREECAM=0.5,0,300,900,0,-20`): the checker
    plane round it, into the fog, the hill in the middle. Loaded in play (`--test BF_TEST_GOTO=0,-490,0,-560`): Tex
    runs off the ground's south edge onto the plane and on to z -560, the checker under him; with the first build
    (the plane's entity keeping the 200 m plane's box) the plane was culled there and he ran on over black.
  * **Sculpting, painting, a pool, saving and loading at 512 m** (`--edit BF_MAP=flat BF_EDITOR_GROUND="0.5,new,512,2;
    0.6,radius,24;0.7,strength,8;1.0,hold,40,-60,1.5;3.0,paint,e34:3;3.0,radius,20;3.1,stroke,-80,40,-20,40,1.0;
    4.5,liquid,sdm_e13:lava;4.6,pour,60,60,100,100" BF_EDITOR_SAVE="7,Big 512 work"`): "Sculpted: 23 frames, the
    ground there now +0.00 to +12.27 m", "Painted: 15 frames, 1 texture on the ground", "Pool 1 poured: lava of
    sdm_e13, 40.0 x 40.0 m, surface +0.00, 1.50 m deep, its basin dug", saved (676 KB); loaded
    (`BF_TEST_MAP_FILE`), the same hill, paint and pool from the same camera; in play Tex runs from the middle into
    the lava ("t 12.07: tex in a liquid, 1 parts: 97.00 hp, at [60.43, -1.05, 60.46]").
  * **Today's sizes** against main's 829b89d (`tools/capture_diff.py frames`, the same hooks, 60 frames each): the
    test map (`--test BF_MAP=flat BF_TEST_GOTO=0,0,0,-40`), a 192 m ground at 1 m sculpted, from above (`--edit
    BF_MAP=flat BF_EDITOR_GROUND="0.5,new,192,1;0.6,radius,24;0.7,strength,8;1.0,hold,0,-30,1"
    BF_TEST_FREECAM=0.5,0,70,120,0,-35`), a 64 m ground at 0.25 m sculpted (`"0.5,new,64,0.25;0.6,radius,8;1.0,hold,
    0,-10,1" BF_TEST_FREECAM=0.5,0,30,40,0,-35`), CREATE LEVEL's 192 m map from the front end (menu.md's recipe,
    `right@4.5;right@5.0`) and sdm_e34 (`--test BF_TEST_GOTO=-44.4,15.5,-44.4,16.3`): 0 frames differ in each.
    CREATE LEVEL's LOADING screen ran 232 menu frames in this build and 269 and 238 in two runs of main's (its
    length is the load's, on threads); every frame the two have is the same, its 60 map frames too.
  * The frame cost: "The limit and the frame time" above.
  * `cargo test`: 184 in the library (2 more ignored) and 1299 in the bin (1 more ignored), with
    `every_size_fits` (each size at its finest spacing a ground `check` takes; one reaching past 512 m refused),
    `the_plane_goes_on_round_a_bigger_ground` (the plane's area, its texture coordinates and its box round 256,
    512 and 1024 m; the 200 m plane's own round 16 and 192 m), `a_big_grounds_fog_ends_past_its_far_corners`,
    `a_created_ground_is_one_the_editor_could_make` and `the_lines_fit_their_boxes` ("1024 x 1024 m" between the
    spinner's arrows). `cargo build --bins`: no errors or warnings.

* **Indoor light and the shade** (#705, "Indoor light and the shade" above), captures at 15 fps (`BF_MUTE=1
  BF_BACKGROUND=1 BF_TOOLS_LOG=1`, the maps folder a scratch one, the slot-3 build), frames looked at. No
  footage: the game has no editor, so the check is m14_a's own tunnel.
  * **A tunnel of m14_a's pieces against m14_a's own.** m14_a's tunnel round (-190, -88) (`--test BF_MAP=m14_a
    BF_TEST_GOTO=-190,-88,-190,-88,14 BF_TEST_FREECAM="5.0,-190,11.28,-83.886,0,-12;6.0,-213,11,-101,58,-6;
    7.0,-183,15.5,-88,-121,3;8.0,-194,11,-88,51.3,-8.9;9.0,-190,11,-80,180,-5" BF_TEST_FREECAM_OFF="5.9;6.9;7.9;8.9"`,
    152 frames: five views, frames 87, 102, 117, 132 and 150; the hooks' clock runs through the capture's
    warm-up, so poses before 4.6 s are gone by its first frame), and a made map with the same views: the bare
    test map with m14_a's upright tunnel pieces where m14_a has them (h_13e5383c, lit indoors by its type, its
    22 parts; h_0b6a4834, h_f25ad02d twice and h_07943504, LU_GEOSET; hung in the air, turned by their yaw),
    a light of the light tool's at each of the five lanterns' lamps (h_ea460e64: 0.941177 0.321569 0.047059,
    9 m), m14_a's lighting and indoor light and its fog (`BF_TEST_MAP_FILE=<the file>
    BF_EDITOR_LIGHTING="0.1,level,m14_a;0.1,indoor,level,m14_a" BF_EDITOR_FOG=0.1,as,m14_a` and the same free
    camera). The lanterns' bodies (h_fdc73242) and h_fe003325 aren't in the scenery list, so the load skips them
    (kept in the file), and m14_a's tilted tunnel (h_e27ba0e9, 111 degrees off upright) can't be placed by a
    turn: those, its terrain and its floor are what the made map lacks. Where only the pieces show, the pixels
    are m14_a's: the wall of h_13e5383c in the second view (x 1050-1270, y 100-450: mean RGB 17.5 6.8 6.0 in
    both, mean difference 0.0; y 500-700: 29.0 7.6 6.1, 0.1) and the ring of h_f25ad02d in the fifth (x
    800-1100, y 300-600: 20.9 5.0 4.4 in both, 0.0; x 700-860, y 150-300: 0.6); its lower left, where m14_a's
    lantern and floor are, 4.8. Main's build (829b89d) on the same file and hooks, which has no indoor light
    (`indoor` refused with a line), lights those parts by m14_a's outdoor pair: lilac and grey, the floor and
    the pipes plain (the wall 28.4 17.1 23.3, its lower part 41.8 28.7 34.9).
  * **The read.** The two lighting hooks in one frame first gave "now this map's own, indoors as m14_a": the
    indoor light's ask for the level being read took the read from the map's lighting. Now one read serves both
    ("Map lighting and indoor light: as m14_a", "now as m14_a, indoors as m14_a": `take_reads`,
    `each_light_takes_the_level_it_asked_for`).
  * **Saved and loaded.** The made map saved (`BF_EDITOR_SAVE=9.5,t705tunnel_saved`) writes `"indoor": { "from":
    "level:m14_a", "key": { "colour": [0.5, 0.6785727, 1], "brightness": 0.10980397, "toward": [0.61856425,
    -0.52181417, -0.5874422] }, "fill": { "colour": [1, 0.39473894, 0.21052879], "brightness": 0.14901997, ... },
    "ambient": { "colour": [0.6923039, 0.34615195, 1], "brightness": 0.203922 } }` in its `lighting` (m14_a's
    key h_03a7075e, slot 0 as the file's second of its two enable-specular indoor lights, its fill h_0aa037c8
    and its object ambient); loaded in a fresh session without the hooks ("now as m14_a, indoors as m14_a" at
    0.00) it draws the saving run's frames 2 to 151 but the message line (frames 0 and 1: the hooks' lighting
    came at 0.20).
  * **The switch** on that map (`--edit BF_TEST_MAP_FILE=<the saved file> BF_TEST_FREECAM=5.0,-190,11,-80,180,-5
    BF_EDITOR_EDIT="5.5,select,placed:6;6.5,light,outdoor;7.5,light,indoor;8.5,light,level;9.5,light,outdoor;
    10.5,undo" BF_EDITOR_SAVE=10.0,t705switch`, 172 frames): "m14_a h_f25ad02d now lit outdoor (undo 1 / redo
    0)", the selection's line `m14_a h_f25ad02d, outdoor light` and its button `Light: outdoor (M)`. The ring (x
    420-1280, y 40-700) is the same picture as its level and indoors (frames 95, 125 and 140: mean RGB 26.2 6.3
    3.8, 0.00 apart: its parts are all flagged indoor) and goes lilac and grey down its frame's right side
    outdoors (frames 110 and 155: 26.6 6.5 4.3, 0.81 from them); the undo ("Undid the light (undo 3 / redo 1)")
    puts it back (frame 170, 0.00). The file saved at 10.0 has `"light": "outdoor"` on that piece and no `light`
    on the others.
  * **An object** (`--edit BF_TEST_FREECAM=0.1,0,3,10,0,-12 BF_TEST_PLACE="0.5,supply crate,0,4,0"
    BF_EDITOR_LIGHTING="0.3,indoor,dark;6.0,indoor,level,m14_a" BF_EDITOR_EDIT="1.5,select,placed:1;2.5,light,
    indoor;3.5,light,outdoor;4.5,light,indoor;5.5,light,level;6.5,light,indoor"`, 115 frames): the crate lit
    indoors under Dark is black but for Night's faint ambient (frames 45 and 75), outdoors and as its level it's
    as before (frames 30, 60 and 88: the object tool's things but the hummer are lit by the outdoor pair), and indoors under
    m14_a's indoor light it's dark purple (frames 105 and 114: m14_a's dim key and fill, its violet ambient).
  * **A copy of a level's piece** (`--edit BF_MAP=m14_a BF_TEST_FREECAM=0.1,-200,50,-50,0,-28
    BF_EDITOR_EDIT="0.5,select,h_13e5383c;1.0,copy;1.5,paste,-200,-90;4.0,light;5.0,light"`, 90 frames, and the
    same on main's build): m14_a's own h_13e5383c (LU_INDOOR) pasted on its tunnel's roof, "Pasted scenery m14_a
    h_13e5383c (archetype h_13e5383c, indoor)", is dark as the level's tunnel is (x 340-600, y 230-460: mean RGB
    35.2 34.8 37.0, frame 55) where main's build draws it lilac and grey (42.3 41.3 44.4, 7.0 apart); switched
    outdoors it's main's picture (frame 70, 0.02 apart), and as its level it's as indoors (frame 85: its type's
    LU_INDOOR). An LU_GEOSET piece copied (h_0b6a4834: `2.5,select,h_0b6a4834;3.0,copy;3.5,paste,-196,-94`) is
    pasted as its level ("Pasted scenery m14_a h_0b6a4834 (archetype h_0b6a4834)"): its geosets' own flags.
  * **The Shade** (`--edit BF_TEST_FREECAM=0.1,0,14,18,0,-45 BF_EDITOR_GROUND="0.2,new,32;0.5,shade;0.6,strength,8;
    0.7,stroke,-12,0,12,0,1;2.0,stroke,-12,-6,12,-6,0.5;3.5,erase;3.6,strength,8;3.7,stroke,-14,0,-2,0,1"
    BF_EDITOR_SAVE=5.5,t705shade`, 100 frames): "Shade: the ground darkened, as a level's baked light darkens it
    (Erase takes it off)", then "Shaded: 15 frames, 0 textures and shade on the ground (undo 2 / redo 0)": a
    black band along z 0 with soft edges (x 340-560, y 240-300: mean RGB 86.6 89.0 83.7 before, 14.9 16.9 19.0
    after the stroke, 10.1 12.3 15.2 with the half-second stroke beside it); Erase's stroke over its left half
    ("Erased: 15 frames, ...") takes it off there (85.2 87.6 82.4, 1.3 from the bare ground) and leaves the
    second stroke's. The file has `"shade": { "weights": [...] }` (65 rows of 65) in its `ground`; loaded in a
    fresh session (`BF_TEST_MAP_FILE`, 40 frames) its last frame is the saving run's last but the message line
    and the test map's spinning pickups far off (x 485-787, y 40-240).
  * **The page** (`--edit BF_MAP=m14_a BF_EDITOR_LIGHTING="0.5,open;1.0,indoor;2.0,indoor,row,1;2.5,indoor,key,
    0.3"`, 45 frames): the indoor light's page, 55 rows (`This map's own (m14_a's indoor pair)`, `Dark (the lamps
    alone)`, the levels), the note `Indoor: this map's own; on the indoor parts`, `Key #80adff x0.11, from 134
    deg, -31 deg up`, `Fill #ff6536 x0.15, ambient #b158ff x0.20` (m14_a's), the Key buttons and `Outdoor
    light...`; Dark's row ("Indoor light: Dark", "now this map's own, indoors Dark: 2 light buffers, 0 terrain
    layers"): `Key white x0.00 ...`, `Fill #ffffff x0.00, ambient #ffeddb x0.05`; the key to 0.3 ("Indoor light:
    key x0.30"): `Indoor: Dark, edited`.
  * **An older file** (saved by main's 829b89d: a ground of 32 m painted with sdm_e34's ground, a supply crate and
    m14_a's h_13e5383c, LU_INDOOR, on the test map) loaded by main's build and by this one (`--edit
    BF_TEST_MAP_FILE=<it> BF_TEST_FREECAM=0.1,0,10,16,0,-30`, 60 frames): once the piece is in, about 70 pixels
    a frame of the piece differ by 1 of 255 (frames 20 to 59: 2,805 pixels, none by more: the piece is drawn by
    the indoor variant now, and with no indoor light set it adds nothing) and a spot of 10 to 20 pixels by the
    rack differs, as it does between two runs of main's build, where the piece's archive comes in at a
    different time (0.93 s and 0.67 s; this build 0.27 s, frames 4 to 13). Saved again by this build
    (`BF_EDITOR_SAVE=3.5,old705b`) it's the same file but its name: no `light`, `shade` or `indoor` written.
  * **Nothing else changed** (`tools/capture_diff.py frames` against main's 829b89d, the same hooks): the test
    map (`--test BF_TEST_GOTO=0,-6,0,-5.5`, 40 frames), sdm_e34 in a test session and in play (45 each), mp2 and
    the tutorial in a test session (45 each), m01_a in play (45), m14_a in play (`BF_TEST_GOTO=-190,-88`, 40) and
    in a test session with the tunnel's free camera (155), the editor with the light tool open (`--edit
    BF_EDITOR_TOOL=0.5,lights`, 40), #704's lighting on the levels (`--test` with `BF_EDITOR_LIGHTING`: sdm_e34
    and mp2 at Night; m14_a at Night then its own, `0.1,night;1.5,own`; m14_a as sdm_e34, `0.1,level,sdm_e34`;
    45 each): 0 frames differ in each. Three m14_a pieces placed on the test map (`--test
    BF_TEST_GOTO=0,-6,0,-6 BF_TEST_SCENERY_PLACE="0.5,m14_a:12,0,6,0,0;0.5,m14_a:39,-6,8,1,0;0.5,m14_a:0,8,14,0,0"`,
    60 frames): frames 32 to 42 differ, as the pieces' archive came in later in this run ("Loading the scenery
    of m14_a" where main's shows "Placed m14_a h_0b6a4834" at frame 40), and frames 43 to 59 are main's.
  * `cargo test`: 185 in the library (2 ignored), with `an_indoor_pair_takes_only_its_bytes` (level_scene.rs),
    and 1303 in the bin (1 ignored), with `the_switch_and_its_words` and `a_material_is_copied_once_for_each_light`
    (play_editor_indoor.rs), `the_shade_darkens_as_baked_light_does` (play_editor_shade.rs),
    `the_shade_is_a_layer_of_its_own` (play_editor_ground.rs), `the_indoor_light` and
    `each_light_takes_the_level_it_asked_for` (play_editor_lighting.rs), and play_editor_maps.rs's round trip
    with a piece lit indoors, a turret lit outdoors, the ground's shade and the indoor light. `cargo build
    --bins`: no errors or warnings.
  * **Round 2** (#705's review; main's 2909fad, #693, merged in; this build against round 1's, the same hooks,
    frames looked at). The red key below is `BF_EDITOR_LIGHTING="0.5,indoor,level,m14_a;0.6,indoor,key,1;
    0.7,indoor,colour,1,0.1,0.1;0.8,indoor,turn,90;0.9,indoor,height,30"` (m14_a's indoor pair, its key made
    bright red and turned to the camera's side), and the things are switched indoor (`BF_EDITOR_EDIT="1.5,
    select,placed:1;1.7,light,indoor;..."`) before play from the map's start (`BF_TEST_PLAY=3.0,start`).
    * **A second ask for the level being read** (`--edit BF_DETERMINISTIC=0 BF_EDITOR_LIGHTING="6.0,level,m14_a;
      6.1,level,m14_a"`, 120 frames, the read on its thread as outside a capture): round 1's build answered the
      second with "as m14_a (reading its level file...)", a second read, the first's answer dropped; this one
      with "as m14_a (still reading its level file...)", and the one read lights it at 6.27 ("now as m14_a"),
      as main's build did before #705. `a_second_ask_waits_for_the_read_under_way`: each light asking twice,
      one read, the one answer lighting both.
    * **This map's own indoor light under Night** (`--edit BF_MAP=m14_a BF_TEST_FREECAM=0.1,-213,11,-101,58,-6
      BF_EDITOR_LIGHTING="6.0,night;7.0,indoor;8.5,indoor,key,0.10980397"`, 150 frames: the key set to the
      value it has): the note's `Fill #ff6536 x0.15, ambient #ffeddb x0.05` (Night's, which the tunnel is drawn
      with; round 1's build said `ambient #b158ff x0.20`, m14_a's object ambient, frame 120), and the edit
      changes nothing drawn (x 320-1280, y 30-700: mean RGB 19.0 6.2 4.6 at frames 120 and 140, 0.00 apart;
      round 1's build went to 19.4 6.3 6.8, 0.88 apart, its indoor surfaces then taking the object ambient).
    * **A hummer's wheels** (`--edit BF_TEST_PLACE=1.0,hummer,0,-8,0`, the red key, `BF_EDITOR_EDIT=...;
      11.0,select,placed:1;12.0,light,level` `BF_TEST_VEHICLE_ENTER=4.0,vehicle:0 BF_TEST_DRIVE="4.5,0.5,0;5.5,
      0,0" BF_TEST_EDIT=8.0,12,2.5,-5,90,-8`, 240 frames): driven, its wheels cut red ("its drawn wheels cut
      from 3 of its model's parts, its axles from 1"); switched back to as its level, round 1's build left the
      cut wheels red (frame 200) where this one draws them as the rest (x 1050-1180, y 440-500: mean RGB 67.1
      43.3 41.3 in round 1's, 54.8 54.9 50.3 in this one's, its wheel grey again).
    * **A crate's pieces and a hummer's wreck** (the hummer at (0, -8) and a supply crate at (4, -3), the red
      key, `BF_TEST_FREECAM=3.5,12,2.5,-5,90,-8 BF_TEST_HIT=6.0 BF_TEST_HIT_NEAR=4,-3
      BF_TEST_VEHICLE_DAMAGE=8.0,500,10,vehicle:0 BF_SCENERY_LOG=1`, 200 frames): frames 0 to 89 are the same
      in both builds; the crate's pieces (h_0b774f8a, a compound) fly red (frame 95: x 348-661, y 387-594,
      mean RGB 90.5 76.5 75.5 against round 1's 84.1 85.1 80.5, their own cardboard) and the wreck is red
      (frames 120 on; frame 140, x 641-1012, y 328-483: 79.7 45.9 38.2 against 69.8 58.8 47.7, round 1's
      drawn by its own materials).
    * **A turret on its stand and a missile rack** (`--edit BF_TEST_PLACE="1.0,Human turret on its stand,0,-8,0;
      1.0,missile rack,5,-2,0"`, the red key, the same camera, `BF_TEST_HIT=6.0,6.3,...,9.3
      BF_TEST_HIT_NEAR=0,-8`, 200 frames): the stand is red with its turret from the switch on (frame 80, x
      746-872, y 273-480: mean RGB 84.0 25.9 30.0; round 1's build left it grey, 53.6 51.7 50.6); the turret
      breaks at 6.33 (its pieces h_fd65ed4e, its wreck h_fe4ae5f9, object-type 2, a remains) and the rack at 6.67
      (its missiles h_07e0ef05 and its base h_f77cc3a0, a remains): the turret's wreck on the stand and the
      rack's base stay red (frame 190: 44.9 4.1 7.7 and 65.4 25.0 25.4; round 1's 27.1 26.0 25.6 and 57.4 58.3
      55.1).
    * **Nothing else changed** against main's 2909fad (the cases of round 1's list above, the same hooks): 0
      frames differ in each but the three m14_a pieces on the test map, where frames 35 to 42 differ as the
      pieces' archive comes in at another time; two runs of main's own build on that case differ more (11
      frames, from 31).
    * `cargo test`: 185 in the library (2 ignored) and 1306 in the bin (1 ignored, #693's two among them), with
      `a_second_ask_waits_for_the_read_under_way`. `cargo build --bins`: no errors or warnings.
  * **Round 2's additions** (the product owner's two calls on round 1's build and the tester's other notes; this
    build against the one above, `BF_TOOLS_LOG=1`, frames looked at):
    * **The shade's edge** (the tester's recipe: `--edit BF_TEST_FREECAM=0.1,0,16,20,0,-50 BF_TEST_KEYS=0.5,h
      BF_EDITOR_GROUND="0.2,new,32;0.3,paint,sdm_e34:2;0.35,radius,3;0.36,strength,8;0.4,hold,-6,8,1.5;2.2,shade;
      2.3,hold,6,8,1.5;4.4,erase;4.6,shade"`, 75 frames: sdm_e34's ground held at (-6, 8) and the shade at (6, 8),
      1.5 s each, radius 3 m, strength 8, falloff 50%): the build above leaves the shade black to the brush's
      rim, its edge a step one cell wide along the grid's stairs (frame 63, the row y 420: luma 52 to 0 within 8
      pixels); this one's fades out over the falloff's 1.5 m, as a level's baked shadow does (luma 73 to 10 from
      x 740 to 772 and 3 to 89 from 892 to 932, a cell about 30 pixels wide there). The texture beside it is as
      it was. `the_shade_keeps_the_brushs_soft_edge`.
    * **A stroke's shade** (round 1's two strokes: `BF_TEST_FREECAM=0.1,0,14,18,0,-45 BF_EDITOR_GROUND="0.2,new,
      32;0.5,shade;0.6,strength,8;0.7,stroke,-12,0,12,0,1;2.0,stroke,-12,-6,12,-6,0.5"`, 50 frames): with the
      shade capped at each frame's own weight the half-second stroke, its brush 3.2 m on from one frame to the
      next, came out beaded along its middle (frame 49, the row y 205: luma 42, 41, 35, 39, 36, 41 at each
      frame's spot, 80 pixels apart, 29 to 34 between); capped at the most weight the stroke's brush has had at a
      vertex (`stroke_paint`), its middle is the build above's to the pixel along that row (60 down to 29 and up
      to 46, smooth) and its sides fade out as the held brush's.
      `a_shade_stroke_shades_up_to_the_most_its_brush_had`.
    * **The rows' words**: "Erase: the paint and the shade taken off, back to the floor" (picked at 4.4) and
      "Shade: the ground darkened, as by a level's baked light" (at 2.2 and 4.6), which the status line shows
      whole (the build above's Shade words were cut off there, "... (Erase tak...").
    * **An older file on a level** (the tester's three, saved by main's 829b89d: the test map's, sdm_e34's at
      Night and m14_a's), loaded by round 1's build: on m14_a the pasted h_13e5383c goes from mean RGB 12.4
      11.4 19.3 in main's build to 6.6 7.1 13.7, the level's indoor pair, and on sdm_e34 the m14_a piece takes
      e34's own indoor pair; on the test map it's main's picture (35 pixels 1 of 255 apart). The product owner
      kept that. Loaded by this
      build and saved again (`BF_EDITOR_SAVE=3.5,<name>_c`), each is the file it was but its name (and sdm_e34's
      camera, which the free camera had moved), and round 1's build's re-save but the name.
    * **Nothing else changed** against main's 2909fad (`tools/capture_diff.py frames`, the same hooks): the test
      map (`--test BF_TEST_GOTO=0,-6,0,-5.5`, 40 frames), sdm_e34 in a test session and at Night (45 each), the
      editor with the light tool open (40) and m14_a's tunnel with its five free-camera views (155): 0 frames
      differ in each. A ground painted with sdm_e34's texture and partly erased (the recipe above to 0.4, then
      `2.2,erase;2.3,hold,-5,8,0.5`, 60 frames): frames 34 to 42 differ, in the status line alone (x 894-1095, y
      701-718: Erase's words), the ground the same.
    * `cargo test`: 185 in the library (2 ignored) and 1308 in the bin (1 ignored), with the two above. `cargo
      build --bins`: no errors or warnings.
* **#714, caves: the volume ground** (`--edit BF_MAP=flat BF_MUTE=1 BF_BACKGROUND=1`, `BF_MAPS_DIR` a scratch folder;
  the hill, the tunnel and the chamber: `BF_EDITOR_GROUND="0.5,new,64,0.5;0.5,brush,set;0.5,height,8;0.5,radius,14;
  0.5,falloff,0.6;0.5,strength,8;0.6,hold,0,-16,2.5;3.5,carve,-16,0.85,-16,16,0.85,-16,1.9,8,6;
  9.7,carve,0,1.95,-16,3,8,1.5"`, a hill 8 m high round (0, -16), a 1.9 m tunnel through it along x with its floor
  at the floor's height, and a 3 m chamber in its middle; frames looked at):
  * **The edit views** (with `BF_TOOLS_LOG=1 BF_TEST_HELP=0 "BF_EDITOR_TOOL=0.3,ground;11.4,none"`, then
    `16.5,rock,-16,0.85,-16,16,0.85,-16,2.2,8,6;23.5,undo;24.5,redo` and `BF_TEST_FREECAM=0.2,-30,14,8,-51,-16;
    11.5,-22,2.5,-9,-62,-6;12.5,-7,0.3,-16,-90,0;13.5,2,1.0,-16,90,0;14.5,0,30,-2,0,-59;15.5,22,2.5,-23,118,-6;
    16.4,-22,2.5,-9,-62,-6`, 390 frames): "Sculpted: 38 frames, the ground there now +0.00 to +8.00 m (undo 2 /
    redo 0)" (t 3.13), "Carved: 91 frames, 60 chunks of the rock changed, 1092 cells of rock (undo 3 / redo 0)"
    (9.60), "Carved: 23 frames, 37 chunks of the rock changed, 1164 cells of rock (undo 4 / redo 0)" (11.27). The
    hill from outside with its west mouth round (frames 172, 180: in the hill's shadow), from inside the tunnel to
    its round lit end (197), from the chamber back to the tunnel's round mouth (212), the hill's top whole over
    them seen from above (227, the test map's things on it), and the east mouth in the light (242: the steps and
    bands round its rim of "Limits" above). Fill rock along the tunnel (2.2 m): "Filled with rock: 91 frames, 69
    chunks of the rock changed, 1580 cells of rock (undo 5 / redo 0)" (22.60): the mouth closed, and a round lump
    of rock on the floor west of it where the line begins outside the hill (262 to 352); "Undid the rock filling
    (undo 4 / redo 1)" (23.67: the mouth open again, 356, 365) and "Redid the rock filling (undo 5 / redo 0)"
    (24.67: closed, 372 to 389).
  * **The squad in and out** (with `BF_TEST_FULL_SQUAD=1 BF_MOVE_LOG=1`; play from the edit camera's spot,
    `BF_TEST_FREECAM=11.3,-26,3,-16,-90,-30 BF_TEST_PLAY=11.5 BF_TEST_GOTO=-19,-16,24,-16`, 330 frames: the test
    map's start, `BF_TEST_PLAY=11.5,start`, puts the squad at its own places, on the hill): the squad round Tex on
    the floor west of the hill ("play from [-26.00, -1.05, -16.00] facing -90 deg", brutus at [-22.75, -1.05,
    -17.50]); Hawk and Tex run at the round mouth, Tex into it (178 to 198); he runs through from x -26 to 23.9 at
    z -16 within 0.07 and 7.4 to 8.1 m/s between the move log's half seconds (his run's 7.8: nothing slows him);
    the follow camera stays in the tunnel behind him (202 to 234), and out of the east mouth (242, 250). From outside the east mouth (`BF_VIEW_AT=30,3,-28,124,-7`, 360 frames): Tex comes
    out at 16.3 s (245), the three after him (275), and they stop just outside the mouth (290 to 355), about 10 m
    from him (the squad's follow distance, play_follow.rs `FOLLOW_D`). From outside the west mouth (`BF_VIEW_AT=-20,1.5,-9,-54,-7`,
    330 frames): the squad runs into it (220, 230; in the hill's shadow, dark). From the chamber back out west
    (`BF_TEST_FREECAM=11.3,2,1,-16,90,-30 BF_TEST_GOTO=-1.5,-16,-26,-16`, 300 frames): the squad is put down round
    Tex in the cave, on its floor (brutus at [-1.25, -0.58, -14.50], flint [-1.97, -0.24, -17.61], hawk [-3.75,
    -0.85, -15.20]: up the curved floor where the tunnel meets the chamber), runs out of the west mouth after him
    (175 to 198) and stands outside it (245 to 299).
  * **Walls and ceilings** (with `BF_NO_SQUAD=1 BF_MOVE_LOG=1 BF_HELD_LOG=1`): Tex started in the tunnel at (-6, -16)
    (`BF_TEST_PLAY=11.5,start BF_TEST_GOTO=-6,-16,-6,-8,0`, 240 frames) and run across it is held by its side wall
    ("t 11.87: tex held 0.59 m short at (-6.03, -0.55, -14.73) by body 22 (terrain)", his feet 0.5 m up the curved
    floor) to the end. A tunnel too low to stand in (the recipe and `11.5,carve,0,-0.25,-1,0,-0.25,-10,0.8,8,2`, 1.6
    m high, into the hill's foot from the south: "Carved: 30 frames, 13 chunks of the rock changed, 1376 cells of
    rock (undo 5 / redo 0)"), Tex run at it from (0, 4) (`BF_TEST_PLAY=14,start BF_TEST_GOTO=0,4,0,-12`, 300 frames):
    held at its mouth ("t 15.13: tex held 0.59 m short at (0.03, -1.02, -3.02) by body 72 (terrain)") to the end.
  * **A grenade** (with `BF_NO_SQUAD=1 BF_GRENADE_LOG=1`, Tex in the chamber at (-1, -16) facing its north wall,
    `BF_TEST_PLAY=11.5,start BF_TEST_GOTO=-1,-16,-1,-16,0 BF_CAMERA_PITCH=0.4 BF_TEST_THROW=14.2`, 260 frames): "Frag
    leaves the hand 2.13 m over the floor at the thrower's feet at 24.7 m/s, 37.9 degrees up", "Frag down 0.07 s
    after leaving the hand, 2.6 m from the thrower" (the chamber's wall over him); its trail comes back off the wall
    and goes east (236 to 252), "Frag blast at [3.92, -0.92, -15.36]" (on the tunnel's floor), lighting the chamber
    (256).
  * **Its cost** (`BF_GROUND_LOG=1 BF_TOOLS_LOG=1 BF_TEST_FREECAM=0.2,-50,30,30,-55,-25`, `BF_EDITOR_GROUND=
    "0.5,new,64,0.5;0.5,brush,set;0.5,height,12;0.5,radius,24;0.5,falloff,0.6;0.5,strength,8;0.6,hold,0,0,2.5;
    3.5,carve,-20,6,0,20,6,0,2,8,1.5;5.5,carve,0,6,0,8,8,1.5;7.5,carve,0,4,0,24,8,1.5"`, 140 frames): the times in
    "Its cost" above.
  * **Nothing else changed** (`tools/capture_diff.py frames` against main's 829b89d, the same hooks): the flat test
    map with a throw (`BF_TEST_GOTO=0,0,0,-30 BF_TEST_THROW=2.0`, 90 frames), sdm_e34 the same (`BF_TEST_GOTO=
    20,40,30,10`, 90), the ground tool's Raise, paint, Cut, Fill, undo and redo on a new 32 m ground (`--edit`, 100),
    a Cut hole run into from the map's start (`--edit BF_TEST_PLAY=1.5,start`, 200) and the light tool open
    (`--edit`, 60): 0 frames differ in each.
  * `cargo test`: 184 in the library (2 more ignored) and 1310 in the bin (1 more ignored), with
    play_editor_cubes.rs's 3 (`every_crossed_edge_is_in_one_loop`, `a_lone_corner_is_faced_from_the_air`,
    `a_ball_is_closed_and_faced_out`) and play_editor_volume.rs's 9 (the seam, a tunnel's floor and ceiling, the top
    over it the heights', a stroke's balls, threads, undo and redo, a hole kept). `cargo build --bins`: no errors or
    warnings.
  * **#714's review** (the second build, with main's 2909fad, #693, merged in; the same hooks, frames looked at):
    * **The runs above again**: the same results but the counts of the rock's chunks and cells, fewer with BAND
      ("Carved: 91 frames, 36 chunks of the rock changed, 876 cells of rock (undo 3 / redo 0)", then 21 / 944; Fill
      rock 40 / 1204), and the low tunnel's mouth, where Tex is held 0.5 m further in ("t 15.07: tex held 0.11 m
      short at (0.06, -1.03, -3.02)", then at z -3.45 to -3.65 to the end: the mouth's rim less dug round with
      BAND). No "taken out of a rock" in any.
    * **The squad played from inside the tunnel** (the tester's: `BF_TEST_FULL_SQUAD=1 BF_TOOLS_LOG=1
      BF_MOVE_LOG=1 BF_TEST_FREECAM=11.3,<x>,1,-16,90,-89 BF_TEST_PLAY=11.5`, 260 frames, x -6, 0 and -11): "play
      from [-6.25, -1.05, -16.00]": brutus at [-9.51, -0.43, -14.62], flint [-10.12, -0.41, -17.40], hawk [-12.00,
      -0.85, -15.20] (the first build's flint [-10.25, 6.95, -17.75], on the hill); from x 0 flint at [-4.22, -0.41,
      -17.40] (it was 6.95); from x -11, by the west mouth, as before. The four in the tunnel (195 to 259).
    * **A jump in a low tunnel** (the tester's: the recipe and `11.5,carve,0,0.25,-1,0,0.25,-9,1.3,8,2`, a 2.6 m
      tunnel into the hill's foot from the south; `BF_NO_SQUAD=1 BF_MOVE_LOG=1 BF_TEST_PLAY=14,start
      BF_TEST_GOTO=0,-6,0,-12,0 BF_TEST_JUMP=14.5,15.5,16.5 BF_CAMERA_PITCH=-0.2`, 300 frames): no "taken out of a
      rock" (the first build's: Tex 1.1 m to the side in a frame, 2.3 m near the mouth); his jumps at the tunnel's
      end, under its lower ceiling, rise 0.1 to 0.2 m; the camera in the tunnel from 220 on (218 and 219 are the
      editor's flight in, through the rock: "The camera" above). Standing at (0, -5) (`BF_CAMERA_LOG`): the feet
      from -1.05 to -0.62 m (14.80 s), held there to 15.13, down at 15.33; the eye from 1.85 m to 1.39 under the
      ceiling. From the side (`BF_VIEW_AT=4,0.4,-6,90,12`) the head comes up to the ceiling's line and not into it.
      Run in from the mouth (`BF_TEST_GOTO=0,-1.5,0,-8,0 BF_TEST_JUMP=14.3,15.1`): 0.47 m a frame at most (his
      run), the feet held at -0.65 m under the ceiling, the eye under 1.4 m in the tunnel.
    * **The tester's mesa** (Set height 12 m, radius 16, falloff 0 round (0, 0), then four carves into its west
      side: `0.5,new,64,0.5;0.5,brush,set;0.5,height,12;0.5,radius,16;0.5,falloff,0;0.5,strength,8;
      0.6,hold,0,0,2.5;3.4,falloff,0.5;3.5,carve,-14.8,0.85,-6,-2.5,5.95,-6,1.9,8,3;7.0,carve,-15.9,0.85,2,-10.5,
      7.3,2,1.9,8,2.5;10.0,carve,-12.5,0.85,10,-10.7,5.8,10,1.9,8,1.2;11.5,carve,-10.7,5.8,10,-4,5.8,10,1.9,8,1.5`,
      nine views by `BF_TEST_FREECAM` from 13.6 s, 300 frames): no crack at the seam in 210, 219 and 236 (the first
      build's 219 showed the sky through it, x 373-377, y 290-520), the heights' streaked cliff meeting the rock's
      squares; the tester's thin-line check (its slivers.py, contrast 90) finds the crosshair and the far floor's
      checker alone.
    * **Its cost**: the runs of "Its cost" above (`BF_FRAME_TIME_LOG=1 BF_GROUND_LOG=1 BF_TEST_HELP=0
      BF_TEST_SETTINGS=vsync=false BF_TEST_FREECAM=0.2,-50,30,30,-55,-25`, `BF_EDITOR_GROUND="0.5,new,64,0.5;
      0.5,brush,set;0.5,height,12;0.5,radius,24;0.5,falloff,0.6;0.5,strength,8;0.6,hold,0,0,2.5;
      3.5,carve,-20,6,0,20,6,0,2,8,2;6.0,carve,0,6,0,8,8,1.5;8.5,carve,0,4,0,24,8,1.5"`, no capture, stopped after
      26 s; the last carve's 24 m held to 12 by this build): the table's are eight of this build and four of the
      first's, run in turn (two pairs alternated). In some runs of both a frame or two of the 2 m or 8 m stretch
      took 60 ms to 1.9 s (the faces' threads up to 405 ms, or outside the rock's logged work), with other agents'
      demos and builds running: the alternated pairs had one such frame, 215 ms, in the first build's. Two more of
      each, beside this ticket's regression captures or two builds, were slower for both: the 12 m ball 10.5 / 25 /
      255 ms (median / 95% / most), the 24 m 39 / 49 / 49 ms (16 frames in the 1.5 s) and 13.5 / 66 / 357 ms.
    * **The save** (the recipe and `"BF_EDITOR_SAVE=12.5,cave test"`, 200 frames): "map file: "cave test" saved
      without its caves: the file has no rock yet (#653's part 6)", and on the status bar "Saved map "cave test"
      (its caves aren't saved yet)" (195).
    * **Found, not the rock's**: the tester saw a pickup in the tunnel creep up its curved floor (y -0.64 to -0.49
      in 7 s). Main does it on the heights too: 2909fad, a hill 8 m high, radius 14, falloff 100% round (0, -26)
      under the test map's pickups (`BF_STATE_LOG=1 BF_STATE_DUMP=d3c042c0`, 200 frames), three crept up its
      flank 0.13, 0.27 and 0.48 m in 10.7 s. play_pickups.rs `ground_up` takes ground steeper than MAX_TILT (26
      degrees) as level: a body there isn't slid down it. A ticket of its own. That pickup was one the hill had
      buried, let out when the tunnel was carved round it: main's Set height leaves 8 of the test map's 43 at the
      floor's height inside the recipe's hill (2909fad, the hill alone, the same dump, 100 frames), as #714's does.
    * **Nothing else changed** (`tools/capture_diff.py frames` against main's 2909fad): the five runs above and the
      tester's two, Set height, Lower, Smooth, Flatten, undo and redo on a 32 m ground (`--edit`, 130 frames) and
      the ground tool's panel open (`BF_EDITOR_TOOL=0.3,ground`, 60): 0 frames differ in each but the panel, its
      Caves heading and two rows (55 of 60, as with the first build).
    * `cargo test`: 184 in the library (2 more ignored) and 1316 in the bin (1 more ignored), with
      `the_seam_is_the_heights_edge_in_a_cliff`, `the_ceiling_over_a_body` and `the_rock_brushes_go_to_12_m`.
      `cargo build --bins`: no errors or warnings.
  * **#714's second review** (the third build, with main's 981d907, #145 and #705, merged in; the same hooks,
    frames looked at):
    * **The squad played from inside, facing across the tunnel** (the reviewer's: `BF_TEST_FULL_SQUAD=1
      BF_TOOLS_LOG=1 BF_MOVE_LOG=1 BF_TEST_FREECAM=11.3,-6,1,-16,0,-89 BF_TEST_PLAY=11.5`, 260 frames): "play from
      [-6.00, -1.02, -16.25] facing 0 deg"; the build before these fixes (the merge alone) put flint at [-4.25,
      6.95, -20.25] and hawk at [-6.80, 6.95, -22.00], on the hill; this one flint at [-5.24, -0.41, -17.40] and
      hawk at [-6.16, -0.41, -17.40], the four in the tunnel (177 to 259). From the chamber
      (`BF_TEST_FREECAM=11.3,0,1,-16,0,-89`): hawk at [-0.80, 6.95, -22.02] before, [-0.30, 0.05, -18.30] now, the
      four in the chamber. The squad menu there (the first recipe and `BF_TEST_SQUAD_SLOT=13,flint,empty;
      13,hawk,empty;14,flint,flint;14.5,hawk,hawk`): "squad slot 2 (Flint's place): Flint (h_023e2095) at [-4.26,
      6.95, -20.25]" before, at [-5.25, -0.41, -17.40] now; Hawk at [-6.16, -0.41, -17.40] (it was [-6.80, 6.95,
      -22.00]). The cells the recipe's carves took (`BF_GROUND_LOG`'s): z -19.5 to -12.5 for the tunnel, 3.5 m each
      side of its axis, -21 to -11 for the chamber.
    * **Facing along it** (the first review's, yaw 90 at x -6, 0 and -11): the same places as before and 0 frames
      differ against the merge alone.
    * **The camera**: no capture shows the eye over a hill pulled into a tunnel under it; the one tried (the low
      tunnel, Tex standing in its mouth facing out, the camera pitched down 1 rad) kept the eye 0.4 m off the
      pivot (the wall test met the hill behind him). `the_eye_is_held_under_the_rock_alone` has it: an eye 0.5 m
      over a hill with a tunnel through it, the ray from 1 m over the floor in the tunnel, held at the tunnel's
      ceiling less EYE_ROOM (1.9) without the fix, where it was with it.
    * **The first review's runs** (the edit views, play through the tunnel and back, the wall, the low tunnel,
      the grenade, play from inside at x -6, 0 and -11, the mesa, the save, the two jumps): 0 frames differ against
      the merge alone; the merge alone against the second build, 0 but the edit views' ground panel in 167 frames
      (5 to 171, x 23-291, y 108-402: #705's Shade row in its list). No "taken out of a rock" in any.
    * **Nothing else changed** (`tools/capture_diff.py frames` against main's 981d907): the runs of the first
      review's "Nothing else changed", and #705's Shade on a 32 m ground (`BF_EDITOR_GROUND=0.5,new,32;0.6,shade;
      0.6,radius,6;0.6,strength,1;0.7,hold,0,-9,1.0;1.9,stroke,-8,-6,8,-12,0.8;3.0,erase;3.0,radius,3;
      3.1,hold,0,-9,0.3;4.0,undo;4.8,redo`, 110 frames): 0 frames differ in each but the panel, its Caves heading
      and two rows (55 of 60).
    * `cargo test`: 185 in the library (2 more ignored) and 1332 in the bin (1 more ignored), with
      `a_place_round_a_leader_in_a_cave_is_in_it` and `the_eye_is_held_under_the_rock_alone` (both fail with the
      fixes taken out). `cargo build --bins`: no errors or warnings.
* **Squads in the NPC tool** (the predefined squads of the squad menu at the top of the NPC menu, in
  play and in the map editor; `--edit` on the flat floor with `BF_MUTE=1 BF_BACKGROUND=1 BF_TOOLS_LOG=1`):
  * **The list and a squad's spawn** (`BF_EDITOR_TOOL=0.5,npcs BF_TEST_POINTER=0.6,0.5,0.62
    BF_EDITOR_ROW=1.2,13 BF_TEST_KEYS=2.0,enter`, 45 frames at 15 fps): the browser reads "154 rows":
    Brutus, Flint, Hawk and Tex (under no heading), then "squads 10" (Campaign squad, Brute Force, Feral
    Hunting Pack, Shrike Raiders, Seer Coven, Ferguson Platoon, Terrorist Cell, Kingman Posse, Mutant
    Horde, V-Squad: each "4 NPCs", the squad icon), then the types' places (m01_a first); the default
    pick is Brutus (its copy at [0.00, -1.05, 0.73] at 0.60 s); row 13 picks V-Squad ("row 13 of 154
    shown: V-Squad (squads)", the status bar "NPCs: V-Squad (squads)", the note "0 spawned: a click in
    the world spawns the squad"); its four copies at 1.27 s: Corporal Stout h_0d7c89ef at [1.50, -1.05,
    3.98], Sgt. Gonzales h_184cf5ca at [-1.75, -1.05, 4.73], Private Cogburn h_ebc25f13 at [0.80, -1.05,
    6.48] and the Confed Marine h_186ff89d (Tex's place, the leader) at the pointer's ground [0.00,
    -1.05, 0.73], all facing -180 deg (the formation's half spacing round the leader: FORMATION's
    (-3, -6.5), (3.5, -8), (-1.6, -11.5) turned 180 deg, halved); with Enter at 2.0 s the four NPCs
    spawn at those same spots, enemy dummies ("NPC 1: enemy Corporal Stout (dummy) at [1.50, -1.05,
    3.98] ..." to NPC 4, the Confed Marine), each a placement of its own ("placement 1" to "placement
    4"), the status bar "Spawned V-Squad (4 NPCs)" and the toolbar "4 placed: 4 NPCs". Frames 21 and 36
    looked at: the four see-through copies round the cross, then the spawned squad at the same four
    places (the three behind the leader toward the camera, the last cut by the window's foot).
  * **Other squads and a single type** (`BF_EDITOR_ROW="1.0,10;1.6,5;2.2,0" BF_TEST_KEYS=2.6,enter`):
    row 10 Terrorist Cell (copies h_ebefd26c, h_03589fbb, h_1f330430, the leader h_1b39dea1), row 5
    Brute Force (h_ed26c1ea, h_f5d46d69, h_fbea9513, the leader h_fa6ca831 at [0.00, -1.05, 0.73]), each
    four at the same four places; row 0 Brutus (a type, under no heading) one copy, and Enter spawned one
    NPC ("NPC 1: enemy Brutus (dummy) at [0.00, -1.05, 0.73] ... type h_f1da9590"), no squad line.
  * **The menu in play** (`--test BF_TEST_FREECAM=0.3,0,3,0,0,-60 BF_TEST_KEYS="0.6,n;1.0,up;1.6,enter"`,
    45 frames at 15 fps): N opens "SPAWN NPC   (N / Esc: close)" with "[predefined squads]"
    (Ferguson Platoon, Terrorist Cell, Kingman Posse, Mutant Horde, "> V-Squad (4 NPCs)") above
    "[character types]" (Brutus, Flint, Hawk, Tex); Up from Brutus picks V-Squad, the panel listing
    "V-Squad (4 NPCs):" with "Brutus: Corporal Stout   Flint: Sgt. Gonzales" and "Hawk: Private
    Cogburn   Tex: Confed Marine", and "click / Enter: spawn V-Squad (4 NPCs) at the crosshair";
    Enter spawns the four at the crosshair's ground point [0.00, -1.05, -2.94] (the Confed Marine,
    the leader) and their places round it (Corporal Stout [1.49, -1.05, 0.31], Sgt. Gonzales
    [-1.76, -1.05, 1.05], Private Cogburn [0.78, -1.05, 2.81]), facing 180 deg, "Spawned V-Squad
    (4 NPCs)", the panel "4 spawned". Frames 18 and 27 looked at: the panel with V-Squad picked,
    then the spawned leader at the crosshair and the status message. Enter straight after N (Brutus)
    spawned one NPC (h_f1da9590) and Down once (Flint) one (h_023e2095). In the map editor the list
    and the copies are as before (row 13 V-Squad, four copies, four NPCs), and Down, Down, Up moved
    the pick one row a press (copies h_f1da9590, h_023e2095, h_1639d89c, h_023e2095); the squad
    menu's own list moved as before too (T, Up, Enter: "squad V-Squad (reloaded/v_squad) in all four
    slots", 4 of 4 slots put).
  * Unit tests: `the_npc_menus_squads_stand_before_the_types` (the pick's squad and type rows, in
    play and in the map editor, and a pick past the list),
    `a_step_moves_the_pick_through_the_squads_and_the_types` (`testsquad::step_row`: round the list
    from the types to the squads and back, the squad menu's keys and the NPC menu's in play),
    `the_npc_menus_panel_in_play_ends_above_the_item_box` (`npc_panel_text`: 20 lines at worst with
    ten squads and long labels, a squad picked; with the free camera's 6, the panel's 26) and
    `a_squads_members_take_their_places_round_the_leader` (`Preset::members`: the member in Tex's
    place at the click, the others at their own slots' places, an empty slot left out); `cargo test`:
    1472 in bf_play (1 ignored),
    223 in the library (2 ignored). `cargo build --bins`: no errors or warnings. The ghost on a world
    with unloaded squad types (a map that leaves some out) was not driven by a hook here.
* **The three new presets in the squad tool** (2026-12-19): the squad tool's list reads "163 rows"
  (the four slot rows, the nineteen predefined squads at rows 4 - 22, the types after); rows 20 - 22
  are the Hunter Lodge, the Shrike Assault Team and the Seer Zealots, each pick putting its members
  into the slots (Shrike Hound h_15d1a23e, Shrike Soldier h_e08868ca, Seer Follower h_16901a80 at
  Brutus's place), and the list and the grid show their group pictures (the frames and recipes are
  testtools/verified.md's; the grid at frame 95 shows the Hunter Lodge and the Shrike Assault Team,
  and at frame 132 of the last scroll 1 the Seer Zealots above the types).
* **The markers' icosphere** (#817, 2026-12-19; `--edit BF_MAP=flat BF_TEST_HELP=0.2 BF_TEST_STAYS=0.4,stays
  BF_EDITOR_FREEZE=0.45,on BF_TEST_PLACE="0.5,exp-gascan,0.45,-3,0" BF_EDITOR_LIGHT="1.0,row,0;1.1,place,-0.45,-3,0.2"`,
  45 frames, `BF_MUTE=1 BF_BACKGROUND=1`, the slot-1 build against main's af5e5bea; the freeze keeps the gas
  can's explosion from covering its marker): with the camera 1.2 m off (`BF_TEST_FREECAM=0.3,0,-0.55,-1.6,0,-14`)
  the bulb and the effect's marker are polygons of about the same number of sides before (the UV sphere) and
  after (the icosphere), and the same size: 29,531 white pixels against 29,542, 29,529 orange against 29,582;
  every other pixel of the frame the same. From 7.4 m (`BF_TEST_FREECAM=0.3,0,1.5,4,0,-18`) the two are round
  balls of about 1,000 pixels each, the same to the eye (133 pixels differ, on their edges). Why two
  subdivisions: the convex hull of each sphere's vertices, seen from fifteen directions (level, 14, 18, 45
  and 90 degrees down, each at three turns), has 16 to 28 sides for the UV sphere (22 on average), 16 to 22
  for two (19), 22 to 32 for three (26) and 12 to 18 for one (13).
* **The ray** (#839, 2026-12-19; build slot 1, this branch's debug exe against main's 03481730 built the same
  way, `--edit BF_MUTE=1 BF_BACKGROUND=1 BF_TOOLS_LOG=1 BF_EDITOR_FREEZE=0.45,on BF_CAPTURE_EVERY=2`): the
  selection picks what bevy's `MeshRayCast` picked. Each run put the pointer (`BF_TEST_POINTER`) on a grid of
  places from 4 s on, a place every 0.14 s, each followed 0.07 s later by `select,pointer` (`BF_EDITOR_EDIT`):
  12 x 9 places over the window, and after a `select,<what>` and a `look` at each thing, 6 x 6 over the
  window's middle (x 0.36 to 0.64, y 0.30 to 0.70; for the small things x 0.47 to 0.53, y 0.45 to 0.55):
  * the flat floor (`BF_MAP=flat`) with one of each thing the tools place (`BF_TEST_NPC="0.5,hawk,friend,dummy,6,24"
    BF_TEST_PLACE="0.5,supply crate,9,20,0;0.5,radiation barrel,11,20,0;0.5,medkit,2,22,0;0.5,Human turret (e05),0,16,0,0,friend;0.5,Human turret on its stand,13,15,0,0,friend;0.5,exp-gascan,4,24,0"
    BF_TEST_STAYS=0.4,stays BF_TEST_SCENERY_PLACE="0.6,sdm_e34:h_f455bbb6,4,18,0" BF_EDITOR_LIGHT="0.7,row,0;0.8,place,8,17,1.5"`),
    the window from `BF_TEST_FREECAM=4.0,6,4,32,0,-20`, then each of the nine looked at (the medkit, the
    effect's marker and the light's bulb on the small grid): 432 clicks, 88 picks of all nine;
  * e34: the console (h_09da26aa), a door (h_e7fb17bb), level objects 20 (the medkit), 528 (the iKhan-GPL),
    100, 200 and 300 looked at, then the window: 360 clicks, 212 picks of 36 things;
  * e05: the tower's turret (h_13e090b2) and its stand (h_1b0b40ec), objects 50 and 150, then the window: 252
    clicks, 179 picks of 27;
  * sdm_e34: the crate (h_e45338bd), the missile rack (h_128f3de2), the Kingman silo (h_ebace085, a building),
    objects 100 and 150, then the window: 288 clicks, 150 picks of 33;
  * sdm_e10: the hummer (fv_hummer_0), objects 300 and 500, then the window: 216 clicks, 162 picks of 27.

  Every selection line of the five runs' `BF_TOOLS_LOG` (1,649: the placings, the selections by name, the
  picks and the "nothing under the pointer"s) the same in the two builds, in order. The captures
  (`python tools/capture_diff.py frames`): e34's 451 frames, e05's 324, sdm_e34's 366 and sdm_e10's 282 the
  same, and the flat floor's 538 from the sweep's start (frame 46) on, with the white outline under the
  pointer in each; before it, frames 14 and 42 differ, where the scenery piece, read from its archive while
  the game runs, comes a frame sooner or later (the panel's "8 placed" against "9 placed"), as frame 44 did
  between two runs of this build. Frames looked at: the light's bulb selected (its yellow outline and ring),
  the NPC and the crate with their status lines, the same in both.
  * Its time (a build of each that printed how long the pick's mesh part took, the ray and the owner lookup,
    with `BF_FRAME_TIME_LOG=1` and no pictures saved, `BF_CAPTURE_EVERY=1000`; the two builds in turn, twice
    each): a pick on sdm_e10 (1,477 selectable meshes shown) 77.6 and 61.8 µs on average (95% within 108.7
    and 89.3) against bevy's 72.7 and 56.0 (104.1, 76.5); on e34 (1,499) 95.9 and 90.5 (162.1, 158.7)
    against 85.7 and 78.1 (139.1, 127.8); on the flat floor, once, 41.1 (53.4) against 25.7 (38.3). That is
    5 to 15 µs more, as bevy's box test runs on several threads (`par_iter`) and this one on one. The
    frames' main schedules took the same within the runs' spread: 3.8 and 3.0 ms on average against 3.8 and
    2.9 on sdm_e10, 5.2 and 5.0 against 5.5 and 4.9 on e34, 3.8 against 4.0 on the flat floor.
  * What there is to meet (the timing build counting, over each map's first 3 s with the pointer at the
    window's middle, the shown meshes the selection could pick): the 53 levels have 92 (mp2) to 3,078 (e06),
    the flat floor with the nine things above 60; none mirrors, one is scaled at all (on m03_b, its
    determinant 1.0013), and each is a triangle list with float positions.
  * The release exe: a release build of each that keeps its symbols (release.md's command, `nm --demangle`):
    main's has 167 symbols of bevy_picking's `mesh_picking` (`MeshRayCast::cast_ray`,
    `ray_intersection_over_mesh`, `ray_mesh_intersection`'s closures ...), this branch's none of them and
    the new test's instead (`editor_select::ray::front_hit`, `MeshRays::nearest`); release.md's "How it was
    checked".
  * Unit tests (play_editor_ray.rs): `a_hit_and_a_miss`, `its_edges_and_corners_are_met`,
    `a_ray_along_its_plane_misses`, `behind_and_back_faces_are_passed`, `every_index_format_is_met` (U16,
    U32, none, an index past the vertices, seven indices), `the_nearest_of_two_meshes` (in either order,
    the filter, the reach, both behind the ray, and the nearer turned away, so the farther is met through
    it), `a_mesh_is_met_where_it_is_placed` (moved, turned and scaled, 7 m off; mirrored through each of
    two planes; a scale of 0; a box that doesn't hold its mesh), `the_box_test` and
    `only_the_shown_meshes_are_met` (a world with a hidden mesh, one without a box, and the filter).
    `cargo test --bin bf_play`: 1,641 passed, 1 ignored; `cargo test --lib`: 266 passed, 2 ignored.
    `cargo build --bins`: no errors or warnings.
  * The review round (main merged at 1cf5116e, `bevy_mesh_picking_backend` off, the departures from
    `MeshRayCast` written down; the code's two changes leave what it does as it was: the entity settles
    the boxes' order, and a place with no inverse was passed over before too): the same runs on
    sdm_e10 and the flat floor, this branch's debug exe against main's `bf_main/bf_play_1cf5116e.exe`, no
    pictures kept (`BF_CAPTURE_EVERY=1000`). sdm_e10's 226 selection lines the same; the flat floor's 468
    the same but for where the scenery piece's placing comes among them, which moves from run to run in
    either build as its archive is read while the game runs (the 9th and the 10th line in main's two runs,
    the 16th and the 11th in this branch's), the other 467 the same in all four. The ray's tests with the
    new case (seven indices); `cargo test --bin bf_play`: 1,654 passed, 1 ignored; `cargo test --lib`:
    276 passed, 2 ignored; `cargo build --bins`: no errors or warnings. The release exe and the crates:
    release.md's "How it was checked".
  * Not compared: the drags (`BF_EDITOR_DRAG`) on their own, which start from the same pick (`sel.hover`);
    a mirrored mesh against bevy's, as there is none (above).
* **Doors that work** (#725, "Doors that work" above; 2026-12-26; this branch's debug exe against its starting point's,
  9c315a99, built the same way; `BF_MUTE=1 BF_BACKGROUND=1 BF_DOOR_LOG=1`, `BF_MAPS_DIR` a scratch folder). Each door
  is the one thing in a map file (`BF_TEST_MAP_FILE`) on the bare flat floor, as high over it as its level has it,
  at (0, 0) and facing +z, unless it says otherwise:
  * **The levels' own doors, and everything else, as before**: sdm_e34 through its door h_06537687
    (`BF_TEST_GOTO=-45.94,13.78,-56.38,8.02,30`), e01's panel and the gate it opens
    (`BF_TEST_GOTO=96.06,9.22,96.06,9.22,36.5 BF_TEST_USE=3.0,0.6`), m08_b's red panel as Hawk (`BF_CHARACTER=2
    BF_TEST_GOTO=61.46,14.87,61.46,14.87,24`, the same use), through m09_c's iris
    (`BF_TEST_GOTO=2,-271.6,24,-271.6,8`), 30 s of a bot match on mp8 (`BF_DEATHMATCH=1 BF_MATCH=2,-,7
    BF_BOTS_START=1`), the flat test map and the editor on sdm_e34, 1,280 frames; and the first 60 frames of fourteen
    more levels, which have every one of the 14 types between them (sdm_e01, sdm_e10, m01_a, m03_b, e10, m05_d, m05_y,
    e16, e23, m07_c, m08_a, m09_b, m14_b, m14_d; `BF_NO_FADE=1`): not one frame differs between the two builds, nor a
    line of their logs. `BF_SCHEDULE_DUMP=1`: the 781 systems there were are in the same order, and
    `PlacedDoorUpdate`'s 8 are new.
  * **Against a level's own door**: an automatic h_e7fb17bb put in the very place of sdm_e34's h_03639b03, and Tex run
    through both: each starts to open at 4.73 s and is open at 5.93; the level's starts to shut at 6.13, ours at
    6.20.
  * **All 14 types, automatic and shut** (`BF_TEST_GOTO=0,10,0,-9 BF_TEST_GO_AT=3`, at the way's own place for the
    ones it isn't at 0): each automatic one opens before Tex, he runs through, and it shuts behind him (the hut and the
    ramp, which his run ends in, once `BF_TEST_WARP` has taken him away); each shut one stops him, but the dropship's
    ramp, which hangs 2.45 m up and is walked under.
  * **The green switch** on the big gate (`BF_TEST_USE=3,0.8`): used at 3.60 s, lets through at 6.53, open at 8.53,
    starts to shut at 18.60, shut at 23.53. **The red one** on the door h_e7fb17bb, used by Hawk: she sets to work at
    3.47 s and the cover opens, used at 10.33, open at 11.53, starts to shut at 41.53, shut at 42.73. Tex with the
    squad (`BF_TEST_FULL_SQUAD=1`) orders her at 4.33 s, she walks up, and it opens at 12.73; Tex alone can't use it.
    Then the two switches of every type, green by Tex and red by Hawk, each in a run of its own: all 56 opened their
    door, and the Shrike gate's at each of the four heights its levels have.
  * **Nobody is shut in** (`BF_TEST_WARP`): with Brutus put in the green door's doorway at 7 s and taken out at 20, it
    starts to shut at 20.20; put there at 15.05 as it shuts, it opens again at 15.13. A hummer left standing under the
    big gate keeps it open till it drives on, 7 s past its time.
  * **On the dropship's ramp**: with Tex standing where it comes down (`BF_TEST_GOTO=0,22,0,12.3 BF_TEST_GO_AT=2`) it
    comes down round him, he isn't moved, and it doesn't block till he has left its place. A green one, its 10 s up at
    15.47 s, stays down with him on it and then under it, and starts to lift at 26.20, 0.2 s after he's taken away.
  * **The dead** (`BF_TEST_HURT`, `BF_RAGDOLL_LOG=1`): Brutus put in the open doorway of each type's automatic door
    and killed there, which shuts on him: he lies where he fell, no more than 1 cm up from there, and goes to sleep;
    only on the dome's sill does he go on twitching, about 1 cm, as he does there with the dome standing open. Before
    `Ragdoll::through`, ten of the 14 threw him about ([ragdoll.md](ragdoll.md)). The same with him half in the leaf
    (eight types) and where a leaf comes to stand open (the side door, the hut and the ramp). On the lowered ramp he and
    what he dropped fall to the ground as it lifts.
  * **Wrecks**: a hummer that stands in the big gate's way as play starts keeps it open; blown up at 4 s
    (`BF_TEST_VEHICLE_DAMAGE=4,1000,10,vehicle:0`), its wreck comes to rest at 5.33, the gate starts to shut at 5.33 and
    is shut round it at 10.27, and the wreck doesn't move. One blown up under the lowered ramp keeps it down, and so does
    one that reaches over the ramp with an end or a side alone: of six places round its end, the five where the wreck's box
    meets what the ramp moves through keep it down, and the one clear of it doesn't. A gate round
    sdm_e10's `fv_chopper_2` stays open till that has burst (`BF_TEST_EFFECT` with a hummer's blast, h_e0cb343b, four
    times), then shuts. Where a wreck comes to lie before the wall a switch hangs on, the switch stays where it was.
  * **A gun and a medkit in the doorway**, put there by the map file: the door shuts on them, and the medkit is taken
    and the gun's swap offered there afterwards. As the door first opens the medkit is let go of and settles 9 cm higher,
    on the door's sill. Under the ramp the medkit is taken after it has come down and lifted.
  * **Out of a made map with a door of it standing open**, into sdm_e34 and through its own h_06537687
    (`BF_TEST_LEVEL=4.0,sdm_e34`): nothing of the map stays (`BF_TOOLS_LOG=1`: "0 of its own"), and from there on every
    frame and Tex's way are those of the same run with that door a plain open piece.
  * **The sounds** (every level's sound library and language bank read, `BF_SOUND_LOG=1`): the nine the doors have and
    the red switch's are sound effects by the `Type` of their library entries, have no lip-sync, the same bytes in all
    five languages and a place to be heard from, and their waves are named for what they are: metal_door_1a,
    metal_gate_05_close, metal_door_5, obj_casp_door, metal_gate_05, metal_gate_01, eb_shrike_gate_03, metal_door_7,
    wood_door_8 and terminal_08. The tree hatch and the hut's door first had h_1e3f5b34 and h_1c5a37f2, which a router of
    m01_a and one of m05_y start along with their clips: speech by all four signs, Bratton's dxmi_bratton_m01013 and
    dxmi_bratton_m05041. No sound effect goes with either clip in any level. The two now play h_fa7f5d3f (wood_door_8) as
    they start to open and as they start to shut, and nothing else.
  * **Shots and hummers**: Tex fires at Brutus behind an automatic door while a friend steps on its plate at 4 s and
    off it at 7 (`BF_SHOT_LOG=1`): the seven bolts he fires while it lets through, from 4.93 to 7.73 s, go through it,
    one of them into Brutus; the ones before and after stop at the door. A hummer drives through the automatic big and
    small gates and is stopped by a shut one.
  * **One half alone**, on the six types that have halves: the way is free on the side of the half that opens, and the
    other half stops him.
  * **Open once** (`"stays_open": true`; `BF_SOUND_LOG=1`). The tree hatch, opening by itself: open at 11.40 s and
    still at 60, though Tex has been taken off its plate and put back on it. The big gate with somebody on its plate
    for 0.2 s (`BF_TEST_WARP`): it opens all the way, from 20.20 to 25.13 s, and is open at 50. The big gate with its
    green switch, whole and by its left half: used at 9.60 s, open at 14.53 and at 40, and the button held at 16 s and
    at 30 does nothing and has no prompt. The door h_e7fb17bb with its red switch, used by Hawk: open from 17.53 s and
    at 72, long past its 30 s, with the switch's cover open and its light green. Each plays the sound it opens with,
    once, and no other. Back in edit mode (`BF_TEST_EDIT`) it stands shut at once and silent, and opens again in the
    next play; the map loaded again (`BF_EDITOR_LOAD`) has it shut. In a squad deathmatch on sdm_e34
    (`BF_MATCH=5,5,0,0,1 BF_MATCH_ROUND=14`) one that is open since 8.47 s is shut as the next round starts, at 18.13;
    the same door without the setting, left open by the round, starts to shut at 18.27, when it finds nobody at it.
  * **Editing**: the settings, the leaf and staying open by the keys (`BF_TEST_KEYS`: C, Shift+C, Alt+C, Ctrl+Z,
    Ctrl+Y), by the panel's three buttons (`BF_EDITOR_OPTION=<s>,14`, `15` and `16`) and by `BF_EDITOR_EDIT`, on a
    selected door and on the scenery menu's next one, whose own buttons take a click too
    (`BF_EDITOR_CLICK=<s>,85,629`, `234,629` and `85,653`; `85,653` and `234,653` for a door without halves) and which
    goes in as they say; a switch and a door moved, turned, nudged, copied, pasted, duplicated and deleted, each
    undone and redone, with the switches where they should be after each step; a door moved in edit mode opens at its
    new place in play and leaves nothing at its old one (`BF_TEST_PLAY`, `BF_TEST_EDIT`). A map with five such doors
    saved, loaded and saved again holds the same, and so does one of six with `stays_open`. The build before it loads
    that map, all its doors shut, and leaves the new members out if it saves it. The unreleased build d2916086, which
    has all of them but `stays_open`, loads a map with it: the door opens and shuts again, and its save has everything
    but that. Release 0.2.1 loads a map of all 14 types set to green: it leaves the five sliding ones out, shows the
    other nine shut, and saves all 14 without their settings.
  * **Where the switches hang**: each type's two looked at on the bare floor, and 150 on five large made maps (not in
    the repository), in tunnels, passages and rooms and on open ground.
  * **Bots**: 80 s of that match on mp8 with a door of ours 1.3 m before each of four of its own. With manual doors left
    shut, 13 times a bot counts as stuck for 2 s, three of them more than once in a row, and the longest one stays by
    a door is 22 s; with automatic doors, two times, neither at one of ours; with none, never.
  * **What it costs** (`BF_FRAME_TIME_LOG=1`): on a made map of 335,000 triangles the game's systems take as long a
    frame with its 30 doors green as with them shut, 7 to 8 ms while editing and 4 to 5 in play. A map file's doors want
    their switches together, so they go into the arena together (`Arena::place_all`): on 347,000 triangles 30 shut
    doors are put in in one frame of 0.9 to 1.2 s, in the build before it as well, and 30 green ones with their 60
    switches in one of 1.1 to 1.3 s. That was each door copying the whole arena for itself. The ones that work and are
    ready in a frame go in together now (`Arena::place_doors`). On a made map of 3,000 pieces and 433,000 triangles,
    loaded as a player loads it (`BF_TEST_MAP_FILE` and no capture), the frame 30 of them go in in, green or automatic,
    took 0.80 to 1.06 s before and takes less than 0.08 now, and that of 36 took 0.77 to 1.10 s and takes 0.07 to 0.08.
    The 72 switches of 36 have a frame of their own of 0.08 to 0.09 s, before and now. One copy, with the doors added to
    it, is 25 to 55 ms of the doors' frame (`BF_TOOLS_LOG=1`). A capture run reads the doors' sounds and the switches'
    models on the main thread and puts the switches in in that same frame (`determinism::on`), so there it takes 0.1 to
    0.2 s longer than both together.
  * Tests: play_placed_doors.rs (`an_automatic_door_opens_and_shuts_behind_the_last_one`,
    `a_switch_keeps_it_open_for_its_time`, `nobody_is_shut_in`, `its_open_leaves_ask_before_they_block`,
    `the_dead_hold_it_only_till_they_fall`, `a_wreck_is_found_by_its_box`, `its_leaves_block_where_a_level_s_do`,
    `it_stands_with_the_clock`, `one_that_stays_open_never_shuts`, `staying_open_is_for_a_door_that_works`,
    `a_new_round_shuts_the_ones_that_stay_open`, on the levels' data `no_door_speaks` ...), play_testscenery.rs
    (`a_door_s_buttons_step_its_settings`),
    play_ragdoll.rs (`a_leaf_that_shuts_on_a_body_leaves_it_be`), play_door_switches.rs (`it_hangs_on_the_wall`,
    `it_hangs_on_a_leaning_frame`, `it_finds_a_wall_it_can_be_reached_on` ...), arena.rs
    (`a_placed_door_opens_and_shuts`, `doors_put_in_together_are_as_one_at_a_time`,
    `several_pieces_at_once_are_each_a_piece`), play_editor_maps.rs
    (`a_working_door_round_trips`, `a_working_door_is_read_as_written`) and, on the levels' data,
    `bf::pieces::door_tests`. `cargo test --lib`: 331 passed, 2 ignored; `cargo test --bin bf_play`: 1,965 passed, 4 ignored;
    `cargo build --bins`: no warnings.
  * Not checked: the sounds by ear, and a gamepad in use; both are the same code as a level's panel.
* **Things saved on placed pieces** (#1045): a bare flat map with a 32 m ground and a hole in it, six
  copies of one of `sdm_e34`'s pieces (a 5.6 m tower, its top 5.3 m up) on the ground, hung past the edge,
  over the hole and under the ground beside it, with NPCs, medkits, guns, a turret, supply crates and hummers
  put on them by the hooks and saved (23 things). Without the fix, loaded for editing or for play, the guard
  on the piece on the ground came down 5.6 m, the ones past the edge and over the hole were moved onto the
  ground, the one under the ground fell to -1000 m, the medkit on the piece on the ground came down and the
  two others fell out of the map (guns, turret, crates and hummers stayed), and a save wrote the guards' wrong
  places. With it every place is the saved one, in edit and play, after F5 and back (also with F5 pressed while
  the load still waits for the pieces) and over a second save, and F5 from a piece past the edge puts the
  whole squad on it. After a delete and its undo every one is on its piece too, but the NPC deleted and
  undone stands 2.3 cm from where it was saved: the undo makes it where it stood when deleted (`record`),
  and it had edged that far.
  `BF_TEST_SCENERY_FAIL=mp1` with an `mp1` piece and a piece the list hasn't: the rest is made at 3.2 s and both
  are reported. A map with no scenery, and `sdm_e34` through two F5 round trips, give the same frames (130 and
  170, `capture_diff.py`) and state lines as without the fix. On a large made map (1,239 pieces) six people on
  its pieces, which without the fix came down 4 to 50 m off, stand where they were put.
  * The review round, each against the build before it. A 16 m ground with a hole under the first formation
    place and a tower hung so that its roof is less than a step over the floor there, and another past the
    edge under the third, played from the map's start (`BF_TEST_PLAY=6,start`): two of the squad fell out of
    the world in the first frame, and now they're put on the ground beside. A piece of the large map deleted
    5 s into its load: before, the save at 40 s was refused, its 11 turrets (all that waits there) came at
    77 s, and the next save had the piece again; now the load ends at 18 s, the save lacks only that piece, and
    the map loaded again has one thing fewer. With `BF_TEST_SCENERY_HANG=mp1`, Ctrl+S at 20 s and a second load
    at 22 s are refused, the wait gives up on the piece at 63 s and the save at 150 s has all 27 entries where
    they were.
