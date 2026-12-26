*Part of [testtools/](README.md), the former page `testtools.md`.*

* **NPCs** are `Player`s added at the end of the squad with `npc` set, so everything that acts
  on the squad acts on them: the player's shots (with instant kill), blasts, Sentries,
  ragdolls, blood. They aren't in the formation, can't be taken control of (1-4, the hand-over
  after a death) and don't show on the portraits, health bars or speech icons (the squad menu's
  members do: **The squad**, below). Friends are on
  the squad's team (0), enemies on `ENEMY_TEAM` (1); the hooks can put one on any of the game's
  ten teams, `neutral` (2, ALIGN_NEUTRAL) among them, and give it a radar-contact (#141).
  * An enemy sets off the squad's Sentries. The crosshair turns red on an enemy in its lock box
    (out of the box an enemy under its centre stays blue, whatever its radar-contact: a hostile
    skips the radar test), green with its centre on a friend, and yellow with its centre on a
    friend or a neutral given radar-contact 2 or 4; a neutral with its 1 is blue ([play.md](../play/crosshair-colours.md),
    "The crosshair's colours").
  * A **dummy** stands where it was put, facing the way it was put, a target for the player:
    the AI never fires at it (as BF_TEST_HOSTILE's held squadmate; the product owner's
    choice: the squad shoots only enemies set to fight). It doesn't dive from grenades. It
    never fires itself either, at a hostile turret as at anyone (#619, "A hostile turret" below).
  * **Who sees whom** is the game's team table (0x3ffd80, `damage::hostile`; #175): a character's
    sensor takes as targets only the teams its team is hostile to, so a `neutral` set to fight
    neither fires at the squad nor draws its fire (the squad's 0 is hostile to 1, 7 and 8 only).
    Checked with `BF_TEST_FULL_SQUAD=1 BF_TEST_NPC="1,brutus,neutral,fight,4.5,6" BF_SIGHT_LOG=1
    BF_COMBAT_LOG=1 -- --test` (150 frames): the NPC logs "sees no hostile" and no contact, where
    `enemy` finds the four squad members as contacts at 1.07 s and, before #175, `neutral` did too
    (31 hits on Tex in 300 frames, now none); at `4.5,-12`, in front of the squad, `enemy` is a
    contact of Brutus, Flint and Hawk and `neutral` is seen by none.
  * One set to **fight** (since #336) closes in on the nearest hostile it knows as a level
    character's attack goal does ([brain.md](../brain/goals-on-routes.md) "Its goals on routes", [nav.md](../nav/enemies-on-routes.md)
    "The enemies on routes"): its personality's EVT_ENEMY_SEEN goal (the placement's personality,
    else its type's; an NPC has no brain to hold a cover point, so its ATTACK_COVER refuses and
    is struck out and its DEBUG1 runs ATTACK_VARY, #384), and for an approaching goal
    (GOAL_ATTACK, ATTACK_VARY, DEBUG1) a dash
    without firing while the target is beyond its stand-off (its type's h_150b4e02, at most its
    gun's reach), straight across the test map's bare floor (no points there; by routes on a
    map that has them, a made map with them since #720, each kept from frame to frame since #854 but a squad type's, which no drive
    walks: [brain/bots.md](../brain/bots.md)), until (the near bound + 3 x the stand-off) / 4 from it: 26.25 m for most
    types. There, or for a goal that stands (the guards'), it stays put (but dives from a grenade
    landing near, as the squad does) and aims and fires at the nearest hostile in sight, and the
    squad AI fires at it. **Since #385** one whose goal is ATTACK_VARY (DEBUG1's, `default`'s line: every
    enemy type's) runs ATTACK_VARY's behaviours there instead ([brain/vary.md](../brain/vary.md)): it
    dodges, crouches, stands and strafes (straight, 3 m, on the test map's floor) and fires in its fire
    behaviours' windows, holding fire for the 1-2 s of each pause behaviour (the pause timer counted
    down as a brain's AI update counts it, FUN_000126f0: `vary::ai_step` runs for every NPC each frame;
    `BF_VARY_LOG=1` says why; `BF_TEST_VARY=<goal>,...` picks the behaviours). An NPC set to fight from
    its spawn draws a pause behaviour first (the init's 2 s pause). A shot passing close to it
    (EVT_SHOT_AT: `default`'s GOAL_DODGE 1 : NOOP 9) and a hit reaction run over its attack goal and start
    it again when they end ([brain/restarts.md](../brain/restarts.md)). Its strafes can take it behind one
    of the floor's pillars, where its muzzle line is blocked and it holds fire until the target moves: an
    NPC has no brain to post EVT_SHOT_BLOCKAGE, and the floor no points for its reposition
    ([brain/not-done.md](../brain/not-done.md)). To shoot at one that survives: `BF_TEST_TOGGLE_KILL=0.2` (the instant kill off),
    `BF_TEST_NPC_HP`, `BF_TEST_AIM_HOSTILE`. A hostile it sees within its too-close radius (3 m for the Red Hand and the
    mutants) sends it back (ATTACK_FALLBACK, #383, [brain.md](../brain/fallback.md) "The fallback"): 7 m straight
    away from it on the floor, facing and firing at it, done once it is 8 m off or at the walk's end
    (a target that follows doesn't start it again meanwhile: the event stays queued); a Filthy Mutant
    (`BF_TEST_GOTO=4.5,30,4.5,30 BF_TEST_NPC="0.5,h_0b5f6e21,enemy,fight,4.5,28"`) backs off at
    1.84 m/s (BACKSTEP x 0.8) from 2 m to 8 m in 3.7 s. A squad type (Brutus, Flint, Hawk, Tex) set to
    fight has no drive and stands as before. It has no home area and doesn't pursue. A Filthy Mutant
    (`BF_TEST_GOTO=4.5,30,4.5,30 BF_TEST_NPC="0.5,h_0b5f6e21,enemy,fight,4.5,-15" BF_TEST_HEALTH=5000
    BF_BRAIN_LOG=1 BF_GOAL_WATCH=0.5 -- --test`) dashes in from 45 m and stands 25.9 m from Tex at
    3.1 s, firing from 4.7 s. This is the squad AI's fire, which until now never had a target
    (play_brain.rs `glance`, play.rs `ai_fire`): an AI character sees by its sensor, as a level
    character's brain does (#197, [brain.md](../brain/sight-and-contacts.md) "Sight and contacts"): anyone on another
    team within its type's vision-range (its placement's `vision` when that says so) x 1.15 once
    it's a contact x their visibility (a stealthed Hawk's falls to 0, skills.md § Hawk's
    Stealth), within its field of view (its placement's, else its type's `half-fov`: 60 or 90
    degrees either way of its facing, or of its aim while it fires), with nothing of the world or
    the pillars between its head node and theirs (the pair table's ray, #244: [brain.md](../brain/sight-and-contacts.md)
    "The sight ray"). A contact unseen 15 s,
    stealthed to 0.2 or gone is forgotten. One who hits it becomes a contact at any range, and
    with nothing to fire at it turns to the last place of a contact seen in the last 3.75 s, so
    one shot from behind turns and fires back. It fires at the nearest contact it sees within its
    weapon's range (at least 20 m; the shot's own limit, not sight's). `BF_SIGHT_LOG=1` prints
    each one finding or losing its target and its contacts, and the muzzle corridor to each
    contact when it changes. It faces them, turns the gun onto
    them and fires when the attack check's burst gate lets it, by the goal it runs (#569,
    [brain/burst-gate.md](../brain/burst-gate.md): GOAL_ATTACK and ATTACK_GUARD always within 60 m,
    ATTACK_VARY and DEBUG1's vary half in their drawn windows, the rest on its type's timers; one
    that follows asks it by the squad's stand-in for its mode), at its gun's own cadence (until #569
    in random bursts of Reloaded's own: a delay, bursts and pauses); the aim is exact. It fires
    only with a clear muzzle corridor to the target (#244, [brain.md](../brain/sight-and-contacts.md)
    "The muzzle corridor": a body in the line, a dummy or a teammate, holds it, with the gun up).
    Its shots stop at the first body on their line but its own, and hurt by the held weapon's
    damage when they get there (`AiHits`). In the main
    game everyone is on team 0, so nobody has a target and nothing changes. The target
    (`Player::ai_target`) is the AI's only: it's dropped when control passes to a character
    (the number keys, the hand-over after a death) and never kept by the controlled one, whose
    gun and body follow the crosshair from the first frame.
  * **A hostile turret** (#619; a placed one, [editor.md](../editor.md) "Turrets", or a level's, e05's) is answered as the
    level brains answer it ([play/turrets.md](../play/turrets.md), "Turrets 8", "The test map's NPCs"). Every NPC is an AI
    character to the sense step: a hostile turret within 50 m with the pair table's ray clear becomes its contact (kind 5),
    allow_combat is set and EVT_TURRET (95) is posted about it (a dummy's too: `BF_BRAIN_LOG=1` says so). One **set to
    fight** answers the event with GOAL_ATTACK_GUARD (14, at 18.5), drawn from the personality the game's brain would run (a
    squad type's FOLLOW, any other type's FREEWILL, the placement's else the type's: FUN_00016ff0; 126 of the 128 types have
    an entry for it, the two that don't are m01_a's h_05578f70 and m04_a's h_13ee9801): it stands, turns to the turret at its
    view rate with the gun up and fires at its middle, with no miss, until the turret breaks or its contact goes, then stands
    as it did (play_goals.rs `npc_fight`, `npc_turret`). In the brains' order: ATTACK_FALLBACK (20.17), a near miss's dodge
    (20.15) and the hit reactions (20.2) go over it; it goes over the attack goal (18), which waits under it and starts again
    once the turret is gone; with no character to fight the same goals run over it (`npc_calm`, the brains' calm path); it
    knows an enemy by the turret contact alone, as a brain does, so a near miss on it is EVT_SHOT_AT and a bolt on it
    EVT_DAMAGE_LIGHT or _HEAVY, not a dummy's stun (`brain::attacked`, `enemies::knows_an_enemy`). So a
    **friend** set to fight shoots a hostile turret down and an **enemy** set to fight one on the squad's side (placed
    `friend`, or e05's with `BF_TEST_TURRET_SIDE`). A **dummy** has no goal: it never fires, at a turret either (#364's
    rule), and the goal of one made a dummy while it runs ends. `BF_GOAL_WATCH=<s>` shows the goal as `ATTACK_GUARD (a
    turret, EVT_TURRET)` with `target turret h_... <m> m`.
  * A **follower** (#364, the product owner's request, not the game's: `Npc::follow`; the
    apostrophe on the NPC under the crosshair, or in the menu for the next one; `BF_TEST_NPC`'s
    `+follow`, `BF_TEST_NPC_FOLLOW`) trails the controlled character by the squad's own follow, in
    FOLLOW (Cover Me): play.rs `update_player` hands it to `orders::think` as it hands a squad
    member, so it runs play_follow.rs's states ([squad.md](../squad/the-follow.md) "The follow"): it holds,
    kneeling and looking about, while he's within 11.2 m; beyond that it chases a route to his
    point at the dash (over the level's world points where the level has them, straight on the
    test map's floor), stops within 9.8 m of him once he isn't running, and takes a cover point
    near him where the level has one (the filter looks through the followers too, so two never
    take one point, nor one a squad member holds). Its routes, steering and speeds are the
    squad's (play_routes.rs, play_avoid.rs, play_speed.rs; a type of its own, a marine or a
    Shrike, moves by its clips' root as the tutorial's marines do, [brain.md](../brain/confed-marines.md); once a player
    controls one it takes its type's speeds, [ground-speed.md](../play/ground-speed.md), #265). It's no
    squad slot: it joins no formation list, so its leader is always the controlled character,
    whoever that is after a hand-over, and no order, hand-over re-order or target broadcast
    reaches it. It combines with the two behaviours above: set to fight it fires at the hostile
    it sees as it trails him (the upper body on the target), a dummy never fires (and stays the
    player's target, nobody else's), at a hostile turret either (#619: the goal `orders::think` runs
    for a squad member is not run for a dummy). One set to fight answers a turret by the same personality
    as a standing one (`goals::npc_turret_personality`): its type's FOLLOW personality, the squad's mode for it, when it is
    a squad type (47 types have one: the squad's four, the marines, McTavish, the friendly colonists, the multiplayer
    types) and, for any other type (most enemy types, placed as a friend), its FREEWILL personality, the placement's else
    the type's: the game's rule that a fresh brain runs FOLLOW for a squad type and FREEWILL for any other (FUN_00016ff0).
    Set to stay again it stops where it is, facing the way it
    was going, its cover point given up. Only a friend of the controlled character (the same
    team) follows: an enemy keeps the setting (its message says "idle: only a friend follows")
    and stands; so does every follower while the map editor's stand-in leads (edit mode), until
    play starts again. The squad's members, the enemies and the level's characters run what they
    ran.
  * NPCs take no pickups (medkits and fruit are the squad's).
  * Removing one takes its body; the gun it dropped, its blood and its DNA stay.
  * **Before one is spawned, in the editor** (#521): with the NPC menu open in edit mode a
    see-through copy of the type picked stands on the ground under the pointer, in the new NPC's
    idle pose with its first gun (a predefined squad's member the guns its squad lists, in place of
    its type's own: play_testsquad.rs `Preset::guns_in`, Reloaded's own nine presets of 2026-12-18
    and 2026-12-19; else the
    gun the tool's "Gun" button has chosen, if one, #629), facing the way the click will spawn it (toward the controlled
    character's stand-in, turned 15 degrees a notch by the wheel over the world or the Turn buttons;
    the spawn faces the same way: `testtools::npc_facing`). It hides over the editor's panels and
    goes when the menu closes or play starts. In play the menu has the same list (the predefined
    squads first: a squad's members spawn together in formation at the crosshair, `Preset::members`,
    each with the guns its squad lists where it has a loadout (Reloaded's own nine: `Preset::guns_in`),
    else its type's own; the log says "guns [Feral Cutter, Bower 20]" for one),
    the wheel picks, and a new NPC faces the controlled character ([editor.md](../editor.md) "The
    NPC's see-through copy").
  * **Any gun** (#629, play_gun_choice.rs; demo tooling: the game has no such thing, a character's guns
    are its type's and its placement's `weapons`, and a squad mate changes gun only by picking one up). An NPC
    holds the gun its placement or its type gave it unless it's told otherwise: `BF_TEST_NPC`'s ninth value
    (`BF_TEST_NPC=1,shrike soldier,enemy,fight,,,,,Jax-iC`: empty values keep their defaults) spawns it with
    any gun `BF_TEST_WEAPON` names (a label in any case or a hash; a grenade or a name the data lacks is
    said and the NPC keeps its own) in place of the first gun of its inventory, and `BF_TEST_NPC_WEAPON=<s>,<who>,<weapon>[;...]` gives one already in the world that gun:
    `who` is the n-th NPC spawned, `aim` (the one under the crosshair), `all`, or a squad name (`brutus`,
    `flint`, `hawk`, `tex`, or `me`, the controlled character's slot); `weapon` a label or a hash (`h_` or
    `H_` first), or `own` (what its placement or type gave it); a definition with no clip (a grenade: Frag,
    Sonic, Sentry; a natural weapon, a prop) is refused with a line ("Frag isn't a hand gun"), as the lists
    don't offer it. The gun **replaces the one in its hand** (the first slot of a
    character with none), its clip full, and is in its hand at once, built as a weapon pickup's grab builds one
    (play_weapon_pickups.rs `grab`: FUN_0014ce00 makes the gun in the slot, FUN_0014d020 draws it; FUN_0022daf0
    loads a grabbed gun's clip from the reserve and clears its burst counter, and the demo's clip is full with
    nothing taken from the reserve, its choice; the recharge, accuracy and fire cooldown start afresh as a new
    weapon object's do, FUN_0014ce00); a character in the middle of a weapon switch or pickup is given it when
    that's done; from then on the fire loop,
    the muzzle effect, casings and sound, the rate and bursts, the AI's reach and aim (`ai_fire`) and the
    reload and its clip read that gun's data, an NPC reloading from an endless reserve as always (checked:
    a Shrike Soldier with the RVG50 Minigun fires 15 rounds a second, ammo type 2, 0.5 to 1.3 a hit at
    the squad; with the Jax-iC 9 a round at Brutus, ammo type 3; with the 6-round L-Shot-50 it reloads six
    at a time). A dead NPC isn't given one. In the editor the NPC tool's "Gun:" button chooses the gun
    the next NPCs spawn with, the selection's "Give a weapon..." gives a selected one a gun (a step of the
    undo and redo; a placement keeps it for a copy, an undone deletion and the F5 replays), and the Squad
    tool's "Gun:" button the gun of the slot picked, which the squad F5 makes holds ([editor.md](../editor.md)
    "The selection"). **Guess**: the hold pose, as a pickup's: a type the game never armed with that class (a
    Filthy Mutant with a cannon) holds it by its side. The first row of every list, "The type's own", takes the
    choice back. **A predefined squad's loadout** (Reloaded's own nine, 2026-12-18 and 2026-12-19, `Guns::squad_guns`)
    is the other way a slot's guns change: chosen with the squad ([the-squad.md](the-squad.md)), in place of
    the slot's member's type's own guns, until the slot is given one type or emptied; a gun the list
    gives the slot replaces slot 0 over it, and "The type's own" there takes the loadout away (the slot
    is its type's own guns again).
  * Any loaded character type can be spawned (#128). The test map's own levels define 55
    (common's squad, e01's, mp_common's deathmatch and squad deathmatch types, m02_a's and
    m09_a's); it adds the other 73 of the data's 128 from the level archives that define them
    (#180, `BF_TEST_TYPES`, below; character-types.md, "The test map's other types"): the
    terrorists (Red Hand, Terrorist, Subversive), Kingman, Gunthar Ghent, McTavish, the
    Militia, the Supermutants, the ferals, the Seers and the Shadoon, the Hunter Lord, the Fire
    Hounds, e34's, e40's and m14's Shrikes and the campaign's other copies of the marines,
    mutants and Brutus. The menu names each by the archive it came from (`Red Hand (e05, 31
    hp)`), as `name@archive` does. **Reloaded's own 67 types** (#394, the V-Squad, #832) follow them as
    types of their own (a class is a campaign type with the squad deathmatch types' rule applied, the
    V-Squad's Confed Marine from the Ferguson Platoon's sdm_ferg type), listed by their place with each
    one's guns, and a member type's seat after the place (`Edward Kingman (reloaded/dm, 95 hp) [Kman
    Auto, Kman Auto]` beside `Edward Kingman (m03_c, 311 hp)`), and taken by their keys: the fourteen
    deathmatch characters of "reloaded/dm", the classes (`mp_edward_kingman`,
    `mp_subversive_marine`, `mp_red_hand`, `mp_terrorist`, `mp_supermutant`, `mp_mutant_molotov`,
    `mp_mutant_ugly`, `mp_mutant_filthy`, `mp_sgt_gonzales`, `mp_corporal_stout`,
    `mp_private_cogburn`) and `mp_feral_meancast`, `mp_lesser_priest` and `mp_seer_slave`; the old key
    `mp_vsquad_marine` (#843: the V-Squad's marine's member type again, not listed, still taken); and each of
    Reloaded's thirteen squads' four member types of "reloaded/<library>", the seat's slot, skull and
    footsteps and the squad's guns for it (`mp_edward_kingman@terrorist_cell`,
    `mp_supermutant@kingman_posse`, `militia@ferguson_militias:3`, `feral meancast@feral_outcast_pack`):
    [character-types.md](../character-types.md) "Deathmatch classes (#394)" and "Reloaded's own types". A squad type is that squad slot's character; any other is slot
    `OTHER`, with its own model, clips, face, HP, weapons, flesh and blood decals, and it takes
    damage by its type's factors, hit parts and damage-multiplier (play_damage.rs). It runs its
    type's own behaviour (#129, [enemies.md](../enemies.md)): the MOTION table's clips and the
    type's speeds, hit reactions by its personality, the game's ragdoll (every character's,
    [ragdoll.md](../ragdoll.md)), its death line from its type's chatter, and on Shrike flesh green
    blood and the game's decal rule. It says nothing else; its skill, for a type whose class the demo has (the
    Molotov Mutant's and the Supermutant's among them), is stepped and toggled by its goals or by
    `BF_TEST_NPC_SKILL` (#374, [skills/npc-skills.md](../skills/npc-skills.md): a Molotov Mutant NPC set to fight dashes at the
    player and bursts, a Supermutant pounds a target within 3 m; a hit reaction's clip cuts a pose short and switches the skill off,
    as `BF_TEST_NPC_KNOCK`, retired in #471, did by throwing one down); its ground is the squad's (the sole lift); its
    capsule is the squad's and its skin's glow isn't drawn (#173). The other species' tickets
    (#130-#134) check theirs. See character-types.md, "In play" and "Not done".
  * **Staging traps for the skill recipes** (#374): a Molotov Mutant **stands still when the player is at the world's origin,
    (0, 0), exactly** (`avoid::steer`'s NO_TARGET guard, play_avoid.rs, reads a steering target at the origin as none), so keep the
    player off it (`BF_TEST_GOTO=0,8,0,8`); a Supermutant spawned within 3 m of its target is asked its pound before its
    model and skill exist and falls back, so give it room; and an NPC's log lines carry its **own clock** (it starts at its spawn,
    0.5 s after the player's for `BF_TEST_NPC=0.5,...`), which is not the clock the
    hooks' times and `BF_GOAL_WATCH`'s "watch" lines use.
  * A **frozen** one (`BF_TEST_NPC`'s behaviour) is a dummy with its brain off, as the takes'
    trainer freeze: no hit reactions (enemies.md).
  * Several characters can share a squad character (an NPC Tex beside the squad's Tex), so
    what reaches a body later tells them apart by `Player::who` (a squad member's character, an
    NPC's number): Energy bolts and Sonic rings land on the body they were drawn to, and the
    thrower's own share of a Frag, Gas, Energy or Sonic blast is the squad thrower's only, not an
    NPC's of the same character.
