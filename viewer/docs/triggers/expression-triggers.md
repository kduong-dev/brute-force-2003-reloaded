*Part of [triggers/](README.md), the former page `triggers.md`.*

## Expression-triggers

#326, `play_triggers.rs` (`Triggers::expression_trigger`, `expression_set`) and `bf/triggers.rs`
(`Class::Expression`). From the code: the expression-trigger's vtable 0x396038 (its parser
FUN_00206fe0 is a Ghidra function; its handler 0x207030 and constructor 0x207150 are not, so
their disassembly is read). What the face does with it is [faces.md](../faces.md), "Expressions".

* **Attribute** (FUN_00206fe0): `expression` (h_f556d7b6, +0x40), an EFE_ number: 0 ANGRY, 1 BASE,
  2 CONFUSED, 3 GREAT_PAIN, 4 HAPPY, 5 SAD, 6 SURPRISED (the table 0x3be030). The constructor sets
  it to 1 (BASE) before the parser, which `Class::Expression` reads the same way.
* **The handler** (0x207030; analyst's answers, `todo/255-facial-animation/answers-326.md` §4):
  disabled, its base actions (FUN_001ff0f0, then FUN_001ff000). Enabled, each entry that answers
  the event (FUN_001feb60: the same signal and match-id, used fewer times than its limit) is
  met once, in the list's order, and the entry's action (+8) decides:
  * **1, OPERATE**: the trigger's **first** object (the head of the list at +0x24, not each
    of them) is resolved to a character, and if it has a face controller (char+0x5b8) the setter
    writes `+0x5c = +0x58; +0x58 = expression` (0x207105-0x207118). The entry is counted
    (FUN_001feac0) whether anything was found or not;
  * **4, STOP**: counted and nothing else, the base's actions not run;
  * any other action: the base's (FUN_001ff0f0, then FUN_001ff000).
  OPERATE and STOP never reach FUN_001ff000, so the one-shot disables (h_f657f799, h_1eec0e75)
  don't take effect for them; both are false in the two triggers of the data.
* **The object** is resolved as the game's inline FUN_001fb020 does: a game object (its vtable +4
  non-zero) is taken as it is; otherwise the object's vtable +0xc gives a trigger, and a
  spawn-trigger's (vtable +0x20 is 7) current copy (+0xc4) is the character, 0 when nothing is
  spawned. There is **no dead check and no check that it is a character**. The demo resolves it
  as the warp-trigger's and the ai-trigger's objects are (`Triggers::warp_object`: a spawn-trigger's
  copy, or the squad's start standing for its spawn's), by the character's trigger name, and
  leaves out a character not in the world (`Player::absent`, `stand_in`).
* **Nothing sets the face back**: the class has no update, no timer and no second state. The
  expression stays until another writer changes the controller's pair (Tex's Berserker toggle, a
  chatter line's `<expression>` event: [faces.md](../faces.md), "Expressions").
* **The data**: only e06 has any (`levels-e06.xml` 13791-13806; 2 in the game). Both have one
  entry, USER_SIGNAL1 (11), action 1, match-id 0, no targets and one object, the spawn-trigger of
  the character:
  * `trigger_expression_brutus` (h_fafcb2d3), `expression` 0 (ANGRY), on Brutus's
    spawn-trigger h_14640a2e. `e06_start.gscr` line 390 sends it at 10.301 s (`{10.301,
    USER_EVENT, "trigger_expression_brutus", "103, 1, 11"}`), 12 ms before the dialog-trigger
    `trigger_dialog_brutus_1` (line 391, `dxud_brutus_us00522`, 1.94 s): Brutus's jaw drops as he
    speaks and stays so (his face table's `angry` is a lowered jaw: one jaw bone, no brows);
  * `trigger_expression_hawk_1` (h_edd6fdd4), `expression` 4 (HAPPY), on Hawk's first
    appearance's spawn-trigger h_18da3153. **Nothing signals it**: its hash appears once in the
    whole level file, and no script names it. Dead data in the game; the class would work.
* **In the demo**: the OPERATE asks (`Act::Expression`), and `run` carries it out after the
  triggers' updates (`expression_set`), the same place as a warp or an ai-trigger's goals;
  `faces::expression` puts the pair on the character and logs it. `BF_TRIGGER_LOG=1` says
  `t 10.27: trigger_expression_brutus (expression) OPERATE on USER_SIGNAL1: ANGRY on h_14640a2e`
  and `t 10.27: trigger_expression_brutus: brutus takes ANGRY`, or `... isn't in the world: no
  expression` for an object not spawned (or a squad member whose copy hasn't come). `BF_FACE_LOG=1`
  has the face's side: the setter line, the swap and the weight's rise ([faces.md](../faces.md),
  "Test hooks").
* **Checked** (`BF_MAP=e06 BF_TRIGGER_LOG=1 BF_FACE_LOG=1`, 330 frames, `BF_MUTE=1 BF_BACKGROUND=1`,
  against main's 5b20d0c with `tools/capture_diff.py frames`): `t 2.40: object brutus_1 sends SPAWNED
  to trigger_dialog_brutus_1, trigger_expression_brutus ...`, then at 10.27 s the script's
  USER_SIGNAL1, the OPERATE and `brutus takes ANGRY`; the face's `expression ANGRY set
  (trigger_expression_brutus); target ANGRY, shown BASE` at 10.27, shown ANGRY at 10.33 with every
  weight 0, the weight +0.133 a 15 Hz tick to 1.000 at 10.87 s (0.5 s of ticks after the swap, the
  fade's 2.0 a second), `[e ANGRY/ANGRY]` on every row of Brutus's dialog line (10.40-12.27 s), and
  no `expression` line after: it stays. Nothing is logged for Hawk (`trigger_expression_hawk_1` is
  never signalled). The frames are main's up to frame 154 (10.27 s); from 155 Brutus's jaw drops
  with the weight, in the cutscene's wide shot, and stays down (77 of 330 frames differ; in the
  four looked at, frames 150, 158, 164 and 185, a difference image shows the jaw and teeth and
  nothing else).
* **Not done / not known**: nothing the game does with it is left out; the look on the character
  (Brutus's and Hawk's faces in e06 on camera) has no footage (the #326 spec's shot D was not
  taken), so the pose is the face table's `angry` / `happy` as `BF_FACE_CHECK` reproduces it
  (0.0000 degrees from the clips).
