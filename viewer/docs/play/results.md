# The deathmatch and squad deathmatch results screen (#217)

A multiplayer match ends on the game's results screen (`play_results.rs`): the winner's line, the
players' table and four buttons, over the level. It draws the game's menus h_f4fe7eb7 (deathmatch) and
h_f2b3b861 (squad deathmatch) from game-options, so the positions, styles and strings are the data's.
The footage is todo/217-dm-results (D6, D6b, take06 to take10, take07), measured in its `spec.md`; the
functions are in [code-map/hud.md](../code-map/hud.md).

## What opens it

* **A match's end at a limit** (play_match.rs `end_match`): the score limit or the time limit of a
  deathmatch of slots, or squad deathmatch's after its last banner. Both already end in a 0.5 s fade
  to black (`match_rules::END_FADE`), which the screen follows. There is no automatic return to SELECT
  MISSION: the screen stays until a button.
* **The pause menu's QUIT** in a deathmatch or squad deathmatch (the product owner's decision of
  2026-12-22): the box's A closes the menu, the picture fades to black over the same 0.5 s and the
  screen comes (take07's fade measures 0.5 s, about 15.1 to 15.65 s of the take; the 0.25 s in the
  spec and in take07's notes is short). A quit adds nothing to the matches won.
* A start with no rules on a multiplayer map (`BF_MAP=mp1` alone) and a campaign map quit to the front
  end as before (`results::in_match`).

The deathmatch's time-limit end is **not filmed**: the game's code takes the same path to the same
screen (the title goes by the score, never TIME IS UP), and Reloaded does the same.

## The way in

The end's fade to black, then, in one frame, the texts and buttons whole, and the level coming in from
black over 1 s (`WORLD_FADE`) behind a letterbox. The view is one of the level's end cameras picked at
random (the campaign end screen's view, FUN_001092e0; every mp and sdm map has at least one, mp1, mp2
and mp7 only one, where the spec says 2 to 8) and stays still.
There is no HUD, panel or sound of its own (a kill line or name popup in flight, #886, darkens with the
end's fade and is gone with the HUD: [kill-message.md](kill-message.md)). The match goes on behind it with
the world's cutscene bit set: nobody is hurt, no menu opens, the dead are made again.

## The screen

* **The title**: "<COLOUR> WINS" for a colour team's best score, "<NAME> WINS" for a No Allegiance
  player's (his row's name, upper-cased), "TIE GAME" when the two best are equal or nobody is above -1
  (FUN_000fa0c0: a colour's score is the sum of its players', each No Allegiance player a group of his
  own). Squad deathmatch: "<SQUAD> WINS" by rounds won, with " [1]" or " [2]" where both teams play one
  squad, the whole line upper-cased, or "TIE GAME" (FUN_000f9f10, its own string).
* **Squad deathmatch's team lines**: the teams' names and rounds, the score board's
  (`score_board::team_lines`).
* **The table**: one row a player, by score (ties in slot order, competition ranks). Columns: rank and
  name, Score, Kills, Deaths, Accuracy, and in deathmatch the team's colour word. Squad deathmatch's
  table is the player's own row. Every row is the same pale blue; the score board's white own row is
  the board's alone.
* **The buttons**: A Replay, X Change Map/Rules, Y Change Characters, B Quit.

## The buttons (D6b)

| Press | Keys | What follows |
|---|---|---|
| A Replay | Enter, Space, pad A | black, then the same map, rules and players (LOADING) |
| X Change Map/Rules | R, pad X | black, then SELECT MISSION on the match's map |
| Y Change Characters | Q, pad Y | black, then the join page on Select Character, the pressing pad's |
| B Quit | Esc, Backspace, pad B | the box "Are you sure you want to quit?"; A goes to the main menu on CAMPAIGN (the box stays up until the cut, then black for 0.2 s), B back |

**The cut is on the press's frame** for A, X, Y and the box's A (`cut`, #925), as B's box opens on it. The
takes' black came 0.15 to 0.2 s after a press, which is the recording's lag and not a wait of the game's: its
picture is 0.12-0.15 s behind the game and the pad's command 0.02-0.06 s late ([xemu.md](../xemu.md),
"Timing in the takes"). In D6b the black of A, X and Y comes 0.146, 0.165 and 0.173 s after the pad sent the
press, and B's box, which nothing delays, 0.145 s; in take07 every press reads 0.12 to 0.2 s, START and the
box's opening among them; and the buttons' handlers wait for nothing (0xfb060, 0xfb3d0, 0xfb500, the box's
0xfb1d0). The quit box's black stands 0.2 s (`QUIT_AFTER`; take07: black from 31.200 to 31.400 s, the main
menu there on the next frame). The other waits are counted from the black, so the lag doesn't touch them:
X's and Y's page about 0.65 s after it (`PAGE_AFTER`).

**No button has a sound.** A's: todo/800-sdm-round take06 has a squad deathmatch results screen's A sent at
20.001 s, and its sound track is exact digital silence from 19.981 to 22.309 s, over the black and LOADING. The
game stops every voice as the replay is asked for (FUN_00084da0) and again as the level unloads (FUN_000d6b30 at
0xd7a88). #217 had given A the menus' select from the code (the button item sends `menu_selection_made`, the
menu's +0x66 bit 0 permitting, which it didn't read); #925 took it out. X and Y send no event in the code and
the box plays nothing here, as before: no take settles those.

A Replay, like the pause menu's RESTART, plays the same bots, those left to chance too: it draws them
with the last match's seed (`menu::restart_match`, `play_bots::replay_draw`; the product owner's
decision of 2026-12-22). The front end keeps the teams and the roster (`menu::Resume`) for X and Y; the
rules page's choices (the limits and BOTS) are kept on every way back, these two among them, until
Reloaded quits: Reloaded's own rule, as the game resets its limits each time a rules page opens
(#883, [menu.md](../menu.md)).

## Counters

The player's (the profile's `dm-matches-won`, `sdm-rounds-won`, `sdm-matches-won`; [stats.md](../stats.md)):

* **dm-matches-won**: +1 at a limit when his team's score (a colour's sum, else his own) reaches the
  score limit, or at the time limit is the top score and above 0.
* **sdm-matches-won**: +1 at a limit when his team won more rounds.
* **sdm-rounds-won** is play_match.rs's, a round at a time (both teams on a tied round).
* A quit adds to neither matches counter; squad deathmatch's rounds won before it stay counted.

## Accuracy

Shots hit over rounds fired, at most 100, 0 with none (the stats record's value 9; printed `%3.0f%%`).
The player's come from his record ([stats.md](../stats.md)); each bot's are counted for the match alone
by the same rules (`results::fired`, `results::hit`) and never written to a profile.

## Schedules

Two schedules of their own, so no other schedule's order changes: `ResultsInput` before `Update` (while
the screen is up it takes every press, so `back_to_menu` and the characters' controls see none) and
`ResultsUpdate` after the score board's (so a match's end of this frame opens the screen this frame).
The menus that read before it, in `PreUpdate` (the pause menu, the objectives menu and the score board
it holds, the Squad Command menu), are kept shut by the world's cutscene bit and the match being over
(`state.over`), not by the screen's input; its request shuts the pause and Squad Command menus and
takes a squad deathmatch's round banner down, for a QUIT accepted in the frame a round ends.

## Test hooks and log

* `BF_RESULTS_PRESS=<a|b|x|y>@<s>[;...]`: those buttons pressed that long after the screen is up
  (under its quit box, the box's A and B). Read at each map's start, so a replayed match's screen
  gets them too.
* Under `BF_CAPTURE` without `BF_MENU_PRESS` the capture ends 3 s after the screen is up and the last
  press.
* To film the front end after a button (X, Y, the box's A), set `BF_MENU_PRESS` (empty is enough) and
  always `BF_MENU_FRAMES=<n>` with it: `BF_CAPTURE_FRAMES` doesn't stop the front end's frames, and a run
  without the cap writes them until it is killed (one wrote 4.6 GB).
* Log lines start `results:` (the way in, the title and rows, the counters, the presses).

## Not done, and not filmed

* The split screen's and System Link's second player (#606, #609).
* The refusal box the buttons show where FUN_00106600 or FUN_000f93c0 says no (not read; a one-human
  match never meets them).
* How long A's black stands before LOADING: the game's stands 0.43 s (D6b: 3.167 to 3.600 s), Reloaded's
  LOADING comes with the front end, about two frames of the capture after the cut.
* Not filmed: the deathmatch's time-limit end, a No Allegiance winner's title, a deathmatch's pause
  QUIT, squad deathmatch's X and Y, the box's B.

## Verification

All with `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, a scratch `BF_SAVES_DIR` and `BF_CAPTURE` at
15 fps.

| What | Recipe | Result |
|---|---|---|
| a colour wins at the score limit | `BF_MAP=mp1 BF_DEATHMATCH=1 BF_MATCH=5,1 BF_BOTS=flint:blue BF_TEAM=red BF_TEST_HURT="tex,1000:by=npc1,2"` | BLUE WINS; black 0.47 s after the kill, the texts and legends whole on the next frame, the world in over 1.0 s; the title, columns, rows, letterbox and legends as D6's frame within a unit |
| the player wins, with accuracy | `BF_MATCH=5,2 BF_MATCH_KILLS=1 BF_BOTS="flint;brutus;hawk" BF_TEAM=red BF_TEST_WARP="0.5,me,9.8,24.5,90,21" BF_TEST_AIM_HOSTILE=1 BF_TEST_HEALTH=5000` | RED WINS, the player 92%, `dm-matches-won +1` |
| the bots' accuracy | seven bots, `BF_MATCH=0.4,-`, `BF_COMBAT_LOG=1` | each bot's hits equal the ray hits the combat log names it for (24, 21, 16, 4, 3, 3, 2; with #569's burst gate) |
| time limit, No Allegiance | `BF_MATCH=0.1 BF_BOTS=flint BF_TEAM=none`, the player killed by it | FLINT WINS |
| time limit, a tie | `BF_MATCH=0.1 BF_BOTS="flint;brutus"` | TIE GAME, ranks 1, 1, 1 |
| time limit, no bots | `BF_MATCH=0.1,-` | the screen fades to black itself first; 145 frames, two runs identical |
| squad deathmatch | `BF_MAP=sdm_e34 BF_MATCH=5,1,0,0,1 BF_MATCH_ROUND=2` | the banner's 4 s, the fade, FERAL HUNTING PACK WINS |
| the same squads | `BF_MATCH=5,1,0,0,0 BF_MATCH_ROUND=2@0` / `2@tie` | BRUTE FORCE [1] WINS, the lines "(1)" and "(2)", `sdm-matches-won +1` / TIE GAME, rounds won 1, no match |
| pause QUIT | `BF_MATCH=5,5,0,0,1 BF_MATCH_ROUND=2@0 BF_TEST_PAUSE="esc@8;row:quit@9;a@10;a@11"` (sdm_e34); mp1 the same with `esc@3;row:quit@4;a@5;a@6` | the box's A, the 0.5 s fade, the screen: BRUTE FORCE WINS with its round counted / TIE GAME; no matches-won |
| A | `BF_RESULTS_PRESS=a@1.5` | black on the press's frame, LOADING after two black frames, the same bots, scores from zero |
| X | `BF_RESULTS_PRESS=x@1.5 BF_MENU_PRESS= BF_MENU_FRAMES=30` to film the front end | SELECT MISSION on Arena, about 0.65 s after the cut (D6b 0.71) |
| Y | `y@1.5` | JOIN DEATHMATCH on Select Character, about 0.55 s after (D6b 0.57) |
| B | `b@1.5;b@3` / `b@1.5;a@3` | the box over the level, back to the table / the box up to the press's frame, black from it for 3 frames (0.2 s, take07's), the main menu on CAMPAIGN |
| the cut on the press's frame (#925) | `results::tests::a_press_cuts_to_black_on_its_own_frame` (A, X, Y, the box's A at 15 and 60 a second); the captures above: A, X and Y at frame 77, the box's A at frame 100, each the press's | black on the press's frame; the front end after 2, 8, 8 and 3 frames of black at 15 a second |
| no select after A (#925) | todo/800 take06's sound track (ffmpeg); `a@1.5`, `x@1.5`, `b@1.5;a@3` with `BF_SOUND_LOG=1` | the take: exact zeros from 19.981 to 22.309 s. Reloaded asks for no sound at A; after X and the box's A only the front end's own slides and music |
| RESTART keeps the bots | `BF_MAP=mp1 BF_DEATHMATCH=1 BF_MATCH=5,-,7 BF_BOTS_SEED=fresh BF_TEST_PAUSE="esc@3;row:restart@4;a@5;a@6"` | both matches draw with one seed, the same seven bots (the second's line says it is the restarted match's) |
| a match set up in the front end, then Y | `BF_MENU_PRESS="a@0.5;down@1.5;a@2.5;a@3.5;a@4.5;a@5.5;right@6.5;a@7.5;a@8.5;right@9;a@9.5;a@10.5;a@11.5" BF_MATCH_KILLS=50 BF_RESULTS_PRESS=y@1 BF_MENU_FRAMES=360` | a deathmatch with three bots: RED WINS, `dm-matches-won +1`; Y keeps the chosen Red team (the default is Blue) on the join page |
| the same, then X | the same walk plus `;a@19`, `BF_RESULTS_PRESS=x@1 BF_MENU_FRAMES=360` | SELECT MISSION on Arena, and A there shows the rules page as set: SCORE LIMIT 5 (the default is NO LIMIT), TIME 5:00, BOTS 3 |

A match that doesn't end is the game's as before: against main 2e7707fa (with #569's burst gate and
#851), the campaign's e34 fight (150 frames), the tutorial (150), e34's pause QUIT (98), an mp1
deathmatch with seven bots fighting (300) and sdm_e34's round end (150) have 0 pictures different
(`tools/capture_diff.py frames`), and `BF_SCHEDULE_DUMP=1` on sdm_e34 adds `ResultsInput` and
`ResultsUpdate` alone, every other schedule the same.
