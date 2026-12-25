# Campaign state: game flags, objectives and cash (#221)

`src/bf/gameflags.rs` (the flag tree), `src/bf/campaign.rs` (the missions), `src/bin/play_flags.rs`
(the state as the game keeps it), `src/bin/play_objectives.rs` (the MISSION OBJECTIVES menu). The
level's gamevar and score triggers that read and write it are [triggers.md](triggers.md)'s. This
is the tutorial's step 2 (#28's plan; the first slice of #25). Everything here is read from
default.xbe (the addresses are in the code's comments and in [code-map.md](code-map.md)) and
checked against the tutorial's takes (`todo/28-tutorial/`, their `.watch.csv` logs: the member
flags, the objectives' `state`, the clock); what's fitted says so.

## The game flags

`common/default-gameflags.xmb` (the file campaign-bf.xmb's root names, h_1a468238
"default-gameflags"; schema `gameflags`) is a tree of folders and records: 504 records, each a
float, an int or a bool as the schema types it, with a value and a default. The game keeps one
tree per save slot (the session's vtable +0x210); its records are {name hash, value, default,
type}, found name by name (FUN_000782c0), read as a float (FUN_00077e80), an int (FUN_00077e00) or
a bool (FUN_00077e40), and written by FUN_00077eb0: a float as it is, an int truncated, a bool
true unless |v| < 1e-6. A path names a record folder by folder:
`missions/m00/h_eaf792f4/state` (h_0630ae70 is "missions", h_e26b9b3e "m00").

Reloaded keeps one tree as long as bf_play runs, level after level, as a campaign carries it
(`flags::Campaign::flags`), through the mission flow ([mission.md](mission.md)). The front end's
START on JOIN CAMPAIGN gives it (`Campaign::start`, #226 and #741): a new campaign's from the
defaults, a saved one's as its file holds them, with `campaign/difficulty-setting` written
(SELECT DIFFICULTY's -4, 0 or 4: the session's +0x230, 0x7c750); a run started at a map (BF_MAP)
makes it from the defaults as its first level starts. In a mission the difficulty is that flag
(the session's +0x234, 0x7c720; `BF_DIFFICULTY` still overrides it). The campaign's file keeps it
(below, "Saved campaigns"). Only a mission's triggers see it: on a
multiplayer map the gamevars have no flags (they read 0 and write nothing) and the score-triggers
no cash, so a match doesn't touch the campaign's (inferred: [triggers.md](triggers.md),
"Gamevar-triggers").

## The missions (`common/campaign-bf.xmb`)

`bf::campaign::Campaign`: the squad's four `squad-char`s (tex, brutus, flint, hawk), the three
extra members `h_1f45a087` (the Confed marine types h_ef8787e4 Sgt. Gonzales, h_f48ed65e Private
Cogburn, h_fd89e6c8 Corporal Stout), and each mission (`<level h_046391fd="m00">`): its zones
(`file-name`, and `h_ed54d255`, the squad members a zone doesn't have: the tutorial's "brutus hawk
flint"), its primary and secondary objectives (`PATH`, the objective's flag folder;
`display-id`, its line; `h_f71c3e99`, its cash on the end screen: 5000 and 1000 in the
tutorial). A list attribute is the attribute repeated, one value per name.

## The squad's flags

Two sets of flags say who is in the squad.

* **The save-game slots** `campaign/save-game/character-1..4/{archetype, h_03761692, ...}`. When
  the level asked for is the first zone of its mission, or has no mission (FUN_0007f730: the
  session's +0x6c, 0x80dc0, compared with the level's name in any case, FUN_00234c90; #741 corrected
  "a level other than the current one"), the session's +0xb4 (0x841e0)
  sets them back to their defaults (FUN_00083fb0), clears the save-game cash (FUN_000846b0), then
  fills them (FUN_00084230): first the squad members the zone has (the session's +0xec,
  FUN_00080f20: the `squad-char`s not in its h_ed54d255), alive (`h_03761692` true); then as many
  extra members as the zone lacks (+0xf0, 0x80ff0), alive only if a player controls the type. In
  the tutorial: slot 1 Tex alive; 2-4 Gonzales, Cogburn, Stout, not alive. e40: Tex, Brutus,
  Flint, Hawk, all alive.
* **The member flags** `<type>/h_03761692` (default-gameflags' top-level `<tex>`, `<hawk>`,
  `<brutus>`, `<flint>`, `<h_ef8787e4>`, `<h_f48ed65e>`, `<h_fd89e6c8>`: all false by default).
  Only the session's +0xbc writes them (FUN_000814b0, in a mission), from four places:
  * a squad-type character's set-up (FUN_0012f440) sets its type's to 1: each placed one as the
    level loads, a spawn's clone;
  * its death sets it to 0 and its revival back to 1 (the character's +0x144, FUN_00112830);
  * a spawn-trigger with h_0fa4f510 whose template is a squad-type character, as it links
    (FUN_00209890), sets it to whether the session counts the template in the squad (+0xb8,
    0x83ee0: its save-game slot alive, or a player controlling its type, or no slot of its type
    at all);
  * a spawn from a trigger without h_0fa4f510 sets it to 1 (FUN_00209900).

  That gives every value the takes show: tex 1 and the marines 0 at the tutorial's start (take03's
  `1|0|0|0`: the marines' five placements set theirs, then their spawn-triggers' links clear
  them, their slots not alive); `0|0|0|0` while Tex is dead (take05, take08) and 1 again when he's
  recloned; Cogburn and Stout 1 once the V-squad's spawns (no h_0fa4f510) have run (take11's
  `1|0|1|1`). The start marines' spawns at the farcast are re-armable (clones): each clone's
  set-up sets its flag, the member check takes it away at once (its death clears the flag again).

The level's gamevar-triggers test the member flags (the tutorial's four at its first update:
the farcast flashes, the co-op hint, the V-squad); a spawn's join and member check (FUN_00209900,
[triggers.md](triggers.md)) come in that order: the join (0x8d430) puts a squad-type copy in the
player's squad (the V-squad's two marines, #265, from which the d-pad takes them), and the check
reads the save-game slots.

## The cash

The campaign mode's squad (mode+0x1c, made with the mode as each level starts) keeps the
mission's cash (`flags::Cash`): its own totals, what went in under the null name above and below
0 (+0x2c, +0x30), and a map of entries by key, each a sum and a count (+0x38). The player's stats'
**score** is another count, kept apart ([stats.md](stats.md), #214): +1 or -1 a kill or a death,
with no award or difficulty step.

* **A score-trigger** (OPERATE, 0x20ba00): its `amount` x (1 + 0.1 x the difficulty) with
  h_11819686 (all 75 of the data's), into the totals (FUN_0005c5e0; every score-trigger's key is
  the null name). The difficulty is the session's n (play_damage.rs `Difficulty`: STANDARD -4),
  so the tutorial's 5000 and 1000 are $3000 and $600: take12's end screen ("Primary Objectives
  +$3000", "Secondary Objectives +$600").
* **A death** (FUN_00157070, on the character's CBT_DEAD): its type's award (`<base><h_1edc28b5
  amount ...>`, `character_type::Award`) x (1 + 0.1 x n), keyed by the type's display name
  (type+0x120) when its award kind (h_e925f48b, `show-on-debrief`) is 2 (every character that pays),
  else unnamed (`award_key`, below), to the campaign squad when h_f61ecbaf is set (whoever killed it: the marines'
  kills count) and to its own squad when h_199ff965 is and it's on the squad's side
  (FUN_0005c730). The Red Hand 100: +$60 each (take12: "24 x Red Hand +$1440"); the four squad
  types -5000: -$3000 (take12: "1 x Tex -$3000"); the three marine types -1000: -$600. Every other
  type's award is 0.

* **The cash display** (#176): each amount above also takes a popup on the player's HUD, the
  text that rises above the radar (FUN_000b1bb0, FUN_000b1d70; [play/cash-display.md](play/cash-display.md)):
  "+ 780" in green for the player's own kill, "+ 3000" for an objective, the pale blue "+ 300" of
  a squadmate's kill, the dark red "- 3000" of a squad member's death. `Campaign::show` queues
  each amount (`play_flags.rs`: `award`, `object_award`; `play_triggers.rs`: `score`) and
  `play_cash_display.rs` draws them. A death's first share passes the killing hit's attacker
  (`Player::killer`), the second (a squad member's penalty) none; a score-trigger's amount is
  always the player's own. An object's award passes the character the object kept as its killer
  (#492: `Scenery::killer`, FUN_00156e50 / 0x22a450 at CBT_DEAD), and an explosion chain's kills
  the character that set off its first object (FUN_00156300); a turret's bolt has none (its record
  names the turret).

take12's end screen, from those: Cash Awards +$5040 (3000 + 600 + 1440), Cash Penalties -$3000,
Cash $2040. The record also counts the squad's members who die on the level (+0x20: FUN_00115d50
at 0x115e10, unless a cutscene has the world), the end screen's "Operatives Lost". The end screen
([mission.md](mission.md), #226) shows them: "Cash $x / $5040", 5040 being the zone's
`max-score` (BRUTAL's 11760) back at STANDARD (11760 / 1.4 x 0.6), x the penalties plus the
awards capped at it; take05's "$-1526" is a frame of the number counting to $-3000.

## The gate objectives (#262)

Some objectives are gates a console opens, and the console's own gamevar-trigger completes them: its
USE_OBJECT ([triggers.md](triggers.md), "Usable objects") writes the objective's `state` flag and
its score-trigger pays the objective's cash. e23's two primary objectives: console h_f9bcceaf sets
`open-main`'s (h_12f6e3b9 is its hash) and the objectives menu then reads "Open the main gate.
(completed)", +$1200 (2000 x 0.6 at the demo's difficulty); h_ebb2af83 sets "Open the rear gate."'s
(h_fbd70481), +$1200. m14's three secondary ones, "Open the first / second / third gate.", are
m14_a's h_f761dcc1 and m14_b's h_ec688d7b and h_e56fbded, set the same way by their consoles,
+$48000 each (80000 x 0.6); the menu wasn't opened on those. The chains run end to end from the
console's use; each mission's own ticket checks the rest of its objectives.

## The MISSION OBJECTIVES menu

The game's BACK (VB 62, OPEN_OBJECTIVES_MENU) opens it over the game in a mission, but not
during a cutscene (FUN_0008c8c0 opens no menu while the world's cutscene bit is set, #222:
[cutscenes.md](cutscenes.md)), nor under another menu that holds the game's clock (its opener,
FUN_0008c8c0, is a step of the world update, which stands under their pause; the Squad Command
menu also turns the player's game input off, BACK's binding with it, FUN_000c11f0, where the item
list's second input lock keeps it on, FUN_000ac080: #440; #319: the pad's BACK closing the Squad
Command menu opens nothing); Backspace or I (or the pad's Back; in a test session only I, since Backspace
leaves the map there: the product owner's call of 2026-12-20). Backspace or I again, Enter, Space, or the
pad's A or B close it. The game's clock
stops under it (take04: the clock held at 60275 from the press at 62.6 s to the B at 74.5 s), so
the demo's does: `frame_dt` is 0 (nothing in the world moves: characters, triggers' timers,
effects). The menu takes the controls: the keys and mouse buttons pressed in a frame it's up
(the one it opens in and the one it closes in too) are taken from the frame's input before the
game's systems run, so Space or Enter closing it doesn't make Tex jump or click a test tool's
panel, and Backspace waits; `read_input` passes nothing to the character, which stops firing
and aiming, and a Tab held as it opened doesn't step the item when let go. It shows at once,
whole (take04: in the first frame after the press), over the HUD.

It's game-options' menu h_0cfeaf6f, 470 x 360 at (85, 60) on the 640 x 480 screen:

| What | From |
|---|---|
| Panel | the picture h_0d0ce2e2: the bar h_f5392b60 (512 x 32, alpha 180) at the top and, flipped, at the bottom (y 328); the body h_ee1efd50 stretched to 470 x 296 at y 32 |
| Title | "MISSION OBJECTIVES" (h_08300dcd), centred in (2, 2) 246 x 24, style h_e53b67a8: 153 209 251, outlined black, 16 pt |
| Headings | "Primary Objectives:" (h_e7ba5b50) at (8, 40), "Secondary Objectives:" (h_e4ff251d) at (8, 182), h_0a959b2e: 153 209 251, 14 pt |
| Lists | `primary-objectives` (33, 76) 400 x 100, `secondary-objectives` (33, 214) 400 x 106, h_ff54aaed: 30 110 150, outlined, 14 pt, centred up and down. Their lines (FUN_000f8480 / FUN_000f8540): each objective whose `enabled` flag is true (FUN_000f8310), its text, then " (completed)" (h_eb2ff8cb) for state 1 or " (failed)" (h_fdc04956) for -1, each followed by a "\n" |
| Legends | "A Accept" (h_18291278) at (12, 332), "B Back" (h_f1e06461) at (136, 332), h_e35bb628: the button's letter in the icon font h_0e38a4ca at 12 points (its record 0x3c5fe8 on the atlas h_0e233fad, FUN_000cd5d0: outlined discs, cut flat on top; drawn as the tutorial panels' legends, [hints.md](hints.md)), then the word, 153 209 251, 12 pt |

Measured on take04's frame at 63.0 s (1.5 px a unit), as the demo places them: the capitals
13.3 units tall at 14 pt, 10.0 at 12 pt; the title's glyphs at 15.5 (a fit: the take's are 21 px
where the demo's font draws 19 at 14); the headings' capitals 5.3 under their boxes' tops (a fit);
the lists' line pitch 24 units (the height the menu gives a 14 pt line), the lines and the empty
one after the last centred in the box (take04's single lines at 166.7 and 308.0, the rule's 167.3
and 308.3); the words' first ink 2.3 (headings) and 3.3 (lines) right of their boxes. A line
wider than its box wraps (the tutorial's primary does with " (completed)"): no take shows one.

## Saved campaigns (#741)

`src/bin/play_campaign_saves.rs`, with the store of [saves.md](saves.md) (`CampaignSave`: a campaign's
whole tree, written as what differs from default-gameflags) and the front end's screens
([menu.md](menu.md) § Campaign, `play_campaign_menus.rs`). A campaign is a file,
`saves\campaigns\<name>.toml`; the session's current campaign (its +0x58c) is `Campaign::save`, the
name START took; a run started at a map (BF_MAP) has none and writes nothing.

**What the save puts in the tree first.** Each save is the session's +0x1f0 (0x7ee90): in a
campaign's mode with a tree, it runs 0x7e9b0 (`Campaign::mark_progress`), then, with a current
campaign, queues "Saving..." for 1 s and writes the file (FUN_0007f4b0, OPEN_EXISTING, then
FUN_0007f2c0). 0x7e9b0 sets two int flags of the `campaign` folder:

| Flag | What 0x7e9b0 writes |
|---|---|
| `campaign/h_f8ea029f`, the progress (`PROGRESS`) | the 1-based index of the mission of the level asked for (the record's +0x14 is its day, but the saved int is the index: the tutorial 1, Rescue Brutus 2, Cemetery Gates 3 ... The Anvil 18; leads §1.3, and B3 stages 4 for missions 1-4), if higher than it is; with nothing asked for after the last mission, the index of the one played |
| `campaign/h_fa24c672`, the zone to resume at (`RESUME_ZONE`) | the name hash of the level asked for (its file-name, FUN_002383b0: m01_a is 0x1b65a547, take07b's), or 0 after the last mission (0x46d064, a zero in the BSS) |

The session's campaign entry copies both (+0x48, +0x4c, 0x78f90); SELECT CAMPAIGN's A reads the
progress there (FUN_000f3fb0: under 2, a new campaign, SELECT MISSION is skipped, unless the campaign is
named "VENGAR", a cheat's name it compares); SELECT MISSION (#742) lists the missions through it plus
the first locked one and opens on the resumed mission; FUN_000f4c00
the zone (the level a chosen mission starts at: the zone when it is one of the mission's, else its
first). Reloaded reads both from the file's flags.

**The moments** (each run with the level asked for at that moment):

| Moment | The game | The level asked for | Before the save | After it |
|---|---|---|---|---|
| START on JOIN CAMPAIGN | FUN_000f3040 -> FUN_00084d50 -> the session's +0x1fc (0x7ede0), then FUN_00102210 | the level START plays, as JOIN CAMPAIGN's spinner shows | a later zone: FUN_00082160 (the extras out); a mission's first zone: +0x150 (the players' slots: not Reloaded's) | "Saving Campaign..." (1 s); FUN_00102210 the install file's last campaign and profile, 0x7b5f0 ("Saving...", 0.5 s) |
| a zone's end | the level-over trigger (0x207fe0, after a zone-trigger asked for the next zone at 0x207e82) -> +0x1f4 (0x7ed30) | the next zone | +0xa0 (the squad's state: FUN_00082920, #231, `save_squad`: FUN_000816f0 the slots, FUN_00081d10 the store) and +0xa4 (the zone's cash: not done), FUN_00082160 | if it wrote, FUN_0007ba50 (the unlocks, #739: "Saving...", 0.5 s, when written); "Saving Campaign..." (1 s) |
| a mission's end | the end screen's success, FUN_00106d10 -> +0x1f8 (0x7ec40) | the next mission's first zone (+0x70, 0x84b60: the least day above the mission's), or nothing after the last (0x7ee90's `last`) | the mission played made the level before (+0x64); its results merged into `campaign/mission-results` (#742); FUN_00082160 | as a zone's end |

FUN_00082160 puts out the save-game slot (its alive flag and current-weapon 0) of each extra marine
the zone asked for takes in its missing members' places (+0xf0, 0x80ff0) that no player controls
(`Campaign::extras_out`). The status lines are the code's at a zone's end (no take films one); at
START and at a mission's end they are take01's and take12's as before, whatever is written (take12
shows no 0.5 s line at the mission's end).

**A saved campaign played.** A on its row reads the file (`Saves::load_unless_locked` over default-gameflags, #860), and
START plays it: its flags as they were saved (`Campaign::start`), at the mission and zone SELECT
MISSION took (`campaign_saves::start_level_for`, FUN_000f4c00: the chosen mission's own zone when the
save's `RESUME_ZONE` is one of its zones, else its first; the resumed mission when the list is passed),
from its start, through its pre-movies. A campaign saved at the tutorial's end starts Rescue Brutus'
m01_a; a campaign whose progress is under 2 passes SELECT MISSION and starts where it resumes. The
list, its states, score and medals are [mission.md](mission.md) "SELECT MISSION".

**The last played character (Reloaded's own).** The original game has no campaign flag for the
character in control: its player slots (FUN_000820d0, FUN_000823b0, FUN_00082160) are runtime state,
and default-gameflags names none, so `last_character` is Reloaded's own key in the campaign file's
`[campaign]` section (`hawk`, or `h_xxxxxxxx` for any other type; absent until a character is
played). It records only a main squad character (`Campaign::main_squad`: tex, brutus, flint, hawk):
a joined extra marine (the tutorial's V-squad) is the controlled character (`player_kind`) but not
the campaign's last played one, so `Campaign::controlled` keeps the mission's leader (tex) in
`last_character`. Each save writes it: START and RESUME keep the file's, a zone's end takes the
`Player`'s (`Campaign::save_squad`), and the per-frame `deaths` and the end screen's save take it
too (`play_flags.rs`, `play_endmenu.rs`). At START/RESUME and at every zone (`restore_squad`), if
that character is in the level's squad and its saved slot is alive it takes control (swapped into
`Player`); a joined marine not in the squad yet waits for its spawn trigger's join
(`play_triggers.rs` `spawn_copy`), even when its fresh save-game slot isn't alive yet
(`Campaign::joinable`: an extra marine with a spawn trigger without h_0fa4f510, the tutorial's
V-squad), and otherwise the level's leader stays, or on a carried zone a living member takes over a
dead controlled character. A saved extra marine without a join-capable spawn in the level (m01_a)
is dropped at `begin_level` for the level's leader, and its slot is not kept alive, so its
start-marine spawn is taken away; the tutorial's V-squad joins through its own spawns, and once it
takes control `last_character` becomes the leader (tex), so the next mission starts as tex. The
saved character doesn't count as controlled before it joins (`Campaign::in_squad` reads the actual
`player_kind`). `BF_CHARACTER` still wins as a test hook.

**JOIN CAMPAIGN's character choice.** The spinner lists the zone's available squad members in
squad order (campaign-bf's `<squad-char>`s, the session's +0xf4: FUN_00080f20). The original
game's list also adds the extra marines that fill its missing members' places (`<h_1f45a087>`,
FUN_00080ff0: the V-squad, Sgt. Gonzales, Private Cogburn and Corporal Stout), but Reloaded's
single-player choice omits them: they are reserved for co-op players 2-4 (Reloaded's own;
co-op's character selection isn't offered yet: the other quadrants are still disabled). It opens on
the saved campaign's last character when the zone has it, else Tex; Left / Right, the wheel or the
spinner's arrows with the mouse scroll it, and START
passes the selected character as
`last_character` to `Campaign::start`, so the level starts as it (when the zone has it and its
spawn joins) and the campaign file saves it. The original game's slot record (+0x130, its +0x10
the choice) is runtime state; Reloaded's `last_character` is its own record of the same choice.

**The squad carried to the next zone (#231).** At a zone's end, before `zone_end` saves the campaign,
`Campaign::save_squad` (play_mission.rs, the session's +0xa0: FUN_00082920 -> FUN_000816f0 and
FUN_00081d10) writes each squad member's save-game slot: `archetype`, alive (`h_03761692`), the two
weapon keys and their clips (`weapon-one`, `h_e8769c0a`, `weapon-two`, `h_157bb0d2`), `current-weapon`
(1-based; 1 for a dead member), rounded `hit-points` and the inventory selection pair
(`h_07694553` / `h_0800dc00`). It also writes the squad store `campaign/save-game/squad/inventory`: its
`item-count` and each item's `archetype` and `amount`, the reserve's ammo, grenades, Medkits and other
items in the store's (category, index) order (`play_inventory.rs` `carried_stacks`). At a later zone's
start (`Campaign::carried`: not a mission's first zone and not a fresh BF_MAP run), `begin_level` keeps
the slots (FUN_0007f730 rebuilds only a mission's first zone), `restore_squad` restores them
(FUN_00129080): a dead member is taken out of the squad and its placement inventory is skipped
(Reloaded's own: if it was the controlled character, a living member takes control); a member alive
with `current-weapon` above 0 gets its saved weapons on `enemy.weapons` (the gun slots' places are
kept in the save and on restore: a released slot 0 writes `weapon-one` 0 and leaves `weapon-two`'s
gun and clip in slot 2; no guns when both keys are 0), its clips, current weapon slot, hit points
(held to its maximum) and inventory selection (`CarrySpawn`, put on its body by `spawn_unit`, with
an empty stand-in for a gap before a gun), and `play_inventory.rs` `start` restores the saved store
and skips that member's placement inventory. A member restored with one gun keeps to one until the
mission ends (#930): the switch never draws the empty slot, and a gun picked up replaces the one in
hand ([pickups/weapon-pickups.md](pickups/weapon-pickups.md) "The use"). A
member with `current-weapon` 0 keeps its placement's inventory. A mission's first zone clears the
slots and the store and starts from the placements (FUN_00083fb0, FUN_00084230, FUN_00089ea0). What
isn't carried per member: the game's `h_f02f13eb` / `h_10323f44` fields and per-member inventories
(Reloaded has one shared squad store), and joined marines beyond the four squad types.

**QUICK CAMPAIGN and RESUME LAST (#743).** CAMPAIGN TYPE's two conditional buttons are tested when
the screen opens (`TypeState`, `play_campaign_menus.rs` `type_state`): QUICK CAMPAIGN (h_00245356,
FUN_000f7340) needs a free `QUICK%03d` name (h_13e3990c "QUICK", 0x7e1f0, the first free number, 32
campaigns at most; Reloaded's own: a number whose name a profile or a file of either saves folder
has isn't free, [saves.md](saves.md) "Default names"); RESUME LAST (h_1b744c5f, FUN_000f7560) needs
the install file's last campaign to load, its `campaign/h_fa24c672` to be one of its missions'
zones, and the last profile to be on disk (a built-in's name or a made profile, `Profiles::named`).
A failed test draws the button in its style's disabled colour (h_ea5acf71: 100 100 100 200,
FUN_000ef3a0), still selectable, whose A gives the error sound. The game's disk-free-block test for
QUICK CAMPAIGN (over 9 blocks, S.vt+0x268) is dropped on PC (#743's out of scope).

* **QUICK CAMPAIGN's A** (FUN_000f7230): makes a campaign of that name with the default flags
  (0x7e570, "Saving..." for 1 s; FUN_00102300; a refusal shows the game's words in the message box,
  whose A comes back to CAMPAIGN TYPE), at STANDARD (game-options' easy, 0x7c750 with -4), stores it
  and the profile in force as the last played (FUN_00102210, 0x7b5f0, "Saving..." 0.5 s), saves it
  at the tutorial's first zone (0x7ede0: "Saving..." 1 s then "Saving Campaign..." 1 s) and plays
  the zone's pre-movies, LOADING and the tutorial. The campaign is then on SELECT CAMPAIGN.
* **RESUME LAST's A** (FUN_000f7140): puts the last profile in force, makes the last campaign current
  with its saved flags and starts at its `RESUME_ZONE` (S.vt+0xd4 and +0x74) at STANDARD, saves it
  there (0x7ede0: "Saving..." 1 s then "Saving Campaign..." 1 s, take09) and plays its pre-movies,
  with no profile, campaign, difficulty or mission screen. (take09's "Saving Campaign..." is the
  queue's; its first second is 0x7ee90's "Saving..." as in `restart`.)

**The mission results (#742).** At a successful mission's end, before the campaign's save,
FUN_00106d10 reads the mission's record (S.vt+0x1dc, 0x82c10) and merges the run's: `best-score` (the
larger; the end screen's capped cash), `max-score` (the mission's possible), and the medal bits
(completed and all-cash by difficulty, DNA and no-loss; OR'd in). Reloaded's
`Campaign::record_mission_results` writes them at
`campaign/mission-results/<mission id>/{best-score,max-score,medals/<bit>}`; default-gameflags has no
such folder, so `ensure_mission_results` adds every mission's before a save is read or a new campaign
is made. The keys are the mission ids (`m00`, `m01`, ...; B2's statuses use them), and a medal once
earned stays. Its squad is the save-game slots' (`in_squad`): a
later zone keeps the slots the save left, as FUN_0007f730 rebuilds them only at a mission's first
zone (The squad's flags, above); its objectives' flags are as saved, and so would its save-game cash
totals be, but nothing writes them yet (FUN_00082980 at a zone's end: #496).

## Test hooks

* `BF_FLAG_LOG=1`: at a level's start the campaign's squad, the save-game slots, the member flags
  and the mission's objectives' flags; every flag write after (the time, the path, the value
  before and after, who: a gamevar-trigger, FUN_0012f440, FUN_00209890 ...); at a later zone's
  start each member restored (weapons' slot, clips, hit points, selection), each dead member taken
  out and the controlled member's hand-over; and the body that took the saved state, with its hit
  points of its maximum. `BF_FLAG_LOG=all`
  lists the whole tree at the start too. The objectives menu logs its lines as it opens. Since
  #741, at START where the flags came from (`flags: the campaign "CAMP001"'s (n flags)`, or a new
  campaign's, from the defaults) and the difficulty written (0x7c750); at each save of the campaign
  its flag writes (0x7e9b0: the progress and the zone to resume at; FUN_00082160: an extra's slot
  put out) and the save itself (`campaign: "CAMP001" saved at the zone's end (0x7ed30)`, or not
  saved and why: no campaign of its own, no saves folder, the store's error).
* `BF_FLAG_SET=<path>=<value>[;...]`: sets flags at the level's start, after the squad's set-up
  and before the triggers' first update. The path is names or h_xxxxxxxx joined by `/`
  (`h_f48ed65e/h_03761692=1;h_fd89e6c8/h_03761692=1`: both V-squad marines present, so the
  tutorial skips the V-squad); the value a number or true / false. (The objectives' `state`
  is set back to 0 by the tutorial's own first update.)
* `BF_CASH_LOG=1`: every change to the cash: who, the amount and its scaling, the total and the
  record; and each amount handed to the cash display (`cash display: +780, the player's own`) and
  each popup taken or merged (play/cash-display.md).
* `BF_TEST_OBJECTIVES=<s>[,<open s>[,<key>[,backspace]]]`: opens the objectives menu at that time (the game's
  clock), for that long (2 s by default, in real time, or the capture's steps under `BF_CAPTURE`:
  the game's clock stands still meanwhile). With a key (`space`, `enter` or `i`), that key's press
  closes it, put into the frame's input as a player's would be; the press must not reach the game.
  The fourth field, backspace, presses Backspace to open it through the controls.

```sh
# the tutorial's start: the squad slots and the member flags (take03's 1|0|0|0)
BF_MAP=tutorial BF_FLAG_LOG=1 BF_MUTE=1 BF_BACKGROUND=1 cargo run --bin bf_play
# both objectives through their chains, then the menu at 7 s: "(completed)" twice, $3600
BF_MAP=tutorial BF_FLAG_LOG=1 BF_CASH_LOG=1 BF_TEST_OBJECTIVES=7,2 \
  BF_TRIGGER_FIRE="trigger_router103,ENTER_DETECTOR,1;trigger_router38,ENTER_DETECTOR,1;trigger_router50,ENTER_DETECTOR,1;@TUTORIAL_terrorist_0,DESTROYED,3;...;trigger_calculator344,ENTER_DETECTOR,6;trigger_calculator346,ENTER_DETECTOR,6;trigger_calculator348,ENTER_DETECTOR,6" \
  cargo run --bin bf_play
```

## Verified

`BF_MAP=tutorial` unless said, `BF_MUTE=1 BF_BACKGROUND=1`, captures at 15 fps, the logs read and
the frames looked at:

* **The start** (`BF_FLAG_LOG=1`): the slots Tex alive, Gonzales, Cogburn, Stout not; the member
  flags tex 1, the three marines 0, brutus, hawk, flint 0 (take03's `1|0|0|0`); both objectives
  `enabled` true, `state` 0 (written 0 by h_ed0c1544 and h_e0a5fecf at the first update). The
  four member tests at the first update: Tex's TRUE, the marines' FALSE; calculator496 counts 1 of
  4 (the co-op hint stays, as take03 shows it), calculator501 none (the V-squad stays, take11).
* **The primary** (`BF_TRIGGER_FIRE`: routers 103, 38, 50 at 1 s spawn the twelve, their copies'
  DESTROYED at 3 s): router99 passes the twelve to h_e8ea7ba2, at 12 h_fb6dc902 starts timer193,
  whose pulse 1.5 s later pays score510's 5000 x 0.60 = +3000 and sets
  `missions/m00/h_eaf792f4/state` 0 -> 1 (h_11b9e83d).
* **The secondary** (calculators 344, 346, 348 at 6 s, as the three building plates feed them):
  calculator345 at 3: `missions/m00/h_1f7b9cf2/state` 0 -> 1 (h_089d8e5f) and score509's 1000 x
  0.60 = +600. Total $3600.
* **Deaths** (`-- --test`, three Red Hand dummies in front of Tex, `BF_TEST_FIRE=hip`, then
  `BF_TEST_DIE=6`): +60 each, "3 x Red Hand +180" (take12's "+ 180" in its cash display); Tex's
  death: his flag 1 -> 0 and -3000, "1 x Tex -3000".
* **The award kind** (#491; e05, `BF_TEST_HIT=1.0,1.5 BF_TEST_HIT_NEAR=42.21,-58.90` as play/turrets.md's shot-to-death, then the
  level-over trigger `BF_TRIGGER_FIRE="h_f5182ad9,TIMER_PULSE,4"` and `BF_END_PRESS="y@9;y@11"`):
  the turret's 600 is "cash +600 (...)" with no key in `BF_CASH_LOG` (awards 600), the end screen
  says "Cash $600" and the cash page "Cash Awards + $600" with no "1 x Turret" line (main's has
  it); the popup "+ 600" is the same. A kind-2 kill (the tutorial's frozen Shrike Heavy "+ 780",
  Tex's death "1 x Tex -3000" and the squad-killed pages) and the no-payment scenes (e34, the
  objective's "+ 3000") are 0 frames different from main's `capture_diff.py frames`.
* **The kind on m07_c and m14_a** (#491, the tester's checks): m07_c's two Shadoons
  (`-- --test`, `BF_MAP=m07_c BF_TEST_GOTO=-58.0,0.0,-58.0,-1.0,53 BF_TEST_NPC="0.3,h_<placement>,enemy,
  frozen,-58.0,-5.0,53" BF_TEST_NPC_HP=0.6,all,1 BF_TEST_FIRE=hip BF_CASH_LOG=1`): h_f56b2c00 (type
  h_e904cfa4, kind 1) gives an unnamed +3000, h_14dd1e54 (type h_1eabe1bd, kind 2) gives "1 x
  Shadoon"; m14_a's turret +900 is unnamed.
* **The popups** (#176, `BF_CASH_LOG=1`, captures at 30 fps against #129's takes 17 and 21, the
  tutorial's take12, the Friendly Fire 2 and Sonic Grenade videos, #145's take15 and #233's
  take24): a Shrike Heavy kill "+ 780" green, the objective "+ 3000" green, an AI squad member's
  kill "+ 300" pale blue, Tex's death "- 3000" dark red, three pulses within 0.4 s one popup
  "+ 9000", at the takes' place, size, colour and rise; the details and the numbers are in
  [play/cash-display.md](play/cash-display.md).
* **The farcast and the V-squad** (`BF_TRIGGER_FIRE=trigger_router_confed_one_fx,USER1,1;...two...;
  ...three...;trigger_spawn64,USER1,2;trigger_spawn76,USER1,2.2`): each start marine's clone sets
  its flag, is taken away (the save-game slot not alive), its flag back to 0; spawn64 and spawn76
  set Stout's and Cogburn's: tex 1, Gonzales 0, Cogburn 1, Stout 1 (take11's `1|0|1|1`).
* **The menu** (`BF_TEST_GOTO=57.5,68.22,56.8,68.22 BF_TEST_OBJECTIVES=1,2`, take04's spot, against
  take04's frame at 63.0 s): the panel, headings, lines and legends at the take's places within a
  pixel or two (the legends since #224: the 12-point icon discs line up to the pixel, the words'
  capitals 396.0-408.0 as the take's); the title's 176 units across to the take's 183 (the take spaces its letters
  wider). With both objectives completed (the chains above, the menu at 7 s): "Eliminate every
  terrorist at their main base." / "(completed)" (wrapped) and "Investigate all terrorist
  buildings. (completed)". It's whole in its first frame; the world's frames while it's open are
  identical (the clock stopped), and a `BF_TRIGGER_FIRE` due at 7.5 s waited for it to close.
* **A new campaign** (#226: the front end's path at HARD, `BF_FLAG_LOG=1`): the flags made anew
  from default-gameflags.xmb (504), then `campaign/difficulty-setting -4 -> 0 (0x7c750: SELECT
  DIFFICULTY)`. Tex's death counts "operatives lost 1" (take05's), not while a cutscene has the
  world.
* **Regressions**: sdm_e34 (a multiplayer map: no member check, the menu doesn't open; door
  h_10616962 opens and closes from its plate as before); e40 (the four slots alive, their flags
  1, its two objectives read; the squad spawns as before).
* **Saved campaigns (#741)**, with the saves in a scratch folder (`BF_SAVES_DIR`), the front end's
  path driven by `BF_MENU_PRESS` (mission.md's first command; for a saved campaign
  `a@0.5;a@2.0;a@4.7;a@7.3;a@12.5;a@15.7;a@25.2;start@27.9`), `BF_SAVE_LOG=1 BF_FLAG_LOG=1
  BF_MISSION_LOG=1`, each run on the folder the run before left:
  * a new campaign, an empty folder: `CAMP001.toml` made at DONE (menu frame 223, under "Saving..."),
    saved at START with `campaign.h_f8ea029f = 1` and `campaign.h_fa24c672 = 89316401` (the tutorial),
    and `install.toml`'s `last_profile = "DEFAULT"`, `last_campaign = "CAMP001"`;
  * SELECT CAMPAIGN then lists CAMP001 and New Campaign, on CAMP001 (against take05 10.5 s and take06
    36.8 s: the rows, the echo, the legends, Delete Campaign lit); A, SELECT DIFFICULTY on STANDARD;
    START, the tutorial; the canister, the objectives and the ending fired (pickups/dna-canisters.md's
    hooks): the mission's end at 14.07 s saves progress 3, the zone 459646279 (0x1b65a547, m01_a), the
    slots, Tex's member flag and both objectives' state 1, then `install.toml`'s unlock;
  * the next START plays Rescue Brutus' m01_a (zone 0: its slots rebuilt, FUN_00083fb0 and
    FUN_00084230); its zone's end (`BF_TEST_GOTO=80.06,-30.5,80.06,-32.63,87` and the zone hooks of
    pickups/dna-canisters.md) at 3.13 s: FUN_00082160 for m01_b's two extras, the zone 7140605
    (0x006cf4fd, m01_b) saved, then the unlocks; "Saving..." (1 s), "Saving..." (0.5 s) and "Saving
    Campaign..." (1 s) over the fade and LOADING (frames 47-54 and the LOADING frames after);
  * the next START plays m01_b (zone 1): its slots not rebuilt (no FUN_00083fb0 or FUN_00084230
    line), FUN_00082160 at START; that START's save wrote the file it had read, byte for byte;
  * two campaigns, CAMP002 picked, X: the box (side by side with take08 9.5 s: the same box, words and
    legends), B keeps it, X and A delete it and the list comes again on CAMP001 (take08 17.74 s);
  * the refusals: a campaign file of a later version: the list's message "Unable to load "CAMP001"."
    first, then New Campaign alone; DONE on the name that file holds: "Saving..." and "A saved game by
    that name already exists."; DONE with the name cleared: the keyboard's box, the error sound, no
    "Saving..." (take04 10.0 s); each box's A back on New Campaign. 32 campaigns: the list's window
    moves at its edges to New Campaign (0x102e60), whose A shows "You have already created the
    maximum number of campaigns.";
  * with no saves folder (every recipe of the pages before #741), after merging main's #762 and
    #769, against main's ed2fbd3: the front end's path to the tutorial (45 map frames) 723 pictures
    the same as main's (`capture_diff.py frames`), and 2 more LOADING frames on the branch (the
    cover's length follows the pipelines', [testtools/captures.md](testtools/captures.md)); the
    tutorial's pickup and ending (380 frames) 0 differ; `BF_SCHEDULE_DUMP=1` (tutorial, 5 frames),
    grouped by schedule: 27 schedules, 745 lines, identical. Before the merge, m01_a's zone's end at
    the map (240 frames): 11 differ, each by single pixels, from frame 85 (m01_b), where two runs of
    main differ in 23 (that capture doesn't repeat on main either); its log: m01_b keeps m01_a's
    slots now, as FUN_0007f730 rebuilds only a mission's first zone, where main rebuilt them;
  * after that merge, a new campaign and a delete again, on an empty folder: CAMP001 made, saved at
    START and `install.toml` written as above; X and A on it: the box (menu frames 150-165), the file
    deleted, the list again with New Campaign alone (frames 190-225);
  * after merging #744 (profiles), against main's 74ea185: the front end's path to the tutorial, 711
    pictures the same, and 11 more LOADING frames in main's run (made while the tests built). On an
    empty folder, a made profile (`"a@0.5;a@2.0;a@4.7;y@7.3;a@10.3;a@15.8;a@21.0;a@24.2;a@26.8;a@36.3;start@39.0"`:
    New Profile, DONE, Accept, then New Campaign, DONE, STANDARD, join, START): `install.toml`
    `last_profile = "PLAYER001"` at DONE, then at START `last_profile = "PLAYER001"` and
    `last_campaign = "CAMP001"` together; JOIN CAMPAIGN's quadrant names PLAYER001 (menu frames
    540-570). The campaign file holds no profile (the game's saved game doesn't either). The next run,
    DEFAULT chosen on SELECT PROFILE (`"a@0.5;a@2.0;a@4.7;up@7.0;up@7.5;a@8.5"`): `last_profile =
    "DEFAULT"`, `last_campaign = "CAMP001"` kept, SELECT CAMPAIGN on CAMP001 (frame 199).
* **The squad carried and DEL** (#231): `cargo build --bins` has no errors or warnings;
  `cargo test --bin bf_play saved_members_and_items_read_the_slots`,
  `restore_squad_brings_back_the_carried_state`,
  `restore_squad_keeps_health_and_selection_without_guns` and
  `menu::delete_acts_as_x_on_the_campaign_lists` pass. In the binary (`BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none BF_SAVES_DIR=<scratch>
  BF_CAPTURE=<scratch>/cap BF_SAVE_LOG=1 BF_PROFILE_LOG=1`): DEL on SELECT PROFILE
  (`BF_MENU_PRESS="a@0.5;a@2.0;a@4.7;y@7.3;a@10.3;a@15.8;b@19.8;delete@22.5;a@24.5"`,
  `BF_MENU_FRAMES=420`) asks, A deletes (`profiles: deleted "PLAYER001"`, the file gone,
  `last_profile "DEFAULT"`); DEL on SELECT CAMPAIGN (`"a@0.5;a@2.0;a@4.7;a@7.3;a@12.5;a@15.7;b@19.5;delete@22.0;a@24.0"`,
  `BF_MENU_FRAMES=400`) asks, A deletes (`saves: deleted ...\CAMP001.toml`).
* **The carried squad in play** (#231), `BF_SAVE_LOG=1 BF_FLAG_LOG=1 BF_INVENTORY_LOG=1
  BF_AMMO_LOG=1 BF_MISSION_LOG=1`, a scratch `CAMP001.toml` with progress 3 and resume zone m01_a
  (`h_1b65a547`), menu `a@0.5;a@2.0;a@4.7;a@6.5;a@8.5;a@10.5;a@12.5;a@14.5;start@16.5`, movies
  `BF_MOVIES_SKIP=1,2,3`, the zone hooks (`BF_TEST_GOTO=80.06,-30.5,80.06,-32.63,87` and
  `BF_TRIGGER_FIRE` as in pickups/dna-canisters.md), `BF_CAPTURE_FRAMES=280 BF_CAPTURE_EVERY=15`:
  * m01_a to m01_b with `BF_TEST_HEALTH=61 BF_TEST_CLIP=17,5 BF_TEST_SWITCH=1.0
    BF_TEST_AMMO=2:123,6:7 BF_TEST_INV="Frag:2,Medkit:1" BF_TEST_ITEM=Medkit`: the zone's end at
    3.13 s wrote the campaign's slot 1 (Tex alive, weapon-one 205370917 clip 17, weapon-two -90302819
    clip 5, current-weapon 2, hit-points 61, selection group 5 index 0) and store (item-count 4:
    High ROF Ammo 123, Shotgun Ammo 7, Frag 2, Medkit 1), zone m01_b (`0x006cf4fd`), and the save;
    m01_b's start logged `flags: tex restored (FUN_00129080): weapon slot 2, clip [17, 5], hit
    points 61, selection Some((5, 0))`, the body `flags: tex's body from the save: weapon slot 2,
    clips [17, 5], hit points 61 of 115, selection Some((5, 0)) (FUN_00129080)`, the store `5
    stacks; the save game's store (4 items) and the remaining placements` (the saved four plus
    Brutus's Cutter Ammo 75), the reserve `type 2 123, type 6 7, type 7 75`, and the item box
    Medkit; the dead extra slots 2-4 were not rebuilt;
  * a campaign resumed at m01_b (`0x006cf4fd`) with Brutus's slot alive and Tex's slot dead: Tex's
    placement's inventory was skipped (restored) and Brutus was taken out (`flags: brutus is dead in
    the save: taken out of the squad`), his Cutter Ammo 75 too: the store held only the saved High
    ROF Ammo 55, Frag 1 and Medkit 1, and Tex's body took its saved state;
  * the same with Tex's slot dead and Brutus's alive: `flags: the controlled tex is dead in the
    save: taken out, brutus takes control (Reloaded's own)`, `flags: brutus restored ... weapon
    slot 1, clip [9, 0], hit points 47, selection Some((2, 0))`, Brutus's body `hit points 47 of
    105`, the store only the saved High ROF Ammo 55 and Frag 1 (both placements skipped), the item
    box Frag.
  * the same at m01_b with only `weapon-two` saved (`weapon-one` 0, clip 5, `current-weapon`
    2): `flags: tex restored ... weapon slot 2, clip [0, 5]` and the body `weapon slot 2, clips
    [0, 5]`, so an empty slot 1 stays empty and the gun stays in slot 2.
  * Not checked this way: a member dying during m01_a (the trigger clock stops at the controlled
    character's death, so the zone triggers after it don't fire); a saved campaign at m01_b with a
    dead slot covers that restore path.
* **QUICK CAMPAIGN and RESUME LAST** (#743):
  * On an empty saves folder (`BF_MENU_PRESS="a@0.5;a@2.0;down@3.0;down@3.5;a@4.0"`,
    `BF_MENU_FRAMES=90`): QUICK CAMPAIGN enabled, RESUME LAST grey and selected, its description still
    shown; A on it plays the error sound (h_e47668bc).
  * QUICK CAMPAIGN (`"a@0.5;a@2.0;down@3.0;a@3.5"`): QUICK001.toml made with no differing flags,
    `install.toml` `last_profile = "DEFAULT"`, `last_campaign = "QUICK001"`, the campaign saved at
    the tutorial with `campaign.h_fa24c672 = 89316401` and `campaign.h_f8ea029f = 1`; the log's
    `status line: "Saving..." for 1.00 s`, `for 0.50 s`, `for 1.00 s`, then "Saving Campaign..." for
    1.00 s; the mission flow starts tutorial (h_e26b9b3e, zone 0), the pre-movies play.
  * RESUME LAST on that folder (`"a@0.5;a@2.0;down@3.0;down@3.4;a@4.0"`): enabled, A goes straight
    to the tutorial (h_e26b9b3e, zone 0) with the campaign saved at its resume zone and the two
    status lines, and no intermediate screen; the install file is not written again. The briefing
    captures show "Saving Campaign..." over the cutscene.
  * With QUICK001 saved: QUICK CAMPAIGN makes QUICK002; SELECT CAMPAIGN then lists QUICK001,
    QUICK002 and New Campaign, opening on QUICK002.
  * QUICK CAMPAIGN's refusal (checked with a folder in place of `QUICK001.toml`; since #794's default
    names pass over it, and A reads the names again, so this can't be repeated that way: only a file that
    appears in that same moment is still refused as taken): the box says "A
    saved game by that name already exists.", with "Saving..." on the line; A Accept comes back to
    CAMPAIGN TYPE on QUICK CAMPAIGN.
  * RESUME LAST with the made profile PLAYER001 and the save at m01_a: `profiles: chose "PLAYER001"
    ... (RESUME LAST)`, mission h_eb6caba8, m01_a (zone 0), the two status lines; only the
    campaign file was written.
  * Disabled branches: 32 campaigns make QUICK CAMPAIGN grey and A gives the error sound; a missing
    last profile (GONE) and a bad `campaign/h_fa24c672` (12345) each make RESUME LAST grey and A
    give the error sound.
* **The last played character** (real game, `BF_SAVE_LOG=1 BF_FLAG_LOG=1 BF_MISSION_LOG=1`, a
  scratch `CAMP001.toml`): at m01_b with `last_character = "brutus"`, START and RESUME LAST both
  logged `flags: the last played brutus takes control from tex (Reloaded's own)` and kept
  `last_character = "brutus"` in the save; at m02_a with Hawk selected (`BF_TEST_SELECT=2,1.0`),
  the zone's end (`BF_TRIGGER_FIRE="h_07823fb3,0,1.5;h_f36c98cf,0,2.0"`) saved
  `last_character = "hawk"` and m02_b's start logged `flags: the last played hawk takes control
  from tex (Reloaded's own)`.
* **The last played joined marine** (real game, `BF_SAVE_LOG=1 BF_FLAG_LOG=1 BF_MISSION_LOG=1
  BF_TRIGGER_LOG=1 BF_MOVE_LOG=1`): a scratch `CAMP001.toml` at the tutorial with
  `last_character = "h_f48ed65e"` (Cogburn), `BF_SCRIPT=off` and
  `BF_TRIGGER_FIRE="trigger_router_confed_one_fx,USER1,1;trigger_router_confed_two_fx,USER1,1;
  trigger_router_confed_three_fx,USER1,1;trigger_spawn64,USER1,2;trigger_spawn76,USER1,2.2"`
  still logs `flags: the last played ... isn't in this level's squad yet: waiting for its join
  (Reloaded's own)`, takes the three start-marine clones away at 1.00 s (`FUN_00209900, 0x83ee0`),
  joins the V-squad marine at 2.00/2.20 s (`... is the last played character: taking control
  (Reloaded's own)`), and `BF_MOVE_LOG` moves the controlled position from Tex's (65.55, 74.04) to
  Cogburn's (-21.11, -76.27) (Stout's (-16.92, -75.42)). A joined marine is not the campaign's last
  played character: a fresh QUICK CAMPAIGN at the tutorial with Cogburn selected (`BF_TEST_SELECT=2,2.0`)
  or Stout (`0,2.0`), `BF_TEST_GOTO=-55,80,-55,80`, the V-squad spawns and the tutorial mission-end
  recipe (`BF_TRIGGER_FIRE` with the three start-marine routers, `trigger_spawn64,USER1,1.2`,
  `trigger_spawn76,USER1,1.4`, `trigger_timer193,10,3`, `trigger_calculator345,10,3.1`, `3.2` and
  `3.3`, `h_f82e0ba6,ENTER_DETECTOR,4.5`, then `h_0ae8006e,USER1,1` for Cogburn or `h_1605d239,USER1,1`
  for Stout; `BF_END_PRESS="a@1;a@3"`) saves `last_character = "tex"` at the mission's end, not
  Cogburn's or Stout's. Continue loads m01_a with `campaign squad tex, brutus, flint, hawk`, Tex's
  member flag 1 and Cogburn/Gonzales/Stout 0 (`FUN_00209890`), takes `trigger_spawn212` (Cogburn) or
  `trigger_spawn325` (Stout) away at 1.00 s (`FUN_00209900`), and logs no "last played" restore; the
  frame shows Tex in m01_a ("Rescue Brutus" / "Chapter 1"). The saved-campaign START at m01_a starts
  at Tex's (79.63, -100.54) with both start-marine spawns taken away. The same hand-made
  `last_character = "h_f48ed65e"` save through the tutorial mission end also saves
  `last_character = "tex"`, and m01_a's flags are Tex 1, extras 0, `trigger_spawn212` taken away.

## Not done here, or not known

* **The cash display** (#176) is done ([play/cash-display.md](play/cash-display.md)); not done there: the
  split-screen sizes. (The deathmatch's kill message, the victim's name through the same container,
  is #886's: [play/kill-message.md](play/kill-message.md). Done in #492: a turret killed by an AI squad member shows as another's, #233's take24's
  pale "+ 600", and so do kills by a turret's bolt; a chain the player set off is his.)
* **Carrying the flags to the next mission**: take12 shows Cogburn's and Stout's flags back to 0
  once Rescue Brutus (M01_a, no marines) has started (`1|0|1|1` -> `1|0|0|0`); what clears them
  in the original game isn't traced (the squad's save at a level's end, FUN_00082920, resets only
  Stout's, through FUN_00082040). Reloaded clears them at m01_a's start through the start-marine
  spawn-triggers' member check, FUN_00209890 (`... not in the squad`): Tex's flag stays 1 and
  Cogburn's, Gonzales's and Stout's go to 0, and the mission starts as Tex (the joined marines
  don't carry as `last_character`; see "The last played character").
* The no-loss medal uses the level's losses (`Numbers::lost`), not a mission-wide count: the game adds
  save-game/h_08b97eea, which #741 doesn't write yet.
* **Saved campaigns** (#741): a zone's end doesn't write the session's +0xa4 (FUN_00082980 the zone's
  cash, #496; FUN_00083a50 the DNA found, campaign/save-game/dna-archetype; FUN_00083c20 the
  operatives lost), nor the players' character records (FUN_000820d0, FUN_000823b0) or the co-op
  slots (+0x150, 0x7ff50). Reloaded's own `last_character` above is not those records: it keeps only
  the last played main squad character's type (the mission's leader, tex, while an extra marine is
  controlled). The squad's state (#231) is written at a zone's end and restored at the
  next zone (FUN_00082920, FUN_00129080, FUN_00089ea0); its per-member `h_f02f13eb` / `h_10323f44`
  fields aren't. DELETE (the keyboard's DEL) acts as X on SELECT PROFILE and SELECT CAMPAIGN
  (`play_menu.rs` `delete_as_x`), as the mouse's X legend does. The pause menu's RESTART MISSION and the end screen's Replay Mission
  don't save: the game runs the session's +0x1fc (0x7ede0) for them as for START, Reloaded only at
  START. SELECT MISSION is done (#742; an earlier mission replayed moves the resumed zone, take07b);
  QUICK CAMPAIGN and RESUME LAST are done (#743, above), except QUICK CAMPAIGN's disk free-blocks
  test, dropped on PC. The list is sorted by name; the game lists the
  campaigns in the order its start found them, one made in the run last. The default name is the
  first free in any case (the game compares as is), past a profile's too (Reloaded's own, [saves.md](saves.md)
  "Default names"). The boxes' sounds: the keyboard's are the code's
  (0x10d870), the lists' A and X the select sound (a guess). No take films a campaign's zone end, so
  its three status lines are the code's. The mission's end shows take12's three lines whatever is
  written: "Saving..." 358.4-360.4 s and "Saving Campaign..." 360.5-361.4 s (todo/28-tutorial
  take12), where the code queues 0x7ee90's "Saving..." (1 s), FUN_0007ba50's (0.5 s) and "Saving
  Campaign..." (1 s); no other "Saving..." (h_07246856: 0x7b5f0, FUN_0007ba50, 0x7d6e0, 0x7dbc0,
  0x7df10, 0x7e570, 0x7ee90) runs on FUN_00106d10's path, so the take's extra half second is open.
* The title's letters are spaced closer than the take's.
* A wrapped objective line isn't in any take; nor are more lines than one per list.
* The random operands' seed (FUN_00233b90's) is the demo's own; the data's random operands (13
  gamevars, A kind 4) aren't in the tutorial.
* A score-trigger's h_1747360f (bit 0) isn't read by its handler; an award's h_e925f48b (type+0x12c) is
  read by FUN_00157070 (0x1571f7, `cmp eax, 2` at 0x1571fc): 2 passes the dead character, so
  FUN_0005c730 keys the record by its type's name; any other value none, so the amount goes to the
  null totals. Not every payer has 2: 1 is on all ten paying turret records ("Turret", 1000 and
  1500), the m07_c Shadoon (5000), three object types of class game (200, 400 and 250000) and about
  twenty character types that pay nothing; the Seer Pylon (class game, 800) has 2. **The demo
  applies the rule** (#491): `award_key` (play_flags.rs), used by `award` and `object_award`, keys
  by the type's name for 2 only, so a turret's payment goes to the unnamed totals (the end screen's
  Cash Awards and the cash earned count it, no "1 x Turret" line) and the popup is the same.
  Not done: the class-game object types' own awards (200, 400, 250000, 800, and the m07_c
  Shadoons' 5000 as game objects) aren't paid by the demo (the first four are ticket #493); `per_damage` and `on_hit`
  (`award-per-hitpoint` h_ffc62853, `award-on-damage` h_06961311) are set by no type, and the demo
  pays deaths only.
* Under the menu the pad's presses aren't taken from the game's other systems as the keys' and
  the mouse's are (the demo reads the pad in few places).
