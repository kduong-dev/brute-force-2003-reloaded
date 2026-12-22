# Match score board (#808)

Backspace or the pad's Back opens Current Score in a deathmatch or squad
deathmatch. Backspace, Back, Escape and pad B close it. Other presses do
nothing. The board locks the player's controls while the world and match
clock continue. The HUD stays visible. The board closes for the round banner,
the end fade and on leaving the map. A dead player can open it.

In a mission Backspace, I or pad Back opens the
[objectives](../campaign.md#the-mission-objectives-menu) instead. I remains
a second key. Backspace leaves a test session instead. I still opens objectives in a campaign zone.

## Display

The menu items and styles come from game-options. The one-view board starts
at (185, 138) on the 640 x 480 screen. The title uses BODY16, the columns
BODY12 at a 20-unit pitch, and the squad lines BODY14. There is no panel or
time-left line. Text uses normal blue with a black shadow, and the local
player's row is white.

The columns are selected by item hash in `play_score_board.rs`. Rows are
stably sorted by personal score, with competition ranks (1, 1, 3). A match's
[results screen](results.md) (#217) uses the same rows, ranks, columns, team
lines and text lines, with an Accuracy column and the team's colour word, and
no white row.
Deathmatch shows score and deaths, with a blank team column. The player's
profile name is always used, including DEFAULT and INVERTED. This is
Reloaded's choice. The game uses PLAYER n for built-in profiles. A bot is
named by the character it plays, numbered "(1)", "(2)" ... in slot order
where two or more bots play it, so "Flint (1)" and "Flint (2)" but plain
"Brutus"; the player's own character takes no number (#887,
[bots](../brain/bots.md#a-bots-name-887)). play_slots.rs `Slot::display_name`
is the name a row shows. Squad deathmatch shows kills, with
the teams' rounds above the rows. The leading team comes first, and team 0
wins a tie in display order. When both teams use the same squad, the names
have (1) and (2) suffixes. The text is filled at opening and every 0.5 s
of open time.

## Checking

`BF_TEST_SCORE=<s>[,<open s>[,<key>]]` opens the board at the player's
clock time. The duration defaults to 2 s. The simulated closing key is
backspace by default, or escape, pad-back or pad-b. `BF_SCORE_LOG=1`
prints each fill, refill and close.

For captures set `BF_MUTE=1 BF_BACKGROUND=1 BF_SETTINGS=none`, a scratch
`BF_SAVES_DIR`, the supplied `BF_DATA_DIR`, and a scratch `BF_CAPTURE`
directory with a bounded `BF_CAPTURE_FRAMES`. Use
`BF_MAP=mp1 BF_DEATHMATCH=1 BF_BOTS="flint;brutus;hawk"` for a
deathmatch, or `BF_MAP=sdm_e34 BF_MATCH="0.5,-,0,1,2"` for squad
deathmatch. `BF_MATCH_ROUND=3,6` forces a round banner, and
`BF_TEST_HURT="tex,1000:by=npc1,2"` exercises a score change.
`BF_TEST_OBJECTIVES=1,3,,backspace` exercises the campaign's Backspace
opening on `BF_MAP=tutorial`. Compare unopened-board captures with
`python tools/capture_diff.py frames <main> <branch>`. The
[capture guide](../testtools/captures.md) describes frame timing and
repeatability.

## Verification

The names (#887) were checked on mp1 with `BF_DEATHMATCH=1
BF_BOTS="feral shaman;brutus;feral shaman;private cogburn;private cogburn;molotov mutant;tex"
BF_TEST_SCORE=1,3,backspace BF_SCORE_LOG=1 BF_TEST_HURT="tex,1000:by=npc1,2"`. The board read
DEFAULT, Feral Shaman (1), Brutus, Feral Shaman (2), Private Cogburn (1), Private Cogburn (2),
Molotov Mutant and Tex (the player's own character, no number), and at 2.07 s put Feral Shaman (1)
first for its kill. The widest name of the 34 is Edward Kingman's ((1) to (7) end at the same x); the tester's
measure: about 28 px at 1280x720 to a 1-digit score, 18 to a 2-digit one, and about 5 px (3 units of
640x480) to a 3-digit one, which only a match with no score limit reaches (scores are right-aligned,
so a longer one grows toward the name). A
board frame of the same recipe on main differs from the branch's in the name column alone, the recipe
without `BF_TEST_SCORE` gives the same 45 pictures on both, and the sdm_e34 squad deathmatch board
(`BF_MATCH="0.5,-,1,1,2"`) the same pictures, `bots:`, `starts:` and board lines.

The mp1 capture used `BF_DEATHMATCH=1 BF_BOTS="flint;brutus;hawk"
BF_TEST_SCORE=1,3,backspace BF_SCORE_LOG=1
BF_TEST_HURT="tex,1000:by=npc1,2"`. At 2.00 s the bot received the score;
the board showed it at the 2.07 s refill. The 80-frame capture saved every
tenth frame. The HUD remained visible.

On sdm_e34, `BF_MATCH="0.5,-,0,1,2" BF_MATCH_ROUND=3,6
BF_TEST_SCORE=1,4,escape` closed the board with the round banner at
3.07 s. A second capture with `BF_MATCH="0.5,-,0,0,0"
BF_TEST_SCORE=1,2,pad-b` showed the numbered squad names and closed on the
simulated pad B. A deathmatch with `BF_MATCH=5,1` and a bot scoring at 2 s closed the
board in the score-limit fade at 2.00 s. The tutorial capture used
`BF_TEST_GOTO=57.5,68.22,56.8,68.22 BF_TEST_OBJECTIVES=1,3,,backspace`
and showed MISSION OBJECTIVES.

On mp1, `BF_TEST_GOTO=-6.3,-27.69,0,-27.69,21
BF_TEST_SCORE=1,2,pad-b BF_MOVE_LOG=1` held the player near
(-6.30, -27.70) through the open board. After the close at 3.07 s,
the player reached (-3.13, -27.70) at 3.53 s.

The same 45-frame mp1 deathmatch capture without `BF_TEST_SCORE` was
compared with origin/main, built from a detached worktree. `capture_diff.py frames` reported 0 of 45 pictures different.
The build and test commands passed. The captures used the isolated settings and saves described above.

With BF_SCHEDULE_DUMP=1, all 32 schedules in main at c2ce3dbb had the same
system order on this branch. ScoreUpdate was the only new schedule. With the
board unopened, the #853 mp1 deathmatch recipe (BF_TEST_HURT="tex,1000:by=npc1,3,12")
matched main in all 300 frames. The #800 sdm_e34 recipe
(BF_MATCH=0.4,3,0,0,1, BF_TEST_HURT="0,1000,2;1,1000,2;2,1000,2;3,1000,2",
BF_MATCH_ROUND="100,10@0,16@tie") matched all 427 frames captured before
the match ended. Both comparisons used capture_diff.py frames.

On sdm_e10 the hummer was entered at 1.00 s and W held from 1.5 to 8.5 s.
With BF_TEST_SCORE=3,3,escape and BF_VEHICLE_LOG=1, throttle was 1 at 2.93 s,
0 from the board fill at 3.13 s through the close at 6.20 s, and 1 again
at 6.27 s. The hummer coasted from 9.34 to 3.49 m/s during the board.
On sdm_e34, Move To was up before BF_TEST_SCORE=2.2,4,escape. The
BF_TEST_COMMAND cancel and accept at 3.5 and 4 did nothing, and cancel
at 8 was received after the board closed at 6.33 s. With
BF_MATCH_ROUND=3,6 and BF_TEST_SCORE=1,4,escape, the board closed at
3.07 s and frame 45 showed only the round banner.

The tutorial hint chain with BF_TEST_PAUSE="key:i@29;key:enter@31"
logged VB 62 held. In a campaign test session with the opening script off,
Backspace did nothing to objectives and I opened them.
