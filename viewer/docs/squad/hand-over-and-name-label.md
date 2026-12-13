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
* **The marines through the map editor's F5 and the campaign respawn** (#265's review; play_editor.rs
  `leave_world`, `leader_slot`, `keep_after`, play_testsquad.rs `respawn`, `apply`). A marine is a level
  character that came into the squad, so the squad that leaves the world for edit mode (`bench`) and the
  squad a campaign respawn rebuilds (#615, `fresh_squad`) are the squad's own: the joined marines stay in
  `Squad` where they are, as the NPCs do, and one the player controls is let go first (`orders::released`:
  its brain back, its throw and scope ended, its sticks let go of) and stays with them. The leader of the
  new squad is a slot of the squad's own, never a marine's: `leader_slot` takes the controlled
  character's, or, when that is a marine, the first member of the squad's own the squad still has (the
  character control was handed from: Tex). Before, `bench` and the respawn made the stand-in and the
  leader from `player.character`, the marine's slot: the marines went (their bodies taken away, the
  members dropped) and the new squad was led by the slot's campaign type, a Hawk, beside the marine of
  that slot (`Who::Squad(slot)` twice). `apply` leaves a slot a joined member holds alone (the roster is
  the squad's own); a marine whose slot the roster gives a type of its own in edit mode (the squad menu)
  is replaced when play starts, as `change` replaces a member in play (`keep_after`: its body goes).
  The logs say it: `edit mode: ... N joined members stay (names); tex leads when play starts again`,
  `play from ...: tex leads ..., N joined members (M replaced by the roster's slot)` and the respawn's
  `led by tex; N NPCs and joined members kept`, each with a line a unit (name, slot, joined, place)
  under it. Checked (`--test BF_MAP=tutorial BF_TEST_GOTO=-15.6,-87.4,-15.6,-87.4 BF_TOOLS_LOG=1
  BF_TRIGGER_LOG=1`, the frames looked at): **A**, the marines joined and Tex controlled
  (`BF_TEST_EDIT=14 BF_TEST_PLAY=16`, 360 frames): both marines are in `Squad` through both switches
  at their places (-16.87, -75.70 and -21.04, -76.53), Tex leads at the play spot, the radar keeps their
  portraits, and with `BF_TEST_EDIT="14;24" BF_TEST_PLAY="16;26"` they walked 8.0 m (Stout) and 7.5 m
  (Cogburn) toward him in the 8 s between the switches (their brains' follow); **B**, Cogburn controlled, by the d-pad
  (`BF_TEST_GOTO=-16.2,-90,-16.2,-85.3 BF_TEST_VB=16,24,0.12 BF_TEST_COMMAND=24:hawk:0.12
  BF_TEST_PANEL=a,1 BF_TEST_EDIT=32 BF_TEST_PLAY=34`, 720 frames): "Private Cogburn and the squad (1)
  out of the world, 1 NPCs and 2 joined members stay; tex leads when play starts again", then Tex
  ("48 / 500", the brown man) at the play spot with both marines coming up behind him (and with
  `BF_TEST_SELECT=2,10` in place of the d-pad the same log line; that hook is state-based (play.rs:
  `sim_time > at` and `!test_selected`) and the new player's mark is false, so it hands control to
  Cogburn again once play starts, as the frames show: the hook's doing, not the round trip's); **the respawn** (`BF_TEST_KEYS="12,x;18,x;24,x"
  BF_TEST_PANEL=a,1`, 700 frames: X kills Tex, the death camera hands control to Stout, he dies, it
  hands it to Cogburn, he dies last): "Private Cogburn died with its squad: respawned after 4 s ...
  (the whole squad: 0 members made fresh from the level's spawns, led by tex; 3 NPCs and joined members
  kept, 0 of them replaced by the roster's slots)", the dead marines left lying where they fell and
  Tex alive at the level's start with "48 / 548"; **the roster's slot** (`BF_TEST_SQUAD_SLOT=15,2,hawk`
  while editing): "play from ...: 1 more in the squad, ... (1 replaced by the roster's slot)", a Hawk at
  slot 2 and Cogburn gone, Stout kept.
* **What changes now the marines count as squad members**, and what isn't done (#265's review):
  - **The follow's pace record.** `fast_pace` (play_routes.rs, FUN_00058670: a squad brain in
    FOLLOW or WINGMAN, or any alerted brain) tests `in_squad()`, which a joined marine is, so in
    FOLLOW or WINGMAN (the mode a level brain keeps, `Command::default`) it takes the squad's record:
    the level steps up the dash's ramp every 0.17 s (`PACE_STEP_SQUAD`; a stand to the dash in 0.34 s)
    where main's marines, outside the squad, took 1.0 s a level (`PACE_STEP`), and the walk and run
    distances 2.7 and 4.0 m in place of 3.2 and 6.0 m, which the follow's own walk doesn't read
    (`pace_near`: FUN_0004d840 is pushed 0 by FUN_00022130, 0x22377) but a route goal does. Whether
    the game's joined level brain is "a squad brain" (bit 8 of FUN_00058670's 0x586a0 test: set by the
    brain's class or by the join, FUN_0008b400) isn't traced, so the squad's record for the marines is
    the reading that fits ("FUN_00058670 fits"), not a measured fact. A calm follow wasn't compared
    with main's build: the baseline exe logs no NPC pace (`BF_SPEED_LOG` prints running characters,
    and in a run with Tex dashing away neither build printed a marine), so the marines' ramp is from
    the code alone.
  - **The death camera hands control to a marine.** `next_member` (play_deathcam.rs) takes the first
    living member of `Squad`, in its order, that is in the world: a joined marine counts, so after Tex
    dies the camera cuts to Stout (the first marine in the order, the first to join) 4 s later
    (`DEATH_CAM_TIME`; the label at 3.5 s, `DEATH_LABEL_AT`: CORPORAL STOUT in the tester's frames).
    On main's build the marines were NPCs and the camera had nobody to cut to (the squad-dead
    countdown already counted them, `in_squad_record`, so the mission didn't end either). A test
    session's `respawn` counts a living marine too (its `alone`). The game's own pick isn't traced:
    its hand-over (FUN_0008a720) reads nothing about the type, and the player manager's order of
    the squad is what it would walk. Unfilmed.
  - **A far hand-over sets GUARD, and since #643 the marine holds there.** `orders::hand_over`
    (FUN_0005cc20: over 50 m from the one taken) sets the one control leaves to GUARD, and re-orders
    each other member following it in FOLLOW or WINGMAN, a marine too (the loop takes each squad
    member with a brain whose leader, FUN_0005bca0, is the one left, whatever its type; #265's version
    skipped a member with a brain). A marine left that far away is set to GUARD and its brain, back
    on, holds where it was left (`orders::order_goal` from the brain's follower branch), where #265's
    followed the new controlled character regardless. Checked (#643: `BF_MAP=tutorial
    BF_TEST_PANEL=a,1 BF_TEST_GOTO=-15.6,-87.4,-15.6,-87.4 BF_TEST_ORDER="hawk,move,-70,-74@10"
    BF_TEST_SELECT=2,24 BF_TEST_COMMAND="31:tex" BF_ORDER_LOG=2 BF_CHATTER_LOG=1`): Cogburn walks
    his Move To and arrives in GUARD at 20.0 s (e635ecc6); taking him at 24.47 s, 52.2 m from Tex,
    is the far case: Tex GUARD, and Stout, following Tex 9.7 m off, MOVE_OUT to Tex's point (Tex
    e635ecc6, Stout ed05c0d7 from the marines' chatter set), GUARD there at 27.13 s; handing back
    to Tex at 31.60 s, 52.7 m: Cogburn "GUARD already", his flags cleared by the mode (allow 3 ->
    0), and he stays at (-66.7, -72.0) to the end of the run (fighting once an enemy's target grants
    him combat; he died there at 40 s, alone among the Red Hand).
  - **`BF_TEST_ORDER` with `all` reaches the marines** (`test_orders` picks every `in_squad()` member
    but the controlled one), and a name or slot reaches Cogburn (slot 2) or Stout (slot 0), as the
    Squad Command menu does since #643 ([the menu](squad-command-menu.md)): the order sets their
    `Command`, which their brain acts on.
  - **A marine handed back near holds fire in FOLLOW** (#643: FUN_00018230 sets a squad brain's flags
    by its mode). Checked (`BF_MAP=tutorial BF_TEST_PANEL=a,1 BF_TEST_GOTO=-15.6,-87.4,-60,-75
    BF_TEST_GO_AT=16 BF_TEST_SELECT=2,10 BF_TEST_COMMAND="13:tex" BF_TEST_AIM_HOSTILE=30
    BF_ORDER_LOG=2`): left at 13.60 s with allow 3 -> 0, Cogburn follows Tex west and at the fight
    turns to an enemy with the gun up and holds fire (25.87-26.93 s, "aim") while Stout, fresh,
    fires; Stout's shots about 5 m off grant him combat at 27.13 s (EVT_SQUAD_MATE_FIRING) and he fires
    from 28.0 s, as the four do after a hand-over (#33 take02).
  - **The label and the chevrons at the start of a hand-over.** take11 shows the chevrons at the
    pressed place first and the label 0.07 s (a frame) after them; the demo's tutorial shows the label on
    the first frame the SQUAD COMMANDS panel is gone and the chevrons at full strength about three
    frames later (their fade runs on the game's clock, which the panel holds; the label's timer started
    with the selection). Not changed: the label starts on the selection's first frame in every
    map (`NameLabel`), the note above ("its select widget may show the label a frame or two after
    the selection (not traced)") stands, and moving it would change every hand-over's frames (e34's,
    sdm_e34's) for a 0.07 s offset one take shows. It wants the select widget's code (FUN_000c92e0,
    FUN_000c8f70) and a 60 fps shot of the chevrons and the label of a tap, on another map as well.
  - **BF_TEST_GOTO and a hand-over** (the tester's wrong frame at each marine cut, frames 396, 488 and
    548 of `--test BF_MAP=tutorial BF_TEST_GOTO=-16.2,-90,-16.2,-85.3 BF_TEST_VB=16,24,0.12
    BF_TEST_COMMAND="24:hawk:0.12;28:flint:0.12;30:brutus:0.12;34:tex:0.12" BF_TEST_PANEL=a,1`): the hook's, not
    the cut's. The autopilot turns the new character's camera toward the goal the frame after the cut,
    which lands behind the character along its facing (`clear_follow_yaw`); the marines face 150 degrees
    and the goal, Tex's spot, is behind them, so the picture turns about 180 degrees from the cut's frame
    to the next (the camera log's yaw has the autopilot's from the first row after the swap). Shown
    two ways: with `BF_TEST_GOTO_LOOK_UNTIL=2` (play.rs `autopilot`, #265: the camera turned toward the
    goal only until that time) the same recipe's three cuts, frames 396, 488 and 548, are each one
    change of picture (the new character from behind) and the frame after follows on, 560 frames
    identical to a temporary patch that switched the yaw off after 2 s; a goal that lies on the new
    character's facing (`BF_TEST_GOTO=-16.2,-90,-28,-64.4`) turns the picture by the angle between the two,
    5 degrees at Cogburn's cut and more at the others, not none. In play there is no autopilot and the
    camera stays where the cut put it. See [maps/README.md](../maps/README.md).
