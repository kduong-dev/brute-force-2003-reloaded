*Part of [play/](README.md).*

### The cash display (#176)

`play_cash_display.rs`: the green "+ 780" that rises above the radar when a kill pays, the green
"+ 3000" of an objective, the pale "+ 300" of a squadmate's kill and the dark red "- 3000" of a
squad member's death (and, in a match, the victim's name for the one who killed him,
[kill-message.md](kill-message.md), #886), from the game's cash display widget (FUN_000b1a00 and its fifteen text
widgets; their rows are in the HUD's [code map](../code-map/hud.md): FUN_000b1a00, FUN_000b1bb0,
FUN_000b1d70, 0xb1e70 ...). The campaign's cash ([campaign.md](../campaign.md), "The cash") hands
it every amount it adds.

* **What it is.** A container widget of the player's HUD (class h_f0bc0b1b, vtable 0x3a0004:
  FUN_000b1a00; update 0xb1ac0) holding a ring of 15 text widgets (FUN_000b1a40 makes them,
  FUN_000b1c70 constructs each: age 0, life +0x54 = 1.6 s, rise +0x50 = 96 units, the body font
  h_0c626fd5 at 16 then set to 12, FUN_000bb600: `BODY12`). The demo has one such display, the
  player's (`Pool`); the nodes are made with a level's first payment, so a level that pays
  nothing has none.
* **Where the amounts come from.** FUN_0005c730 (a death's award, FUN_00157070: the type's
  `<h_1edc28b5 amount>` x (1 + 0.1 n)) and FUN_0005c5e0 (a score-trigger's amount, handler
  0x20ba00) call FUN_000b1bb0 to take a popup and FUN_000b1d70 to set it on the display of every
  human player. The demo queues them on `Campaign::shown` (`Campaign::show`, play_flags.rs:
  `award`, `object_award`; play_triggers.rs: `score`) and `CashUpdate` drains them each frame.
  On STANDARD (n = -4, x 0.6): a Shrike Heavy 1300 is "+ 780" and a Soldier 500 "+ 300" (take 17
  to 22 of #129), a Red Hand 100 "+ 60", the objectives 5000 and 1000 "+ 3000" and "+ 600"
  (the tutorial's take12), the squad types -5000 "- 3000", the marines -1000 "- 600". A turret's
  kill-reward (1000, 1500 for the Shrikes' x 0.6) is "+ 600" in #233's take24.
* **Taking a popup (FUN_000b1bb0).** The ring's last widget (+0xa4) is merged into when it is
  shown, younger than the container's window (+0xa8, 0.4 s) and of the same own flag: a burst of
  kills adds up in one popup that keeps its age. Otherwise a last popup under half the window old
  is pushed on by 3 / 96 x 1.6 = 0.05 s and the next widget is taken (age and value 0, own and
  name flags clear, 0xb1c48 / 0xb1c5d); the ring wraps at 15. `Pool::take`, `next_widget`. A name
  text (below) is never merged into.
* **A name text (FUN_000b1b80, FUN_000b1cc0; #886).** The kill message takes a widget with merging
  off (`next_widget`), then sets it: the victim's name, age 0.01, value 0, green (own) or the pale
  blue, flagged a name text (+0x5c bit 1; `Pool::set_name`). No amount merges into it while it
  holds the name: the widget's next take clears the flag with the own bit, and so does the popup's
  end (0xb1ec1). It rises, fades and ends as the amounts do.
* **Setting it (FUN_000b1d70).** A fresh popup's age is 0.01; a merged one adds the amount to its
  value and keeps its age. Its text is `"+%8.0f"` (0x40d720) of the value, or `"-%8.0f"`
  (0x40d710) of its size at 0 or less: a sign, then the number in eight places. No "$": the
  "+ $ %d" of the common strings (h_1a06da6d) is the mission bonus list's, and #129's spec
  guessed it here. The colour, stored red, blue, green: the player's own gain green
  (30, 190, 30), another's gain the HUD's pale blue (192, 215, 255, FUN_000b87a0), the player's
  own loss red (160, 32, 32, FUN_000b8820), another's loss dark red (90, 10, 10). `Pool::set`.
* **Own and another's** (FUN_0005c730 with FUN_0005be70). A death's first share (the type's
  to-squad flag, h_f61ecbaf) passes the killing hit's attacker (0x157233): the popup is the
  player's own when that is the human-controlled character (`Player::killer`, set in `take_hit`
  from `Cause::by`), and with any other attacker (an AI squad member, an enemy, nobody) every
  human display shows it as another's. (With a human's character as the attacker only that
  human's display takes it: FUN_0005c730 skips the others. The demo has the one player.) The
  second share (to-own, h_199ff965: a squad member's penalty) passes attacker 0 (0x157243):
  always another's, dark red, **also for the controlled character's own death**. That rule is the
  code's: the footage agrees where it shows a penalty (the Friendly Fire 2 and Sonic Grenade
  videos), but #145's take15, where the controlled Hawk dies to a staged `!hit hawk 9999`, has no
  attacker, so it can't tell the second share's rule from the first's.
  A score-trigger's amount is always the player's own. Checked on the takes: the pale "+ 600" of
  #233's take24 (its notes: the squad's blue tracers damaged the turret, Tex, the controlled
  character, was its target), the pale "+ 180" of the tutorial's take12, the green "+ 780" /
  "+ 300" of the player's kills (#145's take17: a blade kill).
* **An object's kill and an explosion chain (#492).** A damage record names its attacker (+0x14)
  and the attacker's player slot (+0x1c, FUN_0022c4d0 at 0x22c7bb-0x22c7d0); an object that dies
  keeps both (FUN_00156e50 on CBT_DEAD, the handles at object+0xd8 / +0xe0, 0x157005-0x157041; a
  turret's handler 0x22a450 the same, 0x22a4a5-0x22a4e0) and pays its award with that record
  (FUN_00157070, which keeps the attacker only when it is a character: 0x15707d-0x15709f). So a
  turret's "+ 600" is the player's own (green) when the controlled character killed it, another's
  (pale) when an AI squad member did or nothing named did (the trainer's `hit`), as take24's. The
  demo: `Breakable::killer` (play_scenery.rs `damage`), `Scenery::killer`, passed by
  play_turrets.rs `pay_rewards` to play_flags.rs `object_award`. The effects a break spawns are
  its killer's (FUN_00156300 from FUN_0015ac90, 0x15acf2-0x15acff: the effect object's owner), and
  their damage areas name that owner in every record (FUN_0021ade0): a barrel the player's shot,
  grenade or missile set off kills as the player through any number of barrels (green), one an AI
  squad member set off as that member, one set off with no attacker as nobody (pale, #366's take01
  and take02). The demo: play_scenery.rs `break_scenery` gives the effect `EffectSpawn::owner`.
* **A turret's bolt names the turret.** FUN_0022bac0 makes the shooter of a bolt fired by a weapon
  with no holder the weapon object itself (bolt+0x48, 0x22bb84-0x22bb96), also when a player runs
  the turret (his slot goes in +0x6c only). FUN_00157070 drops that attacker, so a kill by a turret
  the player runs is another's (pale), with no killer (play_bolts.rs `Launcher::turret`,
  play_damage.rs `Hit::attacker`). While the player runs a turret his HUD root isn't drawn
  (play_hud.rs `HudHidden::turret`: its view, the body's, is off screen) but its widgets still
  update, so a popup set meanwhile ages unseen: one under 1.6 s old shows the rest of its rise when
  he leaves.
* **Each frame (the update 0xb1e70, the container's 0xb1ac0).**
  * The container is at the safe area's left + 5.0 and bottom - 148.0, each truncated: (56, 291)
    with the shipped margins (`container_at`; FUN_000b2870 / FUN_000b2770), plus 33 or 65 in a
    view under 600 x 400 (split screen, not made) and 64 in the deathmatch's mode, on one full
    screen too: (56, 355), so every popup of a deathmatch is 64 lower (`lowered`: Reloaded's
    deathmatch mode on a multiplayer map; a squad deathmatch's stay at (56, 291), #886).
  * A shown popup (age over 0) ages by the game frame's time (the demo's 1/30 s, "Game frames"
    below) and ends past its life: age, value, the own flag and the name flag go back to 0 and the
    widget is hidden.
    The clock stands still while the game is paused: take12's "+ 180" stood still 2.5 s of video
    through a pause and went on.
  * Its alpha is trunc(255 x clamp((1 - age / 1.6) x 6, 0, 1)) (FUN_000b1f80): whole for the
    first 1.33 s, out over the last 0.27 s.
  * Its y under the container's is -(trunc(96 x (age / 1.6)^2) + its height) (FUN_000b1fd0): 96
    units over its life, the square of the time (slow at first). The height is the widget's own
    field, copied from the measured text at the END of each update (0xb1f0a reads it for the y,
    0xb1f62-0xb1f72 copy the text's size in at the end).
  * The newest popup is drawn on top (FUN_000b2610).
* **The order in a frame, and the low first frames.** The HUD's update runs before the frame's
  payments, and FUN_000b1d70 clears the widget's hidden flag, so a popup is drawn in the frame it
  is set in as the widget's last update left it (age 0.01, not updated). For a widget never used
  that is the base constructor's (0xba5b0): x 0, y 0, height 0, alpha 255. The first update, the
  next frame's, still reads the height 0, and copies 20 at its end. So **the first use of each of
  the 15 widgets is drawn 20 units low for two frames** (ink top 295.6, then 275.6 for the rest;
  the second use onward has the height and shows at 275.6 from the first frame). Measured: the
  Friendly Fire 2 and Sonic Grenade videos (a console capture, 60 Hz of a 30 Hz game) show two
  game frames at 294.7 / 295.0 (4 video frames, in the Sonic Grenade's two clean pairs), then
  three at 275.0, two at 274.0, two at 273.3, one each at 272.0, 271.3, 270.0 ... (the rise's
  0, 1, 2, 3, 4, 5); the demo's frames give the same list (below). The tutorial's take12 "+ 3000"
  is a widget already used: its first 10 video frames, 5 game frames at the take's 2.1, are at the
  first height (the ages 0.01, 0.043, 0.077, 0.11, 0.143; the first with a rise of 1 is 0.177),
  where an update before the draw would give 4. Those frames rest on the widget being made with
  the empty string (FUN_000b1a40 gives FUN_000bb9d0 the string id 0x0c07b477, which the string
  table's line 147 in string-table-en.xml, `value=""`, defines): its measured height is 0 until
  FUN_000b1d70 gives it a text. Inferred from the code and confirmed by the two low frames.
* **Game frames (not in the code: the demo's own step).** The game's HUD updates once a game
  frame, 30 a second, so the two low frames last 67 ms. The demo's frames are not game frames: a
  capture steps 1/15 s by default (`BF_CAPTURE_FPS`), a live run about 1/60. Counted in demo frames
  the low start would be 133 ms at 15 fps and 33 ms at 60 Hz. So `Pool::advance` runs the pool in
  game frames of 1/30 s: a demo frame completes none, one or several (every other frame at 60
  Hz, two at 15 fps), each updates the widgets and then takes the amounts waiting, and the
  frame draws the last one's state (`GAME_FRAME`, `TICK_SLACK`; an amount waits at most one game
  frame, 33 ms). The low start is four demo frames at 60 fps (the console videos' four), two at
  30 and one at 15 (the frame holds the set and the first update, and shows the second's state).
  The 1/30 s is measured (the 60 Hz videos hold each state two video frames), not read from the
  code, and the game's own frame time varies a little (take12's was 35 ms). The popup moves in
  30 Hz steps at any display rate, as the console's does. Nothing owed while no popup shows: a
  scene with none runs as before.
* **The look.** The body font at 12 points, left-aligned at the container's x, with the one-unit
  0a0a0a shadow at half the alpha every record text has, as a node of the HUD (`HudRoot`), so the
  HUD's letterbox fade and the editor's hide take it. The glyphs' extent: 56.0-112.0 for
  "+ 3000" and 56.7-108.0 for "+ 780" in the takes and the demo, ink 12 units tall. The demo's
  UI blend takes the game's alpha to the power 1.4 (`BLEND_POWER`, the HUD fade's fit; 2.2 made
  take12's fade-out 0.77 and 0.43 of its strength at the game's 0.81 and 0.57 where the footage
  has 0.78 and 0.66).

#### Hooks and recipes

No hook of its own: a kill, a squad member's death or an objective in a mission makes the popup.
`BF_CASH_LOG=1` (campaign.md) also prints each amount handed over (`cash display: +780, the
player's own`) and each popup taken or merged. All with `BF_MUTE=1 BF_BACKGROUND=1`,
`BF_CAPTURE=<dir> BF_CAPTURE_FPS=30` (the game's step; 60 lines the frames up with the console
videos' 60 Hz, the default 15 holds two game frames in each) and `-- --test` after `bf_play`:

```sh
# the player's own kill, green "+ 780" at 1.13 s (a frozen Shrike Heavy; the Shrike types are named
# <type>@e34 on the other maps)
BF_MAP=tutorial BF_TEST_GOTO=57.5,68.22,57.5,70 BF_TEST_FIRE=hip \
  BF_TEST_NPC="0.3,shrike heavy@e34,enemy,frozen,57.5,73" BF_CASH_LOG=1
# an objective, green "+ 3000" at 1.0 s (four pulses at 1.0, 1.1, 1.2 and 1.9 s: "+ 3000", "+ 6000",
# "+ 9000" in one popup, then a second popup; 16 pulses 1.7 s apart bring the ring round to
# widget 0 again, no low first frames)
BF_MAP=tutorial BF_TEST_GOTO=57.5,68.22,57.5,70 BF_TRIGGER_FIRE="trigger_score510,TIMER_PULSE,1"
# a squad member's death, dark red "- 3000" at 1.0 s
BF_MAP=tutorial BF_TEST_GOTO=57.5,68.22,57.5,70 BF_TEST_DIE=1
# an AI squad member's kill, pale "+ 300" at 6.40 s (30 fps)
BF_MAP=e40 BF_TEST_GOTO=-18.95,168.85,-18.95,168.85 \
  BF_TEST_NPC="1,shrike soldier@e34,enemy,fight,-5,158" BF_CASH_LOG=1
```

#492's (no `--test` for the first two): the e05 turret killed by `BF_TEST_HIT` as an AI squad
member (scenery.md's `BF_TEST_HIT_BY`; `=tex`, the controlled one, for the player's own, none for
nobody), Tex's own shots at it, the e34 rack and barrel chains, a turret's bolt's kill:

```sh
# pale "+ 600" at 1.53 s (green with BF_TEST_HIT_BY=tex, pale without)
BF_MAP=e05 BF_TEST_GOTO=43.96,-59.89,43.70,-59.74,48.5 BF_CAMERA_PITCH=0.30 \
  BF_TEST_HIT=1.0,1.5 BF_TEST_HIT_NEAR=42.21,-58.90 BF_TEST_HIT_BY=hawk BF_SCENERY_LOG=1 BF_CASH_LOG=1
# Tex's minigun from take24's roof spot: green "+ 600" at 6.93 s
BF_MAP=e05 BF_TEST_GOTO=42.21,-66.90,42.21,-66.90,47.78 BF_CAMERA_AIM_AT=41.75,51.63,-58.74 \
  BF_TEST_TRIGGER=1.0-9.0 BF_SCENERY_LOG=1 BF_CASH_LOG=1
# (with --test) Flint shoots the rack, its blast kills the Soldier: green "+ 300" at 1.80 s; the rack
# hit by nobody (BF_TEST_HIT=2.0 BF_TEST_HIT_NEAR=-31.86,21.87 in place of the aim and the trigger):
# pale, as #366's take01. The barrel: the Soldier at -31.03,15.83, the aim -31.05,29.3,17.52
# (BF_TEST_HIT_NEAR=-31.05,17.52 for nobody's, take02's)
BF_MAP=e34 BF_NO_SQUAD=1 BF_TEST_INSTANT_KILL=0 BF_TEST_GO_AT=100 BF_CHARACTER=1 \
  BF_TEST_GOTO=-39,22.5,-39,22.5 BF_TRIGGER_FIRE=trigger_letterbox204,12,0.05 \
  BF_TEST_NPC=0.3,h_e9a41520,enemy,frozen,-31.97,25.44,30.5 BF_TEST_NPC_HP=1.0,1,5 \
  BF_CAMERA_AIM_AT=-31.86,28.94,21.87 BF_TEST_TRIGGER=1.5-1.7 BF_SCENERY_LOG=1 BF_CASH_LOG=1
# (with --test) Hawk runs the e05 turret (take-over 10.80 s), turns it onto a frozen Soldier on
# take24's roof and kills him at 15.80 s: "killed by nobody", another's; A at 15.9 s leaves, and
# the pale "+ 300" is seen from 16.0 s, half way up
BF_MAP=e05 BF_CHARACTER=hawk BF_TEST_NO_HOSTILES=1 BF_TEST_SWITCH=0.2 \
  BF_TEST_GOTO=-43.40,-63.30,-41.748,-61.391,30.5 BF_TEST_GO_AT=99 BF_TEST_USE=2.0,0.6 \
  BF_TEST_NPC="0.3,shrike soldier@e34,enemy,frozen,42.21,-66.90,47.78" BF_TEST_NPC_HP=1.0,1,1 \
  BF_TEST_RSTICK="12.0,1,0,1.909;14.5,0,-1,0.33" BF_TEST_RT=15.5,1.0,0.35 BF_TEST_VB=36,15.9,0.2 \
  BF_CASH_LOG=1 BF_COMBAT_LOG=1
```

#### Verified

Frames of the demo against the takes, the same crop (game units x 40-170, y 170-340) and
scale, the footage picked by the game's clock where the take has one (take12's `clk`), by the
video's pairs for the console captures, by the popup's height for #129's take17 (its clock is
the VM's minus its gdb pauses: the popup's first frame is held 19 video frames):

* **Own kill, "+ 780"** (take17 of #129 against the tutorial recipe above): the same place,
  size, green and rise at the same heights; the take's ink 57.3-108.0, the demo's 56.7-108.0.
* **Own objective, "+ 3000"** (the tutorial's take12 at 252.33 s, a widget used before, against
  the 16th pulse of the recipe, widget 0 again). The ink's top (units) by the age in game frames
  n from the popup's first frame: n 0: take 274.7, demo 276.0; n 2: 274.7 / 276.0; n 5: 274.7 /
  274.7; n 10: 270.7 / 272.0; n 20: 258.7 / 258.7; n 30: 236.0 / 238.0; n 40: 208.0 / 208.7 (the
  video's 1.5 pixels to the unit quantise by 0.7; the rise's list of 0.01 + n / 30 gives
  275.6, 275.6, 274.6, 271.6, 258.6, 237.6, 208.6); the x extent 56.0-112.0 in both.
* **A squad member's death, "- 3000"** (the Friendly Fire 2 + Death Cam video at 28.33 s and the
  Sonic Grenade video at 11.72 s, against `BF_TEST_DIE=1`): the two low frames, the three at
  the first height and the same rise; the colour (90, 10, 10) over the picture, the "-" short at
  the left, the digits' shadow; the popup's x 56-112. #145's take15 (the controlled Hawk's death,
  a staged hit with no attacker) is the same dark red.
* **The low start at three frame rates** (the game-frame stepping; `BF_TEST_DIE=1` captured at
  `BF_CAPTURE_FPS` 60, 30 and 15, against the Sonic Grenade video's popup at 11.72 s): the video
  holds the popup low for 4 video frames and then up; the demo at 60 fps is low for 4 frames then
  up, at 30 fps for 2 and at the default 15 fps for 1, the same 67 ms. At 30 fps the frames are
  the ones the earlier sheets showed.
* **Another's gain** (the tutorial's take12 "+ 180", three Red Hand kills of 60 in one frame:
  the end screen counts 24 of them) against the e40 recipe's "+ 300": the same pale blue
  (192, 215, 255), size and place; #233's take24's "+ 600" for the AI squad's turret kill too.
* **Merging**: the four-pulse recipe: "+ 3000" at 1.0 s, "+ 6000" at 1.1 s, "+ 9000" at 1.2 s in
  one popup that keeps its age, and the pulse at 1.93 s a popup of its own with the first still
  rising (the newest on top). The takes show no merge forming (take12's "+ 180" is whole in its
  first frame), so the rule is the code's (FUN_000b1bb0) and the unit tests'.
* **The death camera and the HUD fade** (#249 and #86, the merged head, `BF_TEST_DIE=1` on the
  tutorial at 30 fps): the dark red "- 3000" is there from the death's frame (low for two, then
  up), rises over the orbiting camera and is out at 1.6 s, while the death's fade takes the
  bars, the weapon panel and the item box over 1.70 s and leaves the radar and the popup whole,
  as play_hud_fade.rs says of the popups (`HudRoot` nodes with no `DeathFade` mark).
* **e34's rack objective** (the calculator's five DESTROYED signals sent by `BF_MAP=e34
  BF_TRIGGER_FIRE="trigger_letterbox204,12,0.05;h_0ec7329b,6,1.0;...,6,2.2"`): the score
  trigger pays 2000 x 0.6 and the green "+ 1200" rises above the radar, as take27 of #85 shows
  (the popup there comes 2.2 s after the fifth rack, the demo's 1.74 s after the fifth signal).
* **Regressions**: the captures of the tutorial (60 frames), sdm_e34 (45), e34's range spot (60)
  and e40's fight before the kill (85) are identical frame by frame to main's build ad7042d
  (`python tools/capture_diff.py frames`: 0 differ); with the kill the only difference is the
  popup's box (e40 at 15 fps, 90 frames: 2 differ, the capture's last two, in x 55-109: the
  "+ 300" low at y 295-310, then up at 275-290). `cargo test` passes (124 in the library, 604 in
  `bf_play`, 14 of them this module's: the place, the text and its width, the colours, the rise
  and fade, a popup's life (the two low frames, 48 updates), the first frames of the rise, the
  low start at 60, 30 and 15 fps, frame times that are not the game frame, amounts in one
  frame merging, merging, another's flavour, a penalty crossing zero, the ring's wrap, the
  newest on top).
* **Who killed an object** (#492, the recipes above, 15 fps, against main's 7663ca2):
  * The e05 turret by `BF_TEST_HIT`: as Hawk "killed by hawk", "+600, another's", pale (its
    brightest pixels 192, 215, 254 at 0.7 s; take24's "+ 600" at 16.3 s, 0.7 s after it came,
    200, 212, 250); as Tex green (50, 169, 60); by nobody pale. Main's build made all three green.
    The static base under the turret, which the wreck's blast kills, is logged killed by the same
    one. As Tex, Tex says his own-blast line when the turret's death effect reaches him at 2.6 m
    (ff44e83f; main's a pain grunt): a few pixels of his head differ, nothing else.
  * Tex's minigun on the turret: "killed by tex", green; 0 frames differ from main's (green too).
  * e34's rack shot by Flint: the rack, both barrels near it and the three static objects its blast
    kills "killed by flint", the Soldier's "+ 300" green (main's pale); the barrel shot by Flint
    the same. By `BF_TEST_HIT` (nobody): pale, as #366's take01 and take02, and 0 frames differ from
    main's for both. A Frag thrown at the rack and a Therm Sweeper missile into it log their
    objects "killed by flint".
  * The turret Hawk runs: "the turret hawk runs -> Shrike Soldier", "killed by nobody", "+300,
    another's"; nothing on screen while he is on the turret, then the pale "+ 300" from his
    leaving (frames 242-250) where main's was green.
  * The regressions: e34 (`BF_TEST_GOTO=-53.56,30.81,-50.69,36.29 BF_TEST_FIRE=1`), sdm_e34 (the
    same), the tutorial (`BF_TEST_GOTO=-15.6,-87.4,-60,-75`) and e05 from the platform with
    `BF_TEST_FIRE=1`, 150 frames each: 0 differ from main's. `BF_SCHEDULE_DUMP=1`: the same systems
    in the same order.

#### Not done, or guessed

* **The objects that pay but aren't turrets** (the Seer Pylon's 800, three class-game types' 200,
  400 and 250000) aren't paid, so they show no popup: ticket #493.
* **Not filmed (#492)**, the code's reading only: a kill by a barrel the player set off (green), a
  kill by a turret the player runs (pale, no killer) and the player's own turret kill (green).
  Take24 (an AI squad member's turret kill, pale) and #366's take01 / take02 (chains with no
  attacker, pale) are the footage the rule is checked on.
* **The split-screen sizes**: the rise halved in a view under 600 x 400 and the container's +33 /
  +65 aren't made: Reloaded has the one full screen.
* **A sum of exactly 0** (an amount merged with its opposite, which nothing makes): FUN_000b1d70
  negates the value before it formats it for a sum of 0 or less (`fchs` at 0xb1deb), so the
  game likely prints "-0" in the eight places for 0, where `text_of` prints a "-" and a 0. Not
  checked.
* **`BLEND_POWER` 1.4** is a fit (the HUD fade's), checked on take12's last 0.27 s only.
* The first-frame alpha of a widget used before is the last update's (255), as the code says,
  not seen on a take (a reused widget's first frame is at its normal place in take12).
* #129's spec read the popup's span as 1.40-1.47 s and the text as "+ $ N": the code's life is
  1.6 s with the last 0.27 s fading, which the footage's clock (the VM's, less the gdb pauses)
  and the thin last frames show as shorter; the string has no "$".
