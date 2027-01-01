# Character types (`src/bf/character_type.rs`, #128)

The game's own definition of every character, enemies included, keyed the way the game keys
it: the groundwork for the enemies (#110). The species tickets (#129-#134) build their
behaviour on it. Sources: the decoded data (`decompiled/xml/`), default.xbe (the functions in
[code-map.md](code-map.md)), and the analyst's leads in `todo/128-enemy-types/leads.md` and
`todo/110-enemy-species/leads.md`.

## What the game loads

| File (per archive) | What it gives | Read by (code) | Here |
|---|---|---|---|
| `objecttypes-<lib>.xmb` `<character><h_e275fb80 ..>` | a **character type**: its `<base name>` (the key), model, stats, AI, inventory, speeds, capsule, decals, face | the type factory FUN_0015fde0 (archetype-type 4), the loader 0x12ed40 (FUN_00190330 attributes, FUN_00190580 elements) | `CharacterType`, `Game::character_types` |
| `characters/ms_<x>.xmb` | the **motion set** a type's `motion-archetype` names: its animation set, the MOTION table, the overlays, the hit bones | FUN_00131a10 (FUN_00130c50 the MOTIONs' clips, FUN_001314c0 the overlays', FUN_00130aa0 the bones) | `MotionSet`, `Game::motion_sets` |
| `characters/<x>_chatter.xmb` | the type's voice lines (`chatter-library`) | FUN_001304b0 | `Game::chatter` (by file stem) |
| `levels-<lvl>.xmb` `<character-object object-type-name=TYPE name=..>` | a **placed character**: its type with this instance's team, AI and inventory | the character's property handler 0x112eb0 | `Placement`, `Game::placements` |

* **The key** is the hash of the type's `<base name>`: `brutus`, `flint`, `hawk`, `tex` for the
  campaign squad, `mp_brutus` ... for the deathmatch one, a hash for everyone else. The game
  looks a name up library by library and takes the first (FUN_00160da0); here the archive
  loaded first wins. The data has 198 definitions of 128 names; 33 names are defined in 2 to 8
  archives, and every copy is the same definition (checked against `decompiled/xml`: the leads'
  count of 7 is off).
* **Motion sets are keyed by their file**, not their own name: `ms_lf.xmb` and `ms_dm_lf.xmb`
  both call themselves `lf`, and their MOTION tables differ. A type names its set by the file
  (`motion-archetype="ms_lf"`); `Game::motion_sets` is keyed by that string's hash. There are 22
  files, each the same wherever it appears.
* **The animation set** is the motion set's `animation-set-name` (h_fd06d1b2, the type's +0xcc).
  Seven sets play another's clips: ms_feral_colonist plays `brutus`, ms_mutant2 `mutant`,
  ms_mctavish `militia`, the four `ms_dm_*` their campaign set. 15 animation sets for the 22
  motion sets.
* **The face clips** are the set the type's `<face viseme-file>` names (`brutusface` on the
  ferals, `militiaface`, `mutantface`, `seerface` ...; 39 of the 128 types have none: the
  Shrikes, the hounds, some humans such as e01's Sgt. Gonzales). The rest of the `<face>` (the
  blink interval and chance, the visemes it stretches) is `CharacterType::face`, and a model with
  a set gets a face table and a controller that blinks ([faces.md](faces.md), #255).
* `Game::load_level` now opens each level's `ms_*.xmb` and `*_chatter.xmb` too (they live in
  its `characters/` folder; the squad's are in common only, so nothing of the squad's is
  replaced). A chatter file already loaded from another archive is kept, as the motion sets are.

## A type's fields

`CharacterType` holds what the loader 0x12ed40 copies into the runtime type (`type+X` is the
runtime offset; see the code map's rows for each).

| Field | Data | Game | In play |
|---|---|---|---|
| `key`, `archive`, `label` | `<base name>`, the archive, `<base h_1dd3a49d>` (string id: "Shrike Soldier") | FUN_00160da0 | the NPC menu, the dump, logs |
| `mesh` | `<base mesh-name>` | type+0xc4 | the model (`Character::load_type`) |
| `motion_archetype`, `motion_set` | `motion-archetype` | type+0x1a4, FUN_00131a10 | the clips (its set's animation set) |
| `face_set`, `face` | `<face viseme-file h_09109ae2 h_f5a7b9d2><h_e42866a1><h_fa110e09 enum scale>` | FUN_001901a0, FUN_00190210, FUN_001900f0 (the parse record's +0x37c, +0x394, +0x398, +0x3a0) | the face clips, the face table and the blink (`bf/face.rs`, play_faces.rs) |
| `chatter` | `chatter-library` (h_f18a456f) | FUN_001304b0 | loaded; not yet said by enemies |
| `hitpoints`, `target_type` | `<combat-target hitpoints target-type>` (the TTYPE_ enum, 0x3bf294) | FUN_00189f80; type+0x1c, +0x20 | HP |
| `vulnerabilities` | `<vulnerabilities><vulnerability Type modifier>` | type+0x78, FUN_00154740 | every hit's factor for its damage type (play_damage.rs `vulnerability`) |
| `shield` | `<shield shield-type ..>` (1 energy, 2 stamina) | FUN_00189c40, FUN_00189a90, FUN_00154780; 0x223400 / 0x223690 | carried: the deathmatch Shrikes' and Hunter Lord's stamina shields, six bosses' energy shields |
| `damage_multiplier` | `damage-multiplier` (h_e7e9fcd3) | type+0x220, FUN_00125940 | a direct hit's factor when the squad slot has none (play_damage.rs `damage_multiplier`; 0.62 the campaign squad and its allies, 1.8 the deathmatch hounds) |
| `max_stamina`, `height_offset`, `turn_rate`, `player_type` | the attributes | type+0x224, +0x2ac, +0x2d0, +0x1a8 bit 0 | stamina for OTHER; the rest carried |
| `ragdoll_death` | `enable-ragdoll-death` (h_f397278e) | type+0x34c bit 0, FUN_00115d50 at 0x115e1f | carried: false on the 9 Seer Priest types and the 1189-HP Shadoon (they have death clips, #133 / #134); everyone ragdolls in the demo |
| `ai` | `<ai alignment-type personality-* vision-range half-fov squad-leash-dist>` | type+0x358, FUN_0001ff70 | the leash for OTHER; the team rule below |
| `weapons`, `items`, `weapon_classes`, `slot_classes`, `pickup_mode` | `<inventory weapon-name><item>`, `<limit-weapon one two h_fb08d4c6>` | type+0x2d4.., +0x15c | OTHER's weapons; the slots' classes and the pickup mode for the weapon pickups (pickups.md); the mode picks every type's stances too, by the slot (1) or the class (2, 3), and moves Tex's stowed gun (3: play.md, #297); `weapon_classes` only printed |
| `speeds` | `<speeds speed>`: crouch walk, walk, run, dash | type+0x6f8.., FUN_0012c6c0 | the squad's run and dash move by them, as the game's player (x1) and AI (x0.8, x1.25 more in the follow beyond 14 m) do (#345, play.md "Ground speed", `play_speed.rs`); an NPC's drive by all four (play_enemies.rs); the rest by root motion |
| `capsule` | `<cylinder-extents radius height crouch-height><offset>` | type+0x1d4.. | carried (the demo uses one cylinder, `BODY_RADIUS` / `BODY_HEIGHT`) |
| `decals` | the two lists h_fb4bfc68 / h_efc2a874, up to 3 each | type+0x1b4 / +0x1c4, FUN_00124af0 | the blood decals (one of the list at random) |
| `death_effect`, `attached_effects` | `<death-effect>`, `<base><h_18b6ab72>` | type+0x350, FUN_00115d50 | carried (the priests', the Supermutant's; the hounds' body effect) |
| `footstep_type`, `jump_sound` | h_072ab4af, `<movement-sounds jump-sound>` | | OTHER's footsteps |

Lists of the data are stored as the attribute repeated, one per entry (the parsers advance a
cursor per entry: FUN_00190250 the speeds, FUN_00195710 a MOTION's scripts), so every entry of
the attribute is read, not the first.

* **Flesh** (`Game::flesh`): what a model is made of, the world material most of its parts'
  collision triangles carry (`(header >> 24) & 0x1f`, through each PART's archetype's surface).
  The data's 128 types: 61 FLESH_HUMAN (21), 10 MUTANT (22), 23 SHRIKE (23, the Supermutant's
  too, as stored), 5 SYNTHETIC (24: Flint and Kingman), 23 SEER (25), 6 FIREHOUND (26).
* **Root-height** (`Game::default_root_height`): the default motion's clip's `root-height`, or
  0.75 when it has none (FUN_00131a10 at 0x131b2f: type+0x1b0). Brutus 0.980, Flint 1.057, Hawk
  0.897, Tex 1.190, militia 1.119, lf 1.014, hf 1.121, hounds 0.758. The demo still stands
  everyone on `GROUND` plus `sole_lift` (squad.md).

## The motion set's clips

A MOTION has a motion type (the MT_ enum, `MOTION_TYPES`), two slots of `script` and two of
`ready-script` (the gun raised; the parser's two strings of each, FUN_00195710: `stunned
stunned2` fills both slots, most MOTIONs only the first, and an empty slot stays empty in its
place) and a prefix-type. `Motion::clip` resolves a slot as FUN_00130c50 does:

* a slot whose script and ready-script are both empty has no clip (0x130f1a-0x130f26);
* the string a slot is named from is its ready-script for a ready slot, its script for a
  script's, **and its script too when its ready-script is empty** (FUN_00130ba0: `test dl,dl`
  at 0x130bb3 and `cmp byte ptr [eax],0` at 0x130bb7 both go to the script, EDI). 90 MOTIONs in
  21 of the 22 motion sets have a slot like that (all but ms_kingman): stand2crouch,
  crouch2stand and throw_grenade in 15 sets, the priest's and the Shadoon's deaths, the hounds'
  gas attacks, the mutants' eat_*, teleport_*, prayer_*, the Shadoon head's idle; with the gun
  up they play their script's clip;
* the name is `"Sc_" + stance + string + suffix` for prefix-type 1 or 2 (MS_PREFIX_WEAPON,
  MS_PREFIX_WEAPON_NUMBER), the string + suffix for 0 (MS_PREFIX_NONE; the table at 0x40cae8);
  the stances are `w1_` and `w2_` (0x40cb30), the suffixes "", `_cr`, `_left`, `_right`,
  `_left_cr`, `_right_cr` (0x40cafc);
* a name the animation set lacks falls back by suffix (0x38db80: `_left_cr` / `_right_cr` to
  `_cr`, the rest to none), then to the name with no stance and no suffix (the third call,
  0x131063, zeroes both: `xor esi,esi` at 0x131058, `xor ecx,ecx` at 0x131061);
* clips are found by the name's hash in the animation set.

The game builds 48 clips per MOTION this way (two slots x script and ready-script x two
stances x six suffixes). The squad's four pick their clips by fixed names (`pick_clips`,
play.rs); every other type takes its gait, its idles, its drive and its reactions from the table,
at both stances since #888 (play_enemies.rs `motions` and `table_clips`;
[play/weapons.md](play/weapons.md), "Every type by its own mode").

Over the whole cast, 30 of the MOTION clips resolve to nothing, all of them the data's:
ms_mutant2's MT_SURPRISE has prefix-type 1 with a whole clip name as its script
(`Sc_w1_Sc_w1_surprise`: 7 mutant types), and the Shadoon's set has no `Sc_w1_stunned2` and no
`Sc_w1_rp_f_side_lev_r` (4 types), each counted for script and ready-script.

## Placements and teams

`Placement` is a `<character-object>`: its type (object-type-name), name, transform, `<ai>`
(alignment-type, personalities, vision, goal-id), inventory (two weapon slots, ammo and
grenades), drops (inventory-drop), its follow camera flag (h_17a554bf, `enable-follow-camera`:
`Placement::follow_camera`; not a gate on control, #265) and its accuracy bonus. **Its team** (`Placement::team`, 0x10fa60): its own alignment-type
(char+0x1d4), or its type's (type+0x3b0) when that's -1 (ALIGN_NONE). The teams are the ALIGN_
enum (`TEAMS`: 0 CONFEDERATION, 1 SHRIKE, 2 NEUTRAL, 3-6 TEAM1-4, 7 PC_NO_TEAM, 8 HOSTILE,
9 SEER_SLAVE). 30 of the 542 placements set a team other than their type's (the squad as TEAM1
in some missions, e34's neutral Shrike Hound, the Seer Spy on the squad's side in m02_b/c ...).
The level loads them dormant and a spawn trigger clones them (#102): nothing spawns them in the
demo yet.

## In play

* `Player::kind` is a character's type (`Loaded::kind` the one its model was built from).
  `Player::character` stays its squad slot, a `CHARACTERS` index: its place on the HUD, its key
  and its identity for the hand-over. What's read by the squad's names (chatter and its answers,
  skills, the camera, the loadout, Brutus not kneeling, Flint's still scope, the chip's height) is
  read by its type's squad character, `Player::data_slot` (`squad_of` its type): the slot's own in
  the main game, but on the test map a slot may hold any type (#302, testtools.md "The squad").
  A character of any other type (a test map NPC, or such a squad member) has data slot `OTHER`,
  whose name is empty: "a type of its own" (`Player::own_type`), run by play_enemies.rs. Its
  portrait, skull and camera block are its type's (`CharacterType::portrait`, `skull`, `camera`).
* `spawn_unit` loads the model by type (`Character::load_type`: the mesh, the motion set's
  animation set, the face set). For the squad that's the model `Character::load` gives by name;
  `BF_DUMP_TYPES` compares the two (bones, geosets, clips and face clips). Its other data comes
  from the tables keyed by the slot's name where they have it (the squad's, unchanged: the test
  map's rack changes `character_weapons`, a squad deathmatch map the skills and the
  multiplier), else from the type: HP, weapons and their stances, footsteps, the leash, stamina.
* The blood: a character's flesh is read from its parts (`Loaded::flesh`; play_fx.rs picked
  Flint's SYNTHETIC by her name before) and its decals are its type's lists, one of a list at
  random per decal (the squad's have one each, so nothing changes for them; the Shrikes' hit
  list has two). Fleshes other than 21, 23 and 24 still get FLESH_HUMAN's hit effects and
  blood bundle: each species' own is its ticket's. Shrike flesh (23, #129) has its green bundle
  and lays its decals by the game's rule (enemies.md, "Blood").
* **The damage** (play_damage.rs, #127): the victim's hit parts (`hit_bones`: its type's motion
  set's `<collision>` bones, `Game::hit_bones`) and its factor for the damage type
  (`vulnerability`: `CharacterType::vulnerability`) are its type's. Its damage-multiplier is its
  squad slot's name-keyed entry when it has one, else its type's: on a squad deathmatch map
  `load_squad_library` puts sdm_bf's 1 in the squad's entry while their campaign types say 0.62,
  and that override stays. So an enemy NPC takes its own type's numbers (a Shrike Soldier: GAS
  x0.2, SONIC x2, its head x5, multiplier 1), and the squad's are what they were: everything of
  theirs equals their types' but that override (`BF_DUMP_TYPES` on a campaign map: "type's data
  == the name-keyed tables'").
* **An enemy's own behaviour** (OTHER, #129: play_enemies.rs, [enemies.md](enemies.md)): its
  gait's and motions' clips from its type's MOTION table, its speeds, hit reactions by its
  personality (`Game::personalities`, bf/personality.rs), its death line from its type's
  `chatter-library`, the deathmatch types' stamina shield; a `BF_TEST_NPC` placement gives it the
  placement's weapons and personality. Its body at death is the game's ragdoll, every
  character's since #259 ([ragdoll.md](ragdoll.md)).
* What's still looked up by the slot's name, so reads nothing for OTHER: skills, the scope and the
  camera. The chatter is its type's `chatter-library` (`play_chatter.rs` `set_of`): a squad member of
  a type of its own says every line it's asked (#357), a test map NPC of one only its hurt lines and
  its death line (#328).
* Logs name a character by `unit_name` (its slot's name, or for OTHER its type's display name:
  `Player::name`, set at spawn and kept on the Player, so it holds while the update systems have
  its `Loaded` taken out) and, where only its identity is at hand (a shot's or a blast's
  source, a gas cloud's or a damage area's victims), by `who_name`: `Who::Npc` carries the NPC's
  type for it.
* The gas clouds and damage areas keep their victims per character (`Who`), not per squad slot:
  two NPCs that share a slot (OTHER, or an NPC of a squad member's type) each take a damage
  area's first hurt and get their own log line. The squad's are one per member, as before.

## The squad's outfits (#284)

The squad wears each level's own outfit. Nothing in the types, the placements or the level
list says so (`todo/284-squad-outfits/leads.md`): the four types, their meshes and their 20
skin materials are defined once, in common, and those materials name eight colour textures
(Hawk h_ea43a355 and h_ec3831c0; Tex h_14a67d23, h_f693182d, h_f0e88ab8; Brutus h_02a0c7fe;
Flint h_079d2872, h_01e6bae7) that common's library lacks. Every level's `textures-<lvl>` and
each of mp_common's six libraries carries all eight, in one of five outfits (the same grouping
for all eight; Brutus's two other textures, h_e095a2f0 and h_e6ee3065, are common's, one copy):

| Set | Look (the decoded textures) | Zones |
|---|---|---|
| 1 | tan and olive, brown leather; Tex's trousers khaki, Brutus's wraps tan | tutorial, e01, e05, m01_a/b, m02_a/b/c, m14_c/d |
| 2 | blue-grey camo (olive in m03_a's light); Tex in blue denim | e06, e10, m03_a/b/c, m04_a/c, m05_a/b/c/d/x/y |
| 3 | dark grey and olive camo, grey-white boots; Brutus's wraps white | e16, e23, m07_a/b/c, and every multiplayer match (mp_common's libraries) |
| 4 | black; Tex's trousers black leather, Brutus's wraps dark brown | e13, m08_a/b, m09_a/b/c/x |
| 5 | brown and dark grey, Brutus's wraps white with orange pads | e34, e40, m14_a/b |

(The multiplayer maps' own libraries carry sets 1 (mp1-mp8, sdm_e01, sdm_e13, sdm_m03), 2
(sdm_e10), 3 (sdm_m07), 4 (sdm_e34) and 5 (sdm_e40), but a match shows mp_common's set 3, below.)

* **The rule.** The game loads the level's texture library after common's (the level file's
  `<texture-libraries library-name="common <lvl>">`, FUN_000d61a0), so the level's copies are
  the ones the squad's materials find. `Game::load_level` does the same: the level's library
  replaces every texture but common's (levels.md, "Which copy of a texture"). Before #284 the
  demo read no level's library and found the skins by searching the archives in name order:
  e01's set 1 on every map.
* **A match** (a deathmatch arena or a squad deathmatch map) also loads the libraries its
  players name from mp_common, after the map's (FUN_000d5f60 fills FUN_000d61a0's second list:
  the deathmatch characters' `dm`, a squad's own, e.g. `sdm_bf` for the Brute Force squad;
  game-options-en.xml). Those carry set 3, and the takes show set 3 whatever the map's own:
  #35 take20 (sdm_e34, whose own is set 4: Tex's olive sleeves, khaki-topped camo trousers,
  grey-white boots and vest) and #146 take01 / take02 (sdm_e13, whose own is set 1: Brutus's
  white shoulder wraps, Tex's grey-white boots). So mp_common's copy wins: bf_play's `load_map`
  loads `dm` or `sdm_bf` after the map's library (`Game::load_match_textures`), replacing the
  map's. The game side's lookup FUN_000a7770 takes the *first* library holding a name, which
  would give the map's set; the materials bind their textures through the engine's named-texture
  locator (FUN_00090970, its vtable +0x2c), whose rule isn't read: the later library winning is
  the footage's, not a code reading. (For the campaign it makes no difference: no level shares a
  differing name with common.)
* The stealth shader and the dead bodies draw the same materials, so they follow the outfit;
  the HUD's
  portraits (h_082379f7, h_076b684b, h_fdfb4331, h_eb2fda05) are common's, one copy, and don't
  change. The skin glow of #173 isn't drawn on characters yet.
* **Test hooks.** `BF_TEX_LOG=1` (bf_play, bf_level) prints where each texture came from and its
  bytes' fingerprint (levels.md); `BF_TEX_LOG=squad bf_level <zone>` prints the squad's skins on
  a zone and exits.
* **Verified (#284).**
  * All 53 zones from the data: `BF_TEX_LOG=squad bf_level <zone>` for each, checked by script
    against a byte survey of every archive's libraries (md5 per copy): every skin of every zone
    comes from the zone's own library (mp_common's `dm` on mp1-mp8, `sdm_bf` on the sdm maps),
    each set's fingerprints are the same on all its zones, and the zones fall into the five sets
    as the leads' table says (the multiplayer maps into set 3).
  * Against the takes (bf_play, `BF_MUTE=1 BF_BACKGROUND=1`, frames at 15 fps):
    * set 1, the tutorial (`BF_TEST_GOTO=-15.6,-87.4,-15.6,-84`, frame 39) against #28 take05 at
      90 s: Tex's olive shirt, tan vest and khaki trousers;
    * set 2, m03_a (`BF_CHARACTER=2`, no hooks, frame 39) against #51 take01 at 3 s and 8 s:
      Hawk's camo, the same pattern on the back and shoulders; the take's is greener in its light;
    * set 4, m09_a (`BF_CHARACTER=0 BF_TEST_GOTO=28,-118,28,-114`) against #43 take06 (both dark
      in the purple light);
    * set 5, e34 at the range spot (Tex and Brutus, `BF_TEST_GOTO=-53.56,30.81,-53.69,31.29`)
      against #126 take01 / take10, and e40 (`BF_CHARACTER=0 BF_TEST_GOTO=-15.2,152.3,-15.69,152.21`)
      against #43 take01: Brutus's orange shoulder pads over a white back, brown loincloth;
    * matches: sdm_e34 Tex (`BF_CHARACTER=3 BF_TEST_GOTO=-81.78,63.86,-82.5,62.5`) against #35
      take20 at 3 s, and sdm_e13 Brutus (`BF_CHARACTER=0 BF_TEST_GOTO=-19.97,-122.8,-19.97,-120`)
      against #146 take01 at 2 s: set 3 in both;
    * set 3's campaign zones have no take: e16 (`BF_CHARACTER=0
      BF_TEST_GOTO=-124.9,-207.1,-124.9,-203`) checked from the log and the decoded textures.
  * A level switch swaps the outfit: `--test` with `BF_MAP=tutorial BF_TEST_LEVEL=2,e34
    BF_TEX_LOG=1`: the squad's skins from `tutorial (library)`, then after the switch from
    `e34 (library)`, and the member spawned on e34 wears set 5.
  * Regressions: Hawk's stealth fade on e34 (`BF_TEST_SKILL=1.0`), fading with the set 5 skin;
    Hawk's dead body on e40 (`BF_TEST_DIE=1`), textured; the HUD portraits unchanged;
    `cargo test --bin bf_play` passes.

## The squad deathmatch squads (#339)

The five squads squad deathmatch offers are data of game-options (`common/game-options-en.xmb`),
in its character list h_f5a42d61 beside the 20 deathmatch `<character>`s (`Game::option_squads`,
`Game::option_characters`):

* `<squad name image h_fed0689a library-name>` (parser FUN_00198d50): its `name` a string of the
  string table (Brute Force, Feral Hunting Pack, Shrike Raiders, Seer Coven, Ferguson Platoon, in
  the file's order), its `library-name` one of mp_common's libraries (`sdm_bf`, `sdm_feral`,
  `sdm_shrike`, `sdm_seers`, `sdm_ferg`), and `h_fed0689a` once per member: the four names, each
  the `archetype-name` of one of the list's `<character>`s (`mp_tex mp_brutus mp_hawk mp_flint` for
  Brute Force; the others' names are unrecovered hashes). A sixth squad name sits in the string
  table (h_0f3ad7a9 "Kingman Posse") with no squad, library or type (the demo's own Kingman Posse,
  "Deathmatch classes (#394)" below, takes the name).
* Each `<character>` has an `archetype-name`, its type in the deathmatch library `dm` (20 types:
  the four of the Brute Force squad, then the militia, the Confed marines, the ferals, the Seers,
  the Shrikes), and h_fa8c572a, its type in the squad libraries (`GameCharacter::squad_type`).
  The two types agree in motion set, HUD slot (h_072ab4af) and hit points on all 20 (only the Flint
  place's McTavish's portrait texture differs), and each squad library holds exactly the four
  types its members name this way; a squad deathmatch match loads its squad's library
  (FUN_000d5f60), so those four types are the squad. (`BF_DUMP_TYPES=all` lists them: "mp_common/
  sdm_shrike" in the type's place.)
* Where each stands: its type's h_072ab4af, the HUD slot (1 top, 2 right, 3 bottom, 4 left: Tex,
  Flint, Brutus, Hawk in the campaign squad; FUN_000c84e0). Every squad has the four slots once
  each, in an order of its own in the file (Brute Force lists 1, 3, 4, 2; Seer Coven 4, 2, 3, 1).
  The squads and their members by place: testtools.md "The squad" (the T menu's predefined squads).
* The test map's squad menu (T) puts any of them in the four slots at once; the members are types
  of their own as any type of this page ("In play" above).

In a deathmatch the joined player plays its picked character's own type, not its campaign type:
Select Character lists all 20 game-options characters, then Reloaded's own fourteen deathmatch
characters (own_types.rs `DEATHMATCH`, #832: the classes of `character_class::CLASSES` but the V-Squad's
Confed Marine, whose deathmatch character is the game's Confed Marine, #843, then the Feral Meancast,
the Lesser Priest and the Seer Slave), and the pick goes to `Rules::character_type`
(`play_multiplayer_menu.rs` `deathmatch_character`, `play_menu.rs` `Menu::rules`). A game-options
character's `archetype` (`mp_*`) is loaded by `play.rs` `load_match_squads` from mp_common's `dm`
library; one of Reloaded's own (the spinner's values 20-33, `CLASS_CHOICE_FIRST` on) is its type key
in "reloaded/dm" (`DmCharacter::type_key`: a class's own key, `Class::type_key`, or a tuned one's,
`mp_feral_meancast`, `mp_lesser_priest`, `mp_seer_slave`), for which `load_match_squads` loads its
base's archive and calls
`Game::add_classes`, making the type. Where that type's camera would be the guess (the tuned three,
whose campaign bases carry the enemies' `1.55 10 0`) it also loads the `dm` types of the same body,
which give it theirs (`load_camera_donors`; "Reloaded's own types" below). `seat_deathmatch_type` plays either as the player's own type (model, hit points, weapons,
skill block, camera, footsteps, portrait and HUD slot h_072ab4af, `own_type` true). The four squad
slots are spinner values 0-3 in `CHARACTERS` order (0 Brutus `mp_brutus`, 1 Flint `mp_flint`, 2 Hawk
`mp_hawk`, 3 Tex `mp_tex`), so Tex, Flint, Brutus and Hawk in a deathmatch play their `dm` types
too (70, 55, 75 and 50 hp; Tex's Berserker 6.5 / 1.2, Flint's Advanced Targeting, Brutus's Spirit
of Vengar, Hawk's Stealth); the other sixteen take the spinner's values 4-19, and Reloaded's
own 20-33. `BF_CHARACTER` still overrides and keeps the campaign type. Of the `dm` types' skill
blocks only those `own_type_skill` builds fire (the four slots' own, the Orbital Beam, the Air
Strike, the Cloak, Tracking, the ferals' Spirit of Vengar and Spirit of Garner, Wrath); the Seers'
set 10, the Feral Shaman's set 7 and the Shrikes'/hounds'/Hunter Lord's set 0 have no special skill
yet. Every class's skill block is one `own_type_skill` builds (Berserker, the Orbital Beam, the
Cloak, Ground Pound, the Molotov Mutant's Self-Destruct, Corpse Eater).

## Deathmatch classes (#394)

The shipped game's 20 deathmatch characters each have a multiplayer type of their own (mp_common's
`dm` and `sdm_*` libraries), and each differs from the campaign type of the same character in the
same few fields. The characters the multiplayer has no type for (the three own squads of #365 and
#394, the V-Squad of 2026-12-17, and the cut ones of #395: the data keeps their names, faces and
pictures, no hit points or skill data) get a **class**: the campaign type with that rule applied
(the V-Squad's Confed Marine starts from the Ferguson Platoon's squad deathmatch type instead, the
one class whose base is not a campaign type), a type of its own in `Game::character_types`. `bf/character_class.rs` is the record (`Class`: the campaign type it
starts from, the values that are its own and where each came from), the rule as code
(`Class::apply`), the check that a type satisfies it (`rule_gaps`) and `Game::add_classes`. The
rule's source is the analyst's diff of all 20 sdm types against every campaign copy
(`todo/drafts/done/sdm-classes-kingman-monsters.md` section 1.3), which `BF_DUMP_TYPES` repeats on
the loaded data (below).

| Column | A campaign enemy | The 20 sdm types (`BF_DUMP_TYPES=all`) | A class |
|---|---|---|---|
| `hitpoints` | 21 - 90000 | tiers in 45 - 95 (45 the hounds, 50 - 55 the light ones, 70 - 80 the standard ones, 85 the Priest, 95 the Shadoon) | usually a tier of the band; three use the owner's 65 |
| damage-multiplier | 1 (the squad 0.62) | 1; the Shrike Hound 1.8 | 1 |
| player flag h_e78efbb2 | false | true | true |
| HUD slot h_072ab4af, also the footstep set | 0 | 1 - 4, once per squad (`footstep_type`); the member steps with its slot's footsteps, Tex's, Flint's, Brutus's or Hawk's (play.rs `spawn_unit` reads the type's `footstep_type`, `step_player` plays `surface.footsteps[footstep_type]`) | its seat's slot: its place round the radar, its skull and its footsteps, as the sdm types' |
| skull h_00c51907 | none | the slot's: skull_tex, _flint, _brutus, _hawk for 1 - 4 | the slot's |
| portrait h_f9d94425 | none | one face each | the cut face where the data has one, else none (the "?") |
| vulnerabilities, shield | 1 - 5 factors, six bosses' shields | none on 15 of the 20; the Hunter Lord, the Shrike Heavy and Soldier and the two hounds keep a species factor, the three Shrikes a stamina shield | none |
| radar-range | 30 | 60 (humans, ferals, Follower, Shrike Soldier), 80, 130, 150, 180 | 60 |
| kill reward | 0 - 3600 (the mutants 200, the Red Hand 400, Kingman 3500, the Supermutant 3600) | 0 | 0 |
| speeds | militia 1.18 / 3 / 5.5 / 6.8, mutants 0 / 2.3 / 5 / 7 | Tex's 3 / 3.6 / 7.8 / 8.5 on ms_militia (the Ferguson four), the species' own elsewhere | Tex's on ms_militia, else kept |
| skill block, max-stamina | cost 3, recovery 1.5, 100 | the squad's sdm skills; the Shrikes' 28 - 45 | kept |
| the gun | one, grenades | one or two, plus an ammo item | the campaign gun and grenades, plus the gun's ammo item |
| camera h_0d41e5f1 | 1.55 m at 10 degrees in every mode (the snipe's 0.001 0 0 aside): the body fills the lower part of the screen | a player camera of 2.9 - 4 m, the five live modes equal (walk, run, dash, ready, h_e42d50a5), dead `3.5 5 0` (the Hunter Lord's `4 5 0`), snipe `0.001 0 0`: `3.2 1 0` on nine types (the Ferguson four, Flint, the Shrike Heavy and Soldier, the hounds), the species' own on the rest (Tex 3.9 at 0.9, Brutus and the ferals 3.4 at 7, Hawk 2.9 at 1.5, the Follower 4 at 8, the Priest 3.5 at 3, the Shadoon 4 at 6, the Hunter Lord 4 at 5); the `dm` library's the same | every class: the common `3.2 1 0` set (dead `3.5 5 0`), by the rule (the same values as the sdm Militia's for the militia-model terrorists; no sdm type is of the bosses' or the mutants' model) |

Not copied, because the rule's table doesn't list it: the sdm types' shared **AI block** (alignment 0, vision 80, half-fov 90 ...: the demo's squad AI is its own).
Everything else is the base type's: model, clips, face block, chatter (#357's rule: no sdm chatter
library exists for the cut characters), capsule, decals, death effect.

**The one part of the AI block copied: the squad personalities (#712).** A campaign enemy's `<ai>` names its
`personality-freewill` alone, and the squad AI draws what a member does in each command mode from the mode's
personality ([squad/ai-table.md](squad/ai-table.md)): without them the classes in the squads (the Terrorist
Cell, the Kingman Posse, the Mutant Horde, and the classes of the McTavish Clan, The Red Hand and Ghent's Crew)
answered no EVT_TURRET ([play/turrets.md](play/turrets.md) "Turrets 8"), took no grant of combat after Cover Me
and used no medkit. So `apply_seated` gives a class, for each mode the base type names nothing for, the squad
deathmatch types' (all 20 `sdm_*` types name them). With them, as the player's squad mates:

* they shoot turrets, and under Cover Me open fire once shot at;
* they use the squad's medkits under 25% health (Edward Kingman and the Supermutant under 10%: each type's own
  `<ai h_1a6e5c6e>`; the low-health poll posted EVT_HEALTH_LOW before too, and it was dropped for want of an
  entry, play_heal.rs `draw`);
* their fire windows are the modes': 3 or 5 s in Cover Me (h_169b2725's), 4 s in Fire At Will (h_f1f9fd24's);
* at rest in Cover Me they draw FOLLOW's plain standing pause too, not only the crouch and the cautious pause.

Their hit reactions are unchanged: a member that runs a type of its own takes them from its FREEWILL personality
(play.rs, the `enemies::damaged` branch), so a hit can stun it or knock it down, and the squad's dodge rows for
a hit (#471, [squad/ai-table.md](squad/ai-table.md)) aren't its. The presets' tuned campaign types (the Feral
Meancast, the Seer Zealots' Lesser Priest and Seer Slave) aren't classes and get none of this: they answer a
turret by their FREEWILL personality ([play/turrets.md](play/turrets.md) "Turrets 8").

| mode | personality |
|---|---|
| FOLLOW | h_169b2725 |
| FORMATION | h_16334a37 |
| GUARD | h_155e52d6 |
| WINGMAN | h_f1f9fd24 |
| MOVE_OUT | h_0f69b8b2 |

The freewill one is always the base's, and a base that names its own keeps them (the V-Squad's marines and the
Confed Marine, whose follow, formation, guard and moveout are the same four and whose wingman personality stays
their own). The wingman is the sdm types' h_f1f9fd24, as all 20 `sdm_*` types name it (the dm types mostly
name h_06f3949b). The two aren't alike: h_06f3949b adds nothing to the four's h_ea20a17d, while h_f1f9fd24
changes nine of its events (4, 5, 13, 24, 30, 35, 61, 62 and 87). In Reloaded the difference shows in a class
squad member's Fire At Will windows (61: RUN_LATERAL's 4 s alone, where the four draw 2 s or 4 s); the
low-health draw (5) only adds GOAL_ATTACK_SM_GUTTERBALL 1 to GOAL_HEAL 4, which Reloaded can't run
([squad/heal.md](squad/heal.md)). A class's deathmatch bot fights as before: it runs FREEWILL, the base's
([brain/bots.md](brain/bots.md)).

**How one is made.** `Class::apply_seated(base, key, library, slot)` clones the base type and sets its key,
archive `reloaded` (`CLASS_ARCHIVE`, the product owner's rename of `demo`, 2026-12-17: the map editor's NPC
and squad lists show it as the place's prefix) and library (its squad's: the place reads "reloaded/terrorist_cell"), then
the rule's columns and the class's own values (the slot goes in `footstep_type`, which is the footstep
set too, and picks the skull; the camera block is the class's). `Game::add_classes` does that for each of
Reloaded's own types whose base type is loaded with its model (own_types.rs `own_types`, #832: each class's
deathmatch type in "reloaded/dm" and its member type in each squad that seats it, below), after every type of the
data, so a name lookup without an archive still finds the data's first (the test map calls it after its
types, `testmap::load_types`; `BF_DUMP_TYPES` calls it too). Nothing else changes: the NPC menu lists a
class as "Edward Kingman (reloaded/dm, 95 hp)" beside "Edward Kingman (m03_c, 311 hp)",
`BF_TEST_NPC` takes its key (`mp_edward_kingman`, `Game::find_character_type`), the squad menu puts it in
a slot, and play reads its hit points, damage-multiplier, vulnerabilities, portrait and skull,
footsteps, radar-range and speeds from the type as for any type (play.rs `spawn_unit`, play_damage.rs,
play_hud.rs `Face`, `radar_reach`). The campaign types stay as they are: e23's Supermutant is still 669
hp as an NPC. A class whose base isn't loaded (`BF_TEST_TYPES`) is skipped ("test map: 67 of 67 of
Reloaded's own types (#394, #832)"; `BF_TESTMAP_LOG` says why).

**Squads and seats** (`Squad`, `Seat`, `SQUADS`; play_testsquad.rs seats a preset by the types' slots).
The slot belongs to the type, but Reloaded's own squads seat a character per squad: the Supermutant is at
the right of both the Mutant Horde and the Kingman Posse (slot 2). A seat may also give another slot than
the home one (none of the class squads' does since #667 seated the Ugly Mutant, at the bottom in both
squads, where the Filthy, home the left, had sat). Each squad has a member type of its own for each seat,
in that squad's library with the seat's slot, `<class key>@<library>` (`mp_supermutant@mutant_horde`,
`mp_supermutant@kingman_posse`), so its place, skull and footsteps all follow the seat, as in the game,
whose squad libraries each hold their own type of every member with the slot in it; the class's own key
(`mp_supermutant`) is its deathmatch type, in "reloaded/dm" (but the V-Squad's Confed Marine's,
`mp_vsquad_marine`, which since #843 names its V-Squad member type: "Reloaded's own types" below). Before #832 a class's own key was its
member type in its home squad (`Class::library`) and only the Kingman Posse's four were seated types
(sixteen types, NPC menu 144 entries); since #832 every squad of Reloaded's has its four, the presets'
too, beside the deathmatch characters: 67 types (since #843 fourteen deathmatch characters, the 52
member types and `mp_vsquad_marine`'s copy of a member type), NPC menu 194 entries (195 before #843,
which leaves the copy out) ("Reloaded's own types: reloaded/dm and reloaded/<squad>" below).

**The twelve classes** (the Terrorist Cell's and the Mutant Horde's characters of #394, and the
V-Squad's four of 2026-12-17, `character_class.rs`).
Origins: **real** is the data's (the base type's own value kept, or the cut roster's remains),
**rule** is Reloaded's own by the rule above, **guess** is Reloaded's with no rule behind it; the
product owner chose the hit points, the seats, the faces and the names (2026-11-07). The V-Squad's
four are the product owner's request of 2026-12-17: their hit points, faces and skill blocks are
the data's, the three marines' guns are the product owner's request of 2026-12-17 (guess, in place
of the campaign type's Confed LZR-23), and their keys and the Confed Marine's top seat are
Reloaded's own. Every class
also has damage-multiplier 1 (real: the campaign types' own), the player flag, no vulnerabilities,
no shield (real), radar-range 60 and kill reward 0 (rule), and its skill block kept (real) except
four the product owner changed (#407 and #205, **demo-own**, labelled guess in each class's `why`: Kingman's
Berserker, the Subversive's and the Red Hand's Orbital Beam, the Terrorist's Cloak):

| Class (key) | From | hp | Home slot, place | Face | Speeds | Skill-set / cost / recovery | Gun, items |
|---|---|---|---|---|---|---|---|
| Edward Kingman (`mp_edward_kingman`, real: the cut roster's flag h_1b39dea1; also in the Posse) | m03_c (311 hp) | 95 rule | 1, Tex's (top) | `face_kingman.tga` real | kept 0 / 1.41 / 4.53 / 6.2 guess | **3 CSKILL_TEX, Tex's Berserker / 6.5 / 1.2, his start and end sounds, max-stamina 100: demo-own guess** (#407: the product owner's request, the deathmatch Tex's numbers, objecttypes-dm.xml line 51, `<base name="mp_tex">`, not the campaign Tex's 2.2 / 1.8; in place of the campaign type's 5 CSKILL_KINGMAN / 3 / 1.5, the briefcase of #201, built for the campaign types: [skills/kingman.md](skills/kingman.md)) | Kman Auto, 5 Gas grenades real; 120 High ROF Ammo rule (count guess); **a second Kman Auto in the second weapon slot (two of the same gun in the inventory), on the same High ROF Ammo: demo-own guess, against his data** (#407: his `<limit-weapon one="0 8" two="8 8">`, objecttypes-m03_c.xml line 71, has slot 1 take pistols and slot 2 take nothing, so a gun in slot 2 is the demo's, which `spawn_unit` allows because it doesn't check `slot_classes`), switched between as usual, no dual wield; in berserk it is held in his left hand and his left arm is posed as the mirror of his right (demo-own: only Tex's model has a SECOND_HAND and berserk clips; `play_mirror_arm.rs`), across his torso's plane while the arms hang, swing or run and the aim's while they aim; **a holster on each side of his hips and each pistol its side's own (#410): slot 1 on the right hip and in the right hand, slot 2 on the left hip and in the left hand, aimed and fired left-handed with his arms exchanged; a swap is side to side (the hand in use holsters at its own hip, the other draws from its own), the berserk's second gun comes from its own hip into its own hand, with no pop** (demo-own, #409 and #410: his model has no stow hardpoints and his motion set no draw; `play_holster.rs`, `play_reach.rs`); **a pickup replaces the pistol in his hand** (demo-own, #410: his data sends every pickup to slot 1) |
| Subversive (`mp_subversive_marine`, real: h_1f330430; also in the Posse) | m03_c (36) | 70 rule | 4, Hawk's (left; guess, #400) | `face_subversive.tga` real | Tex's 3 / 3.6 / 7.8 / 8.5 rule | **9 CSKILL_ORBITAL_BEAM, the Confed Marine's / 55 / 2.3, max-stamina 100: demo-own guess** (#407: the product owner's request; the campaign type has skill-set 0) | Bower 20, 40 Shotgun Ammo (guess: the product owner's request of 2026-11-09, in place of the base's Confed LZR-23; 40 is the sdm Mauler's Shotgun Ammo count, the rule's) |
| Red Hand (`mp_red_hand`, guess: no cut name) | e05 (31) | 75 rule | 3, Brutus's (bottom) | `demo_face_red_hand.tga`: the demo's own, `face_terrorist.tga` with the armour below the helmet in the Red Hand's tan and red and the Terrorist's own skin under the visor kept (#402), made at load, guess (the data has none) | Tex's rule | **9 CSKILL_ORBITAL_BEAM, the Confed Marine's / 55 / 2.3, max-stamina 100: demo-own guess** (#407: the product owner's request; the campaign type has skill-set 0) | Saryl-45, 100 Particle Ammo (guess: the product owner's request of 2026-11-09, in place of the base's Confed LZR-23) |
| Terrorist (`mp_terrorist`, real: the cut flag) | m03_c (25) | 65 guess | 2, Flint's (right; guess, #400) | `face_terrorist.tga` real | Tex's rule | **8 CSKILL_CLOAK, Gunthar Ghent's Cloak / 6 / 1.5, max-stamina 100, no sounds: demo-own guess** (#205: the product owner's request, the deathmatch Gunthar Ghent's numbers, objecttypes-dm.xml line 415, [his Cloak](skills/ghents-cloak.md); the campaign type has skill-set 0, cost 3, recovery 1.5) | **MK-ASLT, 120 High ROF Ammo (guess: the product owner's request of 2026-12-17, in place of the Ion Beamer h_ea241276 and 100 Energy Ammo h_15c866a4 it had by the request of 2026-11-09 and the base's Confed LZR-23; the MK-ASLT is h_0c3db625, e16's objecttypes-e16.xml line 6096, ammo-type 2; 120 is the sdm Hawk's, McTavish's, Gunthar Ghent's and Shrike Soldier's High ROF Ammo count, the rule's)** |
| Supermutant (`mp_supermutant`, real: the cut flag; also in the Posse) | e23 (669) | 95 rule | 2, Flint's (right; the product owner's, #401) | `face_supermutant.tga` real | kept 0 / 2.3 / 5 / 7 guess | **17 CSKILL_BOSS_SUPERMUTANT / 6 / 1.5, max-stamina 100: cost demo-own guess** (#212: the product owner's choice, 2026-11-09, where the campaign type's 1 a second left the bar still; recovery real; [the pound](skills/ground-pound.md)) | MNR-7 Bio, 5 Energy grenades, death effect h_e19a8348 real; 60 Bio Ammo rule (count guess) |
| Molotov Mutant (`mp_mutant_molotov`, guess) | e23 (55) | 65 guess | 1, Tex's (top; the product owner's, #401) | `demo_face_mutant_molotov.tga` guess (demo-derived: the shared mutant face, box cleared, recoloured from the fur skin h_fe8edd48) | kept guess | 20 CSKILL_MOLOTOV_MUTANT / 3 / 1.5 real; built (#211: [the bottle, the lunge and the burst](skills/molotov-mutant.md), the player's design); **its Self-Destruct's cloud is an instant kill:** demo-own guess, the product owner's request of 2026-12-17 (the campaign types' cloud keeps the game's 78 FLAME a second) | Confed LZR-10, 2 Gas grenades real |
| Ugly Mutant (`mp_mutant_ugly`, guess; also in the Posse, #667) | e23 (55) | 75 rule | 3, Brutus's (bottom) | `demo_face_mutant_ugly.tga` guess (demo-derived: the shared face in its own colours, box cleared) | kept guess | **16 CSKILL_CORPSE_EATER / 3 / 1.5, max-stamina 100: demo-own guess** (#210: the product owner's request of 2026-11-09, the m03 types' numbers; the campaign type has skill-set 0; built: [the feed](skills/corpse-eater.md), as the Filthy Mutant's) | Foley 356 Tact, 25 11mm Ammo (guess: the product owner's request of 2026-11-09, in place of the base's Confed LZR-10) |
| Filthy Mutant (`mp_mutant_filthy`, guess) | e23 (55) | 70 rule | 4, Hawk's (left) | `demo_face_mutant_filthy.tga` guess (demo-derived: box cleared, recoloured from the head skin h_1ac02ad3) | kept guess | **16 CSKILL_CORPSE_EATER / 3 / 1.5, max-stamina 100: demo-own guess** (#210: the product owner's design, the m03 types' numbers; the campaign type has skill-set 0; built: [the feed](skills/corpse-eater.md)) | Jax-iP, 100 Sonic Ammo (guess: the product owner's request of 2026-11-09, in place of the base's Confed LZR-10) |
| Confed Marine (`mp_vsquad_marine`, guess: "mp_confed_marine" is the data's `mp_` name of the Confed Marine, h_048b8580, the dm type's own key, so the class takes the squad's name) | the Ferguson Platoon's squad deathmatch type h_fe5ef6c4 (sdm_ferg, 80 hp) | 80 real | 1, Tex's (top; guess: the one place free beside the marines' own 2, 3 and 4) | `face_marine.tga` real (the sdm_ferg type's portrait h_f6754bb8, the name recovered by hashing) | kept 3 / 3.6 / 7.8 / 8.5 real | 9 CSKILL_ORBITAL_BEAM / 55 / 2.3, max-stamina 100 real (the sdm_ferg type's block) | Saryl-45, 60 Particle Ammo real |
| Sgt. Gonzales (`mp_sgt_gonzales`, guess: the data has no `mp_` name for the marine) | e01's campaign type h_ef8787e4 (90 hp): the V-squad's marine of `common/campaign-bf.xmb` h_1f45a087 | 90 real | 2, Flint's (right; real: his campaign type's HUD slot h_072ab4af 2) | the campaign type's own, h_ff145ed2 real (`face: None` keeps it) | kept real | 9 CSKILL_ORBITAL_BEAM / 99 / 0, max-stamina 100 real (one beam a life; his campaign type's block) | L-Shot-75, 25 11mm Ammo (guess: the product owner's request of 2026-12-17, in place of the campaign type's Confed LZR-23) and 2 frag grenades real |
| Corporal Stout (`mp_corporal_stout`, guess) | e05's campaign type h_fd89e6c8 (90 hp): the V-squad's marine | 90 real | 3, Brutus's (bottom; real: h_072ab4af 3) | the campaign type's own, h_e4b07fde real | kept real | 9 CSKILL_ORBITAL_BEAM / 99 / 0, max-stamina 100 real (one beam a life) | MK-ASLT, 120 High ROF Ammo (guess: the product owner's request of 2026-12-17, in place of the campaign type's Confed LZR-23) and 6 frag grenades real |
| Private Cogburn (`mp_private_cogburn`, guess) | e01's campaign type h_f48ed65e (90 hp): the V-squad's marine | 90 real | 4, Hawk's (left; real: h_072ab4af 4) | the campaign type's own, h_e94f5603 real | kept real | 9 CSKILL_ORBITAL_BEAM / 99 / 0, max-stamina 100 real (one beam a life) | Jax-iR, 100 Sonic Ammo (guess: the product owner's request of 2026-12-17, in place of the campaign type's Confed LZR-23) and 2 frag grenades real |

**The cameras** (`Class::camera`; each with its reason in the class's `why` and the log, and `rule_gaps` checks the walk boom is
2.9 - 4 m and the dead camera 3.5 - 4 m). **Every class has the common set, by the rule**: `CAMERA_COMMON`, **3.2 m at 1 degree** alive
and 3.5 m dead, carried by nine of the 20 sdm types and nine of the `dm` library's. The label is **rule**, not real, for the classes made
from campaign types: a camera taken from another sdm type isn't the class's own data. The V-Squad's Confed Marine is the exception: its base
type is the sdm_ferg deathmatch type, whose own block is the common set, so its label is **real**. For the Subversive, the Red Hand and the Terrorist it is the sdm Militia's block (h_1563301d,
the same ms_militia model), as their speeds are the Militia's; no sdm type is of the bosses' or the mutants' model. The two bosses, Edward
Kingman and the Supermutant, were the open question: the sdm Hunter Lord's block (h_0959b0fc, `4 5 0` alive and dead, the Shrike boss, the
sdm boss of the nearest body: capsule r 0.45 x 2.1 against 0.5 x 2.0 and 0.5 x 1.9; the Shadoon and the Priest are 2.8 m tall, Brutus and
the ferals are not bosses) would have framed them from farther away and higher up; the product owner chose the rule's common set, so the
demo doesn't use the Hunter Lord's block. The block is equal in the five live modes and has the snipe offset `0.001 0 0`, as all 40
deathmatch types' do. Standing on sdm_e34, Kingman and the Supermutant are framed head to toe (testtools/verified.md).

**The four squads** (`Squad`; the seats' reasons are in `Seat::why` and the log):

| Squad (library) | Brutus's place (3) | Flint's place (2) | Hawk's place (4) | Tex's place (1) |
|---|---|---|---|---|
| Terrorist Cell (`terrorist_cell`, demo-own: #365's "Kingman's squad") | Red Hand 75 | Terrorist 65 | Subversive 70 | Edward Kingman 95 |
| Kingman Posse (`kingman_posse`, the data's name h_0f3ad7a9) | Ugly Mutant 75 | Supermutant 95 | Subversive 70 | Edward Kingman 95 |
| Mutant Horde (`mutant_horde`, demo-own: #365's "Monsters") | Ugly Mutant 75 | Supermutant 95 | Filthy Mutant 70 | Molotov Mutant 65 |
| V-Squad (`v_squad`, Reloaded's own, 2026-12-17: the campaign V-squad's marines and the Ferguson Platoon's Confed Marine) | Corporal Stout 90 | Sgt. Gonzales 90 | Private Cogburn 90 | Confed Marine 80 |

## Hit points for the four rebalanced characters (#862)

The product owner's choice of 2026-12-20
gives the Red Hand 75 hp, Brutus's tier, for the Terrorist Cell's heavy fighter. The Molotov Mutant
has 65 hp, between Flint's 55 and Tex's 70. The Terrorist and Seer Slave have 65 hp, between Hawk's
50 and Tex's 70. 65 is not a game tier. These are Reloaded's own values. Select Character,
deathmatch bots and squad deathmatch members use the same tuning. The presets change too. McTavish
Clan's Terrorist goes from 50 to 65, The Red Hand's four Red Hands from 55 to 75, and Ghent's Crew's
three Terrorists from 50 to 65.

The V-Squad's three marines are the campaign's V-squad members (`common/campaign-bf.xmb`'s
`<h_1f45a087>`: e01's Sgt. Gonzales h_ef8787e4 and Private Cogburn h_f48ed65e, e05's Corporal Stout
h_fd89e6c8; `docs/campaign.md`). They sit in their campaign HUD slots (**real**: h_072ab4af 2, 3 and
4: Gonzales at Flint's place, Stout at Brutus's, Cogburn at Hawk's), keep their 90 hp, their own
portraits, their frag grenades (2 for Gonzales and Cogburn, 6 for Stout: their campaign types'
inventories) and their skill block's Orbital Beam (CSKILL 9, cost 99, recovery 0: one beam a life,
[skills/other-characters-skills.md](skills/other-characters-skills.md)); the product owner's request
of 2026-12-17 gives them other guns in place of the campaign type's Confed LZR-23: Sgt. Gonzales
the L-Shot-75 with 25 11mm Ammo, Corporal Stout the MK-ASLT with 120 High ROF Ammo, Private Cogburn
the Jax-iR with 100 Sonic Ammo (guess: the counts are the Ugly Mutant's 25, the Terrorist's 120 and
the Filthy Mutant's 100);
the fourth member is the Ferguson Platoon's Confed Marine (the sdm_ferg type h_fe5ef6c4, 80 hp, Saryl-45
with 60 Particle Ammo, the Orbital Beam 55 / 2.3, `face_marine.tga`), at Tex's place (slot 1, the one
place free beside the marines' own: a guess; the campaign's V-squad has Tex there). A match loads the
V-Squad's classes from e01 and e05 and, for the Confed Marine's base, the sdm_ferg library and its
four types as for the Ferguson Platoon option squad (play.rs `load_match_squads`). A class's gun that
the loaded data lacks (the L-Shot-75 is not in sdm_e01's data, the Jax-iP is in no sdm map's) is
loaded from an archive that defines it (`GUN_ARCHIVES`; `Game::load_weapon_assets`, from
`load_match_squads`).

The Horde's Ugly and Filthy and the Cell's boss and Red Hand are the rule's (the boss at the top, as the real squads'; the heavy
fighter at the bottom, the lightest at the left; #365's rosters). The Horde's top and right are the product owner's (#401,
demo-own, a guess): the Molotov Mutant at the top and the Supermutant at the right, whose portrait fits a side slot. The Cell's two troopers are the product
owner's (#400, demo-own, a guess): the Terrorist at the right (home slot 2) and the Subversive at the left
(home slot 4), the swap of #394's seats. **The data has no seats for the Kingman
Posse**: it keeps the squad's name, six cut characters, their faces and select pictures and a group
picture (h_19f9d1f0, in the front end's `splash_screen` library: a black-armoured trooper with a rifle,
the Supermutant, a crouching pink mutant and Kingman), but no `<squad>` entry, no library and no
multiplayer types. So Kingman at the top follows the real squads' boss-at-slot-1 rule, and the rest is
demo-own, the product owner's, from the picture: the Supermutant at the right, the picture's mutant
(`mutant1.tga`, a pink one with dark hair) as the **Ugly Mutant** at the bottom (#667, the product owner's:
the Ugly's mesh h_0544f25a is the only mutant model with hair, the Filthy and Molotov share the bald
h_18f5f8dc; #394 had taken him for the Filthy), and the
picture's trooper taken as the Subversive at the left, the type `mp_subversive_marine@kingman_posse` (both cut
select pictures, `terrorist.tga` and `subversive.tga`, show black-armoured troopers that look alike in the group
picture; #394 read it as the Terrorist, #400 as the Subversive: **which one it is stays a guess**).

The faces are common's 32 x 32 textures the data keeps without a user (`face_kingman.tga`
h_1cc0787c, `face_subversive.tga` h_f7f1acff, `face_terrorist.tga` h_0be444b1,
`face_supermutant.tga` h_f05a2afc, `face_mutant.tga` h_fc5f519f: the analyst recovered the names
by hashing; `face_mutant.tga` has 109 opaque pure-black texels beside the face, which #401 clears: the three mutants'
portraits are the demo's own images made from it, `demo_face_mutant_filthy.tga`, `_molotov.tga` and `_ugly.tga`
(`mutant_face`: the box flood-filled transparent, the Filthy and Molotov recoloured to the skin textures h_1ac02ad3 and
h_fe8edd48 of their model, which is one model with one set of textures for both, so the pair's difference is the
demo's choice; the whole art scaled down to fit a 24 x 24 box inside the slot, centred; see testtools/the-squad.md)). The Red Hand has no face in the data: its portrait is the demo's own,
`face_terrorist.tga` with its helmet kept and the armour below it recoloured to the Red Hand's tan and red, the
colours those of its skin texture h_e2aebd26 (`red_hand_face`, texture name
`demo_face_red_hand.tga`, made by `Game::texture_rgba` when asked for; see testtools/the-squad.md; #400; #402 keeps the Terrorist's own skin texels under
his visor, a mauve and pink-brown patch the first version had recoloured as armour, the demo's own too),
not the data's. The Feral Meancast has no portrait in the data either (`portrait none` on all its types): its face is
Reloaded's own derived image, `demo_face_feral_meancast.tga` (`FERAL_MEANCAST_FACE`), a 32 x 32 cut of its head in
the data's 128 x 128 select picture `feral_meancast.tga` (h_10b1e538, splash_screen's library, the gallery's;
`feral_meancast_face`: columns 42 - 73, picture rows 3 - 34 from the top, a fit by eye, then fitted into the
portraits' 24 x 24 box as the mutants' are, `fit_face`), made by `Game::texture_rgba` when asked for;
`Game::feral_meancast_portraits` gives it to every loaded type labelled "Feral Meancast" (h_ff097f21) whose
portrait is none (the type-loading sites call it beside `Game::add_classes`; see testtools/the-squad.md),
the skulls the real types' (h_fe6fa2af, h_18343e47, h_19da7869, h_17bd5b5c). The skills
themselves aren't built for most: those classes carry the skill block's
numbers, and V says "has no special skill" for them; the Supermutant's ground pound (#212,
[the pound](skills/ground-pound.md)) and Kingman's passive briefcase skill ([skills/kingman.md](skills/kingman.md)) are built. **The
Molotov Mutant's is** (#211: the campaign type's CSKILL_MOLOTOV_MUTANT 20, cost 3, recovery 1.5, kept; the class's
stamina update is on by the rule, which the campaign type's `h_e78efbb2` false has off (a controlled campaign type
runs it too: `Skill::new` sets the flag on the character's copy); the product owner's
design for a player, [skills/molotov-mutant.md](skills/molotov-mutant.md)): V lights a bottle held in his left hand
(the HUD says "Self-Destruct", the stamina drains 3 a second, no fire), V again puts it away, and a hostile within
5 m has him lunge, take 500 FLAME and burst into the cloud. **The Filthy and Ugly Mutants' corpse eater is too** (#210:
CSKILL_CORPSE_EATER 16, the m03 types' cost 3 and recovery 1.5 kept; demo-own, the product owner's design, and the HUD's
"Feast" while he feeds (the demo's caption: the class names nothing),
[skills/corpse-eater.md](skills/corpse-eater.md)): V next to a dead body kneels him over it (the `eat_start` /
`eat_idle` / `eat_stop` chain, the left hand's gore effect at the loop's three events), he feeds at 6 HP a second
(the demo's value: the class has no heal and the data no rate) while his stamina drains 3 a second, and V again
or moving off the body stands him up. The demo-own skills of #407 and #205 are built: `Class::skill` (`SkillOverride`: the skill-set, cost,
recovery, max-stamina and the start and end sounds, written into the type's skill block by `apply_seated`)
makes the Terrorist's Gunthar Ghent's Cloak (`CLOAK_DEMO`: skill-set 8, 6 / 1.5, no sounds; the same
`own_type_skill` lets skill-set 8 through, [skills/ghents-cloak.md](skills/ghents-cloak.md)), the Red Hand's and the Subversive's an Orbital Beam (`play_effect_skills.rs` `own_type_skill`, as the
Confed Marine's, #200) and Kingman's Tex's Berserker (the same function lets skill-set 3 through for a type
of its own: it runs the squad's `Berserker` class, #121, with the second gun the class adds,
`Class::extra_gun`; without Tex's berserk motion set or toggle clips the character keeps its own motions,
the second gun is drawn at the press and held in the left hand at the mirror of the trigger hand's mount, with the left arm
posed as the mirror of the right, `build_weapon` and `play_mirror_arm.rs`: the demo's own choice, since only Tex's model has
the SECOND_HAND hardpoint and berserk clips; a model without the Biped's arm bones holds it at its SUPPORT_HAND, and one with
none of the three can't draw a second gun; the mirror is across the torso's plane except while the arms aim, and the
pistol that isn't in his hand hangs on a hip, with a timed switch of the demo's own, #409, `play_holster.rs`; since #410 one
holster on each hip, each gun its own side's and its own hand's, the left one held and fired left-handed, his hands drawing and
holstering side to side, `play_reach.rs`). Kingman's Berserker
uses the deathmatch Tex's 6.5 / 1.2 (objecttypes-dm.xml line 51; the product owner's choice), not the campaign
Tex's 2.2 / 1.8. The ammo items are data only: the squad's reserve is shared (play_ammo.rs). The speeds of
a controlled or following member of a type of its own are its clips' root (`play_speed.rs`), so the
values show only in an NPC's drive (play_enemies.rs).

**The check** (`rule_gaps`; `BF_DUMP_TYPES=all` ends with a "16 demo class types (character_class.rs) and
the 40 deathmatch types of mp_common's dm and sdm libraries, with the columns of the rule each doesn't
satisfy" section: one line a type, its hit points, slot, damage-multiplier, vulnerabilities, shield,
radar-range, kill reward and the gaps). On the data: **15 of the 20 sdm types and 15 of the 20 `dm`
library's fit the rule with no gap** (the player flag, multiplier 1, no factors, no shield, kill reward
0, radar-range of 60 or more, a slot 1 - 4 with that slot's skull, hit points in 45 - 95, max-stamina
100, a camera of 2.9 - 4 m with a dead camera of 3.5 - 4 m); the five of each that don't do so by a
species trait: the Fire Hound (a type-5 factor), the Shrike Hound (its multiplier 1.8 and a type-4
factor), and the Hunter Lord, the Shrike Heavy and the Shrike Soldier (the stamina shield and
max-stamina 40, 45, 28; the sdm versions also a GAS x0.75 factor, the dm ones none). All sixteen class
types fit with no gap, the camera included.

Test hooks: `BF_DUMP_TYPES` (the class section above; the totals line counts the data's types
alone, not the classes or Reloaded's own tuned member types, which follow it: "128 character types"),
`BF_TESTMAP_LOG=1` (which classes were made),
`BF_TOOLS_LOG=1` (each class squad's members with the class's values, then one line a value with
where it came from: real, rule or guess, `Class::report`). #395 adds the cut characters the data
has only pictures for (Feral Meancast, Lesser Priest, Seer Slave) as more `Class` consts by the
same rule. Until then the Feral Outcast Pack of Reloaded's own nine squads (2026-12-18 and 2026-12-19,
[testtools/the-squad.md](testtools/the-squad.md)) uses **Reloaded's own tuned copy** of e06's
`feral meancast@e06` (h_19d569c9), `feral meancast@feral_outcast_pack` (`TunedType`,
`FERAL_MEANCAST_PACK_TYPE`): **75 hp** and **McTavish's Tracking skill** (CSKILL_TRACKING 12,
cost 10, recovery 1.1, max-stamina 100, the stamina update on, no sounds: the deathmatch
McTavish's block, objecttypes-dm.xml line 475), the rest of e06's type kept, in the archive
`reloaded` and the pack's library (`reloaded/feral_outcast_pack`, the pack's bottom seat, slot 3; not
a class; the NPC menu lists it under its squad since #832), added by `Game::add_classes` beside the
classes where the base type is loaded with its model. Its deathmatch type `mp_feral_meancast`
(h_117c2935, Select Character's 31, #832; 32 until #843) is the same tuning in "reloaded/dm" with the Confed
LZR-50, e06's own gun, in place of the pack's Sweeper V: the product owner's choice
(`FERAL_MEANCAST_DM`). `BF_DUMP_TYPES` lists both in its section of Reloaded's own types that
aren't classes, after the classes. The data's e06 type, e10's and m01_a/b's keep their own
hit points (e06's and e10's 37, m01_a/b's 41) and no skill. All the Feral Meancast types the
data has (e06's, e10's h_ec828eed and m01_a/b's h_058ec9f0) have no portrait and no skull
(`portrait none, skull none`). Reloaded's own derives their HUD portrait from the data's 128 x 128
select picture `feral_meancast.tga` (h_10b1e538, splash_screen's library, the gallery's):
`demo_face_feral_meancast.tga` (`FERAL_MEANCAST_FACE`), a 32 x 32 cut of the head
(`feral_meancast_face`: columns 42 - 73, picture rows 3 - 34 from the top, a fit by eye, then
fitted into the other portraits' 24 x 24 box as the mutants' are, `fit_face`), made by
`Game::texture_rgba` when the HUD asks for it (the HUD's setup loads splash_screen's textures for
the picture, `Game::load_derived_face_sources`). `Game::feral_meancast_portraits` gives it to
every loaded type labelled "Feral Meancast" (h_ff097f21) whose portrait is none (the tuned copy
too; called beside `Game::add_classes` where types load: play.rs's match squads and
`BF_DUMP_TYPES`, play_testmap.rs's `add_classes` wrapper), so the Feral Meancast's place on the
radar shows the face instead of a "?" (`play_hud.rs` `Face::Unknown`). The data's types keep their
skull none, so a dead campaign Feral Meancast's place is blank; Reloaded's two take their slot's,
Brutus's (#832: a member type takes its seat's, the deathmatch type the same slot).

**The Seer Zealots' tuned types** (2026-12-19, [testtools/the-squad.md](testtools/the-squad.md)): the
Seer Zealots preset's Lesser Priest and Seer Slave are Reloaded's own tuned copies of m02_a's
campaign types (`TunedType`, `LESSER_PRIEST_ZEALOT_TYPE` and `SEER_SLAVE_ZEALOT_TYPE`), since the
data's m02_a types have no skill and no portrait (`skill-set 0`, `portrait none, skull none`):

- `lesser priest@seer_zealots` (from `lesser priest@m02_a`, h_e95d12ff, 47 hp there): **70 hp**
  and **the Seers' Phase
  skill** (CSKILL_PHASE 10, the deathmatch Seer Priest's h_1a552c2a numbers: cost 16, recovery
  1.07, max-stamina 100, the stamina update on, no sounds; `PHASE_SEER`, objecttypes-dm.xml line
  839) and Reloaded's own portrait `demo_face_lesser_priest.tga` (`LESSER_PRIEST_FACE`), cut from the
  cut select picture `lesserpriest.tga` (h_e1555c19, splash_screen's);
- `seer slave@seer_zealots` (from `seer slave@m02_a`, h_ec929d4c, 23 hp there): **65 hp** and the
  same Phase block
  (`PHASE_SEER`; Reloaded's own choice for it too, though its body ms_follower is the Seer
  Follower's, whose block is cost 12, recovery 0.8) and Reloaded's own portrait
  `demo_face_seer_slave.tga` (`SEER_SLAVE_FACE`), cut from `slave.tga` (h_e848500e, splash_screen's).

The **70 and 65 hit points** are Reloaded's own, the product owner's choices of 2026-12-19 and 2026-12-20 in place
of the campaign types' 47 and 23: set against sdm_seers' own (mp_common/objecttypes-sdm_seers.xml:
the Shadoon 95, the Seer Priest 85, the Seer Follower 75, the Fire Hound 45) and inside the deathmatch
band (`HITPOINT_BAND`, 45 - 95): the Lesser Priest at the bottom of the standard tier (Tex's 70),
under the Follower; the Seer Slave between Hawk's 50 and Tex's 70. 65 is not a game tier. The rest of the base types is kept (model, motion set
`ms_priest` / `ms_follower`, speeds, the Psionic Blast and its ammo, the vulnerabilities), in the
archive `reloaded` and the squad's library (`reloaded/seer_zealots`, the squad's right and left
seats, slots 2 and 4; not classes; the NPC menu lists them under their squad since #832). Their
deathmatch types `mp_lesser_priest` (h_f32ff55a) and `mp_seer_slave` (h_e1248570), Select
Character's 33 and 34 (#832), are the same tunings in "reloaded/dm" with their own Psionic Blasts
(m02_a's h_0e450a2e and h_e885930e, objecttypes-m02_a.xml lines 6128 and 6208: one weapon each,
both "Psionic Blast"), at the same slots. The two faces are 32 x 32 cuts of the heads in the
full-body select pictures (Lesser Priest: columns 57 - 68, picture rows 8 - 24; Seer Slave: the same
columns, rows 8 - 28 with the neck), fitted into the portraits' 24 x 24 box **enlarged**
(`picture_face`, `fit_face_in`: the heads' 12 x 17 and 12 x 21 texels are smaller than the box), the
HUD loading splash_screen's textures for them as for the Feral Meancast's
(`Game::load_derived_face_sources`; `DERIVED_FACES`, seven entries). Their cameras are the
`Game::player_camera` body fits of `ms_priest` and `ms_follower` (3.5 m at 3 degrees and 4 m at 8,
the deathmatch Seer Priest's and Seer Follower's). The campaign
m02_a types keep their own values, and so do the other Seer Slaves (m04_a's h_f7114f00).

## Reloaded's own squads: one list, their pictures and cameras (#795)

**One list.** Reloaded's thirteen squads are `character_class::RELOADED_SQUADS`: the four squads of classes
(`SQUADS`: the Terrorist Cell, the Kingman Posse, the Mutant Horde, the V-Squad) and the nine presets
(`OWN_SQUADS`: the McTavish Clan, The Red Hand, the Ferguson Militias, Ghent's Crew, the Feral Outcast
Pack, the Feral Colonist Pack, the Hunter Lodge, the Shrike Assault Team and the Seer Zealots;
[testtools/the-squad.md](testtools/the-squad.md)). The front end's SELECT
SQUAD offers them after the game's five ([menu.md](menu.md)), a match plays them (play_bots.rs
`team_squad`, each preset member with its loadout), and the test map's squad menu and NPC menu list them
(play_testsquad.rs `presets`). Each squad lists its members in the HUD slots' order, the leader (Tex's
place) first, then Flint's, Brutus's and Hawk's places (`OWN_PLACES`, `[3, 1, 0, 2]`, which is the squad
menu's `SLOT_ORDER`): a class squad's seats are its slots 1 - 4 in that order, so a match seats every
Reloaded squad at `OWN_PLACES` (play.rs `take_team`) where the game's own are seated by their types' HUD
slots (`seat_squad`). A member (`SquadMember`) has its type (a class's seat, a preset's type name, or a tuned type's key), its
name on the front end's pages, its select picture, its loadout and what a match loads it from.

**Names and select pictures** (`Class::name`, `Class::picture`; a preset's own members theirs): the menu's
data hasn't the campaign types the classes are made from, so a class names itself (the names #394 gave the
cut characters, formerly play_menu.rs's `demo_class_name`). The pictures are the 128 x 128 select pictures
of the front end's `splash_screen` library, the cut roster's by name where the data keeps one (the names
hash to the textures' ids; the `why` of each class says which):

| Member | Select picture | |
|---|---|---|
| Edward Kingman | `kingmen.tga` h_fb53f8eb | the data's |
| Subversive | `subversive.tga` h_e1a19b31 | the data's |
| Terrorist | `terrorist.tga` h_e0e368d2 | the data's |
| Supermutant | `supermutant.tga` h_f890957c | the data's |
| Ugly Mutant | `mutant1.tga` h_e3730562 | the data's: the haired mutant, the Ugly's mesh h_0544f25a (#667) |
| Molotov Mutant, Filthy Mutant | `mutant2.tga` h_ef8b9f92 | the data's bald mutant, their shared mesh h_18f5f8dc: one picture for both |
| Sgt. Gonzales, Corporal Stout, Private Cogburn, Confed Marine | `vsquad.tga` h_0a6b0f31 | the data's Confed Marine; the campaign's V-squad marines wear the same mesh (h_15cfea1e) |
| Red Hand | `reloaded_select_red_hand.tga` | **Reloaded's own** (below) |
| McTavish, Militia, Gunthar Ghent, Outcast Shaman, Feral Outcast, Feral Colonist, Brutus | game-options' `<character>` pictures h_0a3fb84c, h_010973f3, h_1ef5bfa4, h_eb501d6b, h_0edcbc9a, h_17d993bd, h_f319e17d | the data's |
| Feral Meancast | `feral_meancast.tga` h_10b1e538 | the data's (the cut roster's) |
| Hunter Lord, Shrike Hound, Shrike Heavy, Shrike Soldier | game-options' `<character>` pictures h_020f7ffd, h_e39272cc, h_f16d2763, h_1cd92a67 | the data's (game-options-en.xml lines 83, 80, 82, 81) |
| Seer Priest, Seer Follower | game-options' `<character>` pictures h_05ff4302, h_0f7b0488 | the data's (game-options-en.xml lines 77, 76) |
| Lesser Priest, Seer Slave | `lesserpriest.tga` h_e1555c19, `slave.tga` h_e848500e | the data's (the cut roster's, the gallery's); their HUD portraits are Reloaded's own (above) |

The Red Hand has no picture in the data: Reloaded's own is the Terrorist's (`terrorist.tga`) with his
armour in the Red Hand's colours part by part (`red_hand_picture`), made by `Game::texture_rgba` when
asked for. The two models are one mesh with one skin changed: the Red Hand's h_11ddb853 draws its armour
with h_e2aebd26 (material h_f442845f, no tint) where the Terrorist's h_ee26d1bb draws it with
h_14ccc6cc, the two skins lining up texel for texel; the helmet's visor, the black under-suit, the gloves
and the boots are the same materials on both (h_1c7e6cf8, h_fb7fd9a7, h_0b618930). So the Terrorist's
black plates with grey trim are red-brown with brass trim on the Red Hand (the hood beside the helmet,
the shoulder pads round their brass emblem, the forearms, the thighs, the shins), and his chest, abdomen
and knee pads are brass:

- the parts are polygons on the 128 x 128 picture (`RED_HAND_PARTS`), drawn by eye against the two
  models rendered side by side from the front in Reloaded; what no part covers (the helmet from the
  front, the neck, the upper arms, the belt, the gloves, the boots, the background) is kept, and so are
  the gun's bright texels (rows 40 - 63, columns 44 - 81, value over 0.35) and every alpha;
- a part's texel keeps its shading: its value, raised by the part's gain (`RED_HAND_GAIN`: red 1.71,
  brass 1.75, the median ratio of the two models' values pixel by pixel in those renders; the skins'
  own medians are 1.84 and 1.41), takes the colour of that value in the part's ramp;
- the ramps are the skin's own colours (`RED_HAND_RED`, `RED_HAND_BRASS`): the mean colour of
  h_e2aebd26's red and brass texels in bands of value 0.15 wide, each at its own value, where the skin
  differs from the Terrorist's;
- a red part's texel lighter than 0.25 is its trim and takes the brass (`RED_HAND_TRIM`: the value of
  the Terrorist's skin that best tells the Red Hand's brass texels from its red ones, a fit); on the
  shoulder pads that is their emblem's disc (the skin's band has the Red Hand's red glyph on brass where
  the Terrorist's has his three dots) and their edges: of the pads' red-brown and brass pixels in a
  close render of the Red Hand from the front 37 and 54 percent are brass, and of the picture's pads'
  texels 33 and 48 percent are over 0.25 (the first redo had the pads all brass).

Before the product owner's review of #795 every texel but the gun's took a maroon ramp and the whole
figure was red, helmet, under-suit and boots too. The Red Hand's HUD portrait (`red_hand_face`, #400)
hasn't that fault: below the helmet it reads red at the collar and tan at the chest, as the model's
hood and chest plate are, and is left as it was.

**Squad pictures.** The data has a `<squad image>` for its own five and the cut Kingman Posse's group
picture (h_19f9d1f0, splash_screen's); the other twelve Reloaded squads have none, and before #795 SELECT
SQUAD drew nothing for the Terrorist Cell, the Mutant Horde and the V-Squad. Each now has **Reloaded's
own** group picture, `reloaded_squad_<library>.tga` (`ReloadedSquad::picture`, `squad_picture_name`),
which `Game::texture_rgba` makes when asked for (`derived_picture`, `group_picture`): its four members'
select pictures scaled and stood in a row on a clear 128 x 128 square, as the game's group pictures stand
theirs (Brute Force's h_1ac9ea02, the Ferguson Platoon's h_1233a84c, the Kingman Posse's): Hawk's place at
the left and Flint's at the right, behind and higher (scale 0.78, their feet on row 120), the leader and
Brutus's place in the middle in front (0.88, their feet on the bottom row), the leader left of centre
(`GROUP_LAYOUT`, a fit by eye: the select pictures' figures fill about 0.95 of their picture, so 95 and 107
texels tall). The front end loads splash_screen's textures for them first (`Game::load_picture_sources`),
and so do the map editor's squad lists. The Hunter Lodge's, the Shrike Assault Team's and the Seer
Zealots' pictures are the same group pictures of their members' select pictures (the two cut ones
included), with no code of their own (`RELOADED_SQUADS`).

**Skulls.** A dead member's place shows its type's skull. Before #832 every class had its slot's and the
presets' sdm types theirs, while the Feral Meancast's types and the Seer Zealots' tuned copies kept the
data's none, so their places went blank when they died (#342: the game's way with a type without one).
Since #832 every member is a member type of its own with its seat's slot's skull and footsteps (the
product owner's decision of 2026-12-19, on #832's review; `OwnType::make`:
`SKULLS[slot - 1]`, the sdm types' rule, FUN_00190330's skull h_00c51907 beside the slot h_072ab4af):
the Feral Meancast's is Brutus's, the Lesser Priest's Flint's and the Seer Slave's Hawk's, and a member
seated away from its type's own slot takes the seat's, as the class squads' seated types did before
(McTavish, sdm_ferg's slot 2, at the McTavish Clan's top: Tex's skull and footsteps; the Hunter Lodge's
hounds, sdm_shrike's slot 4, at the right and the bottom; three of The Red Hand's four). The data's types
keep their own.

**Cameras.** Every member of Reloaded's squads has a player's camera block: the classes have the common
`3.2 1 0` (above), the presets' sdm types their own (McTavish, the Militia and Gunthar Ghent 3.2 m at 1
degree, the Outcast Shaman, the Feral Outcast, the Feral Colonist and the sdm Brutus 3.4 m at 7, the
Shrike Heavy and Soldier 3.2 m at 1, the Hunter Lord 4 m at 5, the Seer Priest 3.5 m at 3 and the Seer
Follower 4 m at 8). The Feral Meancast's e06 type has the campaign enemies' `1.55 10 0`, which played put
its back across the lower half of the picture; it takes the dm Feral Colonist's 3.4 m at 7 degrees, the
same body's ([camera.md](camera.md), `Game::player_camera`); the Seer Zealots' tuned Lesser Priest and
Seer Slave, m02_a's `1.55 10 0` too, take their bodies' (ms_priest and ms_follower: the dm Seer Priest's
3.5 m at 3 and Seer Follower's 4 m at 8). A squad deathmatch has those donors loaded with the squads'
types; a deathmatch as one of the three (Select Character's 31 - 33, #832; 32 - 34 until #843) has nothing of their bodies
loaded, so `load_match_squads` loads the `dm` types that give them theirs (`load_camera_donors`:
`camera_donor`, the same test, on mp_common's `dm` library), and the deathmatch Feral Meancast gets the dm
Feral Colonist's 3.4 m at 7, the Lesser Priest the dm Seer Priest's 3.5 m at 3 and the Seer Slave the dm
Seer Follower's 4 m at 8, as their squads' member types do. `BF_DUMP_TYPES` prints each type's walk offset
and which camera a player of it gets (`camera: offset-walk [1.55, 10.0, 0.0] | a player's: [3.4, 7.0, 0.0],
the same body's (ms_feral_colonist): ...`).

What each member had and lacked (in SELECT SQUAD, the join page's Select Character, the HUD, the editor's
lists and the follow camera), before #795 and after:

| | Before | After |
|---|---|---|
| A squad's picture on SELECT SQUAD | the game's five and the Kingman Posse; none for the Terrorist Cell, the Mutant Horde, the V-Squad; the nine presets not offered | all eighteen (Reloaded's own twelve) |
| A member's portrait on Select Character | the game's five's members; none for a class squad's but the Confed Marine (by name) | every member: a Reloaded member's select picture |
| A squad's row in the map editor's squad and NPC lists | the squad icon | its picture (play_testsquad.rs `SquadPictures`) |
| The HUD portrait | every member (the Red Hand's, the mutants' and the Feral Meancast's Reloaded's own: #400, #401, and fe80d574 for the Feral Meancast; the Seer Zealots' Lesser Priest and Seer Slave Reloaded's own, 2026-12-19) | the same |
| The skull | every member but the Feral Meancast and the Seer Zealots' Lesser Priest and Seer Slave | the same; since #832 every member (its seat's slot's) |
| The figure in the editor's type lists (`Thumb::Character`) | every type | the same |
| The follow camera | every member but the Feral Meancast (and the tuned Seer copies, 2026-12-19) | every member |

## Reloaded's own types: reloaded/dm and reloaded/<squad> (#832)

**The game's split.** Each of the game's 20 deathmatch characters is one type of mp_common's `dm` library
(game-options' `<character archetype-name>`), and each of its five squad deathmatch squads has four types
of its own in its `sdm_*` library (`<character h_fa8c572a>`), one to each HUD slot and none twice, so a
character in both is two types (the dm McTavish h_1e04e3d4, sdm_ferg's h_fac6fa93). Paired by
game-options, objecttypes-dm.xml and the five objecttypes-sdm_*.xml agree in hit points, HUD slot and
skull, motion set and camera, and in their skill but for two of sdm_shrike's stamina recoveries
(h_f2a2beb9: the Hunter Lord's sdm h_0959b0fc 5 against the dm h_e49fda49's 4.3, the Shrike Soldier's sdm
h_e08868ca 5.65 against the dm h_1afb57b7's 5). They differ in their guns (10 of the 20: the dm Militia's
MK-ASLT, sdm_ferg's Saryl-45), their ammo items (15: all but the Seer Coven's four and the Shrike Hound),
the Medkit (each dm type carries one, no sdm type any: "The Medkit" below), their chatter library (dm_ or
sdm_, 19) and their AI block (all 20). Every member of the game's squads is also one of Select
Character's twenty.

**Reloaded's** (`bf/own_types.rs`, made by `Game::add_classes` from `own_types`, where each one's base type
is loaded with its model):

- **reloaded/dm** (`DM_LIBRARY`): one type per deathmatch character of Reloaded's own, `DEATHMATCH`, the
  join page's Select Character 20 - 33 after the game's twenty. The classes but the V-Squad's Confed
  Marine (#843, below), under their own keys
  (`mp_edward_kingman` ...) at their home slots with their own guns (`Class::apply`), then three tuned
  ones (`TunedDm`: a squad member's tuning with a slot and guns of its own): the Feral Meancast
  `mp_feral_meancast` (the Feral Outcast Pack's tuning, slot 3, the Confed LZR-50, the product owner's
  choice of 2026-12-19, `FERAL_MEANCAST_DM_GUN`), the Lesser Priest `mp_lesser_priest` and the Seer Slave
  `mp_seer_slave` (the Seer Zealots' tunings, slots 2 and 4, their own Psionic Blasts). The three slots
  are guesses taken from the seat each one's squad gives it (the squads' seating is Reloaded's own, and
  the data's types have slot 0 and no skull: e06's h_19d569c9, m02_a's h_e95d12ff and h_ec929d4c). A deathmatch
  character's guns are never a squad's loadout, as the game's dm types carry their own apart from their
  sdm twins'. Each carries one Medkit, as each of the game's dm types does (The Medkit, below).
- **reloaded/<library>**: each of Reloaded's thirteen squads (`RELOADED_SQUADS`: the four class squads and
  the nine presets) has a member type of its own for each of its four seats, with the seat's HUD slot (its
  place round the radar, its skull `SKULLS[slot - 1]` and its footsteps), the guns the squad gives that
  seat (a preset's loadout; a class squad's seat its class's own) and the member's tuning (a class's
  rule and values, a preset's type of the data as it is, a tuned type's hit points and skill). It is
  named `<who>@<library>` (`member_type_name`: a class's key, a type of the data's or a tuned type's name
  before its `@`), with `:<slot>` after it where the squad seats the same character more than once: The
  Red Hand's four are `mp_red_hand@red_hand:1` to `:4`, the Hunter Lodge's hounds `shrike hound@hunter_lodge:2`
  to `:4`. Those `:<slot>` names tie a saved key to a seat: reseating such a preset later renames its
  member types, and a map saved before then no longer places those NPCs (the map editor keeps an entry
  whose type the data hasn't and writes it back, [editor.md](editor.md), but nothing spawns from it).

Which characters get a deathmatch type is the game's rule: its 20 deathmatch characters are the 20
members of its five squads, so every character a Reloaded squad seats has one, the game's own for a type
of the game's squads (the McTavish Clan's McTavish has the dm McTavish) and one of Reloaded's for a class
or a tuned type. That is why the Seer Zealots' Lesser Priest and Seer Slave are in reloaded/dm; the
product owner put them on Select Character after the Feral Meancast (2026-12-19). The test `every_squad_character_has_a_deathmatch_type` names a
squad's character with none.

**The V-Squad's Confed Marine** (#843, the product owner's decision of 2026-12-19: Select Character
had two Confed Marines, the game's and this class) is a class made from a type of the game's squads,
sdm_ferg's Confed Marine h_fe5ef6c4, so by the same rule its deathmatch character is that type's twin,
the game's dm Confed Marine h_048b8580 ("mp_confed_marine", Select Character's value 4), as McTavish's
and Gunthar Ghent's are theirs (own_types.rs `GAME_DM_TWINS`, `game_dm_twin`; the rule's test checks
each class is in `DEATHMATCH` or there, never both). It has no type in reloaded/dm and no Select
Character entry. Its V-Squad seat is as before: `mp_vsquad_marine@v_squad` in reloaded/v_squad, Tex's
place, the Saryl-45. Its old key `mp_vsquad_marine` (h_186ff89d: its type in reloaded/dm from #832,
its one type before) now names a copy of that member type (own_types.rs `OLD_KEYS`, `OwnOf::Old`:
the same type but for the key, in reloaded/v_squad, no Medkit), which the NPC menu, the squad menu
and the map editor's NPC tool leave out (`OwnType::listed`, play_testtools.rs `npc_list`), so a map
saved before #843, `BF_TEST_NPC=mp_vsquad_marine` and the V-Squad member's fallback (its class's own
key) still make it.

So 67 types: 14 in reloaded/dm, 52 member types and the one old key's copy. The map editor's NPC list and the test map's NPC menu
list each group under its place ("reloaded/dm", "reloaded/hunter_lodge" ...; play_testtools.rs `npc_list`,
which no longer leaves the tuned types out), each member type with its seat round the radar
(`SLOT_WORDS`) and every one of Reloaded's own with its guns: "Militia (reloaded/ferguson_militias,
left, 80 hp) [Saryl-45]". A preset's member placed from the list is the preset's member: its type carries the
loadout, so the NPC spawns with the preset's gun and hit points.

| Select Character | Key | Name | hp | Slot | Guns |
|---|---|---|---|---|---|
| 20 - 30 | the classes' own (`mp_edward_kingman` h_1b39dea1 ...) | the classes but the V-Squad's Confed Marine (#843) | theirs | home | their own |
| 31 | `mp_feral_meancast` h_117c2935 | Feral Meancast | 75 | 3 | Confed LZR-50 |
| 32 | `mp_lesser_priest` h_f32ff55a | Lesser Priest | 70 | 2 | Psionic Blast (h_0e450a2e) |
| 33 | `mp_seer_slave` h_e1248570 | Seer Slave | 65 | 4 | Psionic Blast (h_e885930e) |
| - | `mp_vsquad_marine` h_186ff89d | Confed Marine (unlisted, #843) | 80 | 1 | the class's Saryl-45 |

**The keys a saved map or the data had stay.** The classes' own keys are now their deathmatch types (a
class placed on main is the same character, hit points and guns; the V-Squad's Confed Marine's its V-Squad
member type's copy, the same character, hit points and guns at the same slot, #843), the Kingman Posse's four
(`<class key>@kingman_posse`) are its member types under the same names, and the tuned members' keys
(`feral meancast@feral_outcast_pack` h_031a81b8, `lesser priest@seer_zealots` h_e3cbf5ae, `seer
slave@seer_zealots` h_1f383b78) are their member types' names. The map editor saves an NPC by its type
key (an `npc` entry's `type`, [editor.md](editor.md)), so a map saved before #832 loads its NPCs as before. The settings and the profiles keep no
character or squad pick.

**In a match.** A Reloaded squad plays its member types (play_bots.rs `team_squad`, `SquadMember::kind`
`MemberKind::Key`), seated at `OWN_PLACES`. A member whose loadout has a gun its body can't hold
(`gun_choice::gun_usable`) keeps its member type, so its seat's slot and skull, and carries the guns of
its fallback in place of the loadout (`SquadMember::fallback`, play_bots.rs `own_team`): a class its
deathmatch type's, a type of the data that type's, a tuned member its deathmatch type's. As on main, a
dropped loadout costs the loadout and nothing else (the test `a_dropped_loadout_keeps_the_seat`). A deathmatch as one of
reloaded/dm loads its base and makes it (`load_match_squads`), and for the three tuned ones, whose
campaign bases carry the enemies' camera, the `dm` types of the same body that give them a player's camera
(`load_camera_donors`, `character_class::camera_donor`: the deathmatch Feral Meancast the dm Feral
Colonist's 3.4 m at 7 degrees, the Lesser Priest the dm Seer Priest's 3.5 m at 3, the Seer Slave the dm
Seer Follower's 4 m at 8, as their squads' member types get them in a squad deathmatch).

**The Medkit.** Each of the game's 20 deathmatch types carries one Medkit beside its ammo (h_192d5337, the
80-point one: `<item count="1" name="h_192d5337"/>` in its `<inventory>`, mp_common's objecttypes-dm.xml
line 44 mp_tex, 105 mp_flint, 164 mp_brutus, 225 mp_hawk, 286 the Confed Marine h_048b8580, 348 the
Militia h_055acb5f, 408 Gunthar Ghent h_1dc1aa6d, 468 McTavish h_1e04e3d4, 529 the Feral Colonist
h_086bd9cc, 588 the Feral Shaman h_f9170e8a, 648 the Feral Outcast h_e3a313c1, 708 the Outcast Shaman
h_e973af9e, 769 the Seer Follower h_ec4569c4, 831 the Seer Priest h_1a552c2a, 893 the Shadoon h_f1dead6f,
957 the Fire Hound h_0c1886c0, 1021 the Shrike Hound h_18ce0512, 1082 the Shrike Soldier h_1afb57b7, 1142
the Shrike Heavy h_1fd6ecfc and 1202 the Hunter Lord h_e49fda49), and none of its squad
deathmatch types carries one (no h_192d5337 in objecttypes-sdm_*.xml). The game's deathmatch characters
start with it: in todo/206-phase take01 at 1.0 s both players' item boxes on mp1 read "Medkit" (red, at
full health, no count under 2), the Seer Priest's and Tex's. So each of reloaded/dm's fourteen carries one
too (own_types.rs `DM_MEDKIT`, `DM_MEDKITS`; the product owner's decision of 2026-12-19) and no member
type does (`OwnType::make` takes away any its base carries), and a deathmatch start puts the controlled
character's type's Medkit in its store (play_inventory.rs `type_medkits`, from `stock` on a map no
placement starts, outside the test map; a match's next round gives it again, play_match.rs
`next_round`). That gives the game's twenty theirs as well, from their own inventory lines above: the
Medkit goes to all 34 deathmatch types (35 until #843) (the product owner's decision of 2026-12-19, after #832's review
pointed out that it changes the game's characters too). On main a deathmatch character started with
Reloaded's own stock alone (three Frags, dropped since by #842: a deathmatch now starts with no
grenade, as the game's), whatever its type carried. The rest of a type's inventory stays
out of the store: the classes' campaign bases carry grenades of their own (the Corporal Stout's 6 Frags,
the Supermutant's 5 Energy grenades, Edward Kingman's 5 Gas), which no deathmatch character of the game
has. A squad deathmatch is as before: its types carry no Medkit. So a deathmatch as a class, or as any
character, plays differently from main's on purpose: it starts with one Medkit beside the three Frags
(a class's from its reloaded/dm type, a game character's from its own dm type); since #842 with the
Medkit alone, the item box showing it first as take01's.

What changed in play against main before #832, each on purpose: a member seated away from its type's
own slot steps and dies with the seat's slot (every member takes its seat's skull and footsteps: the
product owner's decision of 2026-12-19, on #832's review; Skulls above: McTavish at the McTavish Clan's top, Gunthar
Ghent at Ghent's Crew's, the Outcast Shaman at the Feral Outcast Pack's, the Seer Priest at the Seer
Zealots', three of The Red Hand's
and of the Ferguson Militias' four, two of the Feral Colonist Pack's Colonists and of Ghent's Crew's
Terrorists, one Subversive of the McTavish Clan, a Feral Outcast, two of the Hunter Lodge's hounds, the
Shrike Assault Team's leading Heavy and second Soldier), the tuned members have their seat's skull,
Select Character has the three tuned characters, and every deathmatch character, the game's twenty and
Reloaded's fifteen (fourteen since #843), starts with one Medkit (The Medkit, above). The squad deathmatch captures of all thirteen squads
at #832 were frame for frame main's but for the Seer Zealots' health bar (the Seer Slave's 50 hp, the product
owner's, where main had 23).

**Declaring one.** A new preset is an `OwnSquad` in `OWN_SQUADS` and its `ReloadedSquad::Preset` in
`RELOADED_SQUADS` (character_class.rs): that gives it its four member types, its group in the NPC list and
its place in the menus, with no code here (the Hunter Lodge, the Shrike Assault Team and the Seer Zealots
of 2026-12-19 got theirs so). A tuned member's `TunedType::key` is best named `<name>@<library>`, its
member type's name. A member that is a class or a tuned type needs a deathmatch character: a class is in
`DEATHMATCH` already; a new tuned type needs one `TunedDm` entry there (its key `mp_<name>`, the slot its
squad seats it in, its guns). A new deathmatch character alone is one `DEATHMATCH` entry; Select
Character lists it after the others.

## The test map's other types (#180)

The test map's levels (common, e01 for the first mission, mp_common, mp1-mp8, m02_a, m09_a,
sdm_e34) define 55 of the 128 types. The other 73 are each defined only in campaign
archives: the terrorists (chatter-library terrorist_chatter: Red Hand in e05, e13 and the
tutorial; Terrorist in e16, m03_c and m08_a; Subversive in m03_c and m08_a), Edward Kingman
(m03_c), Gunthar Ghent (e16), McTavish (m08_b), the Militia (m03_b), the Supermutants (e23),
the ferals (e06, e10, m01_a/b, m05_*), the Seers and the Shadoon (m02_b/c, m04_a, m05_c/d,
m07_*), the Hunter Lord (m09_c, m14_d), the Fire Hounds, e34's, e40's and m14's Shrikes, the
Shadoon's head (m02_c, no weapon), and the campaign's own copies of the marines, mutants and
Brutus. `Game::load_type_assets` (`src/bf/type_assets.rs`) adds such types from a level
archive without its level:

* only the types not loaded yet (the first loaded wins, FUN_00160da0, as for whole archives);
  `TYPE_ARCHIVES` (play_testmap.rs) lists, for each of the 73, the first archive by name that
  defines it, so each comes from the archive `BF_DUMP_TYPES=all` names: 31 archives;
* the weapon definitions they carry that aren't loaded (and what those fire), the archive's
  effect and decal types (looked up by name: first wins);
* from the objects file only the archetypes and meshes their models and those weapons' reach
  (each kept element's every name reference followed: PARTs, LOD meshes, hardpoints) with the
  collision surfaces those name (the flesh), not the level's geometry; the materials those
  meshes name; textures are found on demand as for anyone (`Game::texture_rgba`);
* their motion sets and chatter files, and the animation and face sets the motion sets name,
  with only the data channels those clips use;
* the archive's sound bank (first wins), and their chatter's lines: those are streamed files of
  the bank (resource-type 1) in the level's language wave bank,
  `data/ml-sounds/<lang>/<level>-<lang>.tgz`, of which only those lines' bytes are kept
  (`SoundBank::subset` / `merge`), so a terrorist says its death line;
* not the placements, items, object types, level file or anything else: the rack, the pickups
  and the object menu don't change;
* not the archive's `.ale` effect library: the demo has one, the first archive's (common's), so
  a campaign weapon's or type's ALE effect that only its level's library holds isn't drawn.

The archives are unpacked and parsed on threads, then added in list order. The 128 types'
`BF_DUMP_TYPES` blocks are the same as with the whole archives (`BF_DUMP_TYPES=all`). On the
test map it's `testmap::load_types`, by `BF_TEST_TYPES` (testtools.md): every type by default,
the terrorists alone, some archives' or none.

## Test hooks

* `BF_DUMP_TYPES=1` (bf_play, with `BF_MAP` or `--test`): every character type of the loaded
  archives, then their placements, the totals and the squad's checks, and exits. Per type: its
  key, archive, name, model (bones, LOD0 vertices, face clips: loaded to check it loads), motion
  set and animation set (clips), face set, flesh, default root-height, portrait and skull (hash or
  `none`), HP, target-type,
  vulnerabilities, shield, damage-multiplier, team, stamina, turn-rate, the ragdoll switch,
  speeds, capsule, height-offset, weapons, decals, death and attached effects, chatter (and
  whether it's loaded), footsteps; then a line per motion type with each MOTION's clips for the
  w1_ stance (script / ready-script, duration, the idles' root-height; `!name` where the set
  lacks it). Per placement: its archive, name, type (`UNRESOLVED` if no loaded type has it),
  resolved team (its own and its type's), position, weapons and drops.
  `BF_DUMP_TYPES=all` loads every archive of `data/` first (about 12 s), for the whole cast.
  `BF_DUMP_TYPES_FAST=1` leaves the models unloaded. Reloaded's deathmatch classes (#394) whose base
  types are loaded follow the totals, with the columns of the sdm types' rule each class and
  squad deathmatch type doesn't satisfy ("Deathmatch classes (#394)" above), then Reloaded's own
  types that aren't classes (#832: the tuned deathmatch characters and the member types, each
  with its base, hit points and slot); the totals line counts the data's types alone. Each type's `camera:` line (#795) gives its walk offset and the
  camera a player of it gets (its own, its character's, its body's or the guess: camera.md).
* `BF_TEST_NPC=<s>,<character>,...` and the N menu take any loaded type (testtools.md): a squad
  name or 0-3, a display name (`shrike soldier`: the first loaded), `name@archive`
  (`shrike soldier@m09_a`) or `name@library` (mp_common's libraries: `shrike
  soldier@sdm_shrike`), a `<base name>` (`mp_brutus`) or `h_xxxxxxxx`. The menu lists them by
  name, where they're defined (`CharacterType::place`: the archive, `mp_common/dm` for
  mp_common's, `reloaded/dm` for a deathmatch character of Reloaded's own and `reloaded/<squad>` for a
  squad's member type, #394, #832) and HP, with a member type's seat after its place and the guns
  each of Reloaded's own carries after the HP ("Militia (reloaded/ferguson_militias, left, 80 hp)
  [Saryl-45]", #832), and the key added to any two that still read the same. On `--test`
  that's every type (128; `BF_TEST_TYPES`, above), each added one by the archive it came from
  (`red hand@e05`; `terrorist@m03_c` is m03_c's first Terrorist, h_11fe9c5e: its two read the
  same but for their key, which picks the other).
* `BF_TEST_TYPES=all|terrorists|none|<archive>,...` (testtools.md): the test map's other types.

## Verified

* **#862** The unit test `the_rebalanced_types_have_their_own_hit_points_in_both_modes` checks the
  constructed deathmatch and squad types. The four required Cargo build and test commands passed
  with no warnings. The 90-frame `e01` comparison against main had zero differences.

* **#843** (the V-Squad's Confed Marine off Select Character and out of reloaded/dm; `BF_MUTE=1
  BF_BACKGROUND=1`, the branch's build of 2026-12-19 against main 1cf5116e's exe):
  * **Select Character** (the join page walked into a deathmatch, `BF_MENU_PRESS="a@0.5;down@1.0;a@1.5;
    a@2.0;a@2.5;a@3.0;a@3.5;a@4.0;a@4.5;left@5.0;left@5.5;...;left@8.0" BF_CAPTURE=<dir> BF_MENU_FRAMES=135`):
    Left from Tex wraps to Seer Slave, then Lesser Priest, Feral Meancast, Private Cogburn, Corporal
    Stout, Sgt. Gonzales and Filthy Mutant (menu frames 62 - 118): no Confed Marine between Filthy Mutant
    and Sgt. Gonzales; the spinner has 34 entries (`the_character_spinner_has_the_games_characters`).
  * **A deathmatch as the moved entries** (the same walk, 1, 2, 3 and 6 Lefts, A, START, mp1,
    `BF_COMBAT_LOG=1`, 20 frames): "character type h_e1248570: Seer Slave (model)" (33), h_f32ff55a Lesser
    Priest (32), h_117c2935 Feral Meancast (31) and h_184cf5ca Sgt. Gonzales (28), each with its own guns
    (Psionic Blast, Psionic Blast, Confed LZR-50 at "99 Regen", L-Shot-75 at 12 / 50) in frame 19.
  * **The V-Squad as main** (`BF_MAP=sdm_e34 BF_MATCH=0.5,-,0,8,5 BF_STATE_LOG=1`, 90 frames):
    `capture_diff.py frames` 0 of 90 differ; `state` only in entity ids; "squad team 1: Confed Marine,
    Sgt. Gonzales, Corporal Stout, Private Cogburn", the marine with the Saryl-45, in both.
  * **The old key** (`--test BF_TEST_NPC="1,mp_vsquad_marine,enemy,dummy,0,6" BF_TOOLS_LOG=1`): "NPC 1:
    enemy Confed Marine (dummy) ... type h_186ff89d", the Saryl-45, on both builds; a map saved on main
    with it (`BF_MAPS_DIR=<scratch> BF_EDITOR_SAVE="2.5,t843 saved on main"`) loads on the branch
    (`BF_EDITOR_LOAD="1.0,t843 saved on main"`): "1 of 1 placed things made", type h_186ff89d, Saryl-45.
    It is now the V-Squad's member type again under the old key, so it carries no Medkit where main's
    reloaded/dm type carried one.
  * **The lists**: "test map: 67 of 67 of Reloaded's own types" on both, "NPC menu: 194 entries" (main
    195); the map editor's NPC tool (`--edit BF_EDITOR_TOOL=0.3,npcs BF_EDITOR_SEARCH=0.6,<text>`, frame
    85): "reloaded/dm" 14 of 213 rows (main 15 of 214, the Confed Marine [Saryl-45] first); "confed
    marine" 9 of 213 (main 10 of 214): the two squads, the data's six and reloaded/v_squad's "Confed
    Marine [Saryl-45] top, 80 hp", no reloaded/dm group.
  * `cargo build --bins` with no warnings; `cargo test --lib` 277 passed (2 ignored), `cargo test --bin
    bf_play` 1645 passed (1 ignored), among them `every_squad_character_has_a_deathmatch_type`,
    `the_v_squads_confed_marine_is_the_games_dm_confed_marine` and the spinner's.
  * **The review round** (after merging main f20db2b0): `cargo test --bin bf_play` 1655 passed (1
    ignored), with `the_npc_list_leaves_out_an_old_keys_copy`. On the test map,
    `BF_TEST_SQUAD_SLOT="1.0,1,mp_vsquad_marine" BF_TEST_SQUAD_PICK="2.0,mp_vsquad_marine,1"` logs
    "squad slot 2 (Flint's place): Confed Marine (reloaded/v_squad, top, 80 hp) [Saryl-45] (h_186ff89d)",
    and the squad menu picks that row. `BF_DUMP_TYPES=all` marks the copy "(old key mp_vsquad_marine: a
    copy of mp_vsquad_marine@v_squad, unlisted)", with no reloaded/dm Confed Marine.

* **#832** (Reloaded's own types: reloaded/dm and reloaded/<squad>; `BF_MUTE=1 BF_BACKGROUND=1`, the
  branch's builds of 2026-12-19, the last after the merge with main af5e5bea):
  * **Play as main** (the last build against main af5e5bea's exe, `capture_diff.py frames` and `state`):
    a squad deathmatch with each of Reloaded's thirteen squads as team 1 against another as team 2
    (`BF_MAP=sdm_e34 BF_MATCH=0.5,-,0,<s>,<t>`, s = 5 - 17, 90 frames): 0 differing frames for twelve; the
    Seer Zealots' (`0,17,10`) differ in every frame only in the HUD's health bar box (x 300 - 411, y 58 -
    116), the controlled Seer Slave's longer bar (the product owner's 50 hp, main's 23). A deathmatch on
    mp1 as each class (the front end's walk, k = 20 - 31 Rights on Select Character, 60 frames): every
    frame both runs have is the same, the LOADING cover's last menu frames varying in number (1 - 17,
    testtools/captures.md). The state logs differ only in entity ids.
  * **The lists** (`--test BF_TOOLS_LOG=1 BF_TESTMAP_LOG=1 BF_TEST_NPC_MENU=1`): "test map: 67 of 67 of
    Reloaded's own types (#394, #832)" and "NPC menu: 195 entries" (main: "16 of 16 deathmatch class types
    (#394)", 144); every key main had is listed; "Feral Meancast (reloaded/dm, 75 hp) [Confed LZR-50]
    (h_117c2935)", "Lesser Priest (reloaded/dm, 70 hp) [Psionic Blast] (h_f32ff55a)", "Seer Slave
    (reloaded/dm, 50 hp) [Psionic Blast] (h_e1248570)", "Lesser Priest (reloaded/seer_zealots, right, 70
    hp) [Psionic Blast] (h_e3cbf5ae)", "Shrike Hound (reloaded/hunter_lodge, bottom, 45 hp) [Breath Attack]
    (h_e6828101)" and the rest of the thirteen squads' fours. The map editor's NPC tool
    (`--edit BF_EDITOR_TOOL=0.3,npcs BF_EDITOR_SEARCH=0.6,reloaded/<squad>`, frame 85): "5 of 214 rows
    match" for each of the three presets of 2026-12-19, the squad's row and its four member types with
    seat, hit points and guns; "15 of 214" for reloaded/dm; the grid (`BF_EDITOR_GRID=0.9,on`) with each
    one's figure.
  * **Spawned** (`--test BF_TEST_NPC=...` by key, `BF_TOOLS_LOG`): the Shrike Assault Team's four with
    the Therm Sweeper, the Rail CLVR, the Rail RVR and the Jax-iR, the Hunter Lord with the PU Cutter, a
    Lodge hound with its Breath Attack, the Seer Zealots' four and the deathmatch Lesser Priest and Seer
    Slave with the Psionic Blast, The Red Hand's left one with the Saryl-45, the Feral Colonist Pack's
    Brutus with the Feral Cutter and the Bower 20, the pack's Feral Meancast with the Sweeper V and the
    deathmatch one with the Confed LZR-50 (each log's "<name> weapons: [...]").
  * **A map saved on main** (main af5e5bea's exe, `--test BF_MAPS_DIR=<scratch> BF_TEST_NPC=...
    BF_EDITOR_SAVE="2.5,t832 saved on main"`, NPCs placed by the keys main had: `mp_edward_kingman`,
    `mp_terrorist`, `mp_supermutant@kingman_posse`, h_031a81b8, h_e3cbf5ae, h_1f383b78, `mp_vsquad_marine`,
    sdm_ferg's McTavish), loaded by both (`BF_EDITOR_LOAD="1.0,t832 saved on main"`): all 8 made, of the
    same types, with the same guns, but for the Feral Outcast Pack's Feral Meancast, whose member type now
    carries the pack's Sweeper V (main's tuned type had e06's Confed LZR-50: a preset's loadout wasn't
    kept by its type before); the frames differ only round its gun.
  * **A deathmatch as the tuned three** (Select Character's 32 - 34 on mp1, values as run for #832; since #843, Sgt. Gonzales on are one lower, `BF_TEST_GOTO=-15,-24,-15,-24
    BF_TEST_SKILL=1.0 BF_TEST_FIRE=1 BF_COMBAT_LOG=1 BF_CAMERA_LOG=1 BF_SKILL_LOG=1`, 90 frames): "camera donor
    h_086bd9cc: Feral Colonist of mp_common's dm (load_camera_donors)" and the Feral Meancast's camera
    [3.4, 7, 0] from it (the Lesser Priest's [3.5, 3, 0] from the dm Seer Priest, the Seer Slave's [4, 8,
    0] from the dm Seer Follower; before `load_camera_donors` the guess, [3.03, 1, 0], [4, 1, 0] and [2.9,
    1, 0]); at 1.07 s the Feral Meancast's skill on ("Tracking" on the HUD) and the two Seers' Phase
    (fading out, to start point 14); the guns firing in the frames: the Confed LZR-50's counter at 99, 95
    and 88 Regen at frames 5, 30 and 60, its shots sparking on the wall, the Lesser Priest's Psionic Blast
    bursting purple on the wall at frames 50 and 89, the Seer Slave's gold at frame 50. Select Character
    on each of the three, its name and select picture: the walk to 34's menu frames 160, 163 and 166.
  * **The Medkit** (the product owner's decision of 2026-12-19; a deathmatch on mp1 as Edward Kingman,
    the Lesser Priest and the game's Tex, Select Character's 20, 33 and 0 (values as run for #832; since #843, Sgt. Gonzales on are one lower), `BF_TEST_GOTO=-15,-24,-15,-24
    BF_TEST_HEALTH=30 BF_TEST_ITEM=Medkit BF_TEST_MEDKIT=2.0 BF_INVENTORY_LOG=1 BF_PICKUP_LOG=1`, 75
    frames): "inventory: Edward Kingman's type carries 1 Medkit (h_192d5337): its store's at a
    deathmatch start (#832)", "grenades [Frag 3], medkits 1 (Medkit) ... the item box shows Medkit", "t=2.00
    uses a medkit: 0 left, health 30/95" and "t=2.07 used a medkit (h_192d5337): health 95/95"; the Lesser
    Priest 30/70 to 70/70 at 2.07 s, Tex 30/70 to 70/70 at 2.20 s. In Kingman's and the Lesser Priest's frames the item box shows the
    Medkit's icon and "Medkit" with no count (frame 10, the health bar short), then "NEW Frag 3" with the
    bar full (frame 31) and "Frag 3" (frame 60). Against main af5e5bea with no item hooks: the deathmatch
    as Kingman (60 frames) every common frame the same and the state only in entity ids; the squad
    deathmatches `0,13,6` the same frame for frame and `0,17,10` as above (the health bar alone); the
    deathmatch as Tex (60 frames) two pixels one level apart (frame 36 at (830, 30), frame 47 at (879,
    31), dark scene pixels at the top, not the HUD), the same on a rerun of both builds and with the
    Medkit emptied (`BF_TEST_INV=Medkit:0`, whose frames are this build's without it to the pixel), so
    from the branch's other changes, not the Medkit (not traced further). The game's take01 at 1.0 s
    (todo/206-phase) has both item boxes reading "Medkit": the game's deathmatch characters start
    with it and no grenade, where Reloaded's start with the three Frags of its own stock first in the
    box (not in this ticket: #842 dropped them).
  * **The review's findings** (#832's review of 9d68f4c8): a member whose loadout can't be held keeps
    its member type and seat and carries its fallback's guns (`a_dropped_loadout_keeps_the_seat`; with
    the shipped data no loadout is dropped). The build with the findings against the build before them
    (`BF_MAP=sdm_e34 BF_MATCH=0.5,-,0,9,14` and `0,17,10`, 90 frames, and the deathmatch as Kingman, 60
    frames): every common frame the same, the "squad team" lines the same ("squad team 1: McTavish [Rail
    RVR], Terrorist [Confed LZR-23], Subversive [MK-ASLT], Subversive [Jax-iR]"), the state logs the same
    but for entity ids; the Lesser Priest's Medkit used as above.
  * `cargo build --bins` with no warnings; `cargo test --lib` 276 passed (2 ignored), `cargo test --bin
    bf_play` 1631 passed (1 ignored), among them `every_squad_character_has_a_deathmatch_type`,
    `the_deathmatch_seers_are_the_seer_zealots_tunings_with_their_own_guns`,
    `a_camera_donor_is_a_player_type_of_the_same_character_or_body`, the Select Character list's,
    `each_deathmatch_type_carries_one_medkit_and_each_member_type_none`, `a_deathmatch_type_brings_its_medkit`
    and `a_dropped_loadout_keeps_the_seat`.
  * Not checked: footsteps and sounds (`BF_MUTE`), a member's skull after death in a capture, the new
    types on a campaign map.

* **#795** (Reloaded's own squads' pictures and cameras; BF_CAPTURE, `BF_MUTE=1 BF_BACKGROUND=1`,
  this build against main f15043e and 99ee79d): SELECT SQUAD with each of the fifteen squads on Team 1
  (`BF_MENU_SCREEN=teams BF_MENU_PICK=1 BF_MENU_SQUAD=<0-14> BF_MENU_SHOT=<png> BF_MENU_SHOT_FRAME=240`):
  every squad has its picture and every name fits between the spinner's arrows; the join page's Select
  Character (`BF_MENU_SCREEN=members BF_MENU_PICK=1 BF_MENU_SQUAD=<n> BF_MENU_PRESS="a@5;a@6"`) shows
  the Terrorist Cell's, the McTavish Clan's and the Feral Outcast Pack's members' select pictures over
  their squad's (none on main for the Cell); the HUD of a squad deathmatch as each of Reloaded's ten
  (`BF_MAP=sdm_e34 BF_MATCH=0.5,-,0,<5-14>,0`, 30 frames) has a portrait in all four places, no "?";
  the camera checks are camera.md's. Matches of the game's squads and of the class squads
  (`BF_MATCH=0.5,-,0,0,1`, `0,5,7`, `0,8,6`, 45 frames) are identical to main f15043e's frame for frame,
  and after the merge with main 7ac89e3 (#787) `0,0,1` and `0,5,7` to 7ac89e3's.
  The library tests `each_class_has_a_select_picture`, `every_reloaded_squad_has_a_picture`,
  `a_group_picture_stands_the_four_in_a_row`, `the_red_hand_picture_recolours_the_terrorists_armour`,
  `reloaded_squads_are_the_class_squads_then_the_presets` and
  `a_player_camera_comes_from_the_type_its_character_its_body_or_a_guess`.
  * **The Red Hand's picture redone** (the product owner's review: "The red hand is fully red?"): the
    Red Hand and the Terrorist rendered from four sides in Reloaded (sdm_e34, `BF_TEST_GOTO` standing
    still, `BF_TEST_SQUAD_SLOT="0.3,me,mp_red_hand"` and `mp_terrorist`, `BF_CAMERA_DISTANCE=2.6`,
    `BF_VIEW_YAW=0`, `1.5708`, `3.1416`, `4.7124`, 30 frames each) show one mesh, the Red Hand's armour
    red-brown with brass trim and a brass chest, the helmet's visor, under-suit, gloves and boots
    black on both; e13's fire-team takes (todo/234-npc-squads take08 and take09, 18 - 25 m in lava
    light) show the same red-brown and tan. The new picture beside the old and those renders, and on
    SELECT SQUAD as the Terrorist Cell's third member and The Red Hand's four
    (`BF_MENU_SCREEN=teams BF_MENU_PICK=1 BF_MENU_SQUAD=5` and `10`) and on the join page's Select
    Character (`BF_MENU_SCREEN=members BF_MENU_PICK=1 BF_MENU_SQUAD=10 BF_MENU_PRESS="a@5;a@6"`):
    dark helmet, brass chest, red shoulder pads with their brass emblem and edges, red forearms and legs
    with brass knee pads and trim, dark boots, where the old one was red from the helmet to the boots.
  * **The map editor's squad list** (`--edit BF_EDITOR_TOOL=0.5,squad`, after the merge with main
    7ac89e3): all sixteen predefined squads (the campaign squad, the game's five and Reloaded's ten)
    have their picture, in the list (scrolled four lines, `BF_EDITOR_SCROLL=2.0,4`, frame 44: the
    sixteenth, the Feral Colonist Pack, is under the panel's edge before) and in the grid
    (`BF_EDITOR_GRID=1.0,on BF_EDITOR_SCROLL="2.5,2;4.0,2;5.5,2;7.0,2;8.5,2"`, 150 frames: the last
    seven, V-Squad, McTavish Clan, The Red Hand, Ferguson Militias, Ghent's Crew, Feral Outcast Pack
    and Feral Colonist Pack, on frame 95), The Red Hand's with the redone pictures.
* **The changes of 2026-12-17** (the product owner's request; `--test`, logs only, the frames
  weren't looked at):
  * **The place prefix `reloaded`** (`CLASS_ARCHIVE`, in place of `demo`): `BF_DUMP_TYPES=1` on
    `--test` lists the twelve class types of that time as `[reloaded/terrorist_cell]` (Kingman, Subversive, Red
    Hand, Terrorist), `[reloaded/mutant_horde]` (Supermutant, Molotov Mutant, Ugly Mutant, Filthy
    Mutant) and `[reloaded/kingman_posse]` (Kingman, Supermutant, Ugly Mutant, Subversive), "12 of
    12 deathmatch class types"; with the V-Squad's four (2026-12-17) it is sixteen: `[reloaded/v_squad]`
    (Confed Marine, Sgt. Gonzales, Corporal Stout, Private Cogburn), "16 of 16" (see below). The map editor's NPC list (`--edit BF_EDITOR_TOOL="0.5,npcs"
    BF_TOOLS_LOG=1`): "Edward Kingman (reloaded/kingman_posse, 95 hp) (h_f8e83106)", "Terrorist
    (reloaded/terrorist_cell, 50 hp) (h_03589fbb)" and the other ten class rows, the three squads
    "Terrorist Cell (reloaded/terrorist_cell): 0 Red Hand h_ebefd26c, 1 Terrorist h_03589fbb, 2
    Subversive h_1f330430, 3 Edward Kingman h_1b39dea1" and the Posse's and Horde's, no "demo/" in
    either list. The unit test `the_classes_whose_bases_are_loaded_are_added_once_after_the_data`
    checks that `Game::find_character_type("edward kingman@reloaded")` finds the class.
  * **The Terrorist's MK-ASLT** (`mp_terrorist`, in place of the Ion Beamer; the Red Hand's
    Saryl-45 unchanged): `BF_TEST_SQUAD_SLOT="0.3,me,mp_terrorist" BF_WEAPON_LOG=1` logs "Terrorist
    weapons: [\"MK-ASLT (class 1, stance w1) held by bone 0fb0fa10\"]". The unit test
    `the_armed_classes_carry_their_gun_in_place_of_the_base_types` checks the type's weapons
    `[MK-ASLT]` (h_0c3db625) and its items' High ROF Ammo h_02735ad0 120 (in place of the base's
    Confed LZR-23 and of the Ion Beamer and 100 Energy Ammo it had). The ammo item's count wasn't
    seen in a live log (the test map's stock sets the reserve).
  * **The V-Squad's guns** (`mp_sgt_gonzales`, `mp_corporal_stout`, `mp_private_cogburn`, in place of
    the campaign type's Confed LZR-23; the Confed Marine's Saryl-45 unchanged; the product owner's
    request of 2026-12-17): on `--test BF_TOOLS_LOG=1 BF_TEST_SQUAD_PRESET="0.5,v_squad"` the
    report lists "gun: guess (the L-Shot-75 h_f14691fc and 25 11mm Ammo h_12302d03, ...)", "... the
    MK-ASLT h_0c3db625 and 120 High ROF Ammo h_02735ad0 ..." and "... the Jax-iR h_fa1e9bc8 and 100
    Sonic Ammo h_ef0c4c1e ..." for Gonzales, Stout and Cogburn, their items "[2 x h_060f95f7, 25 x
    h_12302d03]", "[6 x h_060f95f7, 120 x h_02735ad0]" and "[2 x h_060f95f7, 100 x h_ef0c4c1e]",
    and the guns logged "Corporal Stout weapons: [\"MK-ASLT (class 1, stance w1) held by bone
    0fb0fa10\"]", "Sgt. Gonzales weapons: [\"L-Shot-75 ...\"]", "Private Cogburn weapons: [\"Jax-iR
    ...\"]". The unit test `the_armed_classes_carry_their_gun_in_place_of_the_base_types` now covers
    the three marines (their `guns` and `ammo`), and
    `the_v_squad_classes_keep_the_marines_data_and_take_the_free_top_place` checks each one's gun,
    ammo item and kept frag grenades. In matches (`BF_COMBAT_LOG=1`) the three guns load on the sdm
    maps' data (sdm_e34, sdm_e40, sdm_m07: "L-Shot-75", "MK-ASLT", "Jax-iR" held); on sdm_e01, whose
    data has no L-Shot-75, `load_match_squads` loads it from sdm_e40 ("squads: class gun h_f14691fc
    loaded from sdm_e40"; `GUN_ARCHIVES`, `Game::load_weapon_assets`), the same pass giving the
    Filthy Mutant its Jax-iP on sdm_e34 ("squads: class gun h_fc8af8aa loaded from e23", "Filthy
    Mutant weapons: [\"Jax-iP ...\"]").

* #180 (testtools.md, "Every character type"): on `--test`, `BF_DUMP_TYPES=1` gives "128
  character types (0 models not loaded, 0 without a motion set, 0 without clips; 30 MOTION
  clips missing), 22 motion sets", and each type's block is the same as `BF_DUMP_TYPES=all`'s;
  with `BF_TEST_TYPES=none` the dumps on `--test` and with `all` are the same as before the
  change. Terrorists, bosses, ferals, Seers, the Hunter Lord and a Fire Hound spawned with
  `fight`: each with its own model and gun, firing, hit, dying with its death line.

* `BF_DUMP_TYPES=all` (BF_MAP=sdm_e34): "128 character types (0 models not loaded, 0 without a
  motion set, 0 without clips; 30 MOTION clips missing), 22 motion sets, 542 placements (0
  unresolved, 30 with their own team)", the four squad members "by type == by name". Against
  the leads, field by field: the speeds (Brutus 3.5 4.55 7.8 8.7, lf 0 2.16 4.70 7.11, hound 0
  2 5.5 11.42), the stun and knockdown pairs (lf 1.20 / 1.33 and 2.30 / 2.00 s), the capsules
  (lf 0.35 x 1.9, hf 0.45 x 2.0, the hound's 0.5 x 1.4 with its offset 0 0 -0.2), the idles'
  root-heights, the shields (six energy, six stamina with their max-stamina 25-45), the 0.62
  and 1.8 multipliers, the death effects, the Shadoon head's height-offset -2.3, the hounds'
  attached effect, the flesh counts above; every face set and chatter library the types name
  is loaded.
* `BF_DUMP_TYPES=1` on e01: the squad's type data equals the name-keyed tables'; on sdm_e34
  every field but the damage-multiplier (the sdm_bf override above).
* In play (`--test BF_TEST_GOTO=6,30,6,30 BF_TEST_FREECAM=0.3,6,2.4,25,0,-5
  BF_TEST_NPC="0.5,flint,enemy,dummy,0,14;0.5,shrike soldier@m09_a,enemy,dummy,2,14;0.5,shrike
  heavy@m09_a,enemy,dummy,4,14;0.5,shrike hound@m09_a,enemy,dummy,6,14;0.5,lesser
  priest,enemy,dummy,8,14;0.5,filthy mutant,enemy,dummy,10,14;0.5,feral
  outcast,enemy,dummy,12,14"`): each stands in its own idle with its own model, skin and gun
  beside an NPC Flint (types h_fcec1024, h_f678d520, h_ffdca587, h_e95d12ff, h_0c5aff87,
  h_e3a313c1; flesh 23, 23, 23, 25, 22, 21 logged at spawn). A closer look
  (`BF_TEST_FREECAM=0.3,3,1.6,19.5,0,-4`, m09_a's Soldier and Heavy and the deathmatch ones,
  `shrike soldier` and `shrike heavy`): on their digitigrade legs, with their guns. Next to
  #35 take04's e34 Shrike Heavy (small, at night) the model and its red markings are the
  same; its glow lines aren't drawn (below). The hound is lowered only 0.29 m: `sole_lift`
  stops at 0.3 m and its pelvis is 0.4 m over its paws (#130's ground height).
* The squad unchanged, against main's build (the same hooks, captures at 15 fps compared frame
  by frame, with a second run of main as the run-to-run noise): Brutus killing Flint on the test
  map (her grey sparks, splats and pool h_0d7a5245, her chip; flesh 24 now read from her parts)
  and Tex (red, Hawk taking his chip); the player's death, the death camera and the hand-over on
  sdm_e34; a hand-over by `BF_TEST_SELECT`; a Frag; fire and a scenery hit; the test map's NPC
  fight (testtools.md's run). Every frame and the combat, pickup, grenade and scenery logs are
  the same as main's but for the first frames after a map loads, which differ between runs of
  either build (when its scenery reaches the screen), and the NPC lines, which now name the
  type. Again after #127's merge (main 9a2ac43): sdm_e34's `BF_AUTOPILOT=1` (300 frames), the
  death and hand-over (100 frames) and Tex's and Hawk's skill overlays (`--test
  BF_TEST_SKILL=1.0,4.0`, 90 frames: every frame the same as main's; the overlays are now read
  from the parsed motion sets).
* The damage by type (`BF_COMBAT_LOG`, #127's recipes in play.md § Damage): the squad's numbers
  are main's line for line (take03, takes 04 / 05's LZR-50 and Jax-iC, take27, take28, #115),
  but for an NPC shooter's name (`brutus (NPC 1)` where main printed `NPC 1`). A Shrike Heavy
  dummy in the NPC Tex's place (`shrike heavy@m09_a`, 139 HP) takes its own: take03's missile
  131.07 at its Bip01 L Thigh (x1), then the blast's share 59.79, which kills it; the Jax-iC
  30.73 and 34.79 (the calves' x0.5 and its SONIC x2: the takes' 30.1-35.2); the LZR-50
  2.48-5.22 (LASER x1). ms_hf's hit list is ms_tex's, so for a list of its own: the test map's
  Feral Outcast (ms_feral_colonist, the head x3) under the LZR-50 at head height (takes 04 / 05's
  recipe with `BF_CAMERA_PITCH=-0.035`) takes `Bip01 Head 3`, where an NPC Tex takes `Bip01 Head
  5` (`-0.02`).
* The ready slots (`Motion::clip`): with the script's fallback the dump's totals are unchanged
  (the 30 missing clips are the data's); the slots it fills now show their script's clip on both
  sides, e.g. the Shrike Soldier's stand2crouch and the hounds' gas attacks.
* **Reloaded's three more squads** (2026-12-19): the Hunter Lodge, the Shrike Assault Team and the
  Seer Zealots are in `RELOADED_SQUADS` after the Feral Colonist Pack;
  `every_reloaded_squad_has_a_picture`, `reloaded_squads_are_the_class_squads_then_the_presets` and
  `the_own_squads_seat_their_members_by_their_places` pass, and the Seer Zealots' tuned types have
  the Phase and their own faces
  (`the_seer_zealots_lesser_priest_and_seer_slave_carry_the_phase_and_their_own_faces`,
  `the_seer_zealots_faces_are_cut_from_the_cut_select_pictures_heads`); in the game the covers, HUD
  portraits, the Phase in a squad deathmatch and the editor's lists were checked as
  [testtools/verified.md](testtools/verified.md) gives them: the Hunter Lodge's, the Shrike Assault
  Team's and the Seer Zealots' group pictures on SELECT SQUAD (squad places 15, 16 and 17) and in
  the editor's squad list and grid, the four Seer portraits on the radar, the Phase on both tuned
  types (stamina 100 -> 68.00), and the dump of the tuned types (`BF_DUMP_TYPES`) with the data's
  own unchanged.

## Not done

* The glow of the h_1df292a1 skins on characters (the Shrikes', the hounds', Brutus's one such
  material): drawn for level objects only (`level_scene.rs`), not by `scene::material`: #173.
* The per-type capsule for shots and collision: #173.
* The per-type ground height (root-height), the ragdoll switch and death effects in play, the
  other species' blood bundles, and every species' reactions and chatter checked against their
  own footage: the species tickets (#130-#134; the Shrikes' are #129's, enemies.md).
* Spawning placements (#102), and placements' teams, AI and inventories in play.
* Reloaded's own characters in the other modes' bot squads (#832): since #852 a deathmatch's bots
  play the game's twenty dm characters and then reloaded/dm's fourteen (play_bots.rs
  `bot_characters`, the product owner's decision of 2026-12-19; menu.md's deathmatch characters),
  but the bot squads of the other modes still play the campaign squad's slot types (play_bots.rs
  `spawn`).
* The map editor's list labels cut a long name and gun short with "..." ("Shrike Hound
  [Breath..."; a grid tile's whole name is in the status bar on hover, editor.md).
