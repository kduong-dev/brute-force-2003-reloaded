*Part of [brain/](README.md), the former page `brain.md`.*

## Its base goal

When nothing else is on (no contact, not going home), the brain does what its personality's
EVT_BASE (3) entry draws (FUN_00054c40, by weight):

| Personality | EVT_BASE | Who |
|---|---|---|
| h_e176c6ce | GOAL_PATROL 1, GOAL_IDLE_VARY 0 | the first patrol's TUTORIAL_terrorist_2 and _18 (template h_f2b759fb), the base's _6 (h_ffd92afd) |
| h_f0330ad7, h_eed3a76a, h_0bb586cf | GOAL_IDLE_VARY | the other Red Hand, the Uglies and the e34 Shrikes: since #620 they cycle the behaviours of [idle-vary.md](idle-vary.md) (pauses, a look-around, crouches, walks about and home), each for its personality's seconds (a `locomotion 1` spawn placed off its home stands instead: its walk home never ends, [spawn-home.md](spawn-home.md)); the squad's holds are not that code |
| the placement's wingman one, h_ebe6044c (-> h_ea20a17d) | GOAL_WINGMAN_FOLLOW 1, GOAL_IDLE 0 | a squad-type character on the player's side: the V-squad's two Confed marines |

A goal whose start refuses (a patrol with no route) is struck out and the draw made again
(FUN_00054bc0); with every weight 0 the first goal is taken.
