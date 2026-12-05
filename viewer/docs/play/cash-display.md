*Part of [play/](README.md).*

### The cash display (#176)

`play_cash_display.rs`: the green "+ 780" that rises above the radar when a kill pays, the green
"+ 3000" of an objective, the pale "+ 300" of a squadmate's kill and the dark red "- 3000" of a
squad member's death, from the game's cash display widget (FUN_000b1a00 and its fifteen text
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
  is pushed on by 3 / 96 x 1.6 = 0.05 s and the next widget is taken (age and value 0, own flag
  clear); the ring wraps at 15. `Pool::take`.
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
* **Each frame (the update 0xb1e70, the container's 0xb1ac0).**
  * The container is at the safe area's left + 5.0 and bottom - 148.0, each truncated: (56, 291)
    with the shipped margins (`container_at`; FUN_000b2870 / FUN_000b2770), plus 33 or 65 in a
    view under 600 x 400 and 64 in the deathmatch's mode (not made: one full screen).
  * A shown popup (age over 0) ages by the game frame's time (the demo's 1/30 s, "Game frames"
    below) and ends past its life: age, value and own flag go back to 0 and the widget is hidden.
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

#### Not done, or guessed

* **The deathmatch's kill message**: FUN_00125f40 in a mode that isn't the campaign puts the
  victim's name (a weight with it) in the same container through the non-merging FUN_000b1b80 and
  FUN_000b1cc0 (#129's take39: "PLAYER 1" from the same spot). The match (play_match.rs) keeps
  no killer for a kill, so it isn't made.
* **A turret's or other object's kill** shows as the player's own: the demo keeps no attacker
  for an object (play_scenery.rs `damage`: the sweeps, the blasts and the missiles' `ObjectHits`
  don't say who), so `object_award` gives the player's own, a GUESS. #233's take24 shows the AI
  squad's kill pale; the player's would be green.
* **A kill by a turret the player operates** shows as the player's own too: play_turret_gun.rs
  gives the bolt it fires the player as its owner (its `Launcher`), so `Player::killer` is the
  player and the popup is green. Whether the game's bolt names the operator or the turret (an
  object, not a character: FUN_0005be70 finds no member, so another's, pale) is not traced.
  And `HudHidden::turret` hides every HUD root while the player runs a turret, the cash display's
  too, so a kill from the turret shows its popup only if the player leaves within its 1.6 s.
* **The split-screen sizes**: the rise halved in a view under 600 x 400, the container's +33 /
  +65 (and the match's +64) aren't made: the demo has the one full screen.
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
