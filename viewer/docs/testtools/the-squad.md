*Part of [testtools/](README.md), the former page `testtools.md`.*

* **The squad** (`play_testsquad.rs`, #302; the product owner's choices, not the game's: its squad
  is always Brutus, Flint, Hawk and Tex, each in its own place):
  * `BF_CHARACTER` (play.rs `start_character`, #330) picks that character, on the test map and on
    every level: a squad name (`brutus`, `flint`, `hawk`, `tex`, any case) or its slot number
    (0-3: Brutus, Flint, Hawk, Tex); Tex when unset or when the value is neither (the demo says so
    on stderr). Before #330 only the numbers parsed, so a name silently gave Tex. Checked on the
    test map (`--test BF_TOOLS_LOG=1`, the "squad at the start" line) for `flint`, `1`, `Hawk`,
    `brutus`, `tex` and `0`.
  * The test map starts with the player's character alone (Tex, or `BF_CHARACTER`'s), its
    other three slots empty, on every start of the flat floor (`--test`, `--edit`, a level
    switch back to it). Any other map keeps its own squad (the four, or a level's squad spawns),
    and so does a session started on a level (`--test BF_MAP=<level>`).
  * A slot is one of the squad's four places (`Player::character`): its portrait's place round
    the radar (Brutus's bottom, Flint's right, Hawk's left, Tex's top), its health channel, its
    speech icon and the key (1-4) that takes control of it. The menu fills it with any type, as
    a real squad member, not an NPC: it gets a formation place (FORMATION by its place in
    `Squad`, where the members come before the NPCs: where it's put, the follow being the game's
    since #331, [squad.md](../squad/the-follow.md) "The follow") and the squad AI, control passes to it (1-4,
    `BF_TEST_SELECT`, the death camera's hand-over: the first living member in `Squad`'s order),
    the HUD shows it, it takes the squad's pickups and memory chips and drops a chip when it
    dies, and the controls panel names it. A new member appears at half its formation place's
    spacing round the leader, facing the leader's way; one replaced keeps the old one's place
    (a dead one's where it stood), facing its way.
  * **A slot's gun** (#629, play_gun_choice.rs; the demo's, not the game's: a squad mate changes gun
    only by picking one up): the squad tool's last button "Gun: ..." (edit mode's browser) opens the gun list
    for the slot picked, and `BF_TEST_NPC_WEAPON=<s>,<brutus|flint|hawk|tex|me>,<weapon>` does it for a
    script ([npcs.md](npcs.md) "Any gun"). The member of the slot in the world, if there is one, is
    changed in place (the gun in its hand replaced, its clip full; one in the middle of a weapon swap or a
    pickup's grab gets it when that ends, as a swap's own grab would put the new gun away); a gun that can't
    be built (a model that doesn't load, a grenade or a natural weapon) is refused whole, so the slot keeps
    what it had and the corner says why, and a dead member's line says it is dead while the slot's choice
    still dresses its replacement. The tool's wheel and Delete are the gun list's while it is open, not the
    slot's. The choice is kept per slot (`Guns::squad`)
    and **dresses every fresh member of the slot**: the squad F5 makes (play_editor.rs `fresh_squad`), a
    campaign map's respawn, the flat floor's, and a type the squad menu puts in the slot in play, in the first
    slot of its inventory. The ammo is the squad's reserve of that ammo type (full stacks on the flat floor,
    only what the squad carries on a campaign map). Reloaded's own nine put a squad's loadout in place of
    their members' type's own guns beside it (`Guns::squad_guns`, below).
  * Its data is its type's (play.rs `Player::data_slot`; the main game's squad members are their
    slots' types, so nothing changes there): a squad type in another's place is still itself
    (its skill, voice lines, camera, scope, Brutus not kneeling, its own face on the HUD at that
    place). Any other type is "a type of its own", as an NPC of it: its model, clips, HP, weapons,
    flesh, decals and damage are its type's; its behaviour is play_enemies.rs's (its hit
    reactions by its personality while the AI drives it, none while a player controls it: the
    controlled character's brain is off, FUN_00129530 with char+0x834 bit 3, and the brain's
    CBT_DAMAGED case tests it first, 0x3e528, #200; its stamina shield, refilled for the
    controlled one too, its
    ragdoll, its death line), it has no skill (V says "<name> has no special skill") but the
    Orbital Beam of the types that carry it (#200: the Confed Marine, the campaign's Confed allies, and
    the demo's Red Hand and Subversive classes, #407), the Militia's Air
    Strike (#203: [skills/air-strike.md](../skills/air-strike.md)), Gunthar Ghent's Cloak (#205: Gunthar
    Ghent himself and the demo's Terrorist class, [skills/ghents-cloak.md](../skills/ghents-cloak.md)) and Tex's Berserker on the demo's Kingman
    class (#407; [skills/other-characters-skills.md](../skills/other-characters-skills.md)), whose stamina its
    skill then refills, not the enemies' refill, and says its
    type's chatter lines (#357: as a member of the squad every line it's asked, the order line,
    the hand-over's, the hurt, kill and death lines, from its type's `chatter-library`; as an NPC
    its hurt lines and death cry only), and its follow camera's boom is its type's
    camera block (`CharacterType::camera`, FUN_0012eca0: sdm_shrike's Shrike Heavy 3.2 m at 1
    degree, its Hunter Lord 4 m at 5, the campaign's Shrikes 1.55 m at 10, so close that the
    body turns see-through with the camera's fade). Its portrait is its type's
    (`CharacterType::portrait`, h_f9d94425: the
    deathmatch types and some of the militia have one, common's textures), else a "?" in pale
    blue; its skull its type's (h_00c51907, #342), and none (a dead one's place goes blank, as the game's
    widget hides itself) where the type has none: the tutorial's marines, which have a portrait.
  * An empty slot shows no face, command tab or channel fill, on the test map and on any
    level alike (#303: the main game's rule for a slot with no member in the world, play.md
    "Radar", "The portraits"; before it the test map's alone); its channel's frame outline is
    drawn all the same, as the game's channel draw does (#354). A dead member keeps its skull, drawn in the same 32 x 32 box as every portrait (play.md, "The portrait box and the skulls").
  * **Dying alone** on the test map respawns the player (`testsquad::respawn`; the product owner's
    rule for the test map, not the game's, where a lone death ends the mission): with nobody to
    hand over to (no living squad member in the world, no hand-over under way), RESPAWN_TIME (4
    s, the death camera's time to its hand-over) after the death it comes back where it stood
    when it died (dead in the void, past a created map's edge, in a hole in the map editor's ground or
    deep under that ground round one, on the ground beside it: play_editor_edge.rs `out_of_void`,
    editor.md "The edge of a created map" and "Cut and Fill"; #674, #692),
    facing its way, a fresh one of its type (the menu's own-slot change: its body
    taken away, its view, the hooks' clock and the squad's inventory kept; the guns, blood and
    memory chip it left stay), and "Respawned" shows. The dead character's own clock stops, so
    the wait counts the hooks' clock on: hooks due during it or after run on time. On the
    test map's floor it is the player alone; on a campaign mission a test session loads (the map
    editor's, #615) the whole squad dead makes a fresh squad as F5 does, at the level's start, dressed
    from the level's squad spawns (editor.md, "The squad's death never ends the level in the editor"),
    led by a slot of the squad's own (never that of a marine who died last), the level characters that
    joined the squad (#265: the tutorial's marines) left where they fell like the NPCs;
    a deathmatch level a test session loads keeps its own rule (the camera goes on circling the body).
    Never for the editor's stand-in. `BF_TOOLS_LOG` prints "t 5.13: tex died alone:
    respawned after 4 s at [-0.00, -1.05, 8.00], its heading -0 deg". Respawned beside the memory
    chip it dropped (0.5 m ahead), it takes it at once.
  * The controlled character's slot changes its type in place: a fresh character of the new
    type where it stood, facing its way, with its view (the aim, the follow camera easing to the
    new boom), the hooks' clock, the help panel and the squad's inventory (its grenades refilled
    to the start's as its body is made, as at a respawn). A dead one comes back alive. It can't be
    emptied. Any other change makes a fresh character too: full health, its type's guns.
  * Removing or adding a member moves `Squad`'s places, so the shots on their way are dropped
    (`AiHits`, as the NPC tool's removal does). In deathmatch (an arena, `BF_NO_SQUAD`) the map is
    played alone: the menu changes only the player's type, and refuses a member ("No squad here:
    the map is played alone"), in the editor's edit mode too.
  * **The predefined squads** (#339; `testsquad::presets`; the product owner's request, the data the
    game's): the first six rows of the menu's list (the four class squads of #365 and #394 and Reloaded's own nine of 2026-12-18 and 2026-12-19 add thirteen after them, below: nineteen rows). The campaign squad (the demo's name for it:
    common's Brutus, Flint, Hawk and Tex, each in its own place), then the five squads squad
    deathmatch offers, from game-options' character list h_f5a42d61: its `<squad name image
    h_fed0689a library-name>` entries (`Game::option_squads`; the parser FUN_00198d50), in the
    file's order and by the game's own names (its string table). Each member is one of the list's
    `<character>`s (`archetype-name`, the deathmatch library's type, e.g. `mp_tex`), whose
    h_fa8c572a names its type in the squad's own library (`GameCharacter::squad_type`: `mp_tex` is
    sdm_bf's Tex h_fa6ca831). That holds for all 20 characters (checked against the objecttypes:
    the two types have the same motion set, HUD slot and hit points; the Flint place's McTavish's
    portrait texture differs), and each library `mp_common/objecttypes-sdm_*.xmb` holds exactly the
    four types its squad's members name; a match loads the squad's library (FUN_000d5f60). **The
    place** each takes is its type's h_072ab4af, the HUD slot (FUN_000c84e0, FUN_000c7cf0: 1 Tex's
    place at the top of the radar, 2 Flint's at the right, 3 Brutus's at the bottom, 4 Hawk's at the
    left; the d-pad and the Squad Command menu go by it, [squad.md](../squad/README.md)): each squad's four
    members have the four slots once each. The file's member order isn't the place order (Brute
    Force lists Tex, Brutus, Hawk, Flint; Seer Coven the Fire Hound, Priest, Follower, Shadoon).

    | Squad (library) | Brutus's place | Flint's place | Hawk's place | Tex's place |
    |---|---|---|---|---|
    | Campaign squad (common) | Brutus | Flint | Hawk | Tex |
    | Brute Force (mp_common/sdm_bf) | Brutus (75 hp) | Flint (55) | Hawk (50) | Tex (70) |
    | Feral Hunting Pack (sdm_feral) | Feral Shaman (70) | Feral Outcast (75) | Outcast Shaman (70) | Feral Colonist (75) |
    | Shrike Raiders (sdm_shrike) | Shrike Soldier (50) | Shrike Heavy (55) | Shrike Hound (45) | Hunter Lord (80) |
    | Seer Coven (sdm_seers) | Seer Follower (75) | Seer Priest (85) | Fire Hound (45) | Shadoon (95) |
    | Ferguson Platoon (sdm_ferg) | Confed Marine (80) | McTavish (80) | Gunthar Ghent (80) | Militia (80) |

    (The string table has a sixth name beside them, h_0f3ad7a9 "Kingman Posse": no `<squad>` entry,
    library or type goes with it, so the game never offers it; the demo's own squad below takes the
    name.)

    **The four class squads** (#365's request, given deathmatch classes by #394, a third squad by the
    product owner's additions and the fourth, the V-Squad, by the product owner's request of
    2026-12-17; Reloaded's own: the data has no such squads, `character_class::SQUADS`) follow the
    five, in the same four places and the same path. Each member is a **deathmatch class**
    ([character-types.md](../character-types.md) "Deathmatch classes (#394)"): the campaign type of
    the character with the rule of the five squads' types applied (hit points by tier,
    damage-multiplier 1, the player flag, no vulnerabilities, radar-range 60, kill reward 0, a HUD
    slot with its skull and its footsteps, the cut face where the data has one; the V-Squad's Confed
    Marine starts from the Ferguson Platoon's deathmatch type, sdm_ferg's h_fe5ef6c4), each seat a
    member type of its own in the place "reloaded/terrorist_cell", "reloaded/kingman_posse",
    "reloaded/mutant_horde" or "reloaded/v_squad" (`mp_supermutant@mutant_horde`; #832, own_types.rs:
    the class's own key, `mp_supermutant`, is its deathmatch type, in "reloaded/dm"). Each sits in the
    place its **seat** names (`character_class::Seat`: the squad's, not the class's: the Supermutant is
    at the right of both the Mutant Horde and the Kingman Posse), which is its member type's HUD slot as
    the real squads' members' is (`seat`), so its skull and footsteps follow the seat
    (`mp_supermutant@kingman_posse`). The boss is at the top, Tex's place (the Mutant Horde's
    top is the Molotov Mutant, #401; the V-Squad's top is the Confed Marine), so the player, who starts
    as Tex, becomes the boss, in the Horde the Molotov Mutant, or in the V-Squad the Confed Marine:

    | Squad (hook names) | Brutus's place (3) | Flint's place (2) | Hawk's place (4) | Tex's place (1) |
    |---|---|---|---|---|
    | Terrorist Cell (`terrorist_cell`, `cell`, `kingman`) | Red Hand (75 hp, the demo's red face) | Terrorist (65) | Subversive (70) | Edward Kingman (95) |
    | Kingman Posse (`kingman_posse`, `posse`) | Ugly Mutant (75) | Supermutant (95) | Subversive (70) | Edward Kingman (95) |
    | Mutant Horde (`mutant_horde`, `monsters`) | Ugly Mutant (75) | Supermutant (95) | Filthy Mutant (70) | Molotov Mutant (65) |
    | V-Squad (`v_squad`, `vsquad`, `v squad`) | Corporal Stout (90 hp) | Sgt. Gonzales (90) | Private Cogburn (90) | Confed Marine (80) |

    * **The names.** The menu lists them after the five, in that order (rows 6, 7, 8 and 9; the
      campaign squad is 0). "Kingman Posse" is the data's cut squad name, read from the string table
      (h_0f3ad7a9); "Terrorist Cell" and "Mutant Horde" are Reloaded's own (the product owner's
      choices of 2026-11-07, the Horde in the real squads' faction + group-noun style; the briefings
      call them "Mutants"), and "V-Squad" is Reloaded's own too (the product owner's name of
      2026-12-17: the data has no such squad or name, only the campaign's V-squad marines). #365 called
      the first two Kingman's squad and Monsters: those names and the hook words `kingman` and
      `monsters` still pick the Cell and the Horde (`Preset::aliases`), so the recipes that name them
      keep working; `kingman` is the Cell's, the Posse is `posse` or `kingman posse`; the V-Squad is
      `v_squad`, `v-squad`, `vsquad` or `v squad`.
    * **The Terrorist Cell's and the Mutant Horde's rosters** are #365's (the product owner's). The
      request's "Subservient" is the data's **Subversive** (the third terrorist type, its name the
      string table's; there is no Subservient). Kingman, the Terrorist and the Subversive start from
      m03_c's types, Kingman's own level; the Red Hand from e05's (the data has Red Hands in e05, e13
      with 128 hp and the tutorial with 23): a guess, the one whose 31 hp sits beside the other two's.
      m03_c holds two copies of each of Kingman, the Terrorist and the Subversive that read the same,
      the first of each is taken. The data has **three mutant variants** besides the Supermutant:
      Filthy, Molotov and Ugly; all three are in the Horde, from e23, the Supermutant's own level. Their
      places are the rule's (the product owner's choice): the heavy fighter at the bottom (the Ugly), the
      lightest member at the left (the Filthy). **The top and right are the product owner's (#401, demo-own,
      a guess)**: the Molotov Mutant at the top (slot 1) and the Supermutant at the right (slot 2), because the
      Supermutant's portrait fits a side slot; #394 had the boss at the top and the Molotov at the right. Their
      home slots follow the seats (`mp_supermutant` is slot 2, `mp_mutant_molotov` slot 1; the Posse's
      Supermutant, also at slot 2, is still its own type `mp_supermutant@kingman_posse`). #365 had the Terrorist at the right and the Subversive
      at the left, the Filthy Mutant at the bottom and the Ugly Mutant at the left; the classes swap each
      pair. **The two troopers' seats are the product owner's (#400, demo-own, a guess)**: #394 had the
      Subversive at the right (Flint's, slot 2) and the Terrorist at the left (Hawk's, slot 4); the Cell now
      has the **Terrorist at the right (slot 2) and the Subversive at the left (slot 4)**. A class's home
      seat sets its type's slot, skull and footsteps, so the Terrorist's home slot is 2 and the
      Subversive's 4.
    * **The Kingman Posse** is the cut squad of the data, matched to its group picture h_19f9d1f0 of the
      front end's `splash_screen` library (a black-armoured trooper with a rifle, the Supermutant, a
      crouching pink mutant and Kingman in his grey suit): Kingman at the top (slot 1), the Supermutant at
      the right (slot 2), the **Ugly Mutant** at the bottom (slot 3) and the **Subversive** at the left (slot 4),
      hit points 95 / 95 / 75 / 70. **The data has no seats for it**: no `<squad>` entry, no library, no
      multiplayer types (the string table keeps only the name). Kingman at the top follows the real squads'
      boss-at-slot-1 rule; the rest is demo-own, the product owner's: the Supermutant beside him, the mutant
      of the picture (`mutant1.tga`'s pink one with dark hair) as the **Ugly Mutant** (#667, the product
      owner's: the Ugly's mesh h_0544f25a, dark hair and a pink torso with a shoulder strap, is the only
      mutant model with hair; the Filthy and Molotov share the bald h_18f5f8dc; #394 had taken him for the
      Filthy, the type `mp_mutant_filthy@kingman_posse` is gone), and the
      picture's trooper taken as the Subversive (both cut select pictures, `terrorist.tga` and
      `subversive.tga`, show black-armoured troopers that look alike in the group picture; #394 had the
      Terrorist, the product owner changed it to the Subversive in #400, so **which trooper it is stays a
      guess**: its seat label says so). The Subversive there is the type `mp_subversive_marine@kingman_posse`
      (`mp_terrorist@kingman_posse` is gone). The members come from the picture, not from any roster in
      the data. Checked for #667 (`--test BF_MAP=sdm_e34 BF_TEST_GOTO=-81.78,63.86,-81.78,63.86
      BF_TEST_SQUAD_PRESET="0.5,kingman_posse"`, with `BF_TEST_SQUAD_MENU=1.5 BF_TEST_SQUAD_PICK="2.0,kingman_posse"`
      for the panel and `BF_TEST_SELECT="0,1.5"` to take the bottom slot): the panel reads "Brutus's place: Ugly
      Mutant (demo/kingman_posse, 75 hp)" (the place's prefix is "reloaded" since the product owner's rename of
      2026-12-17), the bottom portrait is the Ugly's, and the mutant in play has the
      dark hair and the shoulder strap; the Mutant Horde's frames are identical to the build before.
    * **The V-Squad** (2026-12-17) is the campaign's V-squad marines and the Ferguson Platoon's
      Confed Marine. The three marines are the tutorial's and the missions' extra members
      (`common/campaign-bf.xmb`'s `<h_1f45a087>`; `docs/campaign.md`): **Sgt. Gonzales** (e01's
      h_ef8787e4), **Private Cogburn** (e01's h_f48ed65e) and **Corporal Stout** (e05's h_fd89e6c8).
      They keep their campaign data: 90 hp, their own portraits, their frag grenades (2 for Gonzales
      and Cogburn, 6 for Stout), Tex's speeds and their skill block's Orbital Beam (CSKILL_ORBITAL_BEAM 9, cost 99,
      recovery 0: one beam a life), and their **campaign HUD slots** (h_072ab4af 2, 3 and 4: real, not
      a guess), so Gonzales sits at Flint's place, Stout at Brutus's and Cogburn at Hawk's. The fourth
      member is **a generic Confed Marine from the Ferguson Platoon**: that squad's deathmatch type
      h_fe5ef6c4 (mp_common/sdm_ferg: 80 hp, Saryl-45 with 60 Particle Ammo, the Orbital Beam 55 /
      2.3, `face_marine.tga`), which takes Tex's place at the top (slot 1: a guess, the one place free
      beside the marines' own; the campaign's V-squad has Tex there). Its class's base is that
      deathmatch type (`confed marine@mp_common/sdm_ferg`: the only class whose base isn't a campaign
      type), so a match loads the sdm_ferg library and its four types as for the Ferguson Platoon
      option squad and makes the class from h_fe5ef6c4 (play.rs `load_match_squads`). The keys are
      Reloaded's own (`mp_sgt_gonzales`, `mp_corporal_stout`, `mp_private_cogburn`;
      `mp_vsquad_marine`, since "mp_confed_marine" is the data's own `mp_` name of the Confed Marine,
      h_048b8580, the dm Confed Marine type's key, which since #843 is the class's deathmatch
      character: own_types.rs `GAME_DM_TWINS`). The product owner's request of 2026-12-17 gives
      the three marines other guns in place of the campaign type's Confed LZR-23: Sgt. Gonzales the
      L-Shot-75 with 25 11mm Ammo, Corporal Stout the MK-ASLT with 120 High ROF Ammo and Private
      Cogburn the Jax-iR with 100 Sonic Ammo (guess: the counts as the Ugly Mutant's, the Terrorist's
      and the Filthy Mutant's). In a match, a class gun the loaded data lacks (the L-Shot-75 on
      sdm_e01, the Jax-iP on every sdm map) is loaded from an archive that defines it
      (`GUN_ARCHIVES`, `Game::load_weapon_assets`, play.rs `load_match_squads`). Their keys are
      guesses; the marines' hit points, faces, slots, frag grenades and skill blocks and the Confed
      Marine's are the data's.
    * **Portraits, voices, skills:** each class shows its cut 32 x 32 face round the radar, in
      common's textures (`face_kingman.tga`, `face_subversive.tga`, `face_terrorist.tga`,
      `face_supermutant.tga`, and the three mutants' demo-made faces of #401, below), and the slot's skull when it dies. **The Red Hand has no face in the data, so
      the demo gives it a portrait of its own** (#400; it replaces the "?"): the Terrorist's face
      (`face_terrorist.tga`, h_0be444b1, 32 x 32) with **the helmet kept** (its top 17 rows: the grey rim, the
      dark dome and the visor, as the Terrorist has them, close to the Red Hand model's dark helmet) and
      **everything below it recoloured to the Red Hand's armour**: each texel's value (the source's shading) is
      looked up in a ramp of dark brown, a red band for the shaded sides, tan for the lit plate and light tan
      for the highlight, so it reads red-on-tan like the model's collar, shoulders and chest. Every alpha is
      kept, so the background stays transparent. The ramp's colours are the dominant ones of the Red Hand's own
      skin texture, h_e2aebd26 (e05; the colour texture of its material h_f442845f; its other textures are
      the Terrorist's and the Militia's too): a k-means of its saturated texels gave dark brown (30, 17, 8),
      maroon (86, 46, 28) / (114, 61, 49), tans (140, 116, 79) / (163, 143, 97) / (171, 146, 104), light tan
      (206, 169, 129), and its fully opaque texels the markings' strong red (146, 24, 13) / (150, 40, 28). The
      stops' values on the source's shading and the 17 helmet rows are fits by eye against the Red Hand model in
      the demo. **#402 keeps the Terrorist's skin under the visor**: the Terrorist's own portrait has skin there,
      a patch of warm mauve and pink-brown texels in the opening of his helmet (picture rows 16 - 20, columns 4 - 7:
      (74, 52, 57), (98, 76, 76), (123, 100, 95) and the lit chin (148, 125, 115), framed by the visor's blue-black
      texels and the black of the neck), which the first version recoloured as armour because it lay under the 17
      helmet rows. The first #402 try (a flat band of the Red Hand's own flesh, from the pink patch of h_e2aebd26,
      over the visor's lowest rows) read as a salmon rectangle, so the product owner asked for the Terrorist's way:
      rows 17 - 20, columns 3 - 11 (`RED_HAND_SKIN_ROWS`, `RED_HAND_SKIN_COLUMNS`) now keep **the Terrorist's own
      texels**, and the ring of texels round them is half those and half the armour's colour
      (`red_hand_skin_weight`), so the patch blends into the visor and the collar instead of ending on a box.
      **The Feral Meancast has no portrait either**, so Reloaded's own gives it a derived one too (2026-12-18, the
      product owner's request): `demo_face_feral_meancast.tga` (`FERAL_MEANCAST_FACE`), made by `Game::texture_rgba`
      when asked for: **a cut of the head** in the data's 128 x 128 select picture `feral_meancast.tga`
      (h_10b1e538, splash_screen's library, the gallery's picture: a hunched blue-scaled feral with a red crest
      and tail), **fitted into the portraits' box**. `feral_meancast_face` cuts columns 42 - 73 and picture rows
      3 - 34 (from the top; the texture's own rows are the picture's bottom first), alpha kept, a fit by eye on the
      picture enlarged (`FERAL_MEANCAST_CROP_X`, `_TOP`), then fits the 32 x 32 cut into the same 24 x 24 box as
      the mutants' (#401, `fit_face`, `MUTANT_FIT_WIDTH`, `_HEIGHT`, `_TOP`: 32 texels to 24 here), so the feral
      fills the box as the other portraits' art does and nothing touches the 32 x 32 texture's border (the first
      one, an unfinished 1:1 cut, filled the whole texture and painted over the radar frame's bracket at Hawk's
      place). Reloaded's own image, not the data's. All the Feral Meancast types have `portrait none` in the data
      (e06's h_19d569c9, e10's h_ec828eed and m01_a/b's h_058ec9f0), so `Game::feral_meancast_portraits` gives every
      loaded type labelled "Feral Meancast" (h_ff097f21) whose portrait is none this face (the type-loading sites
      call it beside `Game::add_classes`); their skull stays none (a dead one's place is blank). The HUD's setup
      and `BF_DUMP_FACES` load the derived faces' source libraries (`Game::load_derived_face_sources`:
      splash_screen's textures for the picture, as the tutorial's are loaded for the bar). The
      patch's extent and the half weight are fits by eye on the portrait enlarged next to the Terrorist's
      (`tools/tex_tool.py export` on common's archive, flipped upright; the texture's own rows are the picture's
      bottom first). (#400's first version turned the dark armour pure red; the product owner found it too red.) It
      is **the demo's own derived image, not the data's**: `Game::texture_rgba` makes it when the texture
      `demo_face_red_hand.tga` (`character_class::RED_HAND_FACE`) is asked for, the HUD caches it as an image
      like any face. The three mutants' portraits
      are the demo's own derived images too (#401). The data has one mutant face, `face_mutant.tga` (h_fc5f519f), shared,
      with 109 opaque pure-black texels beside the head (a block at the art's right and a corner at its left: the
      radar showed a hard black box). `character_class::mutant_face` makes each portrait when
      `Game::texture_rgba` is asked for `demo_face_mutant_filthy.tga`, `demo_face_mutant_molotov.tga` or
      `demo_face_mutant_ugly.tga` (`DERIVED_FACES`): (1) **the box is cleared**: the opaque texels of value 2 or less
      joined to the art's border by a four-connected flood fill become transparent (109 texels; a black texel
      inside the head stays); (2) **recoloured** (Filthy and Molotov): each texel keeps its place in the face's own
      shading (its rank by value among the remaining texels) and takes the skin's colour at that quantile
      (a ramp of eight quantile means of the skin texture): the Filthy's from h_1ac02ad3, the head and hands'
      skin of e23's model (materials h_ed6ca9fc and h_000f0cc9; brown), the Molotov's from h_fe8edd48 (material
      h_09083c5f: the hair and fur, tan and cream); the Ugly keeps the original colours; (3) **fitted** (the second version, after the
      product owner found the first, which grew the art 32 / 27, cropped): the cleared art's whole opaque bounding
      box (27 x 21 at the top left, touching the texture's top and right edges as the data has it) is scaled **down**
      to fit a 24 x 24 box (aspect kept, never enlarged; a 0.889 scale here), centred across the texture and 3 rows below its top,
      bilinear, so nothing touches the texture's border and the whole head shows. The box is measured on the nine
      other portraits (opaque bounds): their art is 21 - 27 columns wide (mean 23.4 -> 24), 24 - 31 rows tall, from
      row 0 (Kingman's from row 3: the top margin) down to row 26 - 30 (the box's 3 - 26). The numbers are a fit by
      eye on those (`MUTANT_FIT_WIDTH`, `_HEIGHT`, `_TOP`). The portrait box is drawn whole at every slot
      (a grid texture shows all 32 x 32 texels at the top, right, bottom and left: the radar frame doesn't cover it), so
      the ring's frame hides nothing; the art's own top and right edge cut (the data's face is cropped there) is
      now inside the box, with clear padding round it. **The Filthy and Molotov Mutants are the same
      model with the same textures in the data** (compound h_18f5f8dc, materials h_09083c5f, h_ed6ca9fc,
      h_000f0cc9, h_1b065d73, in e23, e01 and m03_a alike; they differ in their AI and skills only), so
      "each its own skin" has no data answer: using two different textures of that one model to make the
      pair read apart is **the demo's choice, a guess**. The Ugly's model has its own mesh h_0544f25a
      but the same two textures h_1ac02ad3 and h_1cbbb846. The ramps, the 2 and the fit's box are labelled in
      `character_class.rs`. `BF_DUMP_FACES=<dir>` (bf_play) writes the five derived portraits (the Red Hand's, the three mutants' and the Feral Meancast's) as raw RGBA. The voices are the campaign types'
      (terrorist_chatter, edward_kingman_chatter, mutant_chatter, mutant_super_chatter, #357's rule; no
      sdm chatter library exists for them). The V-Squad's three marines keep their campaign types' own
      portraits (h_ff145ed2, h_e4b07fde, h_e94f5603; `face: None` keeps the base's), speak as
      confed_marine and carry their Orbital Beam (99 / 0, one beam a life: their campaign type's own
      block, which `own_type_skill` gives a type of its own); the Confed Marine shows the sdm_ferg
      type's `face_marine.tga` (h_f6754bb8), speaks as sdm_confed_marine and carries its Orbital Beam
      (55 / 2.3). The skill block is the campaign type's, kept (the
      Supermutant's CSKILL_BOSS_SUPERMUTANT 17, the Molotov Mutant's CSKILL_MOLOTOV_MUTANT 20, the
      Ugly and Filthy Mutants none); the ground pound is (#212: V plays the 1.97 s `Sc_w1_ground_pound`
      and its burst, [skills/ground-pound.md](../skills/ground-pound.md)), and **the Molotov Mutant's is** (#211, the product owner's design: V lights a
      bottle in his left hand, the HUD says "Self-Destruct", V again puts it away, a hostile within 5 m has him lunge and
      burst: [skills/molotov-mutant.md](../skills/molotov-mutant.md); his class sets the stamina update the campaign type
      lacks, so the bottle drains 3 a second, and so does a controlled campaign type's: `Skill::new` sets the flag on the
      character's own copy; control passing to another member while he holds the bottle puts it away). **Four classes carry a
      skill of the demo's own** (#407 and #205, the product owner's requests, labelled demo-own guess in their `why`
      rows: `Class::skill`): the **Terrorist** Gunthar Ghent's **Cloak** (CSKILL_CLOAK 8, cost 6, recovery
      1.5, max-stamina 100, no sounds; V or `BF_TEST_SKILL`, the HUD says "Cloak", he fades into the
      refraction as Hawk does and a shot costs the gun's damage: [skills/ghents-cloak.md](../skills/ghents-cloak.md);
      Flint's place, `BF_CHARACTER=flint BF_TEST_SQUAD_PRESET="0.3,terrorist_cell"`), the **Red Hand** and the
      **Subversive** the Confed Marine's **Orbital
      Beam** (CSKILL_ORBITAL_BEAM 9, cost 55, recovery 2.3, max-stamina 100; V or `BF_TEST_SKILL`, the
      HUD says "Orbital Beam", the beam lands: [skills/other-characters-skills.md](../skills/other-characters-skills.md)),
      and **Edward Kingman** Tex's **Berserker** (CSKILL_TEX 3, cost 6.5, recovery 1.2, the deathmatch
      Tex's, objecttypes-dm.xml line 51, in place of his CSKILL_KINGMAN 5 whose briefcase #201 isn't built). Kingman also starts with
      **two pistols**: **two Kman Autos**, both on his High ROF Ammo (demo-own, `Class::extra_gun`; the inventory holds the
      two of one weapon: the HUD lists both, the switch swaps them and a reload takes from the one reserve,
      against his data: his `<limit-weapon one="0 8" two="8 8">` gives slot 2 no class, and the demo's
      `spawn_unit` doesn't check it; switched between as usual, no dual wield). Since #410 each Kman Auto
      belongs to a side and its hand, the first on his right hip and in his right hand, the second on his left
      hip and in his left hand (`play_holster.rs`), and with the left one in hand he aims and fires left-handed
      (his arms exchanged, `play_mirror_arm.rs`). In Berserker both are drawn, each by its own hand from its own
      hip, and the arm without the gun in hand is **posed as the mirror of the other** (demo-own: only Tex's model
      has a SECOND_HAND and berserk clips), so it aims and kicks as the other does, and both fire; hanging,
      walking and running the arms are plain mirrors across his torso, aiming across the aim's plane (#409). His
      hands draw and holster (`play_reach.rs`, #410): the swap goes side to side, the hand in use putting its gun
      on its own hip and the other drawing from the other hip. The Terrorist Cell's bottom seat is the
      Red Hand: `BF_CHARACTER=brutus BF_TEST_SQUAD_PRESET="0.3,terrorist_cell" BF_TEST_SKILL=2.5` fires the
      beam; `BF_CHARACTER=hawk` is the Subversive, the default Tex's place Kingman. A class has the sdm types' common camera, not the
      campaign type's 1.55 m (the body filled the lower 40% of the screen): 3.2 m at 1 degree, every class, by
      the rule (the sdm Militia's block for the militia-model terrorists, the same set for the bosses and the
      mutants, whom no sdm type matches; the product owner chose it for the two bosses over the sdm Hunter
      Lord's 4 m at 5); [character-types.md](../character-types.md).
    * **The log.** `BF_TOOLS_LOG=1` lists each class squad with its members and, under each, the
      class's values and where each came from, real / rule / guess (`Class::report`: each value of the
      class, the seat's slot, the rule's columns); `BF_TESTMAP_LOG` says which of the sixteen class types
      were made and why one wasn't.
    * **On a squad deathmatch map** (`BF_MAP=sdm_e34`) the squad menu and `BF_TEST_SQUAD_PRESET` need
      `--test`: they are part of a test session, so `--test` with `BF_MAP=sdm_e34 BF_TEST_SQUAD_PRESET=...`.

    **Reloaded's own nine** (the product owner's requests of 2026-12-18 and 2026-12-19,
    `character_class::OWN_SQUADS`; since #795 one list with the class squads,
    `character_class::RELOADED_SQUADS`, which the front end's SELECT SQUAD and a match read too)
    follow the class squads, rows 10 to 18 of the menu's list, in the same four places. Each is a
    preset of types the data has (the campaign's, sdm_ferg's, sdm_bf's, sdm_feral's, sdm_shrike's,
    sdm_seers's, e06's Feral Meancast and m02_a's Lesser Priest and Seer Slave tuned; the
    Terrorists, Subversives and Red Hands are the deathmatch classes of
    `character_class::SQUADS`), and each member carries the guns the request lists in its
    **loadout**: they take the place of its type's own guns (`enemy::State::weapons`, read by
    play.rs `inventory_of`). The request lists the members without places; they are seated in its
    order (a guess), the first at Tex's place (the leader, `LEADER_PLACE`) and the rest in the
    HUD's slot order (`character_class::OWN_PLACES`: Tex's, Flint's, Brutus's, Hawk's places). As the product owner asked after the first pass, the McTavish Clan is
    seated with the Terrorist at the right (Flint's place) and the Subversive with the Jax-iR at
    the left (Hawk's); the Feral Colonist Pack has Brutus at the bottom (Brutus's place) and a
    Feral Colonist at the top (Tex's place, the leader); and the Ferguson Militias' Bower 20
    became a Saryl-45 (Hawk's place, the left). As the product owner asked next, the Feral Outcast
    Pack is seated with the Feral Meancast at the bottom (Brutus's place), the two Feral Outcasts
    at the right and left (Flint's and Hawk's places) and the Outcast Shaman at the top (Tex's
    place, the leader), and one Feral Outcast carries a Bower 20 in place of its Feral Cutter
    (the one at Flint's place, the right). In the panel's slot order:

    | Squad (hook names) | Brutus's place (3) | Flint's place (2) | Hawk's place (4) | Tex's place (1) |
    |---|---|---|---|---|
    | McTavish Clan (`mctavish_clan`, `mctavish`) | Subversive (MK-ASLT) | Terrorist (Confed LZR-23) | Subversive (Jax-iR) | McTavish (Rail RVR) |
    | The Red Hand (`red_hand`, `red hand`) | Red Hand (MK-ASLT) | Red Hand (MK-ASLT) | Red Hand (Saryl-45) | Red Hand (Confed LZR-23) |
    | Ferguson Militias (`ferguson_militias`) | Militia (MK-ASLT) | Militia (MK-ASLT) | Militia (Saryl-45) | Militia (Confed LZR-23) |
    | Ghent's Crew (`ghents_crew`, `ghent's crew`) | Terrorist (A10 Bioreactive) | Terrorist (MK-ASLT) | Terrorist (Sweeper V) | Gunthar Ghent (MK-ASLT) |
    | Feral Outcast Pack (`feral_outcast_pack`, `feral outcasts`) | Feral Meancast (Sweeper V) | Feral Outcast (Bower 20) | Feral Outcast (Feral Cutter) | Outcast Shaman (its type's own: Feral Cutter and RVG50 Minigun) |
    | Feral Colonist Pack (`feral_colonist_pack`, `feral colonists`) | Brutus (Feral Cutter in hand, Bower 20 on his back) | Feral Colonist (Feral Cutter) | Feral Colonist (Feral Cutter) | Feral Colonist (Feral Cutter) |
    | Hunter Lodge (`hunter_lodge`, `lodge`) | Shrike Hound (its type's own: Breath Attack) | Shrike Hound (its type's own) | Shrike Hound (its type's own) | Hunter Lord (PU Cutter) |
    | Shrike Assault Team (`shrike_assault_team`, `assault team`, `shrike assault`) | Shrike Soldier (Rail RVR) | Shrike Heavy (Rail CLVR) | Shrike Soldier (Jax-iR) | Shrike Heavy (Therm Sweeper) |
    | Seer Zealots (`seer_zealots`, `zealots`) | Seer Follower (its type's own: Psionic Blast) | Lesser Priest (its type's own: Psionic Blast) | Seer Slave (its type's own: Psionic Blast) | Seer Priest (its type's own: Psionic Blast) |

    * **The types** (since #832 each member plays a member type of its own made from them, in
      "reloaded/<library>" with its seat's HUD slot, skull and footsteps and its loadout:
      `mctavish@mctavish_clan`, `militia@ferguson_militias:3`; [character-types.md](../character-types.md)
      "Reloaded's own types") are the data's own: `mctavish@mp_common/sdm_ferg`, `militia@mp_common/sdm_ferg`
      and `gunthar ghent@mp_common/sdm_ferg` (80 hp each), `outcast shaman@mp_common/sdm_feral`
      (70), `feral outcast@mp_common/sdm_feral` and `feral colonist@mp_common/sdm_feral` (75),
      `brutus@mp_common/sdm_bf` (75: the deathmatch Brutus, as Brute Force's and the Feral Hunting
      Pack's own, not the campaign's 105 hp), and the Feral Meancast: **Reloaded's own tuned copy**
      of e06's `feral meancast@e06` (h_19d569c9, 37 hp), `feral meancast@feral_outcast_pack`
      (`FERAL_MEANCAST_PACK_TYPE`, `TunedType`): **75 hp** and **McTavish's Tracking skill**
      (CSKILL_TRACKING 12, cost 10, recovery 1.1, max-stamina 100, the stamina update on, no
      sounds: the deathmatch McTavish's h_1e04e3d4 block; the product owner's request of
      2026-12-18), the rest of e06's type kept, in the archive `reloaded` and the pack's library
      (`reloaded/feral_outcast_pack`; not a class; listed in the NPC menu's type list under its
      squad since #832, which also gives it a deathmatch type, `mp_feral_meancast`, with the Confed
      LZR-50, the product owner's choice).
      `Game::add_classes` adds it beside the classes (`TunedType::apply`), so e06's type and the
      campaign's other Feral Meancasts keep their own values. The Seer Zealots' two campaign Seers
      are tuned copies too (2026-12-19): **`lesser priest@seer_zealots`** (`LESSER_PRIEST_ZEALOT_TYPE`,
      from m02_a's `lesser priest@m02_a` h_e95d12ff, 47 hp there: **70 hp**) and **`seer slave@seer_zealots`**
      (`SEER_SLAVE_ZEALOT_TYPE`, from m02_a's `seer slave@m02_a` h_ec929d4c, 23 hp there: **65 hp**; the
      70 and 65 are the product owner's choices of 2026-12-19 and 2026-12-20, set against sdm_seers' Shadoon 95, Seer
      Priest 85, Seer Follower 75 and Fire Hound 45, inside the deathmatch band 45 - 95), both in
      `reloaded/seer_zealots`, each with **the Seers' Phase skill** (`PHASE_SEER`: CSKILL_PHASE 10,
      the deathmatch Seer Priest's h_1a552c2a block, 16 / 1.07, max-stamina 100, no sounds;
      Reloaded's own choice of block, the same for both, though the Seer Slave's body ms_follower
      is the Seer Follower's, whose block is 12 / 0.8; the data's m02_a types have skill-set 0) and
      Reloaded's own portrait cut from its cut select
      picture: `demo_face_lesser_priest.tga` from `lesserpriest.tga` (h_e1555c19) and
      `demo_face_seer_slave.tga` from `slave.tga` (h_e848500e), 32 x 32 cuts of the heads (columns
      57 - 68, picture rows 8 - 24 and 8 - 28) enlarged into the 24 x 24 box (`picture_face`,
      `fit_face_in`), `TunedType::face` giving them at load. The rest of each base type is kept
      (model, motion set `ms_priest` / `ms_follower` whose teleport clips the Phase uses, the
      Psionic Blast, the vulnerabilities); their member types take their seats' skulls (the right's
      Flint's, the left's Hawk's, #832), and each has a deathmatch type too (`mp_lesser_priest`,
      `mp_seer_slave`, Select Character's 32 and 33 since #843, #832). The Hunter Lodge's, the
      Shrike Assault Team's and the Seer Zealots' other members are the data's sdm_shrike and
      sdm_seers types: `hunter lord@mp_common/sdm_shrike` (80 hp), `shrike hound@mp_common/sdm_shrike`
      (45), `shrike heavy@mp_common/sdm_shrike` (55), `shrike soldier@mp_common/sdm_shrike` (50),
      `seer priest@mp_common/sdm_seers` (85, its own Phase) and `seer follower@mp_common/sdm_seers`
      (75, its own Phase 12 / 0.8 and Psionic Blast). The Feral Meancast's type has no HUD portrait and no skull in
      the data (`portrait none, skull none` in `BF_DUMP_TYPES`, as all the Feral Meancast types
      have: e06's, e10's and m01_a/b's h_058ec9f0); Reloaded's own derives its portrait from the
      select picture `feral_meancast.tga` (`demo_face_feral_meancast.tga`, above), which
      `Game::feral_meancast_portraits` gives it at load (its tuned copy too), so its place on the
      radar shows the face instead of a "?" (play_hud.rs `Face::Unknown`); its member type takes its
      seat's skull, Brutus's (#832; before, a dead one's place went blank); the other members' types have their own portraits
      (Feral Outcast h_16790c63, Outcast Shaman h_e62ae8d0, Feral Colonist h_fda07cb5, Brutus
      h_fdfb4331). The request's
      "Subversive", "Terrorist" and "Red Hand" are the deathmatch classes (`mp_subversive_marine`,
      `mp_terrorist`, `mp_red_hand`); its "red terrorists" are the Red Hand.
    * **The guns** are the request's names as the gun lists show them: Rail RVR h_054f7143 (24 a
      clip), Jax-iR h_fa1e9bc8 (24), MK-ASLT h_0c3db625 (48), Confed LZR-23 h_197bfb0e (50),
      Saryl-45 h_1c8e42e0 (30), Bower 20 h_fa9e169d (12), A10 Bioreactive h_08ae4782 (40), Sweeper V
      h_ed3f6b0c (a cannon, weapon-type 2, 8 a clip) and Feral Cutter h_1545a4e4 (30)
      (`character_class::RAIL_RVR`, `CONFED_LZR_23`, `A10_BIOREACTIVE`, `SWEEPER_V`,
      `FERAL_CUTTER`); and the three of 2026-12-19: PU Cutter h_160ad066 (a cannon, weapon-type 2, 50
      a clip), Therm Sweeper h_0781db47 (a cannon, 6) and Rail CLVR h_1b0310e6 (a cannon, 30)
      (`PU_CUTTER`, `THERM_SWEEPER`, `RAIL_CLVR`; in `GUN_ARCHIVES`: mp1, mp4 and sdm_e34; the Jax-iR
      and the Rail RVR are the McTavish Clan's guns again). The Hunter Lodge's three hounds and the
      Seer Zealots' four have no loadout: their types' own guns (Breath Attack, Psionic Blast).
      "No secondary" and "only feral cutters" are a one-gun list (such a member swaps his only gun
      for one he picks up, cannon or rifle, and never has a second, #930:
      [pickups/weapon-pickups.md](../pickups/weapon-pickups.md) "The use"); the Outcast
      Shaman, its gun left open, keeps its type's own; Ghent's Crew's "(He can only carry cannons)"
      goes with the Sweeper V, the cannon (a member's gun is given whatever its type's
      `<limit-weapon>` says, as the gun list's is). A loadout's order is its inventory's: the first
      gun is the one the member holds, the second goes on its back (Brutus's Feral Cutter in hand,
      Bower 20 on his back).
    * **The loadout** is kept a slot (`Guns::squad_guns`, play_gun_choice.rs) as the editor's single
      slot gun is (`Guns::squad`): put on the member a fresh squad makes (F5's play, a respawn, a
      member changed or put in play), set for all four slots when the squad is chosen (with any
      single gun the editor gave a slot cleared), and cleared when the slot is given one type or
      emptied (`squad_menu`). Its ammo is the squad's reserve of the gun's ammo type, as the gun
      list's is. The editor's "Gun" button shows the slot's given gun, else its loadout's first
      gun (`Guns::slot_gun`); a gun the gun list gives the slot still replaces slot 0 over the
      loadout, and "The type's own" there takes the loadout away too (`Guns::choose`: the slot is
      its type's own guns again). A map file keeps the loadouts as the `squad`'s `weapons` ([editor.md](../editor.md),
      "The map files"), restored on load (`Hook::SquadGuns`). In the NPC menu's list (N in play, and
      the map editor's NPC tool) the nine are listed after V-Squad, each member spawned with the
      squad's guns (`Preset::guns_in`, `npc_tool`'s `Spawn::loadout`; the editor's copies hold
      them); `BF_TOOLS_LOG` lists each member with its guns in brackets and each spawn ("guns
      [Feral Cutter, Bower 20]"). Since #832 the types part of the list has a group for each of
      Reloaded's squads, "reloaded/<library>", its four member types as the squad has them, each with
      its seat and guns ("Feral Meancast (reloaded/feral_outcast_pack, bottom, 75 hp) [Sweeper V]"),
      and "reloaded/dm" with Reloaded's own fourteen deathmatch characters (no V-Squad Confed Marine
      since #843: its deathmatch character is the game's; its old key `mp_vsquad_marine` names its
      V-Squad member type, unlisted): one placed from there is the
      squad's member, its loadout its type's own guns (play_testtools.rs `npc_list`).
    * **Their pictures and a match** (#795): every squad's row in the map editor's squad and NPC
      lists shows the squad's 128 x 128 picture (play_testsquad.rs `SquadPictures`: a `<squad image>`,
      the campaign squad Brute Force's, or Reloaded's own group picture of its members' select
      pictures, character-types.md "Reloaded's own squads"; the squad icon where the data has none),
      made once before the lists are, as a list's small picture and a grid's big one
      (`BF_EDITOR_TOOL=0.5,squad BF_EDITOR_GRID=1.0,on`, `BF_EDITOR_SEARCH=1.2,pack`). All nineteen
      predefined squads have theirs (`--edit BF_EDITOR_TOOL=0.5,squad`, 163 rows: the four slot rows
      Brutus, Flint, Hawk and Tex, the nineteen predefined rows 4 - 22, then the types): the list at
      frame 40 of `BF_EDITOR_SCROLL=2.0,4` shows the nineteen rows from the Campaign squad to the
      Seer Zealots, each with its picture, and the grid, three a row, at frame 95 of
      `BF_EDITOR_GRID=1.0,on BF_EDITOR_SCROLL="2.5,2;4.0,2;5.5,2;7.0,2;8.5,2"` shows the V-Squad,
      the McTavish Clan and The Red Hand down to the Feral Colonist Pack, the Hunter Lodge and the
      Shrike Assault Team, and at frame 132 of the same with the last scroll 1 notch (`...;8.5,1`)
      the Seer Zealots alone on its grid row above the m01_a types. The front end
      offers the nine on SELECT SQUAD after the class squads ([menu.md](../menu.md)), and a squad
      deathmatch plays them on either team with their loadouts (play_bots.rs `team_squad`,
      `TeamSquad::guns`; the other team's members are given them as the player's side's are), the
      player's side seated at the same places as here (play.rs `take_team`), each member its loadout
      again in every round (play_match.rs `next_round`). `BF_COMBAT_LOG` lists each team's members
      with their guns ("squad team 1: McTavish [Rail RVR], Terrorist [Confed LZR-23], Subversive
      [MK-ASLT], Subversive [Jax-iR]") and a loadout gun the map's data lacks as loaded ("squads:
      loadout gun h_08ae4782 loaded from m02_a", the A10 Bioreactive on sdm_e34; `GUN_ARCHIVES`).
      A loadout with a gun that still can't be held (`gun_choice::gun_usable`: not in the data, or
      its model doesn't load) is dropped whole for the guns of the type the member falls back on
      (`SquadMember::fallback`: its class's deathmatch type, the data's type, a tuned member's
      deathmatch type), the member keeping its own type and so its seat's slot and skull (play_bots.rs
      `own_team`, #832's review), with a line on stderr naming the gun and why ("squads: Red Hand of
      red_hand: loadout dropped for Red Hand's guns, its seat kept, as its gun ... can't be held:
      ...", as `load_match_squads`' failures are), whatever the logs; none is with the shipped data.
      The Feral Meancast played takes the dm Feral Colonist's camera ([camera.md](../camera.md)).

    **Choosing one** (Enter or a click on its
    row, `BF_TEST_SQUAD_PRESET`) puts its four members in their places one after the other in the
    keys' order (Brutus's, Flint's, Hawk's, Tex's), each by the single-slot path above (`change`): a
    fresh character of its type, your own slot's in place where you stand (its view, clock and the
    squad's inventory kept), an empty slot's at its formation place round you, a member already
    there replaced where it stands. "Squad: Shrike Raiders (you're Hunter Lord now)" shows; on a map
    played alone (an arena) only your slot changes ("3 not put: played alone"); in edit
    mode only the roster ("(when play starts)"). Reloaded's own nine also put their guns on each
    member (`Preset::guns`); a type put or a slot emptied takes the slot's loadout away. **The panel**
    (`testsquad::panel_text`) shows
    seven rows of the list (`ROWS`) in a window that stays put while the pick moves inside it and
    scrolls a row at a time past its edges (it opens with the first type, picked, at its foot: the
    window shows the last six of the nineteen squads above it, since #365 and #394, the V-Squad and
    Reloaded's own nine added thirteen; the first thirteen are a scroll up away), and, with a squad picked, who goes in each place, two
    to a line in the slot rows' order ("Brutus: Shrike Soldier   Flint: Shrike Heavy" / "Hawk:
    Shrike Hound   Tex: Hunter Lord (you)"). It stays above the HUD's item box (its top at y 565 of
    720 at 1280 x 720) in every state: it starts 18% down the window, so it may take 26 lines of
    13-point text, 15.6 px each with 8 px of padding; the worst state, a filled squad of long names
    (each slot row wraps to two lines) with a squad picked, takes 24 and ends at y 520 (the tests
    count the lines of 1,728 states of the six squads' real names: the worst 24). A squad deathmatch squad's members are types of their own in the
    demo, as any type the menu puts in a slot: no skill, no squad voice (V says "has no special
    skill"), the portrait, camera, weapons, stamina shield and behaviour of their types. That
    includes Brute Force's, the sdm versions of the four (the squad deathmatch maps' own squad is
    the campaign's four with sdm_bf's skill data and damage-multiplier, `load_squad_library`); the
    campaign squad is the one with the skills and the voices.
  * The roster (`testsquad::Roster`): each map's slots as its start made them and the menu
    changed them. In the map editor's edit mode the squad is out of the world, so the menu changes
    the roster alone ("(when play starts)"), and play (F5) makes its fresh squad from it.
