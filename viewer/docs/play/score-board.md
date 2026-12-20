# Match score board (#808)

Backspace or the pad's Back opens Current Score in a deathmatch or squad
deathmatch. Backspace, Back, Escape and pad B close it. Other presses do
nothing. The board locks the player's controls while the world and match
clock continue. The HUD stays visible. The board closes for the round banner,
the end fade and on leaving the map. A dead player can open it.

In a mission Backspace, I or pad Back opens the
[objectives](../campaign.md#the-mission-objectives-menu) instead. I remains
a second key. Neither menu opens in a test session.

## Display

The menu items and styles come from game-options. The one-view board starts
at (185, 138) on the 640 x 480 screen. The title uses BODY16, the columns
BODY12 at a 20-unit pitch, and the squad lines BODY14. There is no panel or
time-left line. Text uses normal blue with a black shadow, and the local
player's row is white.

The columns are selected by item hash in `play_score_board.rs`. Rows are
stably sorted by personal score, with competition ranks (1, 1, 3).
Deathmatch shows score and deaths, with a blank team column. The player's
profile name is always used, including DEFAULT and INVERTED. This is
Reloaded's choice. The game uses PLAYER n for built-in profiles. Bots use
PLAYER 2 through PLAYER 8 by slot. Squad deathmatch shows kills, with
the teams' rounds above the rows. The leading team comes first, and team 0
wins a tie in display order. When both teams use the same squad, the names
have (1) and (2) suffixes. The text is filled at opening and every 0.5 s
of open time.

## Checking

`BF_TEST_SCORE=<s>[,<open s>[,<key>]]` opens the board at the player's
clock time. The duration defaults to 2 s. The simulated closing key is
backspace by default, or escape, pad-back or pad-b. `BF_SCORE_LOG=1`
prints each fill, refill and close. These are private test hooks.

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

The private mp1 capture used `BF_DEATHMATCH=1 BF_BOTS="flint;brutus;hawk"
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
compared with origin/main, built in the Codex target from a detached
worktree. `capture_diff.py frames` reported 0 of 45 pictures different.
All four build and test commands in AGENTS.md were run. The captures used
private runs with the settings and saves isolated as described above.
