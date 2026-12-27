*Part of [maps/](README.md), the former page `maps.md`.*

  * **Blockers and hinters (#292).** A level's `<blocker>` carries a `physics-id`, the PID_ kind
    of its body (its attribute handler FUN_00197e40 reads it through the PID_ names,
    FUN_00186320): 2768 of the 2952 blockers of the 54 levels are 4, PID_BLOCKER, and 184 on 28
    levels are 6, PID_HINTER. A character's sweep meets the world's blockers by a mask of kinds
    (FUN_001525f0) that its physics step builds (FUN_0012cd10, code map): the blockers always,
    the hinters only for a character no player controls (one whose brain has +0x3c4 bit 12, set
    while its route jumps between world points, FUN_00026520, passes them too). A hinter is a wall
    the AI keeps to and the player walks through. 181 of the data's 184 hinters are open bands
    of upright faces (no floor, flank or face looking down among them), none is closed
    (`BF_FIND_BODIES` over the 28 levels, #338: #292's survey said all of them, with e01's shapes
    where a hinter's name was e01's, "Which level's shapes" above); the three others, m02_b's
    body 89 (28 steep and 28 downward faces among its 72 triangles) and m09_a's body 39 and
    m09_x's body 49 (6 floors, 16 steep, 22 downward among 48), are shaped otherwise. The demo's
    floor queries for a character the AI moves (`Body::Character`, `Mover::Ai`) take their faces
    in as any blocker's; for the player's (`Body::Player`, `Mover::Player`, #341) they leave a
    hinter out whole, as its sweep does: `Arena::floor_at`, `floor_around`, `floor_kind`,
    `flank_below` and the spawn's `floor_below` all take who asks. #338's survey of three
    bodies as "stood on like any blocker" had left the player on body 89's steep faces (28 of
    them, normal y 0.12: the flank a body falling past the band lands on and slides down:
    `flank_below`) and on m09_a's and m09_x's floors, which don't exist for the player now.
    The bands run round ground the AI shouldn't leave: sdm_e13's 2.7 km
    band (body 71, 25 m tall) traces its arena's outer lava shore, m14_c's longest (body 49,
    375 m) the edge of its icy plateau.
    * The demo made every blocker a wall to everyone. Before #285 the push-out let a body run
      through a thin band; #285's sweep holds a body at it, so the hinters became walls to the
      player: on sdm_e13 (`BF_TEST_GOTO=90,-91,130,-91`) Tex runs down to the shore and is held
      at the band at (94.9, -102.0), sliding along it, on 018e360 (#285 merged) and on main
      051dce2; on 62b6cd9 (before #285) he went through it into the lava. On m14_c (the free
      camera's teleport to (59.1, 75.4), running to (64.0, 81.7)) main held him at (61.5, 78.4),
      short of the plateau's edge.
    * Now the sweep and the step-up test (`Arena::move_body`, `Arena::clear`) take who moves
      (`arena::Mover`, from `Player::controlled`): the hinters' walls (`Tri::hinter`) are left out
      for the controlled character and kept for the AI's (the wingmen, the enemies, another
      member's cutscene walk; the controlled character's own cutscene walk stays the player's,
      whether or not the game's hold clears the player slot's flag; the demo's AI walks no routes,
      so the hinters always hold it). The player's move is swept in 4 passes, the AI's in 3, as
      FUN_0012cd10 sets them. On sdm_e13 the band holds the wingmen at the outer shore as the
      game's AI is held; the demo's own shore stop for them (squad.md, "Liquids that burn") is
      unchanged.
    * Where (`BF_FIND_HOLES`: the hinters' walls on ground the player can walk to, in metres of
      floor, an upper bound; measured again after #338, which gave the maps their own hinters
      and blockers: the numbers before in brackets where they changed): e13 2613 (18), sdm_e13
      2607 (1532), m14_a 1608 (400), m07_b 1338 (352), m02_a 1323 (670), m02_c 1223 (426), m14_b
      1065 (333), m07_a 973 (494), m04_c 963 (304), m02_b 665 (225),
      m09_a 567 (49), m14_c 523 (289), m09_x 512 (210), m09_b 489 (none), e05 366, sdm_m03 337
      (19), m04_a 308 (276), m03_b 293 (294), m03_a 246 (232), e01 212, the tutorial 198 (51), e16
      117 (31), e40 78 (16), sdm_e40 10 (11), m09_c 8 (14), m07_c none (1); m05_y's one hinter is on
      no such ground; sdm_m07's six (a level with no terrain) aren't scanned. The fix takes the
      kind, so it covers every one.
    * **Only a character meets them (#298).** Ipion's body-pair table at 0x3c01e8 (FUN_00169ab0:
      a byte per pair of PID kinds, 0 never collide, 1 always, 255 ask the pair's own check;
      code-map.md) pairs PID_BLOCKER (4) and PID_HINTER (6) with PID_CHARACTER_PHANTOM (10)
      alone, and the one world query that takes them in is a character's sweep (the weapons'
      leaves them out: play.md, "Bolts and their hits"). So the demo's other queries pass through
      every blocker and hinter (`arena::Body::Thing`): a grenade's flight and its bounces off the
      walls, a corpse's ragdoll bodies (the faces they meet and the floor under them, ragdoll.md;
      a ragdoll is always a corpse's now: the demo's knock-down ragdoll of a living character, which
      kept a character's body because the demo stood it up where its pelvis lay, is gone, #471), the floors that pickups, lying guns,
      casings and memory chips settle and land on, a missile's and an instant shot's hit
      (`Arena::ray_normal`, `ray_material`, `ray_breakable`: a breakable object's own blocker no
      longer takes the shots meant for it, its collision does), the decals' surfaces and the
      blasts' ground. What a character's body meets stays as it was (`Body::Character`): its sweep
      (`Mover`), the floors it stands on, the spawns' places, the AI's ledge probe; so do the test
      tools' and the editor's spots, which put down characters and objects alike. **A blast's line to a
      body passes them too (#700, the map editor's invisible walls and the levels' own blockers alike):**
      its filter (FUN_002249d0, which FUN_00224a90 makes it with) keeps the PID kinds 0 and 1, the
      objects' bodies and the bones, and no other (the kind mask 0xfffffffc). So it is bf_play's play.rs
      `shot_ray`, as the first-person view's hold back from a wall is (where a rail has nothing but its
      blocker, that lets the eye over it: [first-person.md](../play/first-person.md)). `Arena::ray` still
      meets them: for the AI's ledge probe and feelers, a character's way, and the use checks (in the game
      those pass, FUN_000bf2f0 by FUN_00023940's mask 0x58; Reloaded's are still to follow). **The
      crosshair, the aim and the lock** pass some of them, below. **The AI's sight
      ray doesn't meet them either (#244, #340):** its filter, the standard line-of-sight one (FUN_00057730's mask
      0x58 with FUN_0004cfd0's 0x150: PID kinds 3, 4, 6 and 8 left out), skips the blockers, the
      hinters and the fly-blockers, so the demo casts it with `Arena::ray_shot` (the Roller's
      `roller::clear`): an out-of-bounds wall or a lava pit's hinter band hides nobody from an AI
      ([brain.md](../brain/sight-and-contacts.md) "The sight ray").
      * Before, a grenade or a Roller that ended a frame within its radius of a blocker's wall was
        pushed out and bounced back (often not: at a grenade's speed a thin band is crossed between
        two frames), and a blocker's top was a floor to a grenade, a ragdoll, a pickup and a
        decal (sdm_e34's vehicles h_fc0ef12e have their blockers' tops 0.14 m over their roofs).
      * Checked: `cargo test --lib arena` (`a_blocker_meets_characters_alone`: a blocker's and a
        hinter's top, walls and rays against a thing and a character, and a plain object's box
        against both). sdm_e13's band at the shore (`-- --test BF_MAP=sdm_e13 BF_NO_SQUAD=1
        BF_NO_HUD=1 BF_TEST_GOTO=99.64,-92.92,115.84,-104.52 BF_TEST_GO_AT=100
        BF_TEST_GRENADE_TYPE=Roller BF_TEST_THROW=1.0,0.1 BF_GRENADE_LOG=1 BF_CAPTURE_FPS=120
        BF_TEST_FREECAM=0.5,104.82,35,-87.31,21.6,-24`): the Roller set down 3 m short of the
        band rolls down the shore through it and into the lava at (105.88, -97.90) at 3.75 s;
        with the walls met (the old rule, the same run) it was pushed out at the band at 2.68 s,
        (101.78, -94.96), and rolled back up the shore. No pickup or lying gun of the 53 levels
        starts over a blocker's floor (the floor under each is the same for a character and a
        thing), so where the levels lay them is unchanged. sdm_e34's squad run
        (`BF_TEST_GOTO=6,60,6,90`, 120 frames): the same frames as before, pixel for pixel.
    * **The crosshair passes the blockers too, as the game's does, but not the one close round an object it
      can turn yellow over (#700).** The crosshair's colour, the lock, the point a gun is aimed at and the
      target a missile is let go at go by `Arena::ray_object` (play.rs `crosshair_ray`). It passes the map
      editor's invisible walls, the 184 hinters and all but 28 of the 2768 blockers. Of those 195 name no
      owner; the others name one (`object-instance`), a placed object with a mesh. 36 of these 2573 objects
      can be yellow at some time (`Placement::can_turn_yellow`): their radar-contact is 2 or 4, or a
      radar-trigger of the level makes it so. The blockers of 28 of the 36 are the object to the crosshair
      (`Tri::coloured`), as every blocker was before: the ones close round collision of the object's own, at
      most 1 m out past its box on any side (`Arena::colour_blockers`, `COLOURED_REACH`).
      * **The 28**: the missile racks of e34 (5), e16 (5) and e23 (6), type h_fbdcd828, whose blockers stand
        0.77 m over them and 0.45 m to a side at most; six h_f8beb7cb on e16 (4) and e23 (2); two objects each
        on e05 (its chopper h_041cf6ff and h_0a86839d) and m09_b (h_0246c6d4, h_0ffaf965), and one each on e13
        (h_14908485) and e16 (h_fa549a62). None of these twelve stands further out than a rack's.
      * **The other eight are thin air for the most part, and are passed:**
        * m01_a's rope rail h_1af757d4, which the radar-trigger h_edab652a gives a 2: the blocker is all the
          collision it has, 4.8 m high round a rope that hangs a metre up.
        * m14_c's six emitters (h_ed4aec3c): the blocker is 8.5 m high, the model and its collision 3.3 m.
        * e05's dish h_e677aa7b: the blocker stands 3.9 m high along its three legs, 1.14 m out past the post
          and the dish that are its collision.
      * **Before #700 it stopped at all of them, thin air mostly.** An enemy behind one wasn't under the
        crosshair, and as the gun is aimed at what the crosshair is on, the shots went for a point on the
        blocker: with that only a few metres ahead they passed him. Many reach well over their object: for
        275 rope rails on m01_a, m01_b, m05_b and m05_y (h_0f758609, h_0834c24b) it is all the collision
        they have, 4.8 m high where the rope hangs a metre up; the bridges there (h_069dc84a) are 1.7 m high
        with their rails and their blocker 5 m, and 287 objects of the 54 levels have it more than a metre
        over their own collision.
      * On m01_a, an enemy on the bridge 18.5 m off, beyond a rope and the bridge's blocker: `--test
        BF_MAP=m01_a BF_TEST_GOTO=80,-31,79.8,-31.0455,96 BF_CAMERA_PITCH=-0.235
        BF_TEST_NPC="0.5,brutus,enemy,dummy,64,-34,97" BF_TEST_NPC_HP=1.0,1,999 BF_TEST_INSTANT_KILL=0
        BF_TEST_FIRE=hip BF_RETICLE_LOG=2 BF_COMBAT_LOG=1 BF_NO_SQUAD=1 BF_SCRIPT=off`, 105 frames. In main's
        build the crosshair stays blue on him ("hidden") and no shot hits; now it is red, locks, and 24 hit.
        That the original's reaches him too is by its filter; no take has an enemy beyond a rope.
      * **That the 28 count as their object is Reloaded's own choice, and not the game's way.** The game's
        ray passes those too: its kind mask (FUN_000becf0) is the weapons', 0xfffffff8, and the
        original's takes at e34's missile rack h_00815cce show it. #141's take06: in all its 272 reads with
        the crosshair yellow the ray's point is on the top of the rack's plate (y 29.191), 0.26 to 1.27 m
        behind the near side of the rack's blocker, which it crossed at y 29.24 to 29.43 (the blocker stands
        from 28.99 to 33.35). #85's take08 (Tex at (-34.32, 18.72), 4 m from the rack, the crosshair's centre
        between its post and the nose of its lower missile, on the grass behind them): blue, where Reloaded
        is yellow with the blocker counted (heading 243 of `BF_RETICLE_LOG=2`) and blue without; the rack
        does colour it in that session (take07, 1 m from it, on its frame: yellow).
      * **Why it is kept:** taken the game's way, Reloaded's crosshair goes blue on some of the drawn
        missiles, where the ray finds a gap in the rack's collision, and no take has the crosshair on a
        rack's missiles to say whether the original's does. Round e34's rack h_128f3de2 (a full turn from
        (-68.7, 53), 2 degrees a frame) it was yellow on 6 headings the game's way; with the blocker counted
        it is on 31, as before #700, on missiles, frame and the air between them.
      * **What would settle it:** the original on e34 with the crosshair on that rack's missiles from
        (-68.7, 53), looking along -z (the rack is 6 m ahead) and swept slowly over them, with take06's
        live reads (the tint and the ray's point). Blue in the gaps: Reloaded should go the game's way
        there too, with no `Tri::coloured`. Yellow all along: the game takes the rack for more than the
        collision Reloaded reads.
      * Checked: a full turn from a standing spot (`--test BF_MAP=e34 BF_TEST_GOTO=-68.7,53,-68.7,53,31
        BF_TEST_SWEEP=0.5,12.5,30 BF_RETICLE_LOG=2 BF_NO_SQUAD=1 BF_TEST_NO_HOSTILES=1 BF_SCRIPT=off`, 190
        frames) in main's build, with every blocker passed (#700's first round) and in this one: yellow on 31,
        6 and 31 of 181 headings; from (-35.2, 46.5), at rack h_e4e5c96d, on 40, 14 and 40; the tint the same
        as main's on every heading of both. From (-31.9, 28), at h_00815cce, on 11, 11 and 24: there the camera
        is inside the blocker of a structure 22 m wide, open between its posts (h_0f2e0644), and on 13 headings
        main's crosshair stopped at that one, 0.2 to 0.9 m off, blue, with the rack 8 to 9 m ahead under it. On
        sdm_e13's shore (104, -91) main's stopped at the hinters' band round it on 180 headings (at 0, 5 m
        ahead, where the crosshair is now on the ground 81 m off), and on e05 (30, -58.9, height 55) at a
        barrier 28 to 46 m off on 10, where nothing is under it now, and at an object's (h_eb5e8c70) on 26; the
        tint the same on all.
        `cargo test --lib`: `the_crosshair_passes_a_blocker_unless_it_colours_what_is_in_it`,
        `a_blocker_counts_as_its_object_close_round_it_alone` (arena/walls.rs) and
        `what_a_radar_trigger_can_make_yellow` (bf/level.rs).
      * Checked that the eight are passed, against a build where the blockers of all 36 counted (commit
        8d539a7c's rule). m01_a, Tex with his back to the rail, so that the camera hangs outside it, and an
        enemy 4.8 m ahead on the walkway (`--test BF_MAP=m01_a BF_TEST_GOTO=107.6,-49.6,107.4,-49.8,116
        BF_CAMERA_PITCH=-0.3 BF_TEST_NPC="0.5,brutus,enemy,dummy,104.2,-53.0,116" BF_TEST_NPC_HP=1.0,1,999
        BF_TEST_INSTANT_KILL=0 BF_TEST_FIRE=hip BF_RETICLE_LOG=2 BF_NO_SQUAD=1 BF_SCRIPT=off`, 90 frames): the
        crosshair was on the rail's blocker, 1.2 m from the camera, and never red; now it is on him, red on 103
        of 181 lines, and locks. A turn beside m14_c's emitter h_018369b8 (`BF_MAP=m14_c
        BF_TEST_GOTO=-77,-3,-77,-3,51 BF_TEST_RADAR=h_018369b8,2` with the sweep above): 32 degrees up
        (`BF_CAMERA_PITCH=0.45`), over it, yellow on 12 headings, now on none; 18 degrees down (`-0.42`), at it,
        on 12, now on the 5 where it is drawn under the crosshair. e05's dish h_e677aa7b from (68, -56.5, height
        50), its 2 from the hook too: on 24, now on the 7 on its own collision. The racks' three turns above, the
        shore's and e05's again: the same tint, lock and distance on every line.
    * **A wall belongs to its object's type (#1042).** 2573 of the 2952 blockers of the 54 levels name an object,
      all of them PID_BLOCKER and one to an object. Each stands at its object's own transform, to the last digit, and is
      the surface its object's archetype names: `<h_01fcdabb h_051ac63e=...>`, which FUN_0023f960 reads into the
      archetype's record at +0x28 ([code-map/levels-and-triggers.md](../code-map/levels-and-triggers.md);
      `Game::archetype_blocker`). 160 types of object have one, always the same, and every placement of those types has
      it. So it is the type's, and the level only repeats it.
      * 128 of the types are static scenery (2046 placements): rails, decks, ramps, bridges, machines, ships, tanks,
        chimneys. 29 break (444 placements), and the blocker goes with them (`Tri::piece`).
      * 3 have sliding doors (83 placements): the gate h_0792d16a's blocker stands round its three posts and leaves both
        openings free, h_e7fb17bb's and h_09f42ad8's are sills 0.2 m high, which are stepped over.
      * Nine more, seven static and two that break, have parts that an animation moves in the levels (52 placements; from
        a survey of all the levels' animated objects). None of the 12 has a blocker that closes a doorway, cut at the
        heights of a body, 0.5 to 1.9 m over the floor:
        * h_f3e957e1, the doors of m05 and e06 (13): it begins 8.3 m up, over the opening.
        * h_0fb9cdec, the Shrike doors of m09 and m14 (18): two halves, one round what stands on either side of the
          gate, with 2.9 to 3.0 m free between them from front to back.
        * h_0d8aa8f7, m05_y's hatch (3, two of them on m01_a and sdm_e10): two slabs 2.7 m high along its sides, 3.3 m
          apart, which is the width of its doorway, and a metre out past its front and its back: their box, 4.0 by 5.2 m
          round a piece of 3.5 by 3.3 m, is open at the front and the back.
        * Not doors: h_f7ec638c (2, e01 and e23), a rig: round two of its blocks, along its walkway, and a cone at the
          mast. h_166c721a (11: e16, e23, mp8), a derrick: a cone over its base, 2.9 to 11.6 m up. h_f906a8a6 (1, breaks),
          e05's dish: along its three legs. h_0942805a (2: m07_c, sdm_m07), the dome: two sides at its -x end, 14 m apart.
          h_0f478d1c (1), m08_b's dish: round the tower beside it and along its walkways. h_0849d1d8 (1, breaks), m09_b's
          gun: both sides and one end of a strip at its foot, 2.9 by 15.6 m, 1.2 m high.
      * 63 have a top that a character can stand on.
      * So a piece the map editor puts down brings its type's wall ([editor.md](../editor.md), "The pieces' own walls";
        `Arena::place_piece_walls`), and it does there what a level's does: e06's own plank ramp (h_0e17700b at
        (51.51, 157.71)) and one placed on a made map (h_f635c165) hold the same walks and let the same ones through.
        One thing is not as in a level: the crosshair at a missile rack. It passes a placed rack's wall as it does any
        other, and isn't yellow on the rack itself either, since what colours it is the level's own list of objects
        (`radar-contact`, play_reticle.rs), which has no placed ones.
