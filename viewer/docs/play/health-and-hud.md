*Part of [play/](README.md), the former page `play.md`.*

## Health, HUD, locomotion, weapons and sounds

Squad: the four squad members are all in play, each with their own health (the characters'
combat-target hitpoints: Tex 115, Brutus 105, Flint 90, Hawk 65) shown on the radar's diagonal
edges. Each is the game's health channel: its frame outline and its fill, two 32 x 32 sprites in
the diagonal between a portrait and the next, the fill showing the health left in whole hundredths
from the portrait's end and draining toward it as in the game (**The portraits' parts**, #354);
a hit flashes the portrait and the channel red. For whoever you control, health also shows in the
top-left bar. Grenade blasts hurt everyone in range (the explosion's Damage max, falling
off to nothing at its radius; the thrower takes a flat share, see **Grenades**), and every hit asks its hurt line of the chatter gate
(a pain grunt e856009f for a small one, "I'm hit" 0ae8104e, the half- and low-health lines, the thrower's own, a friend's: [chatter.md](../chatter.md)). Friendly
fire: your shots hit squadmates in the way (the weapon's damage, x0.7 on your own side, by the hit part struck and the difficulty: see **Damage**; their line the friendly-fire one, e2d9fb13 "Careful!"
/ "Stop shooting at me!", 10% with a 30 s replay delay), and the crosshair turns green while its centre is on one (see **The crosshair's colours**). At 0 health a
character dies: death cry (chatter e1213623: the game's CBT_DEAD handler FUN_00115f90 says it through FUN_00125f40 (0x125fb4) and the chatter gate (FUN_00140a60, 0x125fc9), or ed35ffae when the dying character's movement state +0x1f0 is 4, the state a landing leaves, FUN_0012b740: a death from a fall, inferred, the demo's for a fall's death; then the killer's kill line: [chatter.md](../chatter.md)), the body goes limp as the game's ragdoll ([ragdoll.md](../ragdoll.md), #259: a rigid body for each hit part and a small ball for each of their ancestors, joined with the game's joint limits, its masses, damping and 66 Hz step, every other bone, the face's among them, carried as it was at death; the level's invisible blockers and hinters don't hold a corpse: only a character's body meets them (until #471 a knocked-down living character's ragdoll kept them, #298; the demo's knock-down is gone); a body that stood still with no hit to kill it (a fall, a liquid, a Gas cloud's tick, `BF_TEST_DIE`) falls from the first frame, as the game's does (#366's take04, a Gas kill: mean speed 0.34, 0.47, 0.75, 0.97 m/s a frame apart; #259's 0.2 s hold is gone), and one that moved keeps its speed; a scenery area's kill, an Energy blast's and a damage plate's are thrown by their own records (a rack's blast 12.7 m/s, a plate's straight up) and a radiation barrel's cloud vaporises the body instead, no ragdoll ([ragdoll.md](../ragdoll.md), #366); a kill by a shot or a blast throws the body along it, 5-11 m at ~16 m/s the game's way (#307: two shoves the death asks for, and an up-kick a weak hit's body takes); a shot or a blast on a body moves it (a blast's shove throws a corpse's every body), and it bleeds where it's hit; `BF_TEST_DIE=<s>` drops the player dead at that time, once; `BF_TEST_DIE=1` at 1 s). Both their guns drop, the one in hand and the one on their back (the ragdoll's start drops whatever both slots hold, FUN_0014dfd0): each falls from where it was, thrown by half of what killed them plus a 1.5 m/s hop, and tumbles as a loose object (see "Pickups are loose"), then lies as a weapon pickup with the rounds it had (pickups.md "Weapon pickups", #17). Then the portrait greys out and the blip leaves
the radar; if you die, the death camera circles your body and control passes to the next
living member after 4 s (with nobody left it circles on; see **Death camera** below; `BF_TEST_KILL=<character>` makes the
player shoot that member). The inventory is shared: the
grenades go with control. Every portrait's tab shows its member's order (the follow arrows
until one is given: see **Radar**, "The command tabs"); a speech icon appears inside the
radar's ring, by the portrait's inner side, while that member talks, a "!" under it while the
member's special skill is on and a target ring while it is scoped (16 x 16 units, the texture 1:1
in pale blue; the game's table `ICON_AT` in play_portrait_parts.rs, #332's measured places for the
first, **The portraits' parts**, #355). The one you control is the player; the other
three are AI that follow you (the game's follow, #331, [squad.md](../squad/the-follow.md) "The follow": they
hold while you're within 11 m, chase a route to your point when you're farther, trail a dash about
14 m back and stop 9-10 m behind you), look where you look, and
reload on their own. They never fire just because you do - only at enemies they can see (by the AI's sensor: their vision-range, x1.15 for one they know, 90 degrees either way of their facing, a clear line; [brain.md](../brain/sight-and-contacts.md) "Sight and contacts", #197), within their gun's range (the level's characters on another side, and the test map's NPCs set to fight, see [testtools.md](../testtools/npcs.md)). Collision: everyone is a 0.4 m circle, pushed out of the pillars and apart from each other. Their footsteps and shots are heard quieter with distance, and they show as
green blips on the radar (turning with the camera, at the radar's scale: see **Radar** below). `BF_NO_SQUAD=1` (or `BF_DEATHMATCH=1`) plays deathmatch: alone, without the radar.

HUD health / stamina frame: the original's own art, the tutorial's picture of it (`h_17f34cbe`,
256 × 64, only in tutorial.tgz: loaded for it directly). It's cut in pieces: the + and bolt icons
(drawn solid), the frame's left cap, a middle that stretches and the right cap (drawn as glass, 45%:
Bevy blends see-through UI in linear light, so that's what matches a capture's body colour,
22 46 86, ours 17 51 91). Its baked bars are cleared, so the bars' empty part is see-through as in
the game (#35 take10: the sky shows through the empty stamina channel; it was the picture's navy
before), and the live bars drawn over them (rows 22–27 and 35–40). The bars are the game's bar
widget's length (FUN_000b7050: value / 150 × 249 units), 1.66 units per hit point of the
character's maximum health (`combat-target hitpoints`: Tex 115, Brutus 105, Flint 90, Hawk 65;
`BF_DUMP_HITPOINTS=1` lists them), from x 73.0, at least 2 units above 0: Tex's are 190.9 long,
x 73.4–263.9 in the demo and in #35 take01 (it was 1.6 per hit point from x 74, 3.5% short). The
stamina bar's value is stamina / max-stamina × max health, so it's as long as the health bar at
full. The frame's middle stretches with them and its right cap follows their end, and a squad
switch resizes it (the picture's right cap ends 12 units past the bars, the game's frame ~9.4:
the demo's frame is ~3 units longer on the right, #35 takes 01, 06, 19). The stamina bar's
colours, trail and low-stamina blink, and the skill's name under it: [skills.md](../skills/hud.md).
Without the tutorial's picture, the frame below is used. A HEALTH or STAMINA POWER walked over
when it can't do anything flashes the bar it would fill amber, four times in 1.2 s (the bar
widget's flash, 0x146900: `BarFlash`, [pickups.md](../pickups/power-ups.md) "Power-ups", #15).

HUD textures found for the panels: the health / energy frame is built from its corner
`h_0cdf5876` (32 × 16 end cap, mirrored four ways; it holds the step from the raised ends down to
the middle, whose level its inner column carries along), drawn as glass at 55% over a faint
tint. Its two channels are open in texel rows 6–11 and (mirrored) 20–25, columns 5–174; each bar
fills its channel exactly, and its icon is level with it. The bar fills (`h_e801997b` red,
`h_e11c7d04` blue, 4 × 8) are coloured in 6 of their 8 rows, matching the channels' 6; only those
rows are drawn. (Placed by hand, the bars sat over their channels' lines and left gaps at both
ends; drawn whole, the clear rows put the colour off-centre.) That corner isn't referenced in
the data and the demo picked it by shape; the HUD code names it, for split screen: h_0cdf5876
is the health bar's split-screen frame's left piece (0xb79f0 at 0xb7a53, with h_e0b02233 and
h_06a1d26e; full screen h_e5634eaf, h_eee38815, h_17470408). The item box's panel is the game's
own, the 64 × 64 h_e16927fb (FUN_000ab580, 0xab614; h_10891a71, 64 × 32, its split-screen one,
which the demo drew 9-sliced before #196): see **The item box and the item list**. (The
tutorial's `h_17f34cbe` is only a baked picture of the whole bar.) The radar's health channels are
not made from the radar frame's dark texels any more (a fit before #354): they are the game's own
sprites, **The portraits' parts**.

HUD (`src/bin/play_hud.rs`), as in the game: health / energy top left, weapon panel top right
(the weapon's own icon from its definition at its own size, 128 x 64 or the pistols' 64 x 64
from the panel's left, #64; the count by the gun's kind, "clip / the squad's reserve", "clip Regen" for a
recharging gun, the clip alone for the iKhan-GPL, nothing for a creature's infinite clip, and the panel
red at a fifth and a tenth of the clip, steady at 0, #408: **Ammo, reload and the crosshair**; every weapon listed with names for 2.5 s after a switch, the held one in orange; in Tex's berserk two rows, the gun in hand over the second hand's, both orange, [skills.md](../skills/texs-berserker.md)), radar with the squad's portraits round it (Tex top, Hawk left, Flint right, Brutus bottom; only the members in the world: **Radar**, "The portraits"),
the item box bottom right (`play_itembox.rs`, **The item box and the item list**), the message line under the middle (the HUD entry's message widget: "No need to heal", "Inventory is empty"; the body font at 12 in (192, 255, 255) with a shadow, its last 0.5 s fading, FUN_000b32d0 / 0xb33b0), and the held weapon's own crosshair (its definition's `reticule-prefix` texture, e.g. f4ea7a92 for the MK-ASLT), 64 units square, above centre (y 192 of 480) - aiming and shots go
through it; red, green, yellow or blue as the game tints it (**The crosshair's colours**, below). Layout is in the game's 640 x 480 screen (measured from an xemu capture) inside a
centred 4:3 area; textures are the game's own from `common.tgz` (stored upside down, drawn
flipped). The HUD is drawn by the main camera's child, the Vengar view's heat camera
(play_vengar.rs, marked `IsDefaultUiCamera`), over the world and the heat figures, whatever the
cameras' order. `BF_NO_HUD=1` hides it, and so does the HUD setting (OPTIONS' Gameplay tab,
`Settings::hud`, #510: the demo's own ON / OFF; `hud::no_hud` is where `BF_NO_HUD` was read, **asked once for
a level, as it starts**: the radar and bars, the weapon box and the messages (`setup_hud`), the targeting
marker and the title card ask it as they are made, and `setup_hud` keeps the answer in `hud::HudOff` for
the parts made or drawn later in the level (the cash display's nodes at its first popup, the special-use
ring at its first countdown, the scope's frame, the test map's controls panel, the turret's three rings
at the take-over), which read that and not the setting; so the HUD is all there or all away for a level
and a change of the setting comes with the next level). `BF_NO_HUD` still wins. **Two menus aren't HUD
and stay with the setting off**: the Squad Command menu and the item list pause the game and are used,
so they're made whatever the setting says (only `BF_NO_HUD` takes them away, as before), and the item box
shows beside the open list then (its alpha is the list's opening, `play_itembox.rs` `box_level`; the HUD
row's description in OPTIONS says so). **The turret's controls line stays too** (the "[A] to
disconnect" and "[Y] to reprogram" row, a hint line as the use prompt is: the product owner's choice at
#478's review); only its three rings go with the HUD, as the crosshair does ([turrets.md](turrets.md)
"Turrets 4").
Ammo, the switch hint and the crosshair's
size and hiding: see **Ammo, reload and the crosshair** below.

**The weapon panel at a character's start** (#938; `play_weapon_panel.rs`, `play_hud.rs`). The game's
panel has two rows, one for each weapon slot, whatever the guns, and a row that changes state plays a
switch's sound (its update 0xcb970, the setter FUN_000cbec0: e1e97460 for a gun in hand, ff820fda for a
holstered one or none) and, on a change to a gun, starts the list's and the name's timers. A new
character's rows are new, so each sounds once. So at a match's start (a replayed one's and the pause
menu's RESTART too) and at squad deathmatch's next round the controlled character makes both sounds in one
step, with no switch animation, and the rows show with their names: the other gun's row for 2.0 s and the
held gun's name for 3.0 s, each fading over its last half second (alpha min(1, 2 x seconds left), squared;
0xcc710 and FUN_000cc310). A deathmatch's respawn lists the guns the same way with no sound.

With one gun both sounds still play (the empty slot's row finds no gun: ff820fda); with none in hand it is
ff820fda twice, and with no gun at all no timer starts either. Reloaded draws no row for an empty slot:
the game's own row for it may show the holder's placeholder icon (FUN_000cc310's no-gun path, behind a
character field that isn't traced), as the dead character's second row would (#86). The panel opens on the
first step the world runs, so not under the LOADING cover. Bots and AI squad members play nothing
(FUN_000bb220). Anything that opens the weapon list again ends a start's (a switch, a second gun drawn or
stowed, a special use's stow and grab: in the game each sets both timers anew). A hand-over ends it too,
which is Reloaded's own: in the game each squad member's HUD entry has its own panel, its timers running
from the round's start. A campaign level's start, a checkpoint load, a squad member's return and a map
started with `BF_MAP` alone play as before: they aren't settled.

* **The times** are the full screen's (FUN_000cb580's +0x60, the list's 2.0; FUN_000cbec0 gives the name
  that plus 1.0): Reloaded draws one view, and a switch's list in `todo/71-saryl-99` take02 goes 2.0 s
  after the draw. The squad deathmatch takes are split screen, so theirs go sooner: in `todo/800-sdm-round`
  take01 the second gun's row is gone by 1.5 s after the cut and the name by 2.5 s, which fits the half
  view's 1.4 (+0x68) and 2.4.
* **The sounds in the takes:** both within 0.1 s of the cut at a next round and a replayed match
  (`todo/800-sdm-round`) and at a deathmatch's start and replay (`todo/dm-bots` D1 10.54 s, D6b 10.93 s);
  none at a deathmatch's respawns (D2a 16.12, 35.32 and 56.52 s, D2b 21.12 s); none found at a mission's
  start (`todo/232` take01 e34, take02 m01a). No take starts a character with one gun.
* **Not done:** the game brings a row that isn't the held gun's up at 5 a second as a list opens
  (FUN_000cc310: Reloaded's lists open at once, a start's as a switch's), lists the guns while the item
  list is open (0xcc710, read only), and plays ff820fda at a deathmatch death, as the rows find no gun
  (`todo/dm-bots` D2a 9.92, 29.10 and 50.38 s). A switch's list still shows for 2.5 s and goes at once.
* **Checked** with `BF_SOUND_LOG` and `BF_CAPTURE` (15 fps): `BF_MAP=sdm_e34 BF_MATCH=5,3,0,0,1
  BF_MATCH_ROUND=2` plays both at 0.07 s and at the next round's 6.07 s, and its frames differ from
  v0.2.2's only in the panel, for the 3 s after each; `BF_MATCH=5,1,0,0,1 BF_RESULTS_PRESS=a@1` plays both
  again at the replayed match's start; `BF_MAP=mp1 BF_DEATHMATCH=1 BF_MATCH=5,- BF_BOTS=flint:blue
  BF_TEAM=red BF_TEST_HURT="tex,1000:by=npc1,1.5"` lists both guns at the respawn (7.60 s) with no sound;
  `BF_MATCH=5,-,0,3,0` (the Seer Priest, one gun) plays both too. A mission's start (the tutorial with and
  without its script, m01_a, e34), a switch (`BF_TEST_SWITCH`) and a pickup (`--test ... BF_TEST_SWAP`)
  give the same frames and sounds as v0.2.2.

**The HUD when the controlled character dies** (#86; `play_hud_fade.rs`, `play_hud.rs`). Three of the
game's HUD widgets fade out when their character is dead, by one rule: the bars panel (the health and
stamina box, widget 0xb83c0), the weapon panel (0xcc710) and the item box (0xabc60, **The item box and
the item list**) each write a fade rate of 127 a second while the character's dead bit is set, and a
fade level of 255 with no rate while it isn't, every frame. FUN_000ba730 takes rate x dt off the level,
truncated to a whole level (5 a frame at the game's 30, a straight line from 255 to 0 in 51 frames,
**1.70 s from the death's frame**), and every widget's draw takes its level (FUN_000bb170), so what a
panel draws goes with it and nothing else does.

* **What fades:** the bars panel (its frame, the + and bolt icons, the health and stamina fills and the
  stamina's trail), the weapon panel (its sprite, its icon, its name and its count) and the item box.
  **What doesn't:** the radar with its portraits, health channels and tabs, the name labels, the
  message line, the hint lines, the popups and the crosshair have no such test.
* **Nothing fades back in by itself.** Each squad member's HUD entry has panels of its own, held at 255
  while he lives, so the next member's HUD is whole on the hand-over's first frame (the controlled
  player is alive again: `HudFade::death` is 1 at once, as it is after a test-map respawn), and with
  nobody left the panels stay out through the squad-dead countdown and the end fade.
* **The weapon panel from the death frame:** the dead character's guns are dropped, so every row finds
  no gun (0xcb970, FUN_000cbec0's state 0): the count and the name are gone from the death's frame, the
  panel sprite is white (never red), and the icon is the slot holder's placeholder (0x14bb00:
  h_fcb4089a when the holder's class byte +0x36 is set, h_e04f3602 for +0x35, else h_124a376e; 64 wide
  for a holder that takes pistols, else 128, 64 tall, in (0x44, 0x5a, 0x8a) at 150 / 255 alpha through
  the tint program as the red panel is). Only the held slot's row shows (Friendly Fire 2 frame 1700: a
  dark navy rifle shape in the panel, no count). The placeholder is drawn for the death only: the
  game's other no-gun looks (a weapon pickup's empty hand, an empty slot) are not done.
* **How it is drawn:** `HudFade::death` is stepped once a frame by `play_hud_fade.rs` `collect` (after
  the frame's deaths and hand-overs) from the same rate as the item box's (`DEATH_FADE_RATE`,
  `itembox::DEATH_FADE_RATE`, 150 levels a second; the demo's steps are continuous, the game's whole
  levels, the same line at 30 a second). The panels' nodes are marked `hud::DeathFade`; while the level
  is under 1 they and what hangs from them are collected, and `apply` multiplies their extracted alpha
  by the level to the HUD fade's blend power (1.4: the console blends the stored values, Bevy blends in
  linear light, [cutscenes.md](../cutscenes.md) "The HUD fades with the bars"). The item box fades
  itself (`b.fade`, not through `apply`) and takes the same blend for its death factor
  (`hud_fade::drawn_level`, the one place the power is taken), so the three widgets the game fades by one
  rule read alike (the box drawn at the plain level, as the first round had it, read 0.63 to the bars
  panel's 0.50 a second after the death in the tester's check).
* **Checked against the recording** (`Friendly Fire 2 + Death Cam.mp4`, Brutus dying at frame 1700): the
  stamina fill's strength over the picture behind it is 0.93 / 0.83 / 0.69 / 0.55 / 0.41 / 0.25 / 0.11 /
  0.03 / 0 at 0.117 / 0.267 / 0.517 / 0.767 / 1.017 / 1.267 / 1.517 / 1.667 / 1.717 s, a straight line
  within 0.02 of 1 - t / 1.70; the frame, both icons, the weapon panel and the item box go with it, gone
  by frame 1803. The demo on `BF_MAP=sdm_e34 BF_CHARACTER=0 BF_TEST_GOTO=15.3,37,15.0,29 BF_TEST_DIE=1
  BF_CAPTURE_FPS=30`, the stamina fill against the same scene with `BF_NO_HUD=1`: 0.90 / 0.86 / 0.74 /
  0.61 / 0.45 / 0.29 / 0.10 / 0 / 0 at the same times, so within 0.03 at the ends and up to 0.06 over
  in the middle: the blend power is the letterbox fade's fit (1.4), a compromise between the HUD's
  parts and what is behind them (`BLEND_POWER`'s doc), and this part over this rock wants a little
  more. The item box's orange icon on the same run, measured the same way: 0.91 / 0.85 / 0.69 / 0.53 /
  0.47 / 0.33 / 0.13 / 0 / 0, within -0.03 and +0.08 of the recording's curve (at the plain level it was
  0.93 / 0.87 / 0.75 / 0.65 / 0.50 / 0.34 / 0.15 / 0 / 0, up to 0.10 over); against the stamina fill it
  is up to 0.08 either way, which the two parts' own colours and backdrops account for (the same drawn
  alpha reads a different strength over a different colour). The hand-over on sdm_e34 shows the next member's panels whole on the cut's first
  frame; the tutorial's take05 repro (`BF_SCRIPT=off BF_MAP=tutorial
  BF_TEST_GOTO=32.67,93.70,12.74,92.06 BF_TEST_GO_AT=99 BF_TEST_DIE=1`) keeps them out to the "SQUAD
  KILLED" card; the test map's respawn (`bf_play --test` with `BF_NO_SQUAD=1 BF_TEST_DIE=1`) brings them
  back whole. The scenes with no death (e34 and sdm_e34, 75 frames) are the same frames as before to the
  pixel.
* **Not done:** the red (the health frame blinking red through the fade, the hit's chevrons and the red
  wash over the picture: #142, #153), and the pickup's empty-hand and empty-slot placeholders.
  `BF_HUD_FADE_LOG=1` prints the death fade's level (and the share it is drawn at) each frame it changes.
