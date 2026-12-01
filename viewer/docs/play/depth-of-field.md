# The screen's depth of field (#38)

The blur when the player is hurt, and the blur in the scope: one pass in the original, the
camera block's depth of field (`FUN_000702a0`, 0x7173c-0x7188d) and the renderer's stage 8
(`FUN_000e7d40`), whose composite `FUN_000e5730` draws shader **0x1e** in mode 2. The reading of
the code is `todo/38-depth-of-field/answers.md` (the analyst's); this page is what the demo does with
it. An earlier version of the page (and the ticket's comments) had the depth in **metres** and the
low-health bias as `hp / 0.5 - 1`: both were wrong, see "What the first version got wrong" below.

## What the game does

**The camera block** writes three bytes each frame, and the composite's constants are those bytes
exactly (the begin-render 0x6c3c0 turns them into R+0x11c, +0x118 and +0x120; `FUN_000a4d80` clamps,
x 255 and rounds them back into the combiner's constant bytes):

| | S (cam+0x117) | focus (+0x118) | bias (+0x119) |
|---|---|---|---|
| **Scoped and alive** (cam+0x4c bit 3) | 255 (S 1) | the aim ray's hit point's depth along the view, clamped to near..far, eased at 1000 m/s (cam+0x1f8; taken at once on the first scoped frame), as a byte: `trunc(255 z(d))` | 127 (bias -1/255: "0" within a byte step) |
| **Alive, not scoped, hit points under half the max** | 204 (`trunc(255 x 0.8)`) | the byte of the character's **root, the hips** (the node's translation, `FUN_0010fda0`), its depth along the view axis from the live camera, in the same formula | `trunc(127.5 k)`, `k = 1 - clamp(hp / max, 0, 0.5) / 0.5` |
| Dead, or half health and up | off (the default branch clears bit 3) | | |

- **The low-health bias is `-hp / 0.5`** (hp the share of the max): the renderer reads the byte as
  `bias = byte x 2 / 255 - 1 = k - 1`, so it is -1 just under half health and 0 at death. **The
  blur grows as health falls**, from nothing at half to everything at death. Nothing eases: the
  bytes follow the hit points and the camera frame by frame, and the effect goes off the frame
  health reaches half, with no fade (the block runs while `k` is above 0).
- A cutscene or script state sets mode 3, a different soft-contrast effect (shader 0x11): not this.
- The follow camera's own archetype has the effect off (h_fa21933f false on every follow camera),
  so there is nothing to blend from.

**The depth is compared as z-buffer bytes, not metres.** `z(d) = (1 - near / d) far / (far - near)`
is the projection's own value for a surface `d` metres deep (`FUN_0006ee30`; 0 at the near plane, 1
at the far), with the follow camera's clip planes: near 0.1 and far 250 on 36 levels (e34,
sdm_e34, the tutorial ...), 100 on e06, e10, m01, m05, mp4 and sdm_e10, 300 on m07_c and sdm_m07,
350 on m02, 800 on m14_c and m14_d. `d` is the depth along the view axis (the view matrix's z),
not the distance from the eye. The pixel's byte is the depth surface's top 8 bits: the D24S8
buffer is fixed point (MinZ 0, MaxZ 1: z x 16777215), read as A8R8G8B8, so `t0.a =
floor(z x 16777215) >> 16`, and the cleared sky (1.0) is 255. The focus byte is `trunc(255 z)` (the
camera's `_ftol`). **The two quantisers differ**: a surface exactly at the focus distance reads one
byte deeper than the focus byte (for almost every distance past 1 m).

**The composite** downsamples the picture to half and quarter size (2x2 box steps), then draws one
full-screen quad, SRC_ALPHA over the frame, with the depth buffer bound as a texture. Shader 0x1e:

```
rgb   = 1/4 sharp + 1/2 half + 1/4 quarter
alpha = clamp(64 (2S - 1) |t0.a - focus| + bias, 0, 1)            (S, t0.a, focus in 0..1)
      = clamp((64 (2S - 1) n + 2 bias_byte - 255) / 255, 0, 1)    (n = |depth byte - focus byte|)
```

In byte steps `n`, the scope's alpha (S 255, bias byte 127) is `(64 n - 1) / 255`: **0, 0.247, 0.498,
0.749, 1** for n = 0..4. At low health (S byte 204, 2S - 1 = 0.6) a step is 38.4 / 255 = 0.15 of
alpha, against the bias: `(38.4 n + 2 bias_byte - 255) / 255`.

**The depth bytes** (near 0.1, far 250; `depth_byte` and the aim's `focus_byte` in `play_dof.rs`, from
answers.md §4). A byte step is 0.2 m wide near the camera and tens of metres wide far off:

| depth byte | surfaces at (m) | focus byte | aim points at (m) |
|---|---|---|---|
| 255 | 23.23 to 250, and the sky | 255 | 250 only (the far clamp: a ray that hits nothing) |
| 254 | 12.18 to 23.23 | 254 | 23.15 to 250 |
| 253 | 8.25 to 12.18 | 253 | 12.14 to 23.15 |
| 252 | 6.24 to 8.25 | 252 | 8.22 to 12.14 |
| 251 | 5.02 to 6.24 | 251 | 6.22 to 8.22 |
| 250 | 4.20 to 5.02 | 250 | 5.00 to 6.22 |
| 249 | 3.61 to 4.20 | 249 | 4.18 to 5.00 |
| 248 | 3.16 to 3.61 | 248 | 3.59 to 4.18 |
| 247 | 2.81 to 3.16 | 247 | 3.15 to 3.59 |
| 246 | 2.54 to 2.81 | 246 | 2.80 to 3.15 |

(The bands move by a few percent with the far plane: far 100 starts byte 255 at 20.4 m, 350 at 23.9
m.) So **in the scope aimed at a far wall** (focus 254, anything from 23.2 m up): under 5 m fully
blurred, 5.0-6.2 m 75%, 6.2-8.3 m 50%, 8.3-12.2 m 25%, **12.2-23.2 m sharp**, and the far field,
the wall and the sky 25% (n = 1: 81% sharp + 12.5% half + 6% quarter, a soft edge, not a blur).
**Aimed at a figure 5.2 m off** (focus 250): 4.2-5.0 m sharp, the figure itself 25%, 6-8 m 50%.

**At low health** the focus byte is the hips' depth, which is the boom to a few centimetres: at a
level view Hawk 2.9 m (byte 246), Flint 3.2 and Brutus 3.4 (247), Tex 3.9 (248); one byte more of
focus moves every pixel's `n` by one, 0.15 of alpha. The bias byte by hit points:

| hp | 49.9% | 47.6% | 45% | 40% | 35% | 25% | 20% | 14% | 10% | 5% | 1% |
|---|---|---|---|---|---|---|---|---|---|---|---|
| bias byte | 0 | 6 | 12 | 25 | 38 | 63 | 76 | 91 | 102 | 114 | 124 |
| far field and sky, Tex (n = 7) | 0.05 | 0.10 | 0.15 | 0.25 | 0.35 | 0.55 | 0.65 | 0.77 | 0.85 | 0.95 | 1 |
| far field and sky, Brutus (n = 8) | 0.20 | 0.25 | 0.30 | 0.40 | 0.50 | 0.70 | 0.80 | 0.92 | 1 | 1 | 1 |

A band `n` byte steps from the focus starts to blur when the bias byte reaches `(255 - 38.4 n) / 2`:
the character's own band (n <= 1) stays sharp down to 7.3% (bias byte 109), the band behind or in
front of him (n = 2) from 14.7%, n = 3 from 22.5%, n = 4 from 30%, n = 5 from 37.5%, n = 6 (Tex's
12-23 m) from 45% (0.10 at 40%, 0.90 at death: it never reaches 1), and the far field (n = 7 or 8) from
the first byte below half.

## What the demo does

`dof.wgsl` draws that shader in `play_dof.rs`'s own render node (`DofLabel`), between the
tonemapping and the Vengar view's pass: so before the scope view's pass and the HUD, as the game's
stage 8 runs before its HUD (the scope's frame and the bars stay sharp over the blur).

- **The bytes** (`scope_bytes`, `low_health_bytes`, `update`): the table above. The scope's focus is
  `reticle::Reticle::depth` (the centre ray's hit point along the view), clamped to the map's
  follow-camera clip planes (`Game::follow_cameras`, near 0.1) and eased at 1000 m/s, taken at
  once on the scope's first frame; the flag clears whenever the character isn't scoped and alive. The
  low-health focus is `missile::root_point` (the hips: the feet + the clip's root-height) dotted
  with the live camera's forward from its transform, each frame, with nothing eased. `k` and the
  bias byte are worked in single precision in the game's order, so 30% is a knife edge (127.5 x 0.4 is
  51.0 in the real numbers and 50.99999 in single precision: byte 50).
- **The depth**: Bevy's depth texture is reverse-Z, its value the camera's near / z (0 where nothing
  was drawn). The shader turns it into metres, then `z_buffer(d)`, then `floor(floor(z x 16777215) /
  65536)`, and **the sky and anything past the far plane are byte 255**, nothing drawn is the far end,
  not the near plane. A surface nearer than the near plane is byte 0. With MSAA on the texture is
  multisampled, so the pass has two pipelines and reads the pixel's sample 0
  (`#ifdef MULTISAMPLED`); the camera's depth gains `TEXTURE_BINDING`.
- **The half and quarter copies** are box samples of the picture: a tap where four pixels meet is
  their 2x2 average (the half-size copy), and four such taps a second apart the 4x4 box (the
  quarter-size copy): the same two 2x2 downsample steps without separate targets.
- **Off** is S byte 0: the node draws nothing, so nothing is added to or removed from the camera.
- **The picture's values**: read and written as sRGB, the console's frame-buffer values, as the
  scope view's pass does.

## What the first version got wrong (corrected 2026-12-01)

The first version (the ticket's comments 2-4, todo/283 leads §4.3 and this page before) compared
**metres** (`alpha = 64 (2S - 1) |z - focus| + bias`, "the game's, so |z - focus| is metres"), took the
bias as **`hp / 0.5 - 1`**, put the low-health focus at a **3.2 m stand-in** (`DOF_SELF_DEPTH`) eased
like the scope's, and said "at S 1 the alpha reaches 1 about a centimetre past the focus". The code
says otherwise: the shader's `z` and `z_focus` are z-buffer bytes, so `64 |dz|` is 0.25 of alpha a
byte step (a step is 0.2 m to tens of metres wide), not 64 a metre; the bias is `k - 1`, which grows
as health falls (`hp / 0.5 - 1` runs the other way: it is -0.04 at 48% and -1 at death); and the
focus is the hips' depth along the live view, not a constant. Measured on e40's beach (Tex, the
cliff, the edge energy of the picture's high frequencies, 100% = full health): the old build left
**47% at 47.6%, 25% and 10% alike**, a step (its metres made everything but a one-centimetre band
fully blurred the moment health was under half); the new one 97% at 49.9, 94% at 47.6, 84% at 40,
67% at 25 and 52% at 10.

## What the demo shows

- **Low health** (Tex, e40's beach, the cliff 45-60 m off, `BF_TEST_HEALTH`): bias bytes 0, 6, 25,
  63 and 102 at 49.9, 47.6, 40, 25 and 10% as predicted; S byte 204; focus byte 248 (the hips
  4.02 m deep with the camera pitched down 0.05); the far field's alpha 0.05, 0.10, 0.25, 0.55, 0.85
  (n = 7). In the alpha view (`BF_DOF_VIEW=alpha`) the character's silhouette is 0 at 25% and at 10%,
  the ground steps up in bands from 0 near the camera to the far-field value, and the cliff and
  the sky are flat at it. The cliff's edge energy falls 100, 97, 94, 84, 67, 52% over 100, 49.9,
  47.6, 40, 25, 10%: a soft growth, as the code says (the mix is a 2x2 and a 4x4 box, so even at
  alpha 0.85 a rock texture keeps over half its detail).
- **#35 take07**, Brutus at 47.6% (50 of 105 hit points) in front of e34's gate, the demo with
  `BF_MAP=e34 BF_CHARACTER=brutus BF_TEST_GOTO=-55.78,30.28,-58.2,40.0 BF_TEST_GO_AT=999
  BF_TEST_HEALTH=50`: bias byte 6, focus byte 248 (the hips 3.76 m deep), the gate wall about 10 m
  off (n 5 or 6: alpha 0): **all 30 frames are the same, pixel for pixel, as at full health**, where
  the take shows no blur either (edge energy within 3% of the picture at 62% health). Main's old
  build blurred all 30 frames (mean difference from full health 1.34).
- **The scope aimed far** (Hawk on the flat floor, `BF_CAMERA_AIM_AT=4.5,-1.05,-30`: the ray ends
  52.6 m out, focus byte 254; the far floor and the sky are byte 255): the alpha view with the HUD
  off, down the centre column: **0.247** over the sky and far floor (rows 0-419, byte 255), **0**
  (420-538, byte 254: 12.2-23.2 m), **0.247** (539-657, byte 253) and **0.498** (658-719, byte
  252): the band table above. On e40's cliff (Hawk at #60 take07's spot, the crosshair's ray over
  the cliff foot ending at its 50 m range: "scope focus 49.96 m deep: byte 254 (a surface there
  reads 255) ... the far field and the sky at alpha 0.25") the pass on against off changes the
  picture by a mean of 0.32 levels (at most 11-14): an edge's worth of softness, which does not
  read at a glance, and the cliff looks as crisp as in that take (compared by eye). **That does not
  settle the one-step mismatch**: if the console's texel and focus quantised alike the wall would be
  exactly sharp (n = 0) and the 12-23 m band 25%, and a wall at 25% against a wall at 0 is not
  something the footage can tell apart (see "Not checked").
- **The depth byte against geometry** (the flat floor, `BF_DOF_VIEW=depth`): the drawn byte equals
  the byte worked out from the camera's pinhole and the floor plane in 480 of 482 rows of each of
  three columns, the other two a row off at the band edges (5.0 and 4.2 m); the alpha view, from
  the same camera and the log's bytes, differs by more than 2 levels in none.
- **The alpha against the formula, pixel by pixel** (a depth view and an alpha view of the same
  frame, which repeats, with the HUD off; every pixel's byte against its alpha): the scoped ruler
  (five dummies at 3-22 m, the ray 52.6 m out, S 255, focus 254, bias 127: 8 bytes between 246 and
  255 over 920 000 pixels) has each byte at exactly one alpha, the formula's, 0, 63, 127, 191 and
  255 of 255 for n = 0, 1, 2, 3 and 4 or more (byte 255, the far field and the sky, and 253 both at
  63); e40's beach at 25% (S 204, focus 248, bias 63: 16 bytes, 240 to 255) has 0 up to n = 3 and
  25, 63, 101, 140 and 178 for n = 4 to 8. No byte differs from the formula by more than a level.
- **Healing and dying**: a medkit from 40 hit points takes the pass off at 50% in one step (no
  fade); a death turns it off on the death frame (`BF_DOF_LOG`'s "off").
- **Scoped at low health**: the scope's block wins (S 255, bias 127, focus the ray's), and on leaving
  the scope the low-health focus is the hips' depth along the live camera, which first sits at
  0.6 m and moves out with the camera's boom: no easing of its own.
- **Regressions**: five scenes of 60 frames at full health with no scope (sdm_e34's run, the flat
  test map, e34's Brutus, Brutus's Vengar view, the tutorial's start): **0 frames differ** from
  main (0584b22). The HUD, the scope's frame and the Vengar view draw after the pass and are
  unchanged (the alpha view shows the HUD and the frame over the grey).
- **Tests**: 8 in `play_dof.rs` (the depth byte against answers.md §4's bands and the other far
  planes, the focus byte's truncation and the two quantisers, the alpha in byte steps, the scope's
  bands, the bias bytes by hit points 0 / 6 / 25 / 63 / 102 and the rest of the table, the blur
  growing as health falls and the character's band staying sharp, the hook's windows, the focus's
  ease), 118 lib and 453 demo tests pass.

## Checking it

- `BF_DOF_LOG=1` prints a line each time the bytes change: when the effect comes on and off, its
  kind (scope or low health), the focus distance and byte, "a surface there reads" (the texel's
  byte at that distance, the mismatch), S, the bias byte and the bias, the health (the hook's
  share, marked, while `BF_DOF` holds the pass) and the far field's alpha.
- `BF_DOF=<from>-<to>[:<hp%>],...` holds the low-health pass on over those seconds whatever the
  health or the scope, as if the hit points were that percentage of the max (25 by default; bias
  byte 63), so the on and off play in one run.
- `BF_DOF_VIEW=alpha|depth|off`: `alpha` draws the blend's alpha as grey (white is fully blurred)
  and `depth` the depth byte as grey (rows of 245-255 look all white: read the values, not the
  look), both instead of the picture; `off` leaves the pass out (an A / B of the same frame).
  `BF_NO_HUD=1` hides the HUD and the scope's frame, which draw over the views.
- Low health: `BF_TEST_HEALTH=<hp>` starts the character at that many hit points (Tex has 115: 54.74
  is 47.6%); `BF_TEST_HURT=<character>,<amount>,<s>` takes them down in play (play_chatter.rs; a hit
  of 15 or more knocks him down for a few seconds, which moves the camera). The scope: the scope's
  own hooks (`play/scope.md`: `BF_TEST_SCOPE`, `BF_TEST_SCOPE_PRESS`, `BF_SCOPE_LOG`) and
  `BF_CAMERA_AIM_AT=x,y,z` (play_camera.rs) to put the crosshair's ray on a point.
- A recipe of the floor's stripes: `--test BF_CHARACTER=hawk BF_TEST_SCOPE=1,1.0 BF_NO_HUD=1
  BF_TEST_GOTO=4.5,20,4.5,20 BF_CAMERA_AIM_AT=4.5,-1.05,-30 BF_DOF_VIEW=alpha`, 40 captured frames;
  the pixels of frame 35, column 640, give the bands.

## Not checked

- **The one-step mismatch** (the texel's `floor(z x 16777215) >> 16` against the focus's
  `trunc(255 z)`) is implemented as the code says. Whether the console's depth texel really is that
  top byte is not seen: it needs the shot list's B1 (the scope on a far wall with figures at 2, 5,
  10 and 20 m: if the wall is as sharp as the 15-20 m figures the two quantise alike) or a gdb read
  of the depth word at the crosshair pixel against cam+0x118.
- **The game's live bytes** (the shot list's C2 / B4: cam+0x117 .. +0x119, +0x1f8, R+0x110 ..
  +0x120 through the health steps and the scope) are not read. The bias byte's direction rests on
  the code and on take07's "no visible blur" at 47.6%.
- **The strength against the original** at low health below half (the shot list's C1) and the scope
  with a near object against a far wall are not filmed.
- **A hit's knock-down, crouching and a squad switch** change the hips' place and the camera: the
  focus follows them each frame as the code says, but no take compares it.
