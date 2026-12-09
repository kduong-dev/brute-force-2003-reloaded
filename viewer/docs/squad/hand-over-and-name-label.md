*Part of [squad/](README.md), the former page `squad.md`.*

* **Squad hand-over.** It plays one sound as the camera cuts: `h_07949f0d` (common bank,
  0.18 s), found in a capture at all five hand-overs. It replaced the weapon-switch pair used
  before.
* **The name label** (#88, play_hud.rs `LABEL_SHOW`): the select widget's label (FUN_000c92e0),
  the member's name in the heading font at 24 points (the record 0x3c7b90 on h_e0afcd52,
  `fonts::HEADING24`) centred on (320, 240), orange (FUN_000b87e0's ff a0 6a) at 0.8 alpha.
  Each selection shows it for 0.7 s (0xc9440: its timer 0.4 + 0.3): whole for 0.4 s from its
  first frame, then over the last 0.3 s its alpha falls to 0 and it swells to 1 + 3k^3 times
  (k the share of that 0.3 s gone: 4x at its end; 0xc9690). Control passes 0.5 s after the
  selection (the select widget's countdown, FUN_000c8760's +0x7c: `SELECT_TIME`, which was 0.6),
  so the swell runs across the cut. The recordings (`todo/reference/Friendly Fire 2 + Death Cam.mp4`) agree:
  "BRUTUS" from 22.867 s, whole and the same size from its first frame, fading from 23.267 s,
  the cut at 23.367 s; "HAWK" from 31.847 s (3.5 s after the death: FUN_000c9170's 3.5 s), fading
  from about 32.23 s, the cut at 32.333 s; their ink 272.0-368.7 x 230-251 for HAWK and
  256-385 for BRUTUS, the record's cells to a unit, and (209, 138, 86) over the gas. The
  recording's swell runs about 0.05 s ahead of the code's curve counted from the label's first
  visible frame (1.24, 1.56, 2.04 and 2.62 times HAWK's width at 32.330, 32.363, 32.397 and
  32.430 s; the curve gives 1.13 to 2.3 there): its select widget may show the label a frame or
  two after the selection (not traced). Not done: the blue label (0x4a5c90's 3c 69 dc) the
  game gives a member the select widget already holds. `BF_TEST_SELECT=<character>[,<s>]` picks
  that member at 1 s (or s), also together with `BF_TEST_GOTO`.
  Checked at 60 fps on sdm_e34 (`BF_CAPTURE_FPS=60`): `BF_TEST_SELECT=0,1.0`: "BRUTUS" whole from
  frame 61 (1.017 s; 256-385.3 across, (221, 136, 92)), fading from 1.433 s, swelling to 2.3x
  by 1.617 s; `BF_TEST_GOTO=15.3,37,15.0,29 BF_TEST_DIE=1`: "BRUTUS" from 4.517 s, fading from
  4.933 s, the cut at 5.0 s, swelling past it.
* **The character left behind is drawn again** (#268; found by its leads). The follow camera hides the controlled
  character's body in the scope (and, since #268, in the first-person view's gun body) and only ever writes the
  controlled one's visibility, so a hand-over made scoped (or in first person) left the member left behind undrawn
  until it was controlled again. `squad_control` now sets the character it hands over from to `Visibility::Inherited`
  at the swap (not one out of the world, `absent`, or vaporised, whose bodies other systems keep hidden).
  Checked on e34 with `BF_MAP=e34 BF_CHARACTER=1 BF_TEST_WEAPON=L-Shot-75 BF_TEST_SCOPE=1
  BF_TEST_SELECT=3,2.0 BF_TEST_GOTO=-53.56,30.81,-53.56,30.81`: a temporary print of each squad member's root
  read `Hidden` for Flint from the cut (2.5 s) on in main's build and `Inherited` after the fix. In the
  first-person view the cut goes to the new character's eyes, facing its own heading: `clear_follow_yaw` (the
  third-person boom's room) isn't asked ([first-person.md](../play/first-person.md)).
* **A joined level character can be taken** (#265): the tutorial's V-squad marines (Private Cogburn,
  Corporal Stout) join Tex's squad as they spawn (play_triggers.rs `join_slot`; the game's join,
  0x8d430, [confed-marines.md](../brain/confed-marines.md)), so the d-pad, which reads nothing while
  the squad is Tex alone (0xc7f1b), is live from then on: LEFT hands control to Cogburn (place 4),
  DOWN to Stout (place 3), UP back to Tex, RIGHT nothing (nobody holds Gonzales's place). The
  hand-over is `squad_control`'s as for the four: the same 0.5 s countdown (held with the game while
  a panel's up: take11's LEFT took effect only once the SQUAD COMMANDS panel was closed), the
  camera cut, the name label from the type (`display_name`: PRIVATE COGBURN, CORPORAL STOUT), the
  chevrons at the place, the health bar by the type's maximum (90 HP: 222 px against Tex's 115,
  284 px), the weapon panel (Confed LZR-23, 50 Regen), the shared item box unchanged. The member
  left behind follows the controlled one again (its brain comes back, `orders::released`), and its
  hand-over line shows as a speech icon at its portrait (take11). Nothing in the game's
  hand-over (FUN_0008a720) reads the type.
  Checked (#265; `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, 15 fps captures, the tutorial staged
  at the V-squad, `BF_TEST_GOTO=-15.6,-87.4,...`; the frames looked at, compared with take11 and
  with main's build at 30592cb by `tools/capture_diff.py`):
  * the join (`BF_TRIGGER_LOG=1 BF_BRAIN_LOG=1`, 300 frames): Stout (confed_marine3_0) takes squad
    slot 0 at 8.07 s and Cogburn (confed_marine2_0) slot 2 at 8.40 s, each keeping its brain (the
    follow goal, formation slots 0 and 1), their portraits at the bottom and left of the radar
    from frame 132 (the only pixels that differ from main's until the marines fight);
  * take11's d-pad (`BF_TEST_VB="16,24,0.12" BF_TEST_COMMAND="24:hawk:0.12;28:flint:0.12;
    30:brutus:0.12;34:tex:0.12" BF_TEST_PANEL=a,1`, 600 frames): the press at 24 s opens SQUAD
    COMMANDS, A closes it 1 s later and the cut comes 7 frames (0.47 s) after that, PRIVATE COGBURN
    with the chevrons at the left; the press at 28 s (Gonzales's place) does nothing; 30 s
    CORPORAL STOUT at the bottom; 34 s back to Tex at the top; the portraits stay, the
    left-behind member's speech icon shows, the health bar is 224 px for the 90 HP marines and
    286 px for Tex's 115 (take11 222 and 284, the same ratio and the capture's 2 px);
  * a marine as the player (`BF_TEST_SELECT=2,10 BF_TEST_GOTO=-15.6,-87.4,-60,-75 BF_TEST_GO_AT=14
    BF_SPEED_LOG=1`): Cogburn runs at 7.80 (covers 7.80-7.82, mean 7.81 m/s) and, with
    `BF_TEST_SPRINT=14`, dashes at 8.50 (mean 8.50-8.55); with `BF_TEST_AIM_HOSTILE=14
    BF_SHOT_LOG=1 BF_COMBAT_LOG=1` (600 frames) he fires his LZR-23 (bolts "launched by Private
    Cogburn", 150 m/s) at the Red Hand: 5.6, 3.4 and 3.1 off Red Hand 20004 (x1.40 the STANDARD
    step, x0.50 its type), Stout firing from behind him;
  * handing back (`BF_TEST_SELECT=2,10 BF_TEST_GOTO=-15.6,-87.4,-40,-80 BF_TEST_GO_AT=14
    BF_TEST_COMMAND="30:tex"`, 720 frames): the tap's log line at 30.13 s of the game's clock, the
    label TEX and the up chevron, the cut to Tex at frame 474 (0.5 s after the tap, the tutorial's
    first panel's 1 s not counted in the game's clock), the speech icon at Cogburn's portrait at
    frame 490, then both marines' blips on the radar's centre, on Tex, from frame 520 (their brains
    came back: Cogburn runs after Tex and stands behind him, frame 560);
  * the mission's end (`BF_TEST_GOTO=-15.6,-87.4,-57.0,83.8 BF_TEST_GO_AT=14
    BF_TEST_WARP="12,me,-57.5,70,0" BF_TRIGGER_FIRE=h_efdf1040,8,1 BF_TRIGGER_LOG=1
    BF_MISSION_LOG=1 BF_TEST_PANEL=a,1`, 600 frames): with both marines in the squad Tex entering
    the pad's detector at 15.53 s sends the ending and the level-over comes at 24.53 s, the same
    lines as main's build; with Cogburn selected (`BF_TEST_SELECT=2,10`) the detector's sender
    is confed_marine2_0 (its filter, h_e707ecc1, is a character with a human player, `human` on
    the controlled one) and the level-over comes at 24.60 s;
  * unchanged: sdm_e34 (`BF_TEST_GOTO=0,0,0,-20 BF_TEST_FIRE=1 BF_TEST_HIT=2`, 150 frames) frame
    for frame and state line for state line; e34 with Brutus taken (`BF_TEST_GOTO=-83.39,-82.79,
    -43,-80,27 BF_TEST_GO_AT=4 BF_TEST_HEALTH=5000 BF_TEST_SELECT=0,6 BF_SCRIPT=off`, 300 frames)
    frame for frame (its state lines differ only in entity ids, which two runs of main's build
    differ in too); the schedules (`BF_SCHEDULE_DUMP=1`, the tutorial: 689 `SCHED` lines) the same
    sorted lines as main's; the tutorial without a switch (450 frames of Tex fighting west with
    the marines behind him): the first 131 frames the same, then only the portraits, and from 22.9 s the
    marines' own bursts (their shots' seed is `shot_seed(slot, None)` now, not the NPC's number:
    the same random draws, other values).
