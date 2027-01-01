*Part of [grenades/](README.md), the former page `grenades.md`.*

* **Throwing** (thrown types): hold G to charge. The meter (the recordings, every grenade): a
  blue outlined bar at x 354.0-367.7, y 162.0-221.7 right of the crosshair, its fill
  x 355.3-365.7 growing linearly from y 218.7 to 164.3 as the charge grows, sRGB 255 160 53 at 0.65, a
  dark divider at y 179, the box clear inside (only the fill and the frame are drawn, 0xadac0).
  Its timer (the meter widget FUN_000ad8d0's +0x40) is set to 1 with the level every frame the
  charge is above 0 (0x134823) and counts down after, so the meter stays full 0.5 s from the
  last charging frame, thrown or not, then fades as clamp(2 x timer, 0, 1)^3 to nothing at 1 s
  (its update 0xad950; #162). It sits beside the crosshair point (FUN_000ab390), so in the
  scope it moves with the crosshair to the middle (corner (352, 208)). A thrown grenade has no crosshair of its own:
  the held gun's stays, unchanged, through the charge and the throw (#119: `todo/119` take01,
  the Therm Sweeper's crosshair in the same box on every frame of three full-charge Frag
  throws). h_0ef11ee8, the two-bracket texture the demo used to show here, is the Jax-iR's
  crosshair (its `reticule-prefix`), and no grenade definition has one. The count drops at
  the button (the recordings: one game frame after it). The stance's throw clip takes the grenade in hand at its reach
  event - its trail (grenade_trail's smoke, riding on it) and the trail effect type's sound
  (the Frag's hiss, ~0.33 s after the button in the recordings, input to sound: ~0.27-0.31 s
  less the rig's input delay, #140) start then - and lets go at its release event (0.60 s after
  the button for Tex, as recorded: if that was the picture, the game's own release is ~0.40-0.46
  s, the picture lagging 0.12-0.15 s and the input 0.02-0.06; which one the recording timed is
  open, to be re-measured from a marker-synced take by the hiss onset, #140).
  * **The charge** (#161; the player controller 0x1332a0): while G is held on a grenade (an item
    of group 2, IG_GRENADE) the charge grows 1.6 a second (0x3a5088, 0x1347cf-0x1347e0), held at
    1.0 (FUN_000abf30): full in 0.625 s (`CHARGE_TIME`; #119 take01 0.600-0.617 s, the demo's
    0.6 before was fitted to it). At G's release the throw's power is clamp((charge - 0.3) / 0.7,
    0.01, 1) (0x3a50b0, the double 0x3a54c8; 0x1348fd-0x134941): a hold under 0.19 s throws as a
    tap, the meter's bottom 30% no farther (`grenade::throw_power`). The release is the item use
    (FUN_000abf60 -> FUN_00121170), which leaves the scope first (FUN_001249b0), with its sound
    and its button's lockout. Every other kind of item is used at the press, with no charge.
  * **The launch** (FUN_00117660 at 0x117be4, the throw clip's release event): the grenade is let
    go, moved 0.4 m along (0, sin 15, -cos 15) in the world's axes (0x3ecccccd; a quirk: the
    offset isn't turned by the aim) and pushed at the hand with J = 16 + 7 p^2 (FUN_00122ea0) along
    the aim frame x (0, sin 15, -cos 15): 15 degrees above the aim, whatever the charge
    (0x3e84816f, 0xbf774539). The demo's aim frame is the camera's turn (`camera::aim_turn`: its
    yaw and `cam_pitch`), not the crosshair's ray, which is 6 degrees above the view's axis: the
    throw leaves 9 degrees above the crosshair. Ipion's push (FUN_002b3bc0) changes its speed by
    J over the body's mass, the item type's `mass` (h_1a19ff7a, `WeaponDef::mass`: the Frag and
    the Light 0.9, the Energy, the Gas and the Sonic 1.0): a Frag at 17.8 m/s for a tap to 25.6
    m/s full, an Energy 16.0-23.0. It flies under gravity 9.81 (FUN_0016a250's Ipion world). Not
    done: Ipion's speed damping, read as 0.1 in the body template (FUN_00158f80: -10% of the speed
    a second; an inference, #161's leads: take01 fits with or without it, 25.1 against 26.3 m); the
    off-centre push's spin. The thrower's own speed along the ground is added (`carry`), the
    demo's: the game's release gives the body only its push, and whether it already moves with
    the hand isn't traced (#161's shot D would show it). Before #161 the demo threw at 12-20 m/s,
    0.25 rad below the crosshair's ray (fitted to a recording looking down), so a level throw
    landed ~5 m ahead where the game's goes ~26 m.
  * **The AI's throw** (#386, GOAL_THROW_GRENADE, [brain/throw.md](../brain/throw.md)): a level
    character's brain begins the same throw (`Player::throwing`: the stance's `throw_grenade` clip, its
    reach and release events) with the power its goal gives, the throw's distance x 0.025 at most 1
    (0x35091). Its start sets char+0x748 bit 2 (0x353ce), which makes FUN_00122ea0 return 12 + 18 p^2
    (0x3a5020, 0x3a5024) instead of 16 + 7 p^2, and the release (0x117be4) rotates (0, sin 15, -cos 15)
    by the sensor's frame (vtable +0x28, 0x117d68), not the player's aim: `grenade::ai_throw_velocity`
    with the AI's view (the body has turned to it by the release) and the grenade's mass, so a Frag
    (0.9 kg) at 11 m leaves at 14.8 m/s, at 20 m 18.3 m/s, at 40 m 33.3 m/s. The release clears the
    bit (0x117d01). An AI's grenade carries its thrower's side (`Thrown::team`): the dive of the
    characters near its first contact (EVT_GRENADE_NEAR's `dive_from`) is for those hostile to that
    side only (`damage::hostile`; the game's scan takes a hostile's grenade within 10 m and a
    friend's within 7, FUN_00043f00; the demo keeps its 6 m, `DIVE_RADIUS`, and has no dive for the
    thrower's friends), where the player's and the squad's grenades still make everyone near dive. Not done: the grenade in the AI's hand and
    its hiss before the release (the grenade appears at the release event), and a throw cancelled by
    a hit reaction before the release (the grenade is lost with it).
  * Checked (`-- --test BF_NO_SQUAD=1 BF_TEST_GOTO=0,30,0,60 BF_TEST_GO_AT=100
    BF_GRENADE_LOG=1 BF_CAPTURE_FPS=60`, facing away from the rack): at `BF_CAMERA_PITCH=-0.157`
    (#119 take01's -9 degrees) a full Frag (`BF_TEST_THROW=2.0,1.0`) leaves the hand 2.13 m over
    the floor at 25.6 m/s, 6.0 degrees up, and comes down 24.9 m out 0.95 s later (#161: 24-27 m,
    1.0-1.1 s from take01's 2.5 m hand; the demo's hand is lower); a tap (hold 0.1) 15.7 m at
    17.8 m/s (15-17 m); a 0.4 s hold 17.6 m at 19.6 m/s (the leads' 17.9-18.6 m from 2.5 m); a full
    Energy (`BF_TEST_NEXT_GRENADE=0.6,0.9,1.2`) 21.7 m at 23.0 m/s (21-23 m). At -0.52 rad
    (-30 degrees) a full Frag 6.9 m in 0.25 s (7-8 m from 2.5 m; the world-axis nudge takes 0.39
    m off facing +z, as here). On e40 at take01's spot (`-- --test BF_MAP=e40 BF_CHARACTER=3
    BF_TEST_GOTO=-1.97,169.30,-25.63,158.34 BF_TEST_GO_AT=100 BF_CAMERA_PITCH=-0.157
    BF_TEST_THROW=2.0,2.0`) a 2 s charge comes down 25.5 m out 0.93 s after leaving the hand, at
    the foot of the crosshair (take01: its three Frags first touch the sand 26.1 m out, at the
    bottom of the crosshair box). Thrown while scoped (Flint's L-Shot-75,
    `BF_TEST_SCOPE_PRESS=1.0 BF_TEST_THROW=2.0,0.5 BF_SCOPE_LOG=1`), the scope is left at G's
    release (2.53 s: level 0, its lockout 0.83 s), and the throw goes at 21.7 m/s (p 0.71).
  * The recipes elsewhere on this page and in testtools.md, skills.md and levels.md that throw
    with `BF_TEST_THROW` were run with the throw before #161: the same recipe now throws faster
    and higher and its grenade lands farther (a tap at `BF_CAMERA_PITCH=-0.35` ~10 m out where it
    came down ~3 m), so their distances and who stood in a blast don't hold as written; they
    weren't run again. To land one close, aim lower (-0.6 rad: a tap ~5 m, by the launch above) or stand nearer.
  * The level's invisible blockers and hinters don't stop it, nor hold it up: it flies, rolls and
    comes down through them onto what's beyond (#298; Ipion's pair table keeps them off every
    body but a character's: maps.md, "Blockers and hinters"). Before, one that ended a frame at a
    blocker's wall bounced back off it, and one could come to rest on a blocker's top.
  * It keeps 0.3 of its speed along the ground per bounce, a value fitted to the Frag recording
    (resting near where it came down), not from the data: the game's is its physics material's,
    not traced (#161 leaves the bounces and the roll out). Bounces are
  silent; the trail keeps puffing where it lies until the blast.
  * **It meets the terrain's side (#194).** Its floor is the highest one under its height before
    the step (`floor_y`), so terrain rising over that height within one step wasn't a floor to it,
    and a grenade thrown at a slope steeper than its flight flew on inside the hill and came down
    beyond it (the map editor's sculpted hills, up to 65 degrees and past them: [editor.md](../editor.md),
    "The ground"). Now a step from over the terrain (at its own place) to under it (at the new place,
    the terrain there higher than where it was) is met where it crosses: put where the shots' ray
    along the step meets the terrain (`Arena::ray_normal`; a placed object's face before it, if one
    is), its radius off it along the face's normal, and bounced off as off the floor along that normal
    (0.35 of the speed into it back out, 0.3 of the speed along it kept, none back out under 0.4 m/s;
    a Roller hops off with that normal). A step that doesn't cross the terrain, one under the terrain
    already (a level's tunnel), one onto terrain no higher than it was, and the flat floor are as
    before (play_grenade.rs `into_terrain`; the game's grenade is an Ipion body, which meets the
    terrain from any side). Checked on a 12 m hill on the flat floor (`--edit BF_MAP=flat
    BF_EDITOR_TOOL=0.3,ground BF_EDITOR_GROUND="0.5,falloff,1;0.5,radius,10;0.5,strength,8;0.6,hold,0,-20,1.0"
    BF_TEST_PLAY=2.2,start BF_TEST_GOTO=0,-2,0,-2 BF_CAMERA_PITCH=-0.05 BF_TEST_THROW=3.5,0.5
    BF_GRENADE_LOG=1`): the Frag "down 0.47 s after leaving the hand, 12.3 m from the thrower" on the
    hill's face, back down its foot and off at (-0.87, -0.77, -11.22), 0.28 m up the foot; before, it came
    down 29.2 m out behind the hill. The level captures with the editor off (tutorial, sdm_e34, e34, the
    flat floor with a throw) are the same as main's, picture for picture.
  * **On every level too.** The levels' terrain is a height field as the editor's ground is, and a throw into
    a face steeper than the grenade's flight went through it there as well: before this, a Frag thrown at a
    pit's wall, a rock or a canyon's side flew on inside the terrain and came down 50 to 99 m away beyond it
    (the review's tester: the tutorial's lava pit, sdm_e34's rock, e34's walls). Now it meets the face and
    comes down on it or at its foot. Ordinary throws, onto a floor short of any wall, are as before (the captures
    above). The same throw on each (`BF_TEST_GOTO` at the place and its goal the same, so facing -z;
    `BF_TEST_THROW=1.0,0.6 BF_CAMERA_PITCH=0.1 BF_GRENADE_LOG=1`; main's 3e520f8 build against #194's):

    | Level, from | main's 3e520f8 | now |
    |---|---|---|
    | tutorial, the east lava pit's north rim (46.26, -25.92) | down 1.87 s after the hand, 45.8 m out; its blast at (45.98, 15.30, -77.39), 51.5 m away behind the pit's far wall | down 0.67 s after, 17.9 m out; its blast at (53.05, 13.62, -37.67), in the pit at the wall's foot |
    | sdm_e34, (-44.4, 15.5) | down 3.53 s after, 84.3 m out; its blast at (-44.68, 1.62, -78.92), 94.4 m away beyond the rock | down 1.00 s after, 24.7 m out; its blast on the rock at (-36.34, 30.40, -7.44) |
    | e34, its start (-83.39, -82.79) (`BF_SCRIPT=off BF_TEST_GRENADE_TYPE=Frag`) | down 3.40 s after, 81.3 m out; its blast at (-83.61, 0.95, -174.21), 91.4 m away beyond the canyon's side | down 0.80 s after, 21.1 m out; its blast on the canyon's side at (-92.39, 28.01, -102.31) |

    The game's grenade meets the terrain from any side (an Ipion body), so this is nearer the game on the
    levels too; where it comes to rest after meeting a face (its bounces off it) is the demo's, as its bounces
    off a floor are (#161).
  * **It doesn't go through a face (#917).** The floor's check looks under a step's end, and the walls' push
    meets a wall within the ball's radius of that end, so a grenade fast enough (25 m/s is 0.4 m a step at
    60 fps, 1.7 m at a capture's 15) went through a thin wall, a ledge or a roof and flew on where nothing
    was: on mp1 beside start_point1 a Frag thrown steeply down passed the parapet at z 21.2 and fell 19 m
    into the chasm. Now, after those rules, the first face the step from its old place to its new one meets
    (`Arena::ray_normal`: the terrain, the placed objects and the flat floor, not the blockers or the
    liquids) is where it meets the world (play_grenade.rs `through`): a floor as its middle crosses it, a
    wall or a roof as its ball goes 0.2 of its radius into it (counting only a middle that crossed, one
    wedged in a narrow place crept in until it went through). It goes its radius off the face, back along
    the step, turned from the velocity the step began with: off a floor or a roof along the face's normal,
    as off a floor (a first contact, which arms its fuse; a Roller hops off it); off a wall (a face steeper
    than 65 degrees) as off a wall, then along it (`off_steep`: a wall's turn alone keeps the fall speed,
    which into a leaning face put every step back where it began, so it hung beside the face, unarmed).
    * With the ball already against a face where a step begins, it goes along the face by the flight's own
      step; with a second face in that way, along the line where the two meet; held by both, it rests there,
      armed (`meet_faces`).
    * A "floor" the floor's check finds that the flight meets from underneath is none (`underside`): under a
      slanted roof a grenade was put up through the roof, where it hung.
    * The last resort (`caught`): one that stays within 0.1 m for 0.25 s while faster than 1 m/s rests where
      it is, armed. Free flight can't; a narrow place can.
    * A hand through a wall that the thrower is against lets the grenade go on his side of it
      (`release_point`, a ray from inside his body's cylinder, under a low roof too; one whose start point
      put him in a wall, #919, as before).
    * The game's grenade is an Ipion body, which meets every face.
    * A closed door is a face like any other (#1018). At e16's shut gate h_06676419 (0.36 m thick) a Frag comes back on
      the thrower's side, its blast 4.3 to 7.3 m from the gate's plane, thrown soft or hard, at 15, 30 and 60 fps, square
      to it or 35 degrees off (v0.2.1 put it 8.5 to 16 m beyond; one soft throw of it stopped inside the leaf); a Gas and
      an Energy too, and a Sonic and a Molotov go off at its near face. Opened
      (`BF_TRIGGER_FIRE="h_1b064b37,14,0.5;h_1ab0071c,14,0.5"`, thrown at 6 s) it lets one through. The throw:
      `BF_MAP=e16 BF_TEST_GOTO=-53.1,-24.11,-53.1,-24.11,12 BF_CAMERA_PITCH=-0.3 BF_TEST_THROW=1.5,0.1
      BF_TEST_INV=Frag:3 BF_TEST_GRENADE_TYPE=Frag BF_NO_SQUAD=1 BF_TEST_NO_HOSTILES=1 BF_GRENADE_LOG=1
      BF_CAPTURE_FRAMES=105` (square to it: `BF_TEST_GOTO=-56.25,-23.6,-53.11,-28.11,12 BF_TEST_GO_AT=99`; hard:
      `BF_TEST_THROW=1.5,1.0`). A door of small triangles (m01_a's h_ebc753ce) is met too since #997, where the ray
      passed over a cell it only clipped ([maps/collision.md](../maps/collision.md), "Rays"; `cargo test --bins
      a_grenade_stops_at_a_thin_door`).

    Ordinary throws are as before: the flat floor's and e40's Frags, sdm_e34's and e34's rock-wall
    throws, a Roller's 25 s of hops on e34 and a Molotov give the same state lines (entity ids aside) and the
    same grenade lines. Checked (`BF_MAP=mp1 BF_TEST_GOTO=4.79,24.46,4.79,24.46,20.9 BF_CAMERA_PITCH=-1.047
    BF_TEST_THROW=1.5,0.1 BF_TEST_INV=Frag:3 BF_GRENADE_LOG=1 BF_CAPTURE_FRAMES=75`): before, "down 1.20 s
    after leaving the hand, 17.1 m from the thrower", its blast at (4.51, 0.81, 1.88); now down 0.13 s after,
    3.0 m out, its blast at (4.52, 19.88, 23.20) on the floor in front of him. A copy of the flight (no
    Roller, pillars or liquids) that threw 2,088 throws round there ended 1117 of them far below at 15 fps and
    700 at 60 before, and none now, none at 1/480 s steps either; none hung or stayed unarmed. The same copy
    from mp2's points, 97,524 throws at 15, 60 and 240 fps, held none over 0.25 s and left none unarmed (58
    came to the last resort, most in narrow places between rocks).
* **Placing** (Roller, Sentry): the press drops the count and plays the event sound; the
  stance's `Sc_w1/w2_place_hi` clip takes it in hand at its reach event (0.23-0.47 s over the
  squad's clips: the recordings' "in hand 0.38-0.47 s", input to picture, so ~0.2-0.3 s in the
  game's time, #140) and lets go at its 19f8311b event (0.50-0.60 s); it drops from the hand at
  the feet (Tex's Roller is down 0.97 s after the press; recorded ~1.05 s input to picture, ~0.85-0.9
  s in the game's time: so the demo's, from the clip's events, is probably 0.1-0.15 s late, not
  0.08 s early; to be re-checked from a marker-synced take, #140). Squadmates don't dive from one set down. The Roller then
  hops off after enemies (see **Roller**), its object sound h_19dbc65d again every 0.97 s once
  it's down (the recording's loop), full within 5 m and silent at 25 m (the sound's own
  `falloff 5` / `h_fd40e332 25`, sounds-mp1.xml); the fuse (25 s; the Sentry's 9999 s; the
  Thermo's 15 s) runs from when it's down. The take's Tex holds the Roller low in his right hand
  and lets it go by his right foot, 0.72 m ahead along the aim and 1.29 m up (#79 take10 at
  2.7-3.15 s, the spec's §4); the demo's place drops it from the throw clip's hand bone, by his
  left side, 1.16 m up and 0.6 m from him (the shared place, not changed by #79).
* **The fuse** (the grenade update 0x149420, #79 / #82): it counts, and ends in the blast, only
  once the grenade is out of the hand, armed by its first contact (the contact handler 0x149510:
  +0x1dc bit 1; a grenade set down live by the level is armed as it settles at the load), and
  while no cutscene holds the world: the world's cutscene bit (+0xc50 bit 4, a script's 122 sets
  it and its 123 clears it, play_script.rs `in_cutscene`) returns before the subtraction and the
  test, so a fuse at 0 waits too (0x1494be). The demo had no cutscene test before. A Sentry's own
  check, a shot on a mine and a blast setting one off go off at once whatever the bit
  (`Grenade::set_off`: 0x147620 calls the grenade's +0x15c itself).
* **Tab** (the game's B) steps to the next item carried, every category in the store's order,
  and drops a charge in progress, G then dead until it's let go (#196: [play.md](../play/item-box-and-item-list.md), **The
  item box and the item list**; the T key that stepped the grenade types is gone, the game has
  no such button). A throw cut short (an enemy's hit reaction, or control handed over, before the grenade
  leaves the hand) puts the grenade back.
