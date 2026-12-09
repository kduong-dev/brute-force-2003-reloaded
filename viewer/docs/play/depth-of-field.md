# The screen's depth of field (#38)

The blur when the player is hurt, and the blur in the scope: one pass in the original, the
camera block's depth of field (`FUN_000702a0`, 0x7173c-0x7188d) and the renderer's stage 8
(`FUN_000e7d40`), whose composite `FUN_000e5730` draws shader **0x1e** in mode 2. The reading of
the code is `todo/38-depth-of-field/answers.md` (the analyst's); this page is what the demo does with
it. An earlier version of the page (and the ticket's comments) had the depth in **metres** and the
low-health bias as `hp / 0.5 - 1`: both were wrong, and the first fix missed the combiner's **stage
clamp** (§11 of the answers), which makes the far field at low health `2 bias_byte / 255`, the same
for every character: see "What the first version got wrong" below.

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
- **A camera whose target isn't a character runs no block at all.** FUN_000702a0 keeps its target
  as a character at [esp+0x28] only when its object type is 3 (0x702d9-0x702f4), and at 0x71335
  (`cmp [esp+0x28], 0; je 0x71839`) jumps past the scope's and the low-health branches without one.
  The turret's view while the player runs one is such a camera (#476), so a body under half health
  doesn't blur it.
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
alpha = clamp(min(1, 64 (2S - 1) |t0.a - focus|) + bias, 0, 1)                   (S, t0.a, focus in 0..1)
      = clamp(min(1, 64 (2S - 1) n / 255) + (2 bias_byte - 255) / 255, 0, 1)    (n = |depth byte - focus byte|)
```

**The `min` is the stage clamp.** Stage 6 writes the slope term (`4 |r1.a|`) to r0, every
general-combiner stage's register write is clamped to [-1, 1] (the NV2A's; xemu's translator emits
`clamp(..., -1.0, 1.0)` for each stage), and stage 7 reads r0 back and adds the bias as a separate
sum. So the slope saturates at 1 **before** the negative bias is added. The scope's alpha (S 255,
bias byte 127) is `min(1, 64 n / 255) - 1/255`: **0, 0.247, 0.498, 0.749** for n = 0..3 and **0.996**
from n = 4. At low health (S byte 204, 2S - 1 = 0.6) a step is 38.4 / 255 = 0.15 of alpha up to n = 6
and the slope is 1 from n = 7, so every pixel 7 or more steps from the focus, which is the whole
far field, has the same alpha, **`2 bias_byte / 255`, about k, whatever its depth and whichever
character it is**.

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
blurred (0.996), 5.0-6.2 m 75%, 6.2-8.3 m 50%, 8.3-12.2 m 25%, **12.2-23.2 m sharp**, and the far
field, the wall and the sky 25% (n = 1: 81% sharp + 12.5% half + 6% quarter, a soft edge, not a
blur). **Aimed at a figure 5.2 m off** (focus 250): 4.2-5.0 m sharp, the figure itself 25%, 6-8 m 50%.

**At low health** the focus byte is the hips' depth, which is the boom to a few centimetres: at a
level view Hawk 2.9 m (byte 246), Flint 3.2 and Brutus 3.4 (247), Tex 3.9 (248). The focus byte only
places the **near** bands (one byte more moves every nearer pixel's `n` by one, 0.15 of alpha); the
far field, past 23 m and the sky (byte 255), is 7 steps or more from any of them (Tex 7, Brutus and
Flint 8, Hawk 9) and so has the one alpha. The bias byte by hit points, and the alpha of each band
(answers.md §8 and §11.3, the corrected tables):

| hp | 49.9% | 47.6% | 45% | 40% | 35% | 30% | 25% | 20% | 14% | 10% | 5% | 1% |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| bias byte | 0 | 6 | 12 | 25 | 38 | 50 | 63 | 76 | 91 | 102 | 114 | 124 |
| **n >= 7, the far field and the sky, every character** | 0 | 0.047 | 0.094 | 0.196 | 0.298 | 0.392 | 0.494 | 0.596 | 0.714 | 0.80 | 0.894 | 0.973 |
| n = 6 (12-23 m for Tex) | 0 | 0 | 0 | 0.100 | 0.202 | 0.296 | 0.398 | 0.500 | 0.617 | 0.704 | 0.798 | 0.876 |
| n = 5 | 0 | 0 | 0 | 0 | 0.051 | 0.145 | 0.247 | 0.349 | 0.467 | 0.553 | 0.647 | 0.725 |
| n = 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0.096 | 0.198 | 0.316 | 0.402 | 0.496 | 0.575 |
| n = 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0.048 | 0.165 | 0.252 | 0.346 | 0.424 |
| n = 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0.015 | 0.101 | 0.195 | 0.274 |
| n = 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0.045 | 0.123 |

(30% is a knife edge: 127.5 x 0.4 is 51.0 in the real numbers and 50.99999 in single precision, the
game's, so the byte is 50; the byte at 10% lands on 102.) So **nothing happens on the frame health
crosses half**: the pass comes on with the far field at alpha 0, and the blur then grows linearly
with the lost health, far field first (from the first bias byte, just under 50%), then each band
at its own health: n = 6 (Tex's 12-23 m) from 45%, n = 5 from 37.5%, n = 4 from 30%, n = 3 from
22.5%, n = 2 from 14.7%, the band next to the character (n = 1) from 7.3% (bias byte 109), and the
character's own band (n = 0) never. The far field never quite reaches 1 (0.973 at 1%, 0.996 at
death). Healing back is the same in reverse, a fade to 0, then the switch-off at 50% with nothing
to see.

## What the demo does

`dof.wgsl` draws that shader in `play_dof.rs`'s own render node (`DofLabel`), after the glare
(and so after the Vengar view's pass) and before the brightness pass, the scope view's pass and the
HUD: FUN_000e81e0 runs the glare (0xe8755) and then stage 8's composite (0xe87ca), and the game's
HUD comes after both (the scope's frame and the bars stay sharp over the blur). The pass used to
sit before the Vengar view and the glare; its picture, written with alpha 1, wiped the glare's keys
(they travel in the alpha, levels/liquid-surfaces.md "The glare") and lava lost its glow while the
hit points were under half (#640). Now the glow is blurred with the picture, as the game's.

- **The bytes** (`scope_bytes`, `low_health_bytes`, `update`): the table above. The scope's focus is
  the centre ray's hit point (`reticle::Reticle::point`) measured along the live camera's forward
  (what `Reticle::depth` is for the unshaken view), clamped to the map's follow-camera clip planes
  (`Game::follow_cameras`, near 0.1) and eased at 1000 m/s, taken at once on the scope's first frame;
  the flag clears whenever the character isn't scoped and alive. The low-health focus is
  `missile::root_point` (the hips: the feet + the clip's root-height) measured the same way, each
  frame, with nothing eased. `k` and the bias byte are worked in single precision in the game's
  order, so 30% is a knife edge (127.5 x 0.4 is 51.0 in the real numbers and 50.99999 in single
  precision: byte 50).
- **One focus for both effects** (#429): the focus (cam+0x1f8) and the clip planes it's clamped to
  are the resource `play_dof::Focus`, kept by `update` alone. Flint's scope overlay
  (`play_scope_view.rs`, `settle`) reads it (`depth`, `share`, `far`) for its ring's and smear's
  scales, in PostUpdate after `dof::update`, so it sees the same frame's shaken-view focus and the
  same "taken" flag. Before, the overlay kept a copy of its own (the centre ray's unshaken
  `Reticle::depth`, its own near and far, a flag that `BF_DOF`'s window never cleared), so the two
  could differ by the shake's few centimetres, and by `BF_DOF`'s window (the pass's flag clears
  there, the overlay's didn't: it kept following the ray). `settle` also reads this frame's
  letterbox bars (`script::view` steps them in Update after `update_hud`; the old `update` ran
  before `update_hud` and read the previous frame's), so under a cutscene's letterbox the scope
  frame and overlay now fade on the same frame as the HUD: a one-frame change, and the right one.
  Checked on e34 with `BF_TEST_GOTO` held
  at (-44.4, 15.5), `BF_TEST_SWEEP="30;1.5,6,-8"`, 100 frames: Hawk `BF_TEST_SCOPE=1,1.0` and Flint
  `BF_TEST_SCOPE=2,1.0` (her overlay), and no scope at full health, against the build before: 0 of
  100 pictures differ in each, and the `BF_SCOPE_VIEW_LOG` lines are the same.
- **After the camera shake**: the bytes are made in PostUpdate after `shake::apply_shake`, which
  turns the view a little for a blast. The game shakes the camera before its effect block, so the
  depths are measured through the shaken view the depth buffer is drawn from (read in an Update
  system they would be the unshaken view's). Checked with a kick at 0.5 s: the camera's roll as the
  pass sees it is 0 before and about 0.004-0.013 rad after.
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
- **On a turret** (#476): while the player runs one (`turret_control::connected`, read in `update`:
  no new parameter, no schedule change) there are no bytes, whatever the body's health or scope,
  and `BF_DOF_LOG` says "the view a turret's" when that turns the pass off. The pass is back on the
  frame the view comes back to the body. Checked on e05 with the own-bypass recipe of
  [turrets.md](turrets.md) "Turrets 2" and `BF_TEST_HURT="hawk,55,12.0" BF_TEST_VB=36,15.0
  BF_DOF_LOG=1`: Hawk at 15% from 12.07 s, the turret's view the same as without the hit, and the
  low-health pass from the frame back. With the hit at 1.0 s instead the pass is on until the cut,
  off over frames 161 (the cut's) to 225, and on again from the frame back, 226 (see turrets.md's
  Verified list).
- **The picture's values**: read and written as sRGB, the console's frame-buffer values, as the
  scope view's pass does.

## What the first version got wrong (corrected 2026-12-01, twice)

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
fully blurred the moment health was under half).

**The first fix (b48dc33) missed the stage clamp.** It summed the slope and the bias in one
expression, `64 (2S - 1) n / 255 + bias`, and clamped the sum. Stage 6 writes the slope term to r0 and
stage 7 adds the bias afterwards (answers.md §11), and every stage's register write is clamped to
[-1, 1], so the slope saturates at 1 first. The sum overstated the far field at low health by
0.05-0.35 (Tex's n = 7 / Brutus's n = 8: 0.10 / 0.25 at 47.6%, 0.55 / 0.70 at 25%, 0.85 / 1.0 at
10%, and 1.0 for Hawk's n = 9 there; against 0.047, 0.494 and 0.80 for all of them) and made it
depend on the character. The scope changes by 1/255 only (0.996 for n of 4 or more, where the sum
gave 1).

## What the demo shows

- **Low health** (Tex, e40's beach, the cliff 45-60 m off, `BF_TEST_HEALTH`): bias bytes 0, 6, 25,
  63 and 102 at 49.9, 47.6, 40, 25 and 10% as predicted; S byte 204; focus byte 248 (the hips
  4.02 m deep with the camera pitched down 0.05); the far field's alpha 0, 0.047, 0.196, 0.494 and
  0.80 (n = 7). In the alpha view (`BF_DOF_VIEW=alpha`) the character's silhouette is 0 at 25% and at
  10%, the ground steps up in bands from 0 near the camera to the far-field value, and the cliff and
  the sky are flat at it. The cliff's edge energy falls 100, 98, 88, 70, 55% over 49.9, 47.6, 40,
  25 and 10% (100% at full health and at 49.9: nothing blurs yet): a soft growth, as the code says
  (the mix is a 2x2 and a 4x4 box, so even at alpha 0.80 a rock texture keeps over half its detail).
- **The far field is the same for every character** (the stage clamp; BF_DOF holds the share, the
  real camera and hips: e40's beach, the alpha view and the depth view of one frame, HUD off, every
  pixel's byte against its alpha): Tex (focus 248, the sky and the far ground byte 255 at n = 7) and
  Hawk (focus 246, n = 9, and byte 254 at n = 8 as well) both give the far field **0.196, 0.494 and
  0.800 (grey 50, 126, 204 of 255) at 40, 25 and 10%**; Tex's 12-23 m band (byte 254, n = 6) is 0.098,
  0.396 and 0.702 (answers §11.3: 0.100, 0.398, 0.704). No byte differs from the formula by more than
  a level.
- **#35 take07**, Brutus at 47.6% (50 of 105 hit points) in front of e34's gate, the demo with
  `BF_MAP=e34 BF_CHARACTER=brutus BF_TEST_GOTO=-55.78,30.28,-58.2,40.0 BF_TEST_GO_AT=999
  BF_TEST_HEALTH=50`: bias byte 6, focus byte 248 (the hips 3.76 m deep), the far field at 0.047,
  the gate wall about 10 m off (n 5 or 6: alpha 0): **all 30 frames are the same, pixel for pixel, as
  at full health** (nothing in them is past 23 m), where the take shows no blur either (edge energy
  within 3% of the picture at 62% health). Main's old build blurred all 30 frames (mean difference
  from full health 1.34).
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
  254 of 255 for n = 0, 1, 2, 3 and 4 or more (byte 255, the far field and the sky, and 253 both at
  63); e40's beach at 25% (S 204, focus 248, bias 63: 16 bytes, 240 to 255) has 0 up to n = 3, then
  25, 63, 101 for n = 4, 5, 6 and **126 for every n from 7** (the byte 240 at n = 8 too). No byte
  differs from the formula by more than a level.
- **Healing and dying**: a medkit from 40 hit points takes the pass off at 50% in one step (no
  fade); a death turns it off on the death frame (`BF_DOF_LOG`'s "off").
- **In the first-person view** (#268, demo-own, [first-person.md](first-person.md)): the low-health focus is the
  crosshair's point along the view, as the scope's is, not the hips' depth, which from the eyes is about 0 (the
  whole picture would be out of focus at the near plane).
- **Scoped at low health**: the scope's block wins (S 255, bias 127, focus the ray's), and on leaving
  the scope the low-health focus is the hips' depth along the live camera, which first sits at
  0.6 m and moves out with the camera's boom: no easing of its own.
- **Regressions**: five scenes of 60 frames at full health with no scope (sdm_e34's run, the flat
  test map, e34's Brutus, Brutus's Vengar view, the tutorial's start): **0 frames differ** from
  main (0584b22); re-run after the stage clamp and the move behind the shake (sdm_e34, the flat map
  and the Vengar view: 0 of 60 each). The HUD and the scope's frame draw after the pass and are
  unchanged (the alpha view shows the HUD and the frame over the grey).
- **#640 (the pass after the glare)**: sdm_e13, Tex walking into the lava (`BF_MAP=sdm_e13
  BF_CHARACTER=3 BF_TEST_GOTO=-19.97,-122.80,-20.92,-100,25.09 BF_TEST_WALK=1`, 112 frames): main
  (3e520f8) loses the glare keys from the first hit (frame 88) to the death (108, `BF_GLARE_DEBUG=1`
  shows white); now the keys and the glow stay through them. Against main only frames 88-107 differ.
  The tutorial's pit fall (`BF_TEST_GOTO=46.26,-25.92,45.96,-30.40`): 3 of 60 differ, the frames
  with the pit's lava in view while hurt; sdm_e34, e34, the same sdm_e34 run at 40 hit points
  (the blur on, no glare keys in view) and a Frag at the test map: 0 differ.
- **No blur in a vision mode (#640's review)**: FUN_000e81e0 skips the composite (0xe877f
  `test ebx, ebx / jne 0xe8830`) for any mode but 0, and the Vengar branch (0xe8830-0xe8984) and
  the OrgSen's (0xe8987-0xe8ad6) never call FUN_000e5730, so `update` writes no bytes while
  `vision::mode` isn't 0, `BF_DOF` or not: Brutus's Vengar view and the OrgSen's scan lines stay
  sharp under the held blur. Against main 3e520f8 (`BF_DOF=1-3:25`): Brutus on sdm_e34 (`BF_TEST_SKILL=1.0`) 30 of 60 frames differ, main blurred and the demo sharp; the OrgSen in the test session (`--test BF_TEST_INV=OrgSen:1 BF_TEST_ITEM=OrgSen BF_TEST_ITEM_USE=0.5`) 17 of 60 differ, the scan lines sharp; sdm_e34 at 40 hit points 0 differ.
- **The scope's lava (#640)**: the scope's blur is the same pass, so lava, sludge and toxic waste
  also lost their glare whenever a scope was up, at any health; the pass after the glare keeps it
  (a scoped capture over lava: 45 of 60 frames keep the glow).
- **Tests**: 8 in `play_dof.rs` (the depth byte against answers.md §4's bands and the other far
  planes, the focus byte's truncation and the two quantisers, the alpha in byte steps with the stage
  clamp, the scope's bands, the bias bytes by hit points 0 / 6 / 25 / 63 / 102 and the rest of the
  table, the far field's alpha the same for Hawk, Brutus and Tex at 0 / 0.196 / 0.494 / 0.80 /
  0.894, the nearer bands' cells of §11.3 and the character's band staying sharp, the hook's
  windows, the focus's ease), 118 lib and 453 demo tests pass.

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
  `BF_NO_HUD=1` hides the HUD and the scope's frame, which draw over the views. **`alpha` and `depth`
  draw only while the pass is on**: with S 0 (full health, not scoped) they show the plain picture,
  so combine them with `BF_DOF`, `BF_TEST_HEALTH` or the scope.
- Low health: `BF_TEST_HEALTH=<hp>` starts the character at that many hit points (Tex has 115: 54.74
  is 47.6%); `BF_TEST_HURT=<character>,<amount>,<s>` takes them down in play (play_chatter.rs; a hit
  of 15 or more knocked him down for a few seconds before #471, which moved the camera: the game never
  knocks a squad member down, so it doesn't now). The scope: the scope's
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
- **The stage clamp** rests on the hardware's semantics (the NV2A clamps each stage's register
  write to [-1, 1]) and on xemu's translator (its format strings), not on a take: C1 / C2's takes at
  25% and 10% on anything past 23 m (0.49 and 0.80, against 0.55 and 0.85 or more without the
  clamp) would settle it, best on a Hawk or Brutus view, where the unclamped values were highest.
- **The strength against the original** at low health below half (the shot list's C1) and the scope
  with a near object against a far wall are not filmed.
- **Crouching and a squad switch** (and, before #471, a hit's knock-down) change the hips' place and the camera: the
  focus follows them each frame as the code says, but no take compares it.
