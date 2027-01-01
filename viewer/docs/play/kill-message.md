*Part of [play/](README.md).*

### The deathmatch's kill message (#886)

`play_kill_message.rs`: in a match, the line "<killer> killed <victim>." on the HUD of the one who
died, and the victim's name rising for the one who killed him. The game has no feed of every kill:
a death the player neither suffered nor caused shows nothing. Written from the code
([code map](../code-map/hud.md): FUN_000cb470, 0xcb220, FUN_000b1b80, FUN_000b1cc0, FUN_00125f40);
the takes (`todo/886-kill-message/`, two-player split screen) measured the look.

* **The line** (`FUN_000cb470`, run by the first hint line's update outside a mission: the hint
  lines' widget, reused). While the player's character is dead it reads the string h_104c8adb,
  "%s killed %s.", at the hint line's place, (55, 85) with the shipped margins, and in the hint
  line's look: the body font at 14 points in the HUD's pale blue (192, 215, 255) over its dark
  shadow. It is steady (no blink, no fade), up from the frame of the death, and goes in one frame
  with the respawn (deathmatch) or the hand-over to the next member (squad deathmatch); with the
  squad wiped it stays through the round's banner. It is a HUD node, so the HUD's fades and hides
  take it: the match's end fade darkens it, and the [results screen](results.md) (#217) shows none,
  as its letterbox takes the HUD's alpha to 0 (`play_hud_fade.rs`, #380).
* **Who it names.** The victim is the player: the profile's name, as the score board's. The killer
  is the killing record's player slot's name where it has one (his own, for a grenade or a turret of
  his; in a deathmatch a bot's slot's: its character's name, numbered where one repeats, #887), else
  the killing character's type's display name (a squad deathmatch's AI: "Hawk", a type's label), else
  "Turret" for a turret's bolt. With no killer there is no line, however soon after a hit (only the
  death writes the record's attacker and slot): a fall, a liquid, a Molotov's fire (its cloud is
  nobody's, in the game too, where the bottle's own blast is its thrower's:
  [grenades](../grenades/README.md), #916), `BF_TEST_DIE`, the Molotov Mutant's own burst (unless a
  hostile mutant's lunge met his: the line then names that one,
  [molotov-mutant.md](../skills/molotov-mutant.md#what-a-match-credits), #885).
* **The name** (`FUN_00125f40`'s end block). The killer's cash display takes the victim's name,
  with no merging (FUN_000b1b80, FUN_000b1cc0): green for the player's own kill (his record slot,
  his character's too for a test hook's hit), the pale blue for a kill by another character of his
  squad (a squad deathmatch's AI, a kill of an enemy AI included), nothing for any other. The
  victim is called by the same rules as above. An own-hand kill shows both: the line and the
  player's own name in green. The name rises, fades and ends as a cash popup does
  ([cash-display.md](cash-display.md)); in a deathmatch the container stands 64 lower, (56, 355),
  and in a squad deathmatch at (56, 291).
* **Two kills in one instant** (#918). Two names that come in one frame are drawn over each other and
  can't be read. Left so on purpose (the product owner, 2027-01-01: like the original): nothing read in
  the game's display keeps two apart. No take shows a double kill, so this is from the code alone.
* **Reloaded's own.** Bots are slots here (#852), so they are named as slots are; the game has
  none. Only the one view is drawn (split screen is #606).
* **Its schedules.** `KillNamesUpdate`, right before `CashUpdate`, so the name is in the display's
  queue in the frame of the death; `KillLineUpdate`, after `ScoreUpdate`, the frame's last, so the
  line is up in the death's frame whichever schedule dealt it (a hummer's run-in, in
  `VehicleUpdate`, gets its name a frame later, as its cash would). Each is a schedule of its own,
  so no system moves (`BF_SCHEDULE_DUMP`).

#### Hooks and recipes

No hook of its own. `BF_KILL_LOG=1` prints each death and what it shows, each line as it comes and
goes with its place, and each name's widget and place (`kill message: ...`). `BF_CASH_LOG=1` prints
each widget the display takes. The deaths come from `BF_TEST_HURT` (`by=npc<k>` names bot k as the
killer, `npc<k>` as the victim, `by=tex` the player's own hand, `:fall` a fall's;
[chatter.md](../chatter.md)), `BF_TEST_DIE` (no killer) and the bots' own fight.

#### Verified

Captures at 15 fps (`BF_MUTE=1 BF_BACKGROUND=1 BF_KILL_LOG=1`, `BF_MAP=mp1 BF_DEATHMATCH=1
BF_BOTS="flint;brutus;hawk"` unless said; the player's profile is DEFAULT):

* `BF_TEST_HURT="tex,1000:by=npc1,3"`: "Flint killed DEFAULT." from the death's frame, its ink from
  x 56, y 89, in (192, 215, 255), steady while the HUD's panels fade, gone in the frame of the respawn
  (6.07 s); no name for the player. As take D2a.
* `BF_TEST_HURT="npc1,1000:by=tex,3;npc2,1000:by=npc3,6"`: "Flint" in green (30, 190, 30) from (56,
  355), 20 units low in its first frame, rising, gone at 1.6 s; bot 3's kill of bot 2 shows nothing.
* The player's own shot (`BF_BOTS="flint:red:standard" BF_BOTS_START=1 BF_TEST_GOTO=7.5,24.5,7.5,24.5,22
  BF_TEST_AIM_HOSTILE=1 BF_TEST_HEALTH=2000`): the killing record has the player's slot, the name green.
* `BF_TEST_HURT="tex,30:by=npc1,3;tex,1000:fall,4"` (a fall a second after a hit) and `BF_TEST_DIE=2`:
  no line, no name.
* `BF_TEST_HURT="tex,1000:by=tex,3"`: "DEFAULT killed DEFAULT." and the player's own name in green
  (take D3).
* `BF_MATCH="0.2,-" BF_TEST_HURT="tex,1000:by=npc1,10"`: the line darkens with the match's end fade
  and is not on the results screen (#217); the level's end removes its root with the rest. The same
  with the player's death as the deciding kill (`BF_MATCH=5,1 BF_TEST_HURT="tex,1000:by=npc1,3"`),
  with the name popup of the player's deciding kill in flight (`BF_MATCH=5,1
  BF_TEST_HURT="npc1,1000:by=tex,3"`), and with the pause menu's QUIT while dead
  (`BF_TEST_HURT="tex,1000:by=npc1,3" BF_TEST_PAUSE="esc@4;row:quit@5;a@6;a@7"`).
* Squad deathmatch (`BF_MAP=sdm_e34 BF_MATCH="5,-,0,0,1"`: the Feral Hunting Pack is npc2 to npc5,
  the player Flint): `BF_TEST_HURT="flint,1000:by=npc2,3"`: "Feral Colonist killed DEFAULT.", gone with
  the hand-over 4.0 s later, no name; `BF_TEST_HURT="npc3,1000:by=brutus,3;npc4,1000:by=flint,5"`:
  "Feral Shaman" in pale blue, then "Feral Outcast" in green, both from (56, 291). With all four of
  the squad hit at once by npc2 to npc5 (`BF_MATCH="5,3,0,0,1"`, `flint,1000:by=npc2,2;tex,1000:by=npc3,2;...`),
  the player's line stays through the round's banner and goes with the next round.
* The campaign (tutorial's kill, death and objective popups, e34's barrel chain with
  `BF_NO_SQUAD=1`, e40's fight): frame-identical to main's build (`tools/capture_diff.py`). Every
  schedule main has runs its systems in the same order (`BF_SCHEDULE_DUMP`); the two new ones hold one
  system each.

#### Not done, or guessed

* The player's killer being a turret with no player's slot is named "Turret" (inferred: every
  turret type's record carries that name); no multiplayer map has a turret.
* A kill made after the names' schedule (a hummer's run-in) has its name one frame late.
* A name is green also when the attacker is the player's own character and the record has no slot,
  where the game's rule would give pale blue (`popup`); it is there for the test hooks' hits, which
  carry no slot.
* A character killed in the very frame it respawns shows no name: the deaths are found by comparing
  two frames' states (`tell`), and it reads dead in both. The line still updates.
* Not filmed, so the code's reading only: a kill by the Molotov Mutant's Self-Destruct (his victims
  name him), two kills in one frame (the second pushes the first on by 0.05 s).
* The split screen's sizes (the line's and the container's other places): #606.
