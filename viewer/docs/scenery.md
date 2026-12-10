# Interactive scenery

* **Interactive scenery** (`src/bin/play_scenery.rs`, issue #85; the test map's object tool
  puts them down too, see [testtools.md](testtools.md)). Placed game objects whose
  type has a debris list (objecttypes `h_197caf14`, 467 types; `Game::breakable`) break when
  their hitpoints run out. On sdm_e34 that's 38 objects: 23 radiation barrels (h_e04e5a0e, 1 hp),
  6 supply crates (h_09a6856d, 25 hp), the missile rack (h_fbdcd828, 1 hp) and 8 others.
  * **Objects with hit points and no debris list** (#263; `Game::shootable`: a game object,
    object-type 2, whose combat-target has hit points above 0) take shots, blasts and damage
    areas the same way, and at 0 die and stay: drawn and solid, their DESTROYED sent to their
    listeners. From the code: the game object's message handler (FUN_00156e50) hands every
    MSG_DAMAGE to its combat target, whose take-damage (FUN_002232d0) works while the hit points
    are above 0 and at 0 posts CBT_DEAD; the set dead (FUN_00157260) sends DESTROYED and, with no
    debris list (type+0x14c 0), hides nothing and queues nothing. Neither reads the target-type
    or h_fefee7df, so a type at 0 hit points is the only one left whole (19 game types have 9 999
    or 100 000 instead, which reads as the designers' way to keep one: an inference). That makes
    e23's door h_054428e4 (40 hp, no damage factors) open when shot: its anim-trigger plays it on
    its own DESTROYED; m08_b's gate h_f4d77cfd too. The list (`BF_SCENERY_LOG`) is now 445
    objects on e23, 551 on m08_b, 623 on e01 and 221 on sdm_e34 (38 of those break). Not traced: a placed object's +0x1ac mode 1, with which FUN_00157260 takes an
    object without a list away (whether any level sets it); the other object classes with a
    combat-target (object-types 0, 19, 20, ...: their message handlers aren't read) aren't
    damaged.
    **The hummer is the one exception in the demo** (#559, the demo's own: the game's stays like the rest): at 0 it blasts, is
    swapped for its burnt wreck type and hurts its rider, who is set down at a door beyond the wreck's doors, [play/vehicles.md](play/vehicles.md#vehicles-7-a-hummers-damage-and-death-559).
  * Footage:
  `todo/85-interactive-scenery/` (29 xemu takes with 20 Hz HP logs) and
  `todo/interactive scenery objects.mp4`.
  * **Data** (`ObjectType`, `Debris`, `AreaDamage` in `src/bf/character.rs`):
    * the type's `combat-target` hitpoints and its own `h_142be76f` damage-type factors (these
      three: Type 7 x5, 10 x10, 2 x0.25, 3 / 4 / 9 x0);
    * the debris entries `<h_19c8df19 archetype-name h_1c1e17fe h_1b6a0ede h_f2e4e1a3>`
      (parser FUN_00187fc0: type, main, delay, life);
    * an effect type's `<h_fb0a5f1d><Damage amount Type h_ed582b3c h_f724cb8c duration range
      falloff>` (FUN_00191170);
    * the archetype's `<h_e99750a9>` point (`Game::archetype_centre`), read as its physics
      body's centre: where the object is, for its effects and blasts. The barrel's is 0.435 m
      up. With the origin on the ground instead, the barrel's burst was half buried and came
      late and faint (take26 has it full on its first frame). An inference;
    * the level's `<blocker object-instance>`: the object a blocker belongs to.
  * **Damage** (FUN_002232d0): value x the type's factor for its damage-type.
    * Shots: anyone's shot that stops on an intact object's collision
      (`Arena::ray_breakable`) deals its weapon's Damage min..max when it gets there
      (`Shot::damage`).
    * Grenade blasts: Damage max falling to nothing at the radius, measured to the object's
      centre, on the frame the characters take a Frag's (play_grenade.rs pushes an
      `ObjectBlast`). The Energy and the Sonic are dealt the same plain way, though their
      characters' damage comes with their bolts and ring: a simplification. The Gas cloud does
      nothing to objects (Type 4: x0 on these).
    * Missiles (#73, play.md's **Missiles**): one that strikes an intact object deals it a roll
      of Damage min..max at once (`ObjectHits`), then its blast's share as every object in
      reach takes it, flat: the blast's entry for an object is its own centre (FUN_00224a90),
      so it's half the roll anywhere inside the radius for the Therm Sweeper (Damage
      h_011cb154 false), the whole roll when true (`ObjectBlast::flat`).
    * A driven hummer's ram (#557, the demo's own: nothing in the game moves into an object): from 3 m/s of closing
      speed it deals the object 10 + 15 for each m/s past 3 of NORMAL at once (`Scenery::ram`, by the player when
      the player drives), before the hummer's own move; an object that dies breaks then, its debris and blast as for
      a shot ([play/vehicles.md](play/vehicles.md#vehicles-5-impacts-557)).
    * **Who did it** (#492). A damage record names its attacker (+0x14) and the attacker's
      player slot (+0x1c), which the weapon code fills from the hit (FUN_0022c4d0, 0x22c7bb-0x22c7d0):
      an instant shot's the holder's character (FUN_00230040, 0x2300fa-0x2301ba), a bolt's or a
      missile's its shooter (FUN_00224510, FUN_002278e0), a blast's its hit's (FUN_0022bfc0), a
      grenade's its thrower (0x149520), a damage area's its effect's owner (FUN_0021ade0). Each of
      the demo's paths carries it as a character (`ObjectHit::by`, `ObjectBlast::by`, the shots'
      `Player::who`, `area_at_work`'s `by`). An object that dies keeps the killing hit's attacker
      and slot (FUN_00156e50 on CBT_DEAD, the handles at object+0xd8 / +0xe0, 0x157005-0x157041;
      a turret's 0x22a450 the same): `Breakable::killer`, which its award is paid with
      (FUN_00157070: play_turrets.rs `pay_rewards`). The effects its break spawns are its killer's
      (FUN_00156300, from FUN_0015ac90 at 0x15acf2-0x15acff: an effect object's owner, +0xcc /
      +0xd4), and their damage areas name that owner in every record: so an explosion chain keeps
      its first attacker, through any number of barrels, to the characters it kills and their
      cash popups ([play/cash-display.md](play/cash-display.md)). It reaches the characters it
      hurts too, which is **from the code, not on a take** (#366's takes set their chains off with
      the trainer's `hit`, which names nobody):
      * the player caught in the blast of what he broke says his own-blast line (Tex's
        ff44e83f, where before #492 it was a pain grunt with no attacker; seen in the demo only,
        the e05 turret's death effect at 2.6 m);
      * an AI squad member it hurts says the friend's line and reacts as to a hit by the
        player (EVT_DAMAGED_BY_PC, play_squad_hit.rs:
        [squad/hits-and-deaths.md](squad/hits-and-deaths.md));
      * a body a radiation barrel's cloud vaporises leaves a carrier owned by the cloud's
        attacker (FUN_001252b0 arms it with the record's +0x14; play_bio.rs), so the carrier's
        blast is the barrel's killer's: x0.7 on his own side (FUN_0004b9c0), his own-blast or
        friend's line for those it hurts, and its kills, and their carriers, his down the chain.
        Before #492 the carrier was nobody's. **A side effect of the test map, not the game's:** a
        test session's instant kill (`--test`'s default, play_testmap.rs `TestMap::for_session`;
        `BF_TEST_INSTANT_KILL=0` or K turns it off) makes a blast the controlled character owns
        lethal to every other unit it reaches (play_missile.rs `deal_blasts`), so there a radiation
        barrel the player shot, whose cloud vaporises one body, has that body's carrier kill every
        unit round it, where main's dealt its share.

      `BF_TEST_HIT` deals with no
      attacker, as the trainer's `hit` does (its record's +0x14 and +0x1c are 0), unless
      `BF_TEST_HIT_BY` names one. A turret's bolt names the turret, an object
      (FUN_0022bac0, 0x22bb84-0x22bb96): its hits carry no character (`ObjectHit::by` None).
      The slot isn't kept: FUN_00157070 reads it outside a campaign only, where the demo pays
      nothing for objects. Checked with `BF_SCENERY_LOG` (play/cash-display.md, **Verified**): e34's
      rack shot by Flint, hit by a Frag of his and by his Therm Sweeper, each time the rack, the two
      barrels and the three static objects of its blast "killed by flint"; with `BF_TEST_HIT` all
      "killed by nobody"; the e05 turret by `BF_TEST_HIT_BY=hawk` and the base under it "killed by
      hawk".
  * **Breaking** (FUN_00157260 on message 0x4e, then the countdown FUN_0015af20 each frame):
    * a countdown starts at the list's longest `h_1b6a0ede`;
    * each frame the first queued entry whose delay is at least what's left spawns, one a
      frame;
    * on a frame with none due and the countdown at 0, the object goes.

    So the longest delay comes first: the rack's effect (0.2) at once, its pieces and stand from
    0.2 s, then the model. That matches the takes' order (light and fireball while the missiles
    are still drawn, then the model goes; take13 has 0.067 s between them, the first capture
    ~0.17 s). A barrel's pieces come on the first frame, its effect on the next.

    **The game's countdown is another** (the code map's FUN_0015af20 correction, #233): its loop
    has no break, so every entry due spawns in one call and the object goes in that call once
    the countdown is out; and nothing counts while the dead object waits on the world's
    dead-object queue (FUN_000dff10), which lets max(1, n / 4) go a frame before the objects'
    ticks (FUN_000d9a20), so the frame after the death. The turrets break that way (#475,
    [play/turrets.md](play/turrets.md): their three entries and the turret gone together, the
    frame after; `Breakable::at_once`). The scenery above keeps the reading #85 fitted to its
    takes for now: moving it to the code's is a ticket of its own.

    The object's collision and blocker stop blocking at once. What it leaves behind blocks from
    then on (`Arena::set_broken`; its triangles are in the arena from the start, switched off).
    A named one that a level trigger listens to sends DESTROYED as it breaks; one a
    destroyer-trigger removes is hidden and set broken the same way, without debris, and one
    removed as the level starts (the tutorial's four h_0247aefb props) is gone from the list's
    start ([triggers.md](triggers.md), #220). The effects and lamps a level hangs on it go with
    it, on the frame its model does (**What hangs on an object**, below, #308).
    **The decals on it go with it** (#301): the bullet holes, scorches and blood laid on its
    surface vanish on the frame its model goes (the end of the break, as the game's
    countdown ends it: FUN_0015ae30), or after a destroyer hides it. The game keeps a decal laid
    on an object with it: the hole and scorch (FUN_0022ca20) and the blood decals (FUN_00124af0,
    FUN_00124f60) hand the decal manager (FUN_00213e60) the object struck or stood on, which
    clips the decal to that object's own nodes (FUN_00214710) and keeps a weak pointer to the
    object in its record (FUN_00213770); the tick loop destroys the broken object
    (FUN_000db3e0), whose destructor clears every weak pointer to it (FUN_001553f0 ->
    FUN_0008f720), and the decal manager's next update frees each decal whose object is gone
    (FUN_00217430). Nothing follows the remains (a new object: the rack's stand). The demo ties a
    shot's hole to the breakable its shot met, found with the hit as the game's hit record holds
    it (FUN_0022c4a0): a bolt's sweep, or an instant shot's ray at the shot
    (`Shot::breakable`, play_scenery.rs `struck_at`). So the shot that breaks an object takes
    its own hole with it: the damage comes first, as the game's damage handler (0x22d0b0) sends
    it before it lays the hole, and a breaking object keeps its model, and its decals, until its
    countdown ends (`Scenery::model`). A hole laid after its object has gone goes at once (an
    instant ray's comes a few frames after its damage). Other decals (blood, a blast's scorch)
    are tied to the breakable whose collision they lie on as they're laid (play_fx.rs
    `tie_decals`: the floor under a ground decal, `Arena::floor_breakable`, or what a short ray
    back along its normal meets, `Arena::ray_breakable`; on the flat floor the test tools'
    boxes). A decal goes when its model is despawned (`untie_decals`); the scenery's systems run
    before the hit effects' (`fx::FxSystems`), so on the same frame. Decals on the world and on
    objects that don't break, or haven't, stay as they were. Before, they hung in the air where
    the object had been, and after the review the shot that broke an object could still leave
    its own hole there: the hit and the hole's tie ran in either order.
    A decal tied to an object that moves goes with it (#553, [maps/moving-objects.md](maps/moving-objects.md)):
    the game clips it to the object's own nodes (FUN_00214710) and its record keeps the object and
    the node (FUN_00213770), so it is drawn with them (inferred: the drawing wasn't traced);
    `untie_decals` moves it by its model's change of place and turn since the last frame, a shot's
    hole from where the object stood at the hit (`Shot::struck_pose`: an instant ray's hole comes
    a few frames after its hit), so it lies on the face the shot met. A broken object stops
    there: its remains are made where it broke, and its collision's stay with them.
    By the entry type's object-type:
    * 0, a compound: each part flies off as a loose tumbling body (play_pickups.rs' rigid
      body). A crate's go out from the hit, along it and up. An explosive object's go out from
      its centre by (1.2 - d / range)^2, the area push's shape (FUN_00224a90), and only a little
      up: the barrel's go low and fast, the rack's missiles (above its centre) up. The speeds
      are fitted to take25 / take26. The parts shrink away after 1.2 s. That time is a guess:
      the takes lose them out of frame, and the first capture has them gone after ~0.8 s;
    * 2, a game object: stays where the object stood (the rack's stand h_f77cc3a0);
    * 17, an effect object: its ALE effects and light effect at the object's centre, its sounds
      (barrel 14295eb1, rack 14d0b600, crate fa344138), and its damage areas. Loose pickups and
      debris near it are thrown (`pickups::Blasts`).
  * **What hangs on an object when it goes** (#308). A level hangs placed effect objects (fires,
    torches' flames) and light-objects (lamps) on its objects, by a `<parent>` link of type 1 (the
    object itself: e01's 30 barrel fires) or type 2 (a hardpoint of its model: the torches and
    sconces). They go, or die down, when the object has gone from the world: the end of its
    break's countdown (FUN_0015ae30, the same frame its model is taken away) or a destroyer's
    removal (`Arena::set_gone`, set by `break_scenery` and play_triggers.rs). Before #308 the demo
    despawned a barrel's effect entity at the *start* of the break and left what it had made to
    live out (its light particles for 1.3 s: 7 point lights within 3 m at the break, 5 at 0.2 s
    on, 2 at 0.8 s, the last out at 1.3 s), left a torch's flame burning in the air where its
    holder had been and its lamp lit for good. From the code: the world removes an object with
    FUN_000db3e0, which runs the object's vtable +0xa0 first (for a game object FUN_001586a0,
    0x39ae98; the items' and the other classes' tables hold it too), and its destructor then
    clears every weak pointer to it (FUN_001553f0 -> FUN_0008f720):
    * **its static effects are stopped** (FUN_0015a1d0, from FUN_001586a0): the up to 8 effect
      objects its `<static-effects objects>` names (h_1e6b3e1a; the object's +0x88 + 8 x n
      pointers) each get FUN_0021c700 with AL 1, and the pointer is cleared. Every name in any
      object's list in the game's data is an effect object linked back to it (117 by a type 1
      link, 278 by a type 2). The stop has each ALE effect of the effect object, and its light
      effect, take its emitters out of the ALE manager (the instance's 0x2abcd0 with the mask 1:
      the nodes whose flag +0x90 bit 1 is set, the emitter class's) and set its appearances'
      time to the end (0x2ab9a0 with FLT_MAX and the mask 4: SetTime, which puts each past its
      lifespan). No more particles are made, and the ones out finish their lives. That last is
      a reading: an emitter births into another node (the appearance, by the data's pairing:
      FUN_00065800 asks the node at its +0x94 whether it's finished), and that the appearance
      finishes only once its particles are out, rather than at once, rests on the takes: a
      bolt's trail fades where it was laid when its bolt ends (play.md § Bolts and their hits),
      which is the same stop;
    * **a type 1 effect is then destroyed**: its next tick's follow step (FUN_0021a700) finds the
      link's object gone, and for a type 1 link returns 0 with the effect's +0x10c bit 1 clear
      (the placed ones'; set, it detaches instead, FUN_0021c700 with AL 1: what sets it isn't
      traced; **#327: the constructor FUN_0021a310 sets it**, so the game detaches these effects and
      this "destroyed" reading is doubtful, not changed), so the world destroys it (FUN_0021a4d0 ->
      FUN_0021c700 with AL 0): every node of its ALE effects and its light effect is taken out
      (0x2abcd0 with the mask 7), the particles and lights with them, none left to live out.
      The light-object hung on it goes at its next tick (below). The game takes a tick for each
      step: its fire is gone one frame after its object and its light one more; here they go
      together, with the model. `ale_fx::TakenAway` despawns the effect and every particle,
      ribbon and carried effect it made (`take_away`, first in the PostUpdate chain, so none is
      born that frame);
    * **a type 2 effect only dies down**: FUN_0021a700 acts on a type 1 link only (it tests the
      link's +0xc against 1), so a hardpoint effect is never taken away by its parent's going: it
      stays in the world, empty. Its emitters are stopped by the first step, and the flame goes as
      its last particles do (the sconce's over ~0.6 s here) and the light effect's light with
      them. Here `AleEffect::active` is cleared (the same: an inactive effect makes no new
      particles and those out finish). Only the effects the holder lists: 50 of the 328 type 2
      placements are in no list (all but two on holders that never go, 0 or 40 hp with no
      debris list; m05_y's two on a breakable torch), and burn on, as the game's do;
    * **a lamp goes at once**: a light-object's tick (0x14f1d0) asks its link (FUN_0015ed30) whether
      its object is still there and returns 0, to be taken out of the world, when that says 1,
      whatever the link's type (levels.md "Lights that go with their object"). So the torches' glows (a point light
      on the holder's hardpoint, m01_a / m01_b / m05_b / m05_y / e05 / m08_a) and m14_d's three
      capsule lamps (a type 1 link: the capsule itself) go out with their object: 15 lamps over 7
      levels hang on a breakable one (16 more on the 40 hp sconces that only die and stay).
      play_lamps.rs puts them out in the level materials' light buffer and for the
      characters' (`LampsOut`);
    * **a lamp a destroyer names goes out the same way**, and these are the many: the mission
      levels' lamp posts and fixtures (1019 lamps over 25 levels, m04_c's 140) each have a router
      listening to the fixture's DESTROYED and a destroyer behind it, which takes the light out
      at once (FUN_00200b70 -> FUN_000db3e0). The demo ran the chain and logged "removes the
      placed ...", leaving the lamp lit: now it goes out as the destroyer runs (play_triggers.rs
      `Act::Destroy`, `LampsOut::put_out`; triggers.md "What a destroyer takes").
    The object's other list, `<h_f2990a77 objects>` (the **static-lights**: the sconce lists its
    lamp), looks like the lights that light *it* rather than ones it owns: the one reader that
    takes an object's own, 0xe98a0, hands it to FUN_000dc840 with the object's place, and
    FUN_0009f0b0 takes the same getters (vtable +0x110 / +0x114) of the world's own light
    holder. Nothing that was read removes those lights when the object goes (inferred).
    FUN_0015ed30 also returns 1 for a link with no object at all (an empty parent name) and for a
    type 2 link whose hardpoint isn't a node of the parent's model (FUN_00236e00 finds none), so
    a light-object so linked is taken away at its first tick: not applied (see **Not done**).
  * **Damage areas**, the effect object's own code (FUN_0021ade0): starting 0.1 s after the
    effect (the takes' first HP loss) for `duration` seconds. They are `play_effects.rs`'s since
    #373 ([effects.md](effects.md)): the breaking scenery asks it to start the effect in its
    debris list (`EffectSpawn`), the same code any effect type's areas run on (the Molotov's cloud,
    the Supermutant's pound), and `Scenery::area_at_work` is the share that reaches the
    breakable objects. What's below is as it was measured on the barrels and the rack; their
    logs were checked line for line before and after the move.
    * Who: every target within `range` of the object's centre, measured in 3D to the
      character's point 1.45 m above the feet, with a factor above 0 for the Type.
    * How much: amount x dt x their factor each frame. Falloff 1 gives x (1 - d / range);
      2 gives (1 - d / range)^2 x (amount x dt)^2, as the code has it; 0 and 3 (the rack's
      HALF_LIFE) deal it in full. So the barrel's 80 x 0.5 = 40 HP (take29 on sdm_e34: 39.4),
      the rack's 200 x 0.5 = 100, flat at 4 and 7 m as in takes 08 / 09; a character then
      takes its difficulty step (below: 24 for the barrel on STANDARD, the whole 40 on the
      multiplayer maps).
    * The 1.45 m point is a fit: the barrel reached Tex at 2.7 m along the ground but not at
      2.9 m.
    * No line of sight: FUN_0021ade0 sends no ray. The weapons' blasts (FUN_00224a90) ray-test
      the characters they reach, not other objects. So a barrel hurts through a wall, as the
      code does.
    * The player hurt by an area gets the red tint.
    * The breakable objects in range take it too, times their factor: the rack (Type 10, x10)
      sets off the barrels 4.4 m and 5.3 m from it on its first tick (take13, campaign e34). The
      barrel's (Type 3, x0) does nothing to barrels or crates. Each hit is dealt by the effect's
      owner, for a break's effect the object's killer (**Who did it**, above).
    * A Sentry that's down goes off inside a grenade blast landing, on any map, or inside a
      damage area at work, if its own combat-target takes that damage-type (h_e5f1f063: 1 hp;
      Type 3 / 4 x0, so not in the barrel's cloud). This is the demo's choice; no take shows a
      Sentry in a blast.
    * A breakable object in front of a Sentry shields it from shots: the shot's length comes
      from the arena, which holds the intact object's collision.
    * `h_ed582b3c` is the push the damage message carries, scaled by ((1 - w) x 0.4 + 0.6).
      w is world +0xc58, a load measure FUN_000d9090 recomputes every second (0 in
      multiplayer). It scales pushes, not damage. It is a float (`AreaDamage::push`: 2 on the
      barrels and racks, 0.5, 0.2 and 2.5 elsewhere), and it reaches a kill's shove (#366, below).
    * **A character an area kills** (#366: take01's rack, take02's radiation barrel; the damage
      record FUN_0021ade0 builds is read at the CBT_DEAD handler): the record has no body, its
      push is the area's (1.750 for the rack's 2 at w 0.313), its way runs from the object's
      origin (not its centre) to the character's root body (the hips), so the kill's hit request
      has no body and the up-kick merges into it: **a Type-10 kill throws the body at the cap**,
      12.7 m/s mean at 20 degrees up for the rack's Soldier 3.6 m off (play_effects.rs `area_damage`:
      `ragdoll::death_shoves` with `Target::None`, `ragdoll::area_push`; [ragdoll.md](ragdoll.md)).
      A **Type-3 kill (the radiation barrels' cloud) is vaporised**: no ragdoll, nothing thrown,
      the body gone (`Player::vaporised`, the model hidden). `play_bio.rs` (#147) plays the burst (h_eecb39f9) at the body and leaves the carrier's blast 0.25 s later (h_1f4a5a0a: 1.1-1.5 x the body's max HP, 7 m, type 3), which takes its share of the squad and the enemies round it and chains through any body it kills; the bio build-up and the corpse rule aren't in yet. The carrier is the cloud's attacker's, so since #492 the barrel's killer's ("Who did it" above, with what a test session's instant kill makes of it).
    * The campaign's squad took ~0.58 of a blast, against SDM's 1: the difficulty step (#127,
      play.md **Damage**). An area reaches a character through its own handler (FUN_0021ade0
      calls the target's vtable slot 0, 0x125600), which takes x (1 + 0.1n) for the squad:
      x0.6 on STANDARD, the campaign takes'. A match has no step (n = 0): read live in #129's
      mp1 deathmatch takes (B2), as take29 and #146's lava takes on sdm_e13 had it; how a match
      gets there isn't traced (play.md **Damage**). The demo plays the multiplayer maps with
      n = 0 and the missions with STANDARD. The objects aren't stepped. Checked: campaign e34
      at take01's spot (`BF_MAP=e34 BF_TEST_GOTO=-31.52,16.64,-31.52,16.64 BF_TEST_HIT=2.0`),
      Tex 115 -> 91.0 over 2.13-2.60 s (take01: 91.22 by 2.59 s); take29's spot on sdm_e34,
      40.0 (the take's 39.4).
  * **Not done**:
    * intact objects aren't pushed (the takes: they never move, they break);
    * the objects' `h_f2990a77` lists are the lights that light them (not read: the level
      materials light them by the pair's lamps), see above; empty on every sdm_e34 object;
    * (done, #327) lamps and effects the game takes away at their first tick for a link with
      no object: 7 lamps with an empty parent name (m14_d's six, type 1, `enable-static` false;
      e16's h_e8169f89, type 2) and e16's effect h_1f4f877f (a type 1 link to nothing:
      FUN_0021a700 returns 0 for it at its first tick) are no longer made (`bf/level.rs`
      `Link`; `BF_LINK_CHECK=1 bf_level` lists them, levels.md "Linked lights"). A type 2 effect
      whose link finds no object stays (FUN_0021a700 acts on type 1 only: 5 on m01_a, m05_b and
      m05_y), and no lamp or effect has a hardpoint missing from its parent's model;
    * loose pickups resting on a broken object stay where they were (its decals go with it since
      #301, above);
    * a broken object's own award isn't paid, except a turret's (`object_award`, #475; with its
      killer since #492, so the popup is the player's own only when he killed it): the Seer
      Pylon's 800 and the three class-game types' 200, 400 and 250000 (in m09_a, m09_b, m09_c, m09_x
      and m14_c) would be popups (#176, [play/cash-display.md](play/cash-display.md); ticket #493). The
      objective's score is paid and shown: a named object's break sends its DESTROYED to its
      listeners (#220), and e34's rack objective pays its "+ 1200" when its calculator has counted
      five (take27's popup, #85). Checked with the five signals sent by
      `BF_TRIGGER_FIRE=h_0ec7329b,6,<s>`, not by breaking five racks: the popup comes 1.74 s after
      the fifth, where take27 has 2.2 s (not looked into);
    * no damage markers on the HUD (the HUD has none yet).
  * **Doesn't match yet**:
    * The barrel's burst peaks later than take26's (+0.4-0.7 s against +0.13-0.33 s) and lasts
      longer.
    * Up close, the rack's exp-misrack-smoke (about 45 alpha-blended 17-22 m quads a second,
      yellow at birth) stacks to flat yellow, where take07 stays readable. Both are how
      `ale_fx` reads these effects, not this module.
  * **Test hooks**:
    * `BF_TEST_HIT=<s>[,<s>...]` hits the intact breakable object nearest the controlled character
      (or `BF_TEST_HIT_NEAR=<x>,<z>`) with 50 ballistic at those times, as the takes' gdb call
      did: one with a debris list, or with `BF_TEST_HIT_ANY=1` any with hit points (#263). They
      are dealt by nobody, as the trainer's `hit`, unless `BF_TEST_HIT_BY=<character>` names a
      squad member (brutus, flint, hawk or tex, or 0-3 as `BF_CHARACTER` takes them; #492, the
      shot list's `hit` with an attacker): the controlled one's kill is the player's own, another's
      an AI squad member's. A value that is neither is warned of and deals as nobody;
    * `BF_SCENERY_LOG=1` lists the breakable objects and logs each hit, break, spawn and area,
      with who dealt each hit ("from tex", "from nobody") and who killed the object ("killed by
      tex");
    * `BF_SCENERY_HP=<hp>[,<object>...]` (#443) starts the map's breakable objects with that many
      hit points in place of their type's: all of them, or the placed objects named (a name or
      h_xxxxxxxx). It stages what todo/443-looped-scripts take04 did with a memory write: m05_a's
      three barrels (`fo_barrel_burnt_0` to `_2`, 1 hp, which the outcasts' own fire breaks within
      0.6 s of the script's start) at 100000, so the looped script's lap and its command 4 can be
      watched ([cutscenes.md](cutscenes.md) "Looped scripts"). The `BF_SCENERY_LOG` list shows the
      value;
    * `BF_LINK_LOG=1` logs what hangs on an object as it goes (#308): each placed effect taken
      away or stopped, each lamp put out (and the level materials bound to the light buffer
      again), and ten times a second the point lights lit and their summed strength (each
      lamp's largest linear colour channel: one lamp a light effect since #272, levels.md
      "Effect lights"), within 3 m of `BF_LINK_AT=<x>,<z>` when that's set (and only then);
    * `BF_COMBAT_LOG=1` prints each area tick's damage and the victim's difficulty step;
      `BF_DAMAGE_LOG=1` the same with each tick's age, falloff share and push, and each effect
      as it starts ([effects.md](effects.md));
    * `BF_TEST_EFFECT=<s>,<effect type>,<x>,<z>[,<y>]` starts any effect type at a point (its
      look, sounds, damage areas and shakes), as the barrel's burst starts its own
      ([effects.md](effects.md)).
  * **Verified**:
    * #308, e01's fire barrel (`BF_MAP=e01 BF_NO_SQUAD=1 BF_TEST_GOTO=-110.96,58,-110.96,58
      BF_CAMERA_AIM_AT=-110.96,41.2,51.77 BF_TEST_HIT=3.0 BF_TEST_HIT_NEAR=-110.96,51.77
      BF_SCENERY_LOG=1 BF_LINK_LOG=1 BF_LINK_AT=-110.96,51.77`, scratchpad t308dev): it breaks at
      3.07 s, its pieces come at 3.07, its effect at 3.13, the model goes at 3.20 and "placed
      effect h_0b5e92c7 (2 effects) taken away with its object" is logged on that same frame (the
      fire and its light effect). The point lights within 3 m: 6-8 until then and none from 3.27
      s (the build before: 5, 4, 3, 2, 1 until 4.33 s; since #272 one lamp, strength 0.34-0.44
      until 3.20 s and 0 from 3.27 s, the same recipe). The frames are the build before's pixel
      for pixel until the break, and after it differ in a few particle pixels only: the barrel's
      own burst covers the picture for 0.7 s, and the baked ground takes no point lights.
    * #308, m01_a's sconce h_0b35bbce (10 hp, a flame and a lamp on its hardpoint;
      `BF_MAP=m01_a BF_NO_SQUAD=1 BF_TEST_GOTO=41.5,42,41.5,42,92.0
      BF_CAMERA_AIM_AT=41.7,91.0,37.0 BF_TEST_HIT=3.0 BF_TEST_HIT_NEAR=41.27,37.64 BF_LINK_LOG=1
      BF_LINK_AT=41.3,37.6`): it breaks at 3.07 s and is gone at 3.20, where "placed effect
      h_f860925e (2 effects) stopped with the object that holds it" and "lamp h_eec3373e goes out
      with its object" are logged; the flame near the crosshair dies down over ~0.6 s and the
      point lights within 3 m (2-3, their intensity ~50 in all) are gone by 3.47 s. The build before left both for
      good: the flame hung in the air at 6.6 s and the lamp lit the wooden railing's top edge
      (the railing's region 79.5 red against 79.3 after; 79.46 when only the buffer changed and
      the materials weren't touched, `touch_materials`). m14_d's three capsule lamps
      (`BF_MAP=m14_d BF_TEST_HIT=3.0 BF_TEST_HIT_NEAR=40.73,-50.35`) go out with their capsules
      at 3.40 s and (the chain reaction's two) 3.93 s, logged: the view from the floor shows no
      difference, as the lamps light little from there.
    * #308, a destroyer's lamp (m08_a's lamp post h_ec4a51ce, 1 hp; m04_c's h_ff9dba99, 40 hp):
      "trigger_destroyer166 removes the lamp h_f31fce33" on the frame the router passes the
      post's DESTROYED, and the lamp goes out in the same frame (recipe and numbers in
      triggers.md "What a destroyer takes").
    * #308, a destroyer (e34's tutorial pointer, `BF_MAP=e34 BF_NO_SQUAD=1
      BF_TEST_GOTO=69.2,-84,69.2,-84,31.0 BF_CAMERA_AIM_AT=69.22,29.9,-92.54
      BF_TRIGGER_FIRE=h_f211fe52,6,4.0 BF_TRIGGER_LOG=1`): its purple glow is gone on the frame
      the destroyer removes it (4.07 s: "removes the effect h_f3bee12f"); before, the particles
      it had made faded over the next 0.9 s.
    * #301, a crate's holes (`BF_MAP=sdm_e34 BF_NO_SQUAD=1 BF_TEST_GOTO=-42.37,22.5,-42.37,40
      BF_TEST_GO_AT=100 BF_CAMERA_AIM_AT=-42.37,29.4,28.3 BF_TEST_TRIGGER=1.0-1.9 BF_TEST_HIT=3.0
      BF_TEST_HIT_NEAR=-42.37,28.89 BF_SCENERY_LOG=1`): two bolts strike crate 206 (4.94 and
      5.54 of its 25 hp) and leave their holes on its face; the test hit breaks it at 3.07 s, its
      model goes at 3.20 s and both decals with it ("decal ... goes with the object it lay on");
      on main the holes hung in the air where its face had been (frames 49 and 69, 3.27 and
      4.6 s).
    * #301, the shot that breaks it (the review's case): the same spot with
      `BF_TEST_TRIGGER=1.0-6.0 BF_SHOT_LOG=1` and no test hit. Tex's bolts take 4.94, 5.54, 6.03,
      6.46 and 6.83 off the crate; the fifth breaks it at 3.00 s, its hole is laid on it after
      the break, and at 3.13 s the model goes with all five holes, the killing one's too: the
      capture's next frame (46) shows the floor where the crate stood, no hole in the air, and
      the later bolts' holes on the floor behind it stay. An instant ray
      (`BF_TEST_WEAPON=MK-ASLT BF_TEST_TRIGGER=1.0-3.0`): nine
      rounds, the ninth breaks it at 2.20 s; the eight holes laid by then go with the model at
      2.33 s, and the ninth's, laid at 2.40 s after the crate has gone, goes at once.
    * #263, e23's door: shot with Tex's gun (`BF_MAP=e23 BF_TEST_GOTO=37,0.5,37,0.5
      BF_CAMERA_AIM_AT=44.0,22.5,0.5 BF_TEST_TRIGGER=2.0-5.0 BF_SCENERY_LOG=1
      BF_TRIGGER_LOG=1`): 13.8, 13.4, 13.1 (type 6, x1) -> 0 at 3.13 s, "sends DESTROYED
      [h_054428e4] to h_00ea51a5", "door h_054428e4 opens"; the door stays and takes the later
      rounds' marks. m08_b's gate (`BF_TEST_HIT=2.0 BF_TEST_HIT_ANY=1
      BF_TEST_HIT_NEAR=21.6,-107.5`): DESTROYED to trigger_anim194, the gate opens. The recipes
      below as before (the same objects hit and broken, Tex's 40.0 and 91.0). Not filmed: how
      many rounds the game takes and what the door looks like after (the ticket's shot).
    * take29's spot (`BF_MAP=sdm_e34 BF_TEST_GOTO=-53.96,24.6,-53.96,24.6 BF_TEST_HIT=2.0`): Tex
      loses 40.0 HP from +0.07 to +0.53 s (take29: 39.4, +0.10 to +0.64 s), with no
      difficulty step on the multiplayer map (24.0 with `BF_DIFFICULTY=standard`).
    * take26 (`BF_MAP=e34`): the barrel's green burst shows from +0.13 s.
    * The rack from 7.1 m: 100 HP; the fireball and light, then the pieces and stand.
    * Campaign e34: the rack sets off both barrels on its first tick.
    * A Frag 2.3 / 2.4 m from a barrel and a crate breaks both.
    * Tex's laser (Type 8) breaks a crate in 5 shots (takes 16 / 22: 5-6).
