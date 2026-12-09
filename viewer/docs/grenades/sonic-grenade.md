*Part of [grenades/](README.md), the former page `grenades.md`.*

## Sonic grenade (`src/bin/play_sonic.rs`)

"Triggers a powerful sonic blast upon impact." Timer 0: off at its first contact, no bounce;
the explosion h_faced66c (Damage 39-71.5, damage-type 7 = DTYPE_SONIC, radius 10); the effect
type h_0c18f6cc: grenade_sonic (sonic_grenade: the dome and ring; sonic_grenade_flash: godray
shafts) with light_sonic_grenade and the sound f36fb063 at the first blast frame; decal
h_fb24bcb7; its trail grenade_trail with f6dbdb17. Measured from the recording
(todo/reference/Sonic Grenade.mp4, the reference and tester agents' frames; the second blast at frame
449, camera still): a glowing dome growing from +0.03 s, flattening into a ground ring at
~0.25-0.3 s, godray shafts +0.27-0.85 s, the glow gone by ~1 s; hits at +0.17 s (~2 m),
+0.23 s and +0.47 s; no camera shake.

* **The damage comes with the ring** (an inference from those times): every living body within
  the 10 m when it goes off is hurt once, d / 11.68 m/s after it (sonic_grenade.emt's speed at
  its first key), no sooner than the other blasts' 0.1 s: +0.17 s at 2 m, +0.43 s at 5 m,
  +0.86 s at 10 m (on the first frame at or after that time). A body out of the radius by then
  is missed. Damage max falling to nothing at the radius (the other blasts' rule), times the
  damage-type factor. The damage keeps that launch speed, but since #109 the drawn dome and
  ring slow under their air field (below), so past ~2 m it runs ahead of them: at 5 m by
  0.43 s, where the ring passes 5 m at ~0.64 s. The speed stays, held by the recorded hit at
  ~2 m.
* **The thrower** takes 0.653 x Damage max x (1 - d / 5 m): 28 HP at 2 m, nothing from 5 m
  (on STANDARD: measured there, it's taken through the difficulty step like the Frag's, see
  **Damage**). Fitted to the recording's two throws, not the game's formula: Tex lost ~28 HP at ~2 m (T1,
  below the data's minimum of 39) and nothing at ~5 m (T2: his health frame flashed red, the
  bar didn't move, no tint; with ~9.5 HP left a flat share would have killed him). A thrower at
  1, 3 and 4 m (a new shot) would settle the shape. The red tint comes only with a hit of
  1 HP or more on the player (`TINT_MIN`, a guess: the falloff still gives a few tenths of an
  HP at 5.0 m, measured from the pelvis, where T2 had no tint); it isn't scaled with the
  damage, since only the Frag's ~12.5 HP tint was measured.
  The tint quad keeps the picture's alpha (`KeepAlpha`, play_grenade.rs), which carries the
  glare's key (#289, levels.md § The glare). The game lays the tint over the finished picture,
  after the glare; the demo multiplies it in before, so while it's on the glare dims with it.
* **Nobody is knocked down by it** (the recording's Tex and an enemy ~1 m away stayed up). Before #471
  a hit of 15 HP or more floored a body two times in three and the ring's hit held the body's
  knock-down cooldown to keep it up; the game moves no living body with a blast, so none is knocked
  down by any now and the cooldown trick is gone.
* **The dome, the ring and the godrays** (`src/ale_fx.rs`, `GAME_BLASTS`, #109): grenade_sonic
  is drawn under the game's particle rules, each read from the code (code-map
  [effects-ale.md](../code-map/effects-ale.md)). Before #109 three of them were fits to this
  recording (below, "Before").
  * **How many** (FUN_00065800, `game_count`, `Compiled::counted`): sonic_grenade.emt has no
    frequency and no initial count, and two emit-count keys, 27.6 at 0.007 s and 38.3 at
    0.297 s. The game makes a key's particles once, truncated, in the game frame (1/30 s) whose
    time passes it: 27 in the first frame (the dome), 38 in the frame that ends at 0.30 s (the
    ring). sonic_grenade_flash.emt's 45.5-47 a second make 1.52 a frame, truncated to one: 15
    godrays over its 0.5 s. The demo spawns a grenade's blast with no LOD sphere
    (play_grenade.rs, `AleEffect::once` without `with_lod_sphere`), so its LOD stays 1, near,
    at every distance, and the LOD curves take nothing off (the dome's emitter is x1 from LOD
    0.585 up and x0.11 at 0.41 and below, the godrays' x1 at every LOD; Appearance_LODCurve,
    0x0c53b008, is 0.99 near). Passing the effect type's bounds (h_0c18f6cc's radius 22 m) is a
    follow-up. No cap on live particles was found (the issue's comment).
  * **Where they go** (`Compiled::game_spawn`): the cone's spawn (0x2aa190) throws a particle
    between 2 MinSpread - MaxSpread and MaxSpread off the vertical, 0.3 m out along its own way
    (MinRadius = MaxRadius = 0.30 m): the dome's 27 at 0.7-76 degrees (MinSpread 28 -> 90 and
    MaxSpread 74 -> 90 over 0.25 s) and 12.3 m/s, the ring's 38 flat, at 90 degrees and
    16.9 m/s. The godrays' FxCubeEmitter (0x2b17c0) throws them 26-83 degrees off the vertical
    at 5.8 m/s.
  * **The air field** sonic_grenade_air.fld (FxAirField) runs as the game runs it (`AIR_RATE`;
    0x2aa800, 0x2aa890, 0x2aa8f0): once a game frame each of its particles' velocity goes
    dt x Approach x 4 (at most all) of the way to the wind, Magnitude 0.004 m/s along the
    field's up, so a drag. Approach falls 0.80 -> 0.15 over 0.43 s: 10.7% of the way a frame at
    the start, 2% from 0.43 s. Run on the particles a game frame at a time (#109's review; not
    measured on the drawn quads' edges), the rule puts the dome's 3.8-4.3 m out at 0.57 s and
    the ring's 4.9-5.2 m at 0.63 s, 6.1-6.5 m at 0.73 s and 8.4-8.8 m at 0.93 s, near the end
    of their ~0.9 s life.
  * **How they're drawn** (the particle shader 0x3b8bf8, `FACING`, since #286): the dome's and
    the ring's quads (sonic_grenade.app: 0 -> 5.5 m over a quarter of their life, facing 2 with
    AngleFadeOut) lie square to their way out and fade seen edge-on, so the dome is a
    see-through shell with a brighter rim, and the ring a band of quads standing round the
    blast, from above a ring with a dark middle. The godrays (sonic_grenade_flash.app:
    godray.tga, ScaleY 0.5 -> 15.8, facing 3, shape 3) stand on their particles along their way
    out, turned about it to the eye: shafts leaning out of the blast all round.
  * **Before** (#81, #286): the dome's 28 at once, then the emit count read as a rate (~11
    more over its 0.35 s, `EMIT_COUNT_RATE`): no second burst, so the ring was the dome's last
    quads, a haze. The air field off: the first version's fit, Approach once each 1/6 s, held
    the dome in a white ball. The godrays built about the world's up (`VERTICAL_STREAKS`, a
    guess): ~22 upright broad columns. Thrown 54-83 degrees out by the demo's own spawn (#164),
    along their motion they had lain nearly flat as a glare; the game's 26-83 stands most of
    them up. Tried in #81 and not kept: the quads lying along the cone's surface, a funnel
    flattening into a disc (from above a filled disc, not a ring). The Energy's stun_hit_s
    godrays aren't changed.
* **The decal** (`play_fx.rs`, `GAME_PASS_DECALS`, #109): h_fb24bcb7 (the gear of rings
  h_e5fd7278, 3 x 3, RGBA 10 10 20 200, decal-type DT_SPHERICAL, 60 s with a 2 s fade) is drawn
  as the game's decal pass draws it (FUN_002175e0, as the character types' blood is): the ground
  x lerp(1, min(1, tint + 1 - the texel's alpha), 0.78) in stored values, the type's alpha
  baked into its factor texture (left to Bevy, which lerps in linear light, the alpha left 0.50
  of the ground in its middle where the console leaves 0.25). FUN_0022ca20 lays a weapon's decal
  through the decal manager (FUN_00213e60) at scale 1 and alpha 1, and FUN_00217920 reads the
  width and height as half sizes: a 6 m quad, x 0.25 where the texture's alpha is 1 and ~0.64
  where it's 0.5. Over the take's dark ground that's a soft black oval whose rings are lost in
  the dark; on the demo's lighter floors they still show, faintly. DT_SPHERICAL (FUN_00217920:
  the decal is pressed along the mean normal of the triangles it covers, the mapping still
  planar) is the flat quad on the ground's normal on flat ground; like every decal it isn't laid
  over uneven ground. Before, it was alpha-blended at the scorches' rule: hard dark concentric
  rings. The other blasts' scorches keep that rule (`spawn_decal_alpha`, checked against the
  Frag's recording). It is still laid 0.7 s after the blast (`DECAL_DELAY`, every grenade's);
  the take first shows it at ~+1 s, as the glow fades.
* `BF_GRENADE_LOG` prints, per body in reach, when the ring will reach it and when it hits;
  `BF_COMBAT_LOG` the damage.

Verified (15 fps; scratchpad `s81/`):
* Test map, `--test BF_TEST_GRENADE_TYPE=Sonic BF_TEST_GOTO=0,4,0,4 BF_TEST_THROW=1.5,0.4
  BF_TEST_INSTANT_KILL=0 BF_TEST_TARGET=1 BF_CAMERA_PITCH=-0.3 BF_CAMERA_DISTANCE=6
  BF_VIEW_YAW=0.9 BF_GRENADE_LOG=1 BF_COMBAT_LOG=1` (`W1`): blast at t 2.80; due times
  Brutus +0.28, Tex +0.43, Hawk +0.46, Flint +0.51 s, hit on the next 15 fps frames (+0.33,
  +0.47, +0.47, +0.53 s; the first version hit a frame early); Brutus 40.6 HP at 4.3 m, Tex
  (the thrower) 0.1 at 5.0 m, Hawk 18.5, Flint 3.4; nobody floored, no "knocked down" lines.
  With `BF_TEST_THROW=1.5,0.15` (`W2`): Tex 7.8 HP at 4.2 m. After `TINT_MIN` (`W4`): the
  same hits, and Tex's 0.1 HP comes with no tint.
* sdm_e34 (`BF_MAP=sdm_e34 BF_TEST_GOTO=-44.4,15.5,-44.4,16.3`, the same throw and camera):
  Tex (the thrower, 4.9 m) takes 1.1 HP and the tint (the recording: nothing at ~5 m; a thrower
  0.1 m farther gets no tint, `TINT_MIN`).
* **The look against T2 (#109; 30 fps, scratchpad `t109dev/`).** sdm_e34, one blast with the
  camera still: `BF_MAP=sdm_e34 BF_NO_FADE=1 BF_TEST_GOTO=-78.4,5.1,-78.4,4.6
  BF_TEST_GRENADE_TYPE=Sonic BF_TEST_EXPLOSION=1 BF_TEST_EXPLOSION_AT=1.5
  BF_CAMERA_AIM_AT=-78.4,29.14,-0.9 BF_CAPTURE_FPS=30 BF_CAPTURE_FRAMES=130` (the blast at
  t 1.53 s, frame 46, 6 m ahead of Tex on the metal floor; two runs gave identical frames),
  beside T2 from its frame 449 at matching times (`side_one3_a.png`, `side_one3_b.png`):
  * +0.1-0.2 s: a dome in both, the demo's whiter and ~1.5x as wide (rough, by eye against
    Tex);
  * +0.3 s: the ring's 38 leave the dome's foot as a bright band low round the blast, as the
    take's band at its base;
  * +0.4-0.5 s: in both a ring on the ground with a dark middle and godrays leaning out of it:
    the take's two or three narrow blue shafts, the demo's several, paler and broader, all round
    (T1 and T3 show more than two at a time too);
  * +0.6 s: the ring ~5 m out in both (the rule's 4.9-5.2 m at 0.63 s): the ticket's "past
    ~9 m by +0.6 s" doesn't hold up against Tex, ~5 m from the T2 blast. The demo's band is a
    broad pale disc and wall where the take's is a faint thin band: the 5.5 m quads' faint
    margins summed in linear light (#104, below);
  * +0.7-0.9 s: the glow and the godrays gone by ~0.9 s in both;
  * the decal, +1.6 s (`decal_cmp_545.png`): a soft dark oval in both, the demo's ~1.3x the
    take's across (by eye against Tex: the code's 6 m quad is under ~0.55 of the ground over
    ~3.6-3.9 m; the take's oval measured ~2.2-3.3 m, an older measure ~2.5x Tex's height).
    Nothing in the code read makes it smaller (FUN_0022ca20's scale 1, the half sizes): left at
    the code's size. The decal manager's size jitter (its type's +0x30) is taken to be nothing
    here, a guess: which attribute feeds it is open (code-map FUN_00190c40), and if it's
    h_03d424da that is 0 in this decal. On the test map's lighter floor
    (`--test BF_TEST_GOTO=0,4,0,3.5 BF_TEST_GRENADE_TYPE=Sonic BF_TEST_EXPLOSION=1
    BF_TEST_EXPLOSION_AT=1.5 BF_CAMERA_AIM_AT=0,-1.05,-2`, `flat_decal3.png` beside main's
    build): the same size, darker than main's, its gear's rings fainter but there.

  **Doesn't match** (#104's, or not settled): the colours (whiter and paler than the take's
  dark blue), the ring a broad pale disc rather than a thin band, the godrays broad and pale,
  the early dome ~1.5x wide (all the additive rule's faint margins, #104); more godrays at once
  than T2 shows clearly (the code's 15 over 0.5 s, 26-83 degrees all round; nothing found that
  hides some); the decal ~1.3x wide and laid at +0.7 s where the take shows it at ~+1 s.
* **The look and the additive blend (#104).** The dome too wide early, its saturation, the
  characters inside it turning pale grey-blue and the broad godray columns all come mostly
  from how added sprites are summed. The demo adds each sprite's colour as linear light: over
  a dark ground a sprite's faint soft edge (a stored 0.02) shows as a stored ~0.15, so the
  5.5 m quads' and the godray texture's wide faint margins show where the console's would
  vanish. A test (not kept) turned each Sonic sprite's colour x alpha x texel into linear
  light first, as a stored value (exact for one sprite over black): on sdm_e34 the added
  colour came to 0.53-0.62 : 0.75-0.79 : 1 (the recording's 0.53 : 0.77 : 1; linear: 0.70-0.77
  : 0.85-0.91), no white pixels, the godrays narrow and Tex unlit - but far too faint, because
  overlapping sprites then sum in linear light (N sprites give N^0.45 x one, where the console
  gives N x one): a thin pale dome, the ring and shafts nearly gone (scratchpad
  `s81/side_dka/b.png`: recording, linear, stored per sprite, over the darker floor at
  -78.4,0.6). Matching the console needs the added sprites summed in stored values (e.g. drawn
  to their own buffer and added as stored values), a renderer change for every added sprite:
  left to #104. Until then the Sonic stays on the shared linear rule.
* The other effects (#109), against main's build (fff532b) with `tools/capture_diff.py frames`,
  30 fps: the other six grenades on sdm_e34 (the command above without `BF_TEST_EXPLOSION_AT`,
  75 frames, each `BF_TEST_GRENADE_TYPE`), the Therm Sweeper (`--test BF_TEST_GOTO=0,4,0,-10
  BF_TEST_WEAPON="Therm Sweeper" BF_TEST_FIRE=hip`, 60 frames) and the gun's muzzle effects
  (`--test BF_TEST_GOTO=0,4,0,-10 BF_TEST_FIRE=hip`, 45 frames): identical on every frame.
