*Part of [play/](README.md).*

## The character fade (#206)

How much of a character is drawn while it fades out of the world and back into it, whatever its skill:
`src/bin/play_char_fade.rs` (`CharFade`, kept on each character as `Player::fade`). The Seers' Phase brought
it ([skills/phase.md](../skills/phase.md)); it is the same machinery the game's spawn-triggers, warps and
corpses use, which aren't wired to it yet (below).

### In the game

Three fields of the character: **char+0x734** the state (0 fading in, 1 fading out, 2 shown, 3 gone),
**char+0x738** the alpha (the share of the character drawn) and **char+0x73c** the fade's length in seconds.
FUN_0011bd00 steps them every frame from the character update (0x11cca1), the dead's too:

* the step is dt / the length, or 1 (a whole fade in one frame) for a length of FLT_EPSILON (1.19e-7) or
  under;
* fading in, the alpha rises by the step and the state is shown at 1 or over; fading out, it falls by the
  step and the state is gone at 0 or under; then the alpha is clamped to 0..1. Shown and gone hold, and a
  fade started from either end runs from the alpha it finds;
* the **death's branch**: a dead character (char+0x70 bit 0) whose char+0x1a8 is under 2 / world+0xc5c + 0.3
  is set fading out over 2 / world+0xc5c, and one already gone answers 0, which takes the corpse out. Short
  of that the steps run on for the dead as for the living.

The draw FUN_00116480 multiplies the alpha into the body's (0x1164cf: x the follow camera's char+0x72c in
its own camera, x FUN_00116340 in another's), into its shadow's strength and into its material controllers'
draws (0x116523), so the shadow and the guns it holds fade with it.

Who sets it:

| Where | What | Reloaded |
|---|---|---|
| the character's set-up FUN_00110d30 (0x111c3f-0x111c6d) | shown, alpha 1, no length | `CharFade::default`, at the spawn and at a respawn (play.rs, where the body is loaded) |
| the Phase's start FUN_0013eb20 | the fade-out over the `<phase>` block's fade-out (+0x73c, then +0x734 = 1) | `CharFade::fade_out` (play_phase.rs) |
| the Phase's move FUN_0013eb70 | gone at once (+0x734 = 3, +0x73c = 0, +0x738 = 0), then the fade-in over its length (state 0) | `CharFade::fade_in_from_nothing` (play_phase.rs) |
| a warp FUN_00200480 (a living character; the arenas' teleporter pads too, 2 s, #944: nothing there fades the screen) and a spawn-trigger's copy (FUN_00209620, its h_eeae96e7: the tutorial's 2 s farcast fade-in) | a fade-in from nothing | **not wired**: play_triggers.rs `warp` and `spawn_copy` still draw them whole |
| FUN_0008a000, on a character just placed again (FUN_0008ada0, from FUN_0008ab50 and FUN_0008acb0) | the effect type h_fbf2fc76 (the ALE effect `teleport_activate`, the sound h_09020c30) at its node and, when the type was made, a fade-in from nothing over 4 s; the type is in the campaign's and the tutorial's object types only, so a multiplayer map gets neither | its callers not traced further; not wired |
| FUN_0011bd00's death branch | the corpse's fade-out before its removal | not modelled: Reloaded's corpses stay |

### In Reloaded

* **Stepped** by play_skills.rs `step` in the game's order: after the frame's toggle command (the
  controller's) and before the stamina update (FUN_0011a840 at 0x11cedb), for every character with a skill
  or without one, alive or dead. So a fade-out started by a press is 1 - dt in its own frame (take01's first
  row: alpha 0.971 at 0.029 s), and the frame of the Phase's move draws him at 0.
* **Drawn** by play_stealth.rs `fade_bodies`, the body's see-through path that Hawk's stealth and the follow
  camera's fade use: the alpha there is this x the skill's opacity x the follow camera's
  (`camera::body_alpha`), each part blended with its depth copy, the guns it holds with it
  (`stealth::fades` makes a character's copies when it has the Phase, or whenever its fade isn't whole).
* A Seer killed in his fade-out goes on fading out and his corpse stays gone (the death's off,
  FUN_0010e3e0, doesn't touch the fade; the corpse's own removal isn't modelled).

### Open

* **The shadow** doesn't fade with it: Reloaded's character shadow is cast by the blended parts, which bevy's
  shadow pass draws whole until their alpha is under 0.05 (Hawk's page has the same: "the shadow's own fade").
  The game scales its shadow's strength by the alpha. The takes' Arena shows no character shadow to compare.
* **The spawn-trigger's and the warp's fade-ins** (above) and FUN_0008a000's are this machinery's next users. What an arena's
  teleporter pad shows on screen is unknown (#944): no take has a deathmatch warp, so the table's row for it is the code's alone.

### Verified

With the Phase ([skills/phase.md](../skills/phase.md), "Verified"): the alpha logged every frame of the
Priest's Phase at 30 fps falls 0.967, 0.933 ... 0.033, 0 at the move, rises 0.033 ... 1.000 by 2.0 s
(`BF_SKILL_LOG`), and the frames show his body see-through and back. Unit tests (`char_fade::tests`): the
reset whole, the fades linear over their length and holding at their ends, a fade of no length whole in one
step, a fade started mid-way running from the alpha it finds.
