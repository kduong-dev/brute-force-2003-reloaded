*Part of [maps/](README.md), the former page `maps.md`.*

* **Doors and gates.** Their leaves are the parts of a placed object that its clips move: parts
  on sliding joints (joint type h_fd8f670c: sdm_e34's and the tutorial's doors and gates) and,
  since #261, parts on transform joints (h_f35d5b3c) and hinges (h_e94eb66a): m09's and m14's
  Shrike doors, m01's hatches and m01_a's gate, m05's and e06's doors, m05_y's hut, the 8-part
  doors of m08, e10, sdm_e10 and mp8, e10's ramp (Motion, below). A door moves
  only when one of the level's anim-triggers that lists it plays its clip (#220, #125:
  [triggers.md](../triggers/README.md)): forward opens it, backward closes it (the opening played back), at
  the entry's time-scale; an open door stops blocking. There's no door flag: a door nothing
  signals stays shut. An object whose clip an entry *loops* (m09's blade doors, the fans and
  other props: "Looping props" below) turns without end instead and is never a door that
  opens. What signals them, from the data:
  * sdm_e34's eight doors: their plate (a box, `size` its half-extents: e.g. h_f214c88d, +-4 x 2
    x 2 round the doorway) admits any character; its ENTER_DETECTOR_FIRST, through a router,
    opens the door, its EMPTIED_DETECTOR closes it once the last one has been off it 0.2 s. The
    5 m circle the demo used before is gone, and an enemy on a campaign map no longer opens a
    door its plate doesn't admit (#125's e34 gate).
  * the tutorial's two building doors: their plates (squad types), once: h_eefcb023 opens the
    base's h_06537687, h_020415dc the second building's h_0f544611 27 m away; the door
    h_fa29ecfd opens by itself at the level's start (FIRST_UPDATE); the gate h_14690535 from the
    end of its panel's sound (its sound-trigger's FINISHED, #223: [triggers.md](../triggers/sound-and-dialog-triggers.md),
    "Sound- and dialog-triggers").
  * gates with wall panels (below).
  * the campaign's other doors: the door survey (todo/door-survey/survey.md) traces every
    one's chain.
  * Motion: the level's animations-<level>.xmb has an archetype-set named after each door's
    archetype, with one target per leaf (by part name) naming a data channel. The game plays a
    channel only on a joint of its kind (FUN_002340f0), sets the joint's value from it
    (FUN_00234dc0) and places the part by the joint's type (FUN_00234f90; the rows are in
    [code-map.md](../code-map/levels-and-triggers.md), "Levels and triggers"). The demo does the same for three kinds:
    * A sliding joint takes a float channel (data type h_e0b5650b): metres along the joint's
      axis per frame at 24 fps. sdm_e34's doors take 1.21 s (upper leaf 1.89 m, lower 1.70 m);
      the gate takes 4.96 s (3.92 m). A sliding leaf without a channel slides its own length,
      eased (none in the data).
    * A transform joint takes a transform channel (h_06901441, `DT_XFORM`; each one in the data
      is compressed, 18 bytes a frame: a translation and a packed rotation; sampled, or keyed
      with a time before each frame): the part sits at its joint's child-point plus the
      channel's translation, turned by the channel's rotation after the joint's ORIENTATION.
      Between frames the translation goes straight and the rotation by a normalised blend
      (FUN_00233b10). A Shrike door's eight segments (h_e509629f, 43 keys each) turn 60° and
      retract about 6 m into the ring over 3.29 s; its other kind (h_0fb9cdec) rises 6 m over
      3.97 s; m08's 8-part doors (h_01ea42aa) roll up, each slat rising to stack under the
      lintel, over 3.79 s; m05's and e06's palisade gates (h_f3e957e1) rise 5.86 m over 3.97 s;
      m05_y's hut doors (h_0d8aa8f7) swing out 80° on their hinges in 0.8 s (a translation and a
      turn together); m01_a's gate (h_f8f66fa8) slides its two leaves 2.5 m along its own z over
      4.96 s, under the craft-like structure it's part of; m01's hatches (h_fda9208e) turn their
      ring 11.4° in 1.47 s.
    * A hinge takes an angle channel (h_fed99c09, radians; between keys the short way round,
      0x292230), clamped to the joint's limits (`<h_fab3703e min max>`): the part turns about
      the joint's axis with its child-point on its parent-point. e10's ramp h_f3d6c977 (type
      h_1e50b5e0) lowers from the hull to the ground, 16° (0.279 rad) over 1.47 s.
    * Before its clip first plays, a leaf sits at its joint's rest, as the level draws it (a new
      joint's value is zero, FUN_00235c00); played back to the start, it's at the clip's first
      frame (a Shrike segment's is within 5 cm and 1° of the rest).
    * Which objects are doors: one with a sliding part, as before. One whose parts on transform
      joints or hinges have channels of their kind is a door when an anim-trigger of its level
      plays it once (AM_FORWARD or AM_BACKWARD, with AC_PLAY or AC_RESUME:
      `level_scene::Played`), and a looping prop when one loops it (below). m09_b's AA gun
      (h_0849d1d8) is one since #483 (it stood as placed while the demo put a compound's parts
      one level deep): its anim-trigger h_e78dfa7a (`trigger_anim_aa_gun`, no sender) plays its
      clip h_f59f108c once at x5, on the signal USER_SIGNAL1 (11) that m09_b's script
      m09_aa_gunfire_02 sends it 3.0 s in, with a sound, a spawn and a pad rumble at the same
      time (the script-trigger h_fa613ae7 runs it on the pulses of the looping 10 s timer
      h_06f2cc74). The clip is the gun's (h_e93910c4, a transform joint on the mount): 4.96 s of
      clip, 0.99 s of game time, the gun 5.86 m from its rest at most (`BF_DOOR_LOG`: 2.33 m
      0.2 s in, 5.86 at 0.4 s, 4.63 at 0.67 s, 1.01 at 0.87 s) and home at the end. The demo
      plays it on every pulse (#545: an entry for a clip that ended starts it over, "Once-played
      clips start over" below; before, the first pulse only).
      The mount's hinge clip h_0726abec has no entry, so the mount never turns.
      Only the parts on the root are a door's leaves in the arena (`leaf_parts`, #483), so the
      AA gun's body and gun keep blocking as they rest, the recoil running or not. The other
      objects played once move as doors do and stop blocking past 0.6 of their clip: m07_c's
      dome, e16's prop h_e1dc5844, m08_b's special-use panel (never played: #145).
    * **The map editor's doors** (#1001, [testtools/scenery.md](../testtools/scenery.md), "Doors and
      gates"): its scenery list offers these doors, sliding and turning, as still pieces, shut or
      standing at the end of their clip (`bf/pieces.rs` `pose_doors`, `level_scene::open_pose`). Its
      browser lists them first, but for e10's dropship, m07's dome and the wooden hut (`NOT_DOORS`),
      together with the pieces that are doors but stand one way only, m09's blade doors (below) among
      them (`STILL_DOORS`). Each goes in at the height it has over the floor in its level
      (`Piece::lift`, measured from the level's collision).
    * **The ones that work** (#725, [editor.md](../editor.md), "Doors that work"): a placed door can
      also open when somebody walks up, or with a switch beside it, and shuts by itself, or stays open if
      it's set to. It isn't a door
      of the level's: no trigger plays it, and `spawn_level`'s doors and their checks above know nothing of it. It
      follows the same rules by its own clock (play_placed_doors.rs `Works`): its leaves move along the same
      clips (`door_rig.rs` `RigLeaf`, the level doors' `LeafMotion`), it lets through past 0.6 of the
      clip, its plate opens it after 0.1 s and lets it shut 0.2 s after the last one has left, and the arena has
      a flag for its leaves (`Arena::with_door`), and one more for them standing open. Measured beside
      sdm_e34's door h_03639b03, one of ours put on it: both start to open at 4.73 s and are open at 5.93, the
      level's starts to shut at 6.13 and ours at 6.20, a frame later. The levels' switches it has are the wall
      panel h_ee4c83c9 ([gates-wall-panels-and-consoles.md](gates-wall-panels-and-consoles.md)) and m08_b's
      special-use panel h_effacfe2.
    * **Looping props** (#486). An object with parts its clips move that an anim-trigger's OPERATE
      entry plays in a loop mode (AC_PLAY or AC_RESUME with AM_FORWARD_LOOP, 1, or
      AM_BACKWARD_LOOP, 4: the mode table FUN_000cdc40 gives both the wrap 0xef2532de; 228
      entries and 1 in the data) is in the door list too (`Played::loops`, `animates`), and its
      clip runs without end. The clock steps by dt x the entry's time-scale (FUN_00233f80) and,
      past the clip's end, restarts at the overshoot modulo the clip's length (FUN_00233d40: the
      overshoot less whole lengths, so there is no pause at the wrap; play.rs `loop_time`). A
      backward loop is sampled at the length less the time (the same function's backward flag),
      so its clock counts down from the clip's end. A new entry starts at the clip's first frame
      (a backward loop's last): FUN_000cdd10 fills the play record with FUN_000ce0e0's defaults,
      start 0, and FUN_00234190 sets the player's time from the record's start. **An entry played
      again carries on from where the clip is.** The queue shows an entry for a clip it already
      holds again (FUN_000cdcb0 finds it by object and clip; FUN_000cde60, case 0): the new
      record's start is the player's current time (asm 0xcdea1-0xcdea4), mirrored to the length
      less the time when the direction changes (0xcdeb2-0xcdece), and then the player is unbound
      and bound again. A loop's entry is never dropped (FUN_000cdf90), so e23's props, whose
      anim-triggers loop them on each ENTER_DETECTOR with no limit, run on when a second
      character steps in (`DoorState::play` keeps the clock; the clock's `t` is the sampled clip
      time, which the mirror keeps). A clip played once leaves the queue as it ends, so a loop played after that
      starts over; one still running carries on (no object in the data has both a once and a
      loop entry). The same goes for a once entry after that (#545, "Once-played clips start over"
      below). So one loop takes the clip's length over the time-scale. The pose is the
      doors' (the keys blended as `Animated::pose`), which gives the game's uneven speed by
      itself: a rotation clip with keys a quarter-turn apart, blended by the normalised lerp
      (FUN_00233b10), turns slowest at its keys and fastest half way between them.
      * **Never a door that opens.** A looping clip is left out of `DoorState::open` and
        `opening`, and `Arena::new` gives the object's triangles no door flag (the object keeps a
        slot in the arena's flags, so the two door lists line up): its collision is as placed and
        never changes, whatever the clock says. An entry that plays the clip once ends the loop
        (the same replay, FUN_000cde60: the clock goes on from where it is, the wrap now once);
        `BF_TEST_DOOR_SHUT` doesn't hold a loop.
      * **m09's blade doors** (the "green axe doors": a 12 m ring with a double axe turning in it,
        each head ending in a glowing green band; 3 types, 7 objects, `todo/m09-axe-doors/leads.md`):
        one clip of 23.9667 s, four keys on the axe part's transform joint (a full turn about the
        ring's axis, positive about its local +X: counter-clockwise seen from the side the squad
        stands on), from FIRST_UPDATE at the entry's time-scale: x24 for m09_b's B0 and B1 and
        m09_c's C1 and C2 (one turn every 0.9986 s), x12 for m09_b's B2 and m09_x's X0 (1.997 s),
        x30 for m09_c's C0 (0.799 s). The axe passes upright (its rest pose) and its opposite at
        0.64 of its mean speed and level at 1.27 of it: 2 x atan2(f, 1 - f) degrees for the share
        f of each half-turn (36.9 degrees a quarter of the way in, not 45). Its collision is the
        ring and a flat hub plate about 1.7 m in radius round the axis (the blades and bands have
        none), both solid at every angle. The kill is the damage spheres' at each door (#488: they stand still and
        don't read the clip; [triggers/the-damage-sphere.md](../triggers/the-damage-sphere.md)). Not done: the
        death's look and sound at a door and where the zones really begin (no footage yet), the green bands'
        material (type h_15b68988: alpha-blended, glowing; drawn opaque and lit) and the green haze (a
        `particle-fog-object`, not read), so the demo's doors turn but look duller than the game's.
      * **Placed Shrike blades** (#999, [editor.md](../editor.md)). The scenery scan takes the
        first looping placement of the chosen type in its archive. It reads the clip and speed
        and transforms the two damage sphere centres into that ring's frame. The plain and blue
        plate variants in m09_c run at x30 and x24. Copper veins runs at x24 in m09_b and m09_c,
        x12 in m09_x. X0 has no spheres, so Reloaded gives the editor's copy the m09_c copper
        pair. These are always active while the blade switch is on and apply to all characters,
        without the campaign's detector filters or switch scripts. The editor leaves the level's
        own triggers alone. The data test checks every variant's duration, pose, rate and zones.
      * **The other looping props** (43 objects in 9 levels; the door survey counted 42: it left
        m08_b's dish h_e975ce4f, which has a transform channel, out of its looping-only objects
        because its trigger h_11f226af has a second entry, on USE_OBJECT, action STOP, limit 1.
        That entry plays nothing: the anim-trigger's handler at 0x204d00 plays only OPERATE and
        passes the other actions to the base's FUN_001ff0f0, which has no case for STOP (4), so
        the dish turns for good and `Played::of` reads only OPERATE entries). `BF_DOOR_LOG` lists
        each as `object h_<name> loops by <trigger> on signal <n>: clip ... one loop every ... s`.
        By type, with the clip and its length at the entry's time-scale:
        * h_edab60c4, clip h_00f01b8e 4.917 s: a pumpjack (the tutorial's h_0cbffd71, e01 5, e16 10,
          e23 4, m03_a 1, m03_c 2): x1 for 18 of them, x0.5 for 2, x0.7 and x1.4 for one each (e16),
          and e23's one backward loop at x1;
        * h_166c721a and h_f7ec638c, 2.417 s (e16 4 and e23 5; e01 1 and e23 1), x1: small turning
          props, not looked at in play;
        * h_ead1c899, 0.792 s: a wind turbine (the tutorial's h_e5b1f2c8 at x1; m03_a's five at x0.3,
          2.64 s a turn);
        * e05's radar dish h_f906a8a6 (seven hinge parts, 7.967 s at x0.5, 15.93 s a turn), e40's
          h_0fc030ba (one hinge part, 11.967 s at x1) and m08_b's dish h_0f478d1c (one transform
          part, h_e44f5a30, which carries h_ec5d3ae0 with it since #483: `BF_DOOR_LOG` listed
          its four geosets as four leaves, now it lists the part's one; 59.958 s at x1).

        34 of the 50 loopers (these and the blade doors) start on FIRST_UPDATE (signal 13), 14 on
        ENTER_DETECTOR (e01 5, e16 2, e23 7: they start when their detector fires) and 2 (m03_a's)
        on a TIMER_PULSE (8). Their look and rates are the data's: no take was looked up for them.
      * The oscillating modes (2, 5) are still read as once (no level uses them).
    * Each clip of a door runs on a clock of its own (#262, play.rs `DoorState` and `Clock`): an
      anim entry plays one clip forward or backward at its time-scale, and the leaves that clip
      names (`Leaf::clip`) follow that clock alone, as the game plays each clip on its own. A gate
      has two clips, h_10d3fde3 and h_0a48ec76, each moving two of its four parts: its two leaves.
      Where the level starts them together (sdm_e34's and the tutorial's gates, m08's) they move
      as one; where it doesn't they open one after the other: e34's gate h_06676419 (the consoles'
      USE_OBJECT starts one clip and a 5 s timer, h_e4c2a242, the other: take04's yard view, from
      0.8 s after the activation, has the left leaf rising already and the middle one start 5.2 s
      after it), e23's h_14690535 and h_1d6e35a3 (the same 5 s timer), e34's h_0f60548f and e16's
      h_e203f1ba (their second clip on a TIMER_PULSE); m01_a's gate plays its two at x5.5 and x1.
      A door's collision is one flag (`Arena::set_door_open`; its triangles aren't told apart by
      leaf): open once some clip is past 0.6 of its length (`DoorState::open`), so a gate stops
      blocking as its first leaf is up, the other still down for a while (e34's, 5 s) or for good
      (e16's h_e203f1ba plays one clip for each of its two panels, and the first use kills both
      panels: one leaf opens). An entry whose clip names none of the door's leaves plays them all
      (`DoorState::play`, as the demo did before the clocks). Five entries in the data have no
      clip (an empty animation-archetype), and none of them takes that path in play: three have no
      object (m04_a's h_e9d96e23, m04_c's h_e830dbac, m14_b's h_f993d7ef); e34's anim-trigger
      h_e8ad85ec has one on gate h_14690535 (its second entry: signal 0, ENTER_DETECTOR, OPERATE,
      once, which would play both leaves) but its one feeder is the timer h_f36b65f5, whose
      TIMER_PULSE answers the first entry (clip h_0a48ec76) and never a signal 0; m08_a's
      h_e03b5c79, on gate h_f90aa000, has one on signal 14 (USE_OBJECT) with action 3 (DISABLE),
      which is the base's action (it turns the trigger off) and plays nothing. Every other entry
      names a clip of its object's set that has targets. `BF_DOOR_LOG` names the clip on a door's
      lines when it has several. Not done: a moving part's collision doesn't move with it: a
      door's leaves stop blocking past 0.6 of their clip, the transform and hinge doors' as the
      sliding ones'.
  * Sound: a door's anim-trigger sends ANIM_START (31) as it starts opening and ANIM_BACK_START
    (49) as it starts closing to sound-triggers beside it, which play them (#223,
    [triggers.md](../triggers/README.md)): on sdm_e34 h_1edc357e (0.93 s) opening, metal_gate_05_close
    (h_f25b1597, 1.47 s) closing, each played while the player is within its `max-distance`: 7 m
    for three of the eight doors (h_196659f4, h_10616962, h_0b6838d8; full within the min distance,
    3 m, then quieter along the rolloff curve to nothing at 7), 15 m for the other five (full
    within 7 m), and
    the gate's metal_door_5 (h_e1b1f167, 8.5 s) within its 15 m (7 m full). These waves are streamed (resource-type
    1) from the language wave bank `ml-sounds/en/<level>-en.tgz` at the offsets in the level's
    sound bank. (Before #223 the demo played the sound-trigger nearest the door itself.) m01's tree hatches
    (h_fda9208e) and m05_y's hut door (h_0d8aa8f7) open without a sound of their own: no level has a sound effect start
    with their clips. The routers that play two of them start a line of Bratton's too (h_1e3f5b34, m01_a;
    h_1c5a37f2, m05_y), which isn't the door's (#725).
  * The gate's two leaves have a clip each in its set (h_10d3fde3 and h_0a48ec76, 4.96 s, one
    target each); each leaf takes its channel from whichever clip names its part (a transform or
    hinge part: the first whose channel is of its joint's kind).
  * Moved by the map editor (#624, [editor.md](../editor.md) "What goes with a level object"): a door
    the selection moves, turns or deletes takes its leaves (under its root, their faces its
    collision's) and its own triggers along (play_editor_follow.rs `door_own`): the plates in its
    doorway that reach its anim-triggers (5 m across, `DOORWAY`) and the sound-triggers with no
    object its anim-triggers send to, so it opens and sounds at its new place (sdm_e34's h_196659f4
    moved onto the hill: its plate, its opening sound and metal_gate_05_close there). A trip plate
    farther off, a console and a sound a router plays beside the door stay where the level put them.
  * Verified (#261; `--test` for the free camera, `BF_NO_SQUAD=1 BF_NO_HUD=1 BF_DOOR_LOG=1`,
    each door's anim-trigger fired at 2 s with `BF_TRIGGER_FIRE=<trigger>,<signal>,2`, 15 fps):
    * `BF_DOOR_LOG` on m09_b, m09_c, m08_a, m01_a, m05_a, m05_y, e06 and e10 lists every door of
      the survey's tables for them, with "n on transform joints, m on hinges"; m09_b's AA gun
      wasn't a door until #483 (it is now: leaves 2, 1 on transform joints and 1 on hinges), and
      the looping props weren't until #486 (they are listed as loops, never opening).
    * m09_c's Shrike door h_1ced0204 (`BF_MAP=m09_c BF_TEST_GOTO=2,-271.6,2,-271.6
      BF_TEST_FREECAM=0.3,0,12,-271.6,-90,-3 BF_TRIGGER_FIRE=h_faf72c55,0,2`): open from 2.00 to
      5.27 s (its 3.29 s clip); frames 29-52 show the iris opening from its centre, its segments
      turning as they retract into the ring, a little further each frame, the tunnel behind
      clear from frame 62. Its other kind, h_e3b56e9c (trigger h_19088a3c, the camera at
      144.44,47.60,194.55,124,4.1), rises from 2.00 to 5.93 s. Closing: m09_c's h_f4e541da,
      opened at x10 by the level's start, closes backward at x2 on its USER_SIGNAL1
      (`BF_TRIGGER_FIRE=h_17ed0d14,11,3`, the camera at -62.90,11.97,-259.19,134.8,-5.7) from
      3.07 to 4.67 s, its segments closing in from the ring (frames 52-70), back on its clip's
      first frame.
    * m08_a's 8-part door h_027fe272 (trigger h_f2bc037b, x2; the camera at
      -62.33,26.71,11.24,75.8,-2.6): rolls up from 2.00 to 3.87 s, its 3.79 s clip at x2.
    * e10's ramp h_f3d6c977 (trigger h_120ddb37; the camera at 76,24,18,80,-10): lowers from
      the hull to the ground between 2.00 and 3.40 s.
    * m01_a's hatch h_06b98a8e (h_f62e3e2c; a round mosaic door in a circular hut's wall, seen at 80.3,108,-16.6,0,-3, the #261 tester's camera) slides about 2.9 m along the wall in 1.47 s;
      its gate h_fa445160 (h_1267e76e and h_15c8b4ad, signal 50; from under it at
      59.5,133,-49.5,105,-12) slides its leaves apart; m05_y's hut h_f0ce0274 (h_ff133988)
      swings its doors open in 0.8 s; m05_a's gate h_fcb796db (h_0f77a93c) rises 5.86 m.
    * Regression, run with the build before #261 and after: sdm_e34's door walk-through and gate
      panel and the tutorial's gate panel and base door (the commands in
      [triggers.md](../triggers/verified.md), "Verified") log the same door lines, and their frames are the
      same but for the world streaming in (frames 1-6) and a few pixels round the walking
      character that also differ between two runs of the same build. The door lists (`BF_DOOR_LOG`,
      before and after, all 53 levels): every door listed before is listed after, in the same
      order; the tutorial, the squad deathmatch maps and mp1-mp7 are the same; the campaign gains
      the survey's 69 doors on transform joints and hinges and e16's prop, m07_c's dome and
      m08_b's panel; sdm_e10 gains e10's two 8-part doors and mp8 its eight (opened at its start:
      FIRST_UPDATE, x1 and x100). m07_c's dome moves by the log (2.13 m over 6.17 s), but no
      camera spot tried showed it.
  * Verified (#486; `--test` for the free camera, `BF_NO_SQUAD=1 BF_NO_HUD=1 BF_SCRIPT=off BF_DOOR_LOG=1`,
    15 fps, the unit tests `a_looping_clock_wraps_by_the_overshoot` and
    `a_looping_clip_never_opens_its_door` in play.rs):
    * B1 with the camera on the ring's axis (`BF_MAP=m09_b BF_TEST_FREECAM=0.3,-412.51,-4.44,130.40,-60,0`):
      it turns counter-clockwise on screen, 16.0 to 30.5 degrees a frame (the formula: 16.0 to
      30.4, against 24 for an even turn); registering each frame on the next over an annulus
      round the axis gives turns within 0.26 degrees of the formula, 0.16 rms over 20 frame pairs.
      B2 (x12, `BF_TEST_FREECAM=0.3,-11.77,10.59,-341.23,-135.2,0`): 8.0 to 15.5 degrees against
      7.8 to 15.3 (0.17 rms over 49 pairs; slowest near upright, fastest level).
    * 60 s in (`BF_CAPTURE_FRAMES=902 BF_CAPTURE_EVERY=450`): B1's picture at frame 900 is turned
      +6.00 degrees from frame 16's of the short run (the formula: +5.93), frame 450's -9.50 (the
      formula: -9.61): the clock doesn't drift over its sixty wraps.
    * `BF_DOOR_LOG`'s period per door: m09_x's X0 1.9972 s, m09_b's B0 0.9986, B1 0.9986, B2
      1.9972, m09_c's C0 0.7989, C1 0.9986, C2 0.9986; one "loop n" line per wrap.
    * A replayed loop goes on (e23's prop h_016812ad, a 2.417 s clip at x1 that its anim-trigger
      h_143528a8 loops on every ENTER_DETECTOR; `BF_MAP=e23 BF_NO_SQUAD=1 BF_SCRIPT=off
      BF_DOOR_LOG=1 BF_TRIGGER_FIRE="h_143528a8,0,1;h_143528a8,0,2.5;h_143528a8,0,4.2"`): the
      first wrap is at 3.40 s and the next at 5.80 s, as with the one fire at 1 s (the fires at
      2.5 and 4.2 s log "goes on looping"); before the fix the replays threw the clock back to
      the first frame and the first wrap came at 6.67 s.
    * Against the game: #82's take01, the still camera on B1 (v 14-40 s, the bands' orientation
      in each of 1560 pictures at 60 fps): counter-clockwise on screen, one turn per 1.0100
      video seconds, 0.9931 game seconds by that take's clock (0.9833 game seconds per video
      second), against 0.9986 s from the data: 0.55% apart. The keyed turn fits the band angles
      with 8.4 degrees rms, an even turn with 10.9, and the period is sharp (33 degrees rms at
      0.9986 video seconds). take03's startup shot (#232, from its cut at v 65.57): the same
      ring, hourglass axe and green bands as the demo's cutscene at the same shot times
      (the bands translucent there, opaque in the demo).
    * Collision unchanged: the arena's statistics on m09_b, m09_c and m09_x are the same as
      before the change (m09_b: 144952 triangles, 740 door leaves), and walks into B1's ring, on
      the axis and from the side, give the same positions frame by frame (`BF_MOVE_LOG`).
    * Regression (frames compared with `tools/capture_diff.py frames` against main's exe): sdm_e34's
      door walk (150 frames), the tutorial's gate (150) and m09_c's Shrike door (100) have 0
      pictures different, and their door lines are the same but for the new loop lines. Two runs
      of the new build with the same hooks: 0 of 60 pictures differ.
    * The tutorial's pumpjack and wind turbine move, and e05's radar dish turns about its mast
      (free-camera captures). Not looked at in play: m08_b's dish, e40's prop and
      the two small types in e01, e16 and e23 (h_166c721a, h_f7ec638c), listed with their periods
      only; and the loopers that start on ENTER_DETECTOR or a TIMER_PULSE, whose triggers weren't
      fired.
  * **Once-played clips start over** (#545). A clip an entry plays once (AM_FORWARD, AM_BACKWARD)
    leaves the world's animation queue as it ends (FUN_000cdf90 drops an entry whose wrap is
    "once" when the player's time has reached the clip's length), and an entry for the clip after
    that is a new one: FUN_000cdcb0 finds none for the object and clip and FUN_000cdd10 makes
    it, the play record's start 0 (a forward clip's first frame; a backward clip is sampled at
    the length less the time, so its last), so the clip runs from the start of its direction
    again. One still running is on the queue and carries on from where it is (FUN_000cde60,
    above). `DoorState::play` (play.rs) starts a clock over when its clip had ended (the time at
    the end of the old direction, `!queued`): a forward entry on a clock at the clip's end sets
    `t` to 0, a backward one on a clock at 0 sets it to the clip's length; a backward entry after
    a forward clip ended, or a forward one after a backward clip ended, is where it starts
    already. The door log marks a restart, `door h_xxxxxxxx opens again, from its first frame
    (...)` or `closes again, from its last frame`. A clock no entry has played is a new entry's
    too, so a backward first entry would start at the clip's last frame (no door's first entry in
    the data is backward; main kept the closed pose there, and every non-resending door is
    frame-identical to main without a special case). `BF_TEST_DOOR_SHUT` keeps a held door's
    clock at 0 each frame, so a restart can't open it. A door whose clips are on several clocks
    (m01_a's gate h_fa445160, one object with the clips h_e6eb82bd and h_1af51c14, the leaves of
    each on their own clock; there are not two objects of that name) restarts only the clock whose
    clip the entry names (`DoorState::play`'s `named`).
    * **The doors the data can restart** (the tester's run of every level, `BF_TRIGGER_FIRE` where
      forced): m09_b's AA gun (h_0849d1d8, every pulse of the script's timer: reachable in play);
      m08_b's door h_ee003e36 (a panel opens it; the terrorists' deaths, through the calculator
      h_ebd4f538, later send "open" again, so it snaps shut and reopens over 1.2 s: reachable in
      play); m01_a's gate h_fa445160 and m07_c's dome h_01635c74 (only with the senders forced
      to send twice in the logs); m01_b's hatch h_0d7e3bfa (only by the hook: its plate is spent
      after one send). Every other door's triggers send once or in the other direction.
    * m09_b's AA gun recoils on every pulse of m09_aa_gunfire_02 (the script-trigger's timer,
      10 s). To start the timer: `BF_MAP=m09_b BF_DOOR_LOG=1 BF_TRIGGER_FIRE=h_06f2cc74,ENTER_DETECTOR,1
      BF_TEST_GOTO=0,0,0,0 BF_VIEW_AT=-311.07,79.42,-354.80,-101.52,-5.48 BF_CAPTURE_FRAMES=450`:
      the anim-trigger plays the clip at 13.93 s and at 24.00 s ("opens again, from its first
      frame"), the gun's tube moving by the same 0.32, 2.33, 5.86, 4.63 and 1.01 m as in the first
      pulse. Against main's exe 14 of 450 pictures differ, frames 360 to 373 (24.00 to 24.93 s, the
      clip's 0.93 s), in the box x 591-956, y 320-411 of the gun's tube; the pulse at 13.93 s and
      every picture before and after the second are identical.
    * Regression against main's exe (042ff07): a survey of 47 maps (every campaign and SDM map,
      `BF_DOOR_LOG=1`, 600 frames, the level's start and no input) logged no restart line (the
      level's start doesn't pulse the AA gun that early). 0 pictures differ in e34, e05, e01,
      sdm_e34, the tutorial and m14_a (90 each), m08_b and m01_a (150 each), m09_c's Shrike door (100,
      `BF_TRIGGER_FIRE=h_faf72c55,0,2`) and its closing (100, `h_17ed0d14,11,3`). Not run: doors
      driven by hand, so a door whose detector re-sends "open" while open now shuts to its first
      frame and opens again, as the game's queue does.
    * The m01_b hatch forced to restart (`BF_MAP=m01_b BF_NO_FADE=1 BF_TEST_GOTO=31.2,40,31.2,40,85
      BF_TRIGGER_FIRE="h_ecfb1fe4,0,2;h_ecfb1fe4,0,5"`, 110 frames) differs from main in 28
      pictures from the restart at 5.07 s: a black frame, a close-up of Tex's face and a black
      rectangle. **Cause (#546): not a fault, the camera's wall test against a door that stands
      1.5 m behind Tex.** The hatch's object (`door 1`, `BF_DOOR_LOG`) sits at 30.8, 84.7, 56.3, but
      its leaf (part h_f13c8770: a 3.0 x 4.4 m quad, `BF_PART_DUMP=fda9208e`) hangs 14.8 m out from
      that origin along local z, on a ring about the tree's axis (the 11.4 degree turn is the leaf
      sliding 2.9 m round the trunk): in the world the leaf is at z 41.5, in the trunk's wall at the
      end of the deck, and the "16 m from the hatch" of #545's note was the distance to the
      origin, not to the leaf. Tex's test spot (31.2, 40, 85) is the doorstep, 1.5 m from the
      closed leaf, and the aim there (yaw 0) puts the boom back along +z, through the door.
      `BF_CAMERA_LOG=2` names the triangles the wedge meets (it prints at most 4,
      `take(4)`): the leaf's, 29.28..30.79 x 84.68..89.04 x 41.52..41.61, which is only its -x half
      (the whole leaf is about 29.3-32.3). While the leaf is closed it is a solid in the camera's world
      (`Arena::solid`, the collidable objects in their pose: FUN_00152a50), so the wall test
      (FUN_000718f0) finds the wedge blocked at D, 0.75 D and 0.5 D and returns its 0.4 m floor:
      the camera sits 0.35-0.4 m behind Tex's head, the face close-up (frames 30-43 of the
      repro; any wall 1.5 m behind him does the same, take04 / take19 for the steps). The
      hatch's collision lets go at 0.6 of its 1.47 s (2.9 s with the hook at 2.0 s), the boom
      eases out through the 3 m doorway (D is 4.21 m; something in the room, not traced, stops the
      wedge at 0.75 D, 3.16 m, z 43.1) and the camera is then inside the tree, 1.6 m past the leaf
      plane, looking out at Tex through the doorway. The black rectangle (from frame 44) is the leaf, still sliding
      aside, seen from the room: that face draws nearly black (a still camera at 31.2, 87, 44.5,
      yaw 0 shows the same field, with the carving only just visible, while the hut's other walls
      are dim but lit). Which of the leaf's two geosets is the room side is not checked against
      the normals: h_1bc0d087 is the one flagged indoor (h_f89cd77d true), and h_0c8bb58c resolves
      to h_e6a7d80a (h_eae6073b is its material type, not a second name). At the restart (5.07 s) the
      leaf shuts again with the camera 1.6 m inside the room: frame 76 is that closed back face
      filling the view, 77-86 the camera easing in to the 0.4 m floor in front of the leaf, 90-94
      the leaf opening again. A run that never opens the hatch (the flag update skipped) holds the
      floor distance throughout: it is the leaf's solid, as the ticket found. **The closed-leaf
      close-up is the game's rule; the rectangle phase is not wholly.** The demo's door collision
      is one flag (the leaf blocks in its rest pose until 0.6 of the clip and not at all after,
      "Not done" above, #267 item 2), where FUN_00152a50 takes the leaf in its current pose, so
      the game's wedge would keep meeting the sliding leaf, and the camera would not slip into
      the room past it as the demo's does between 0.88 s and the leaf's end. Left for #267.
      **The shut hatch at the doorstep exists only through the hook** (a teleport, or a forced
      restart), the acceptance's "teleport only" branch: in play plate h_15809e8a at 31.24, 81.40,
      17.28 (half-extents 1 2 4 turned 90 degrees, a strip x 27.2-35.2, z 16.3-18.3) opens it
      through router h_0366f154 and anim-trigger h_ecfb1fe4 (on the route, progress points
      h_12e4cf72 then h_085bd2e3, save point h_f7a96908 on it), about 22 m before the doorstep,
      and the plate is spent after one send, so the hatch never shuts again. A walk run from
      z 28 (`BF_TEST_GOTO=31.2,28,31.2,60,85`) starts past that plate, so it is a teleport too:
      it ends against the shut hatch with Tex's centre at z 41.72, past the leaf's faces
      (about 41.55), whether that is what lets the leaf pass him is unverified. Nothing was
      changed (the build is main's: the repro's 110 pictures, 0 differ against main's exe); not
      filmed, so whether the original's room-side face is as dark is open.
    * `cargo build --bins`: no warnings; `cargo test`: 144 library tests and bf_play's 855 pass
      (the new test `an_ended_once_clip_starts_over_when_played_again` and the gate's two clocks
      in `a_gates_two_clips_run_on_their_own_clocks`).
  * Verified (#483; there is no footage of the game's AA gun or dish, so against the data and the
    code. Still cameras, `BF_NO_HUD=1 BF_NO_SQUAD=1 BF_NO_FADE=1 BF_TEST_GOTO=0,0,0,0
    BF_VIEW_AT=x,y,z,yaw,pitch`, 4 frames each, main's exe (c9bcf2a) against the build; the unit
    tests are in weapon.rs, level_scene.rs and arena.rs and pass in `cargo test --lib`):
    * `BF_NEST_CHECK=1 bf_level` over all levels: the placed objects whose model has a part on a
      part that is itself on a joint are `character-object` 542 (the skeletons: none of their parts
      draws), `game-object` 2 (m08_b's dish at 65.4 40.4 -202.3 and m09_b's AA gun at -221.1 27.8
      -292.9) and `turret-object` 49 (the turrets' two models: 1.00 m and 0.90 m from the old
      reading, #475). The other 99 compounds the levels place, every part on the root part, have no
      drawn part moved at all (0.000 m at most).
    * m08_b's dish (five views, e.g. `BF_MAP=m08_b BF_VIEW_AT=-15.50,95.41,-158.15,-65.80,-23.56`
      and four more round it): before, the dish stood on its mast as bare ribs (h_e44f5a30); after,
      it is whole, its skin and its struts (h_ec5d3ae0, which was 17.03 m too low, inside the
      building) on the ribs.
      With `BF_CAPTURE_FRAMES=600 BF_CAPTURE_EVERY=100` from the first view, the dish tips and
      turns over its 60 s clip, and the skin goes with the ribs in every picture: the animated
      parent carries its child.
    * m09_b's AA gun (seven views 70 to 120 m from it, and four from its sides, 95 m up): the body
      and the gun moved together, 5.36 m along the model's +z, so the silhouette is the same and
      the housing's axle (mesh centre z 5.3) is now on the mount's hinge (z 5.36). With `BF_TRIGGER_FIRE=h_e78dfa7a,11,2 BF_CAPTURE_EARLY=1
      BF_DOOR_LOG=1`, the camera at -311.07,79.42,-354.80,-101.52,-5.48 (75 pictures): the
      anim-trigger plays the gun's clip at 2.00 s (x5): the tube slides back into the body by 0.32
      m at 2.00 s, 2.33 at 2.13, 5.86 at 2.33, 4.63 at 2.60, 1.01 at 2.80 and is home at 2.93 s;
      the mean difference between pictures is 0.02 at rest and 0.5 to 0.9 over pictures 39 to
      53, which is the recoil. (Only the first scripted shot recoiled at #483; #545 fixed it,
      "Once-played clips start over" above.)
    * Collision: the arena's statistics are the same as main's on m09_b (144952 triangles, 740
      door leaves) and m08_b (87308, 1128). `BF_FIND_BODIES=1` lists every body: of m09_b's 962
      lines the AA gun's is the only one that differs (collision body 148: the same 536
      triangles, its box moved 3.13 m in x and 4.33 in z, the 5.36 m along the model's +z), and
      m08_b's 717 are the same. A nested part is never a door leaf (`leaf_parts`: the arena has no
      collision that follows a clip's part), so the AA gun's gun h_e93910c4, the part the recoil
      clip moves, keeps blocking where it rests. With the clip-moved rule alone it would be a leaf
      (the AA gun's clips name the gun and the mount h_035d0477, which has no collision surface;
      none names the body h_087442f6) and stop blocking for good once the clip ran past 0.6 of
      its length, the tube back at rest.
    * Regression (frames compared with `tools/capture_diff.py frames` against main's exe, 0
      pictures differ in each): e34 (60), e01 (60), e05 (60, and 45 from a fixed camera at its
      radar dish), m14_a (60, and 45 from a fixed camera at its turrets), sdm_e34 (60), the
      tutorial (60), sdm_e34's door walk (150) and gate panel (150), the tutorial's gate panel (150)
      and base door (150), m09_c's Shrike door (100) and e05's turret fight (300, `BF_TURRET_LOG=3`).
      The door lines and the turret log rows are the same too, and the arena's statistics are the
      same on every one of them (e34 86756 triangles, 584 door leaves; e01 126510, 112; e05 76942,
      0; m14_a 109268, 20; sdm_e34 43444, 752; the tutorial 84036, 312; m09_c 119806, 1044).
    * After the review (main fde22bc merged into the branch; `touch src/lib.rs`, `cargo build
      --bins` with no warnings, `cargo test`: 144 library tests and bf_play's 834 pass): the 12
      views, the recoil run (75 pictures) and the dish's time-lapse (6) are the same pictures as
      before it (0 differ), and the dish's and the AA gun's views still differ from main's exe
      (4 of 4 pictures each, mean 0.42 and 0.98). Against main's exe (fde22bc) e34 (60), m09_b
      (60), m08_b (60), sdm_e34's door walk (150), m09_c's Shrike door (100) and e05's turret
      fight (300) have 0 pictures different, with the same arena statistics.
    * Not looked at: the AA gun and the dish in play at walking distance (no hand-driven run), and
      their behaviour in the mission (the AA gun's gunfire script, its destruction by the level's
      timer-driven destroyer-trigger h_0580a28b), which this ticket doesn't change.
