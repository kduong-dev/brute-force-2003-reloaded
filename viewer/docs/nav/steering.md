*Part of [nav/](README.md), the former page `nav.md`.*

## The steering: the AI's avoidance (#344)

`src/bin/play_avoid.rs` (`steer`), for the route walkers: the follow (play.rs `squad_ai`: the
squad's, the tutorial's marines', the test map's straight walk) and Move To (play_orders.rs
`move_out`). The reading is `todo/344-ai-avoidance/leads.md` §1-§6, checked against the asm; every
function is in [code-map.md](../code-map/ai.md), "AI". Since #336 the enemies' goals walk routes and
are steered by it too (play_goals.rs `go`, "The enemies on routes").

**FUN_000255d0** makes the direction of every walking goal from its steering target (the route's,
brain+0x478; none for a target at the world's origin) in four stages and takes the first that
steers: the target's direction only when nothing is in the way. A stage that steers is the whole
direction (no blend): the stages write into the AI update's direction buffer, which is zero when
they run (zeroed before the goal machine, 0x1b338, and no walking goal writes the target's
direction into it first: the route walker FUN_00026d80 writes the target's position), so the
push, which adds into it (0x523fd), gives its sum alone (#363's reading; #344 read the stage as
overwriting, the same in effect).

1. **The feelers** (FUN_00018c40, `feel`): three rays along the character's heading (iface +0x34:
   its commanded move, the stick the last AI frame gave it, else its body's forward; #363, which
   put right #344's reading of the speed it makes) from its hips 0.25 m lower and
   0.5 m back: the centre 3.15 m, the left and right 2.0475 m at 25 degrees (the brain's list,
   brain+0x354, which the constructor fills and nothing changes). Their lengths: x0.6 at a walk,
   x1.6 at a dash, and x0.9 x the speed factor char+0x720 when that's over 1 (the follow's boost:
   x1.125); off at a stand, and while brain+0x924 runs (the walk's door step sets it, "The door
   step"). Each ray is tilted by the
   ground ahead (FUN_00115b00: the height change to the ground 0.8 m ahead along the move, its y
   added before it's normalised). They meet the terrain, the placed objects, the blockers, the
   hinters and the fly-blockers, never a character, an item or a liquid (the corridor ray's
   filter; `Arena::ray_kind_normal`); a terrain hit whose normal's y is over 0.7 is walkable ground,
   not a block; an object's or a blocker's always is. The response:
   * at a dash (or a run inside a prism) the first block only drops the pace: the level a notch
     down with its timer at 1.5 s, or, with the speed factor over 1, the speed record's timer
     (brain+0x8a4) at 1.5 s, which takes the follow's boost off (FUN_00048270); nothing steers
     that frame. So a boosted dash meets a wall twice: the boost off, then the run;
   * a side ray's block turns it square to its heading, away from it (a left hit: the heading's
     right); both sides blocked, the side whose block is farther;
   * the centre's alone (a wall ahead): two more rays along the side rays, four times as long, and
     the side with more room (a missed long ray keeps its slot's last distance, as FUN_000ddd10
     writes it only on a hit: copied as read); then, at a run or a dash, held to the side the
     target lies on (FUN_00018b50), with the level 2 for 2 s when that overrides the pick.
   A side ray reaches 0.87 m across at a run, 1.56 m at a boosted dash, 0.52 m at a walk: what
   keeps a member about a metre off e13's hinter band.
2. **The push** (the sensor's +0x3c, 0x521c0, `push`): every other living character (of any
   side: the world's two character lists, no team test) within 1.5 m across, overlapping in
   height (1.0 m margin) and in the half in front of the heading (the commanded move, as the
   feelers'), or within 0.5 m anywhere, pushes the direction away from it by 1 over the distance;
   the sum (not normalised there: FUN_0004d970 does it). The stage has no memory: what keeps a push
   of a frame or two from showing is the move's turn after it (below), which starts from the last
   command and turns at most 200 degrees a second.
3. **The side-step** (the sensor's +0x4c, 0x52750, `side_step`): the nearest obstacle disc in the
   path (its offset across the heading under the two radii, the walker's 0.5 m and its own), within
   its radius + 2 m and in front: a step across, away from it. Its discs come from two world lists,
   [world+0xa4] and [world+0x12c], neither identified (the radius method, 0x52c90, takes the body's
   bounding sphere for OT_STATIC_GEOMETRY, OT_PLATFORM and OT_WORLDBUTTON, and 0.5 m for a
   character, the walker's own disc); the demo has none to give it (`obstacles`).
4. **The plain direction** (the sensor's +0x24, 0x519f0, `plain`): to the target, flat.

**A ramp let down to the ground** (#983; Reloaded's own, nothing of the game's): where the Atlas, the troop ship with rooms, or the Phoenix
(#982) stands on the map, put there by the map editor, a map file (#1016) or a hook (`BF_TROOP_SHIP`, `BF_PHOENIX`), `steer_with` first asks
for the way round its ramp (play_ships.rs `round_the_ramp`; with several, the ramp nearest to him). The stages then get the next place on that
way for their target, and the feelers leave out what they meet of the ramp ([troop-ship.md](../maps/troop-ship.md), "The squad beside
it"). Without such a ship the target is the target.

**The move** (FUN_00019af0, `move_turn`, #344's fix round). The direction goes to FUN_0004d970
(play_routes.rs `pace`: the move at the lower of the mode asked and the pace level, the direction
sized x0.01 at a stand, x0.5 at a walk, x1 at a run or a dash) and the AI update's steering
FUN_00019ed0, which turns the character's view toward it (below) and, for the follow and Move To
(no FOLLOW_HOLD_BACK route at brain+0x684), hands the move to FUN_00019af0: the move turns
from the heading toward the direction **at most 200 degrees a second** (3.49 rad/s), its rate eased
from the last frame's, a third of the way a game frame at a run or a dash and a fifth at a walk,
dropped to 0 when the turn reverses, never past what closes the angle; within a degree it keeps the
heading, and after a frame that ended with no direction (a stand) it takes the direction at once.
The move is the character's stick (char+0x5e8, `Avoid::moved`), and the heading it turns from
next frame is that move (#363): the chain is command to command, the speed the character makes
never feeds back. The demo moves a character along its facing by its clip's root and turns the
facing at 9 rad/s, so its facing follows that move; the ease is applied by the frame's share of
the game's 30 Hz frames.
So a feeler's square steer, a frame or two at a time, bends the path by a few degrees where before
it turned the member a third of the way round at 15 fps: the weave of the first round's e13 runs
(Hawk and Brutus 1.18 and 1.13 changes of side a 10 m, take01's 0.36 and 0.42) is gone. A turn at
200 degrees a second has a radius of 1.8 m at a run (6.3 m/s) and 2.4 m at a dash (8.5 m/s), so a
member dashing at a doorway at an angle can miss it, or loop round a corner point it has to close
on. The game's facing turns no faster for the squad (FUN_00019ed0: the type's turn rate x
char+0x7ec, which the brain's constructor sets to 200 / (type+0x2d0 x 57.3): 200 degrees a second
too). What slows its members there: on a Move To the pace near the route's points (FUN_0004d840,
`pace_near`: a walk within 3.2 m of a sharp corner); indoors the level's prisms (FUN_0004d970: a
dash is a run inside one; FUN_00018c40: a feeler's hit there drops a run to a walk), which the
demo doesn't read: see "Not done". The follow's walk has neither in the demo, and in the game only
the prisms (its state 0 passes FUN_0004d970 no fifth argument, 0x22377). A turn past 180 degrees
at the cap (a loop to close on a corner point) lasts over a second at more than 2.5 rad/s, so it
ends in the hard turn's walk; a plain U-turn at the cap, 0.9 s, doesn't.

**The view and the motion** (#363; play_avoid.rs `view_turn`, `pick`; play.rs `step_player`,
`ai_gait`; the reading is `todo/363-squad-combat-freeze/leads.md` §1-§3). A character's motion
comes from its stick in its own view frame (R, char+0x5bc), and the AI turns that view itself:
* **The view** (FUN_00019ed0, `view_turn`): toward the steering direction at **200 degrees a
  second** (the type's turn rate x char+0x7ec, which the brain's set-up makes 200 / (the rate x
  57.3) for a squad type), the fraction of that eased as the move's (a third of the way a game
  frame at a run, a fifth at a walk), a turn the frame can finish closed at 2/3 of what's left
  (its kept fraction first halved, 0x1a086), none within a degree. Its one override (brain+0x488)
  is the follow's look-point near a cover point (FUN_00022790, not done); no fight goal sets it,
  so in a fight the view turns to the move, never to the target. FUN_0011e5e0 hands the turn to
  the character and FUN_00119fa0 applies it, and while the character stands its body follows its
  view.
* **The motion** (FUN_001195c0, `pick`): forward when the move is within about 66 degrees of the
  view (a cosine of 0.4; 0.25, about 75 degrees, with the gun up: the ready timer char+0x7dc over
  0), backward past 114 (105); in between, by the body's half the move is in. Forward, the body
  turns to the move and it runs (CT_RUN: the run, the walk or the dash by its pace) while the
  body is within 45 degrees of the view or still 30 or more off the move, and steps sideways
  (CT_MOVE_LEFT / RIGHT, toward the side of the view the body is on) only with the body on its
  move and the view more than 45 off it. Backward, the body turns to the move's reverse and it
  backs off (CT_MOVE_BACK) with the body within 45 of the view, sideways (CT_MOVE_*_BACK) past
  that once the body is on the reverse, and gives no command while it turns. So on a straight
  the three agree and it runs facing its move; a side step plays for the frames of a sharp turn
  its view lags (from a stand, say, the move taken at once and the view turning after it), a
  backpedal on a reversal until the view has swung to within 66 degrees of the move. The gun
  finds a target with the upper body as it runs (play.rs's aim, the arm chain turned up to 1.9
  rad). The side and back motions at a run or a dash are running states (FUN_00126a40: MT 26 /
  30, 27 / 31, MT_BACKPEDAL) and play the sets' `f_side_run`, `b_side_run` and `back_run` clips at
  the run's speed, x0.8 more while backing off (FUN_0012cb40, char+0x800 = 0: 0.64 x the type's
  run without the follow's boost, play_speed.rs); at a walk the side and back walks keep their
  clip's root, as every walk does.
* **What it replaced.** Until #363 a demo member took the controlled character's camera for its
  own and moved by the player's aimed strafe against it whenever it aimed (a side walk for a move
  30-150 degrees off his look, a walk back past that, a walk for a run: the clips' 0.4-2 m/s), its
  heading read from the speed it made: a member with a target and its way more than 30 degrees
  off the leader's look crawled at 0.3-0.7 m/s, its gait flipping about 12 times a second and its
  clip layers stacking 10-11 deep, and the push's frames swayed a running group. Its move was also
  put in the leader's camera's frame before the fire turned the camera onto its target, so it
  moved off its way by the angle between the two. The game's AI reads no other character's view.

**A brain's walk** (#444; play_goals.rs `walk`, `go_turn`, `let_go`; play_avoid.rs `drive_view_turn`, `View::driven`, `body_turn`,
`along_view`, `Avoid::hold`, `Avoid::keep_view`; play_fallback.rs `picked_mt`, `motion_for`; play_enemies.rs `steer`,
`State::steered`; play.rs `step_player`, `stick_view`). The pick above was the squad's route walkers' until #444; every walk of a
level character's brain now has it, as the game's does (FUN_001195c0 is the same for every character):
* **The view** is the character's own, kept in `Avoid::view` across the frames of its walks. FUN_00019ed0 turns it toward the
  steering direction whatever the goal, at the type's turn rate x char+0x7ec (`drive_view_turn`, `Sensor::view_rate`: 162 degrees
  a second for the Ugly's 90, `brain::VIEW_RATE_OTHER` 1.8), even when the goal holds the character at a stand (the pace level 1:
  the move 0.01 of the direction, under the stick's dead zone, but the direction not zero: `Avoid::hold`) and through the frame a
  goal commands nothing (`Avoid::keep_view`: GOAL_TURN's last, the view stays as it is). A walk that starts afresh starts it from
  the way the body faces. The view remembers which walk turned it last (`View::driven`: a brain goal's, whose drive moves the
  body, or a stick's, `view_turn`). **A goal's stand keeps a view a brain goal's walk turned** (`goals::let_go`, #444's third
  round): char+0x5bc is no goal's to reset (its writers in the code are the set-up FUN_00110d30, the turn FUN_00119fa0 and the
  pitch FUN_0011e7c0), so a goal that takes over in the same frame (FUN_000377b0 running the next one) walks against the view the
  last one left, and only a frame no walk turns it lets it go (`Avoid::tick`; the demo's stands face their own way). Before, the
  stand dropped it and the next walk made a new one from the body, which a back step holds on the move's reverse: e34's fight
  hound (`BF_TEST_GOTO=-83.39,-82.79,-43,-80,27 BF_TEST_GO_AT=4`), whose INVESTIGATE and RETURN_HOME change places each time a
  weapon-fire noise starts and ends one, backed off from a view that swung back 44-66 degrees at each change: the run's 9 back-offs
  (all but one the hound's) took 4.5 s, the longest 1.00 s, the view jumping back three times while it backed. Now 9 back-offs,
  3.7 s, the longest 0.67 s and no jump: the view turns on across the goals' changes and the pick comes forward once it is within
  66 degrees of the move. (The changes themselves, about every 0.4 s, are main's too.)
* **The pick** is against that view (`picked_mt`): so a walk whose first step lies more than 113.6 degrees from the view (a route
  leg behind a character that has just stopped turning, a walk home from the way it was left) **backs off**: BACKSTEP while the
  body is within 45 degrees of the view, MOVE_LEFT / RIGHT_BACK_SLOW past that, at 0.8 of the walk's speed (FUN_0012cb40), until
  the view has come round to within 66 degrees of the move; then the forward walk, the body swinging after the move. A dash is
  forward once the character is in MT_DASH, **and so is its side step** (`motion_for`, #444's third round): dashing, the pick still
  commands one whenever the body is on its move and the view more than 45 degrees off it, which the full stick asks as the run's
  (MT 26 / 30) and every DASH MOTION sends to the dash, so it dashes on at the dash's speed; from RUN or the run's own side step the
  dash flag's CT_DASH starts it (FUN_00117500 allows the running states). Round 2 played the run's side step there: e05's opening
  (the recipe in [brain/test-hooks.md](../brain/test-hooks.md)) had 12 turn-log frames of MOVE_LEFT / RIGHT at the dash's level,
  a Red Hand slowing from 6.7 to 4.0 m/s in them; none now (main's f631730, whose brain walks pick against no view, has none).
* **A step the type hasn't** is played where its motion set sends the request (`motion_for`): FUN_0012eab0 takes the current
  MOTION's `<transition>` for the motion type asked, and a type without the clip has a transition to another MOTION there. The
  sets: ms_hound's MOTIONs send MOVE_LEFT_ / MOVE_RIGHT_BACK(_SLOW) (27, 28, 31, 32) to its BACKSTEP (h_e9516748), ms_dm_hound's to
  BACKPEDAL, ms_mutant's and ms_hf's running steps to their walking ones, ms_lf's walking steps to its running ones; every DASH
  MOTION (all sets but ms_shadoon_head, which has none) sends the run's side steps (26, 30) and RUN (34) to the dash and the slow
  side steps (29, 33) to the slow steps (ms_hound's and ms_dm_hound's to WALK, ms_lf's to its running ones). So a Shrike
  Hound backs off in its BACKSTEP whichever side the pick asks, its body held on the move's reverse (the pick's backward case
  stands, char+0x4a0), and swings forward once when the pick turns forward. Before, a side-back step a type lacked fell to the
  forward walk: e34's opening hounds flipped BACKSTEP / WALK 9 times in 1.6 s, the body turning to the move and back each time
  (round 1 of #444); they flip none now.
* **The body** follows its move by the game's step (`body_step`, FUN_0011caa0's 0x11d7fb): k x 400 degrees a second, 1.8 times that
  when the move is over 90 degrees off the body or the character dashes, k = the angle to go x 2 / pi held between 0.4 x char+0x7ec
  (0.72 for a type without the squad bit) and 1: **288 degrees a second under 65 degrees to go, up to 400 at 90, 720 over it**
  (take09's windows: 28.8 degrees per 100 ms four times, 72.0 twice). The demo's `enemies::steer` took the type's turn rate
  (90 degrees a second for an Ugly) before, which #453's evidence held to blame for a body circling a route entry at a dash's speed
  (the e13 staged hide re-run with the game's step walks the same path, so the circling has another cause as well:
  [brain/hide.md](../brain/hide.md) "Not done"). **Nothing else turns it while it moves**: FUN_00119fa0's follow of the view runs
  only for a character standing, so the gait (play.rs `step_player`) leaves a body its drive turned that frame
  (`State::steered`): no turn to the aim, the stick's way, a settle heading, a slide or a throw on top of the step. The gun
  finds its target with the upper body (the arm chain, as the squad's). Until then the gait turned it toward the aim at its
  9 rad/s after the drive had turned it toward the move, and an enemy with its gun up ran crabwise and shook: e05's opening
  (`BF_TEST_GOTO=43.96,-59.89,43.70,-59.74,48.5`, 60 s, BF_GAIT_LOG) had 1.70% of its characters' frames stepping at 2 m/s or
  more 45-135 degrees off the move, in runs of up to 22 frames (a Red Hand running off after its back step with its body 70-95
  degrees off the move for 1.1 s); 0.43% now, in runs of 3 frames at most, the first frames of a move that jumps 110-130
  degrees in a frame or of a motion that changes case.
* **The squad's stick walkers** keep #363's pick (above): the gait picks against the view only when a stick's walk turned it
  this frame (`stick_view`: not the controlled character's, not a view a brain goal's walk turned), whatever the character's
  type. So a character of an enemy's type on the squad's walk (`BF_TEST_SQUAD=confed marine@mp_common/dm` on the test map, warped
  past) side-steps and backs off as it did before #444, where keying it on the type turned it on the spot.
* **GOAL_TURN** (0x33c80, [brain/hearing.md](../brain/hearing.md)) steers toward its route's place 10 m along the way it stored,
  turns the view toward that and moves straight along the view (`along_view`, FUN_00019af0 not run; the pick is forward all through,
  the move being the view's own). A direction the feelers made (a wall ahead) stands the walk that frame without stopping the turn
  (the steering asked again without the feelers, FUN_0004d970 mode 1: `goals::go_turn`); the frame the facing test passes commands no
  move, CLOSE starts in it, and its first walking frame takes the route's first leg whole (the last direction was empty), so the
  pick's backing is the turn's last act.
* `BF_TURN_LOG=1` ([brain/test-hooks.md](../brain/test-hooks.md)) prints each such frame: the view, the body, the move, the pace level,
  the motion the pick came to and the speed. The speed is the drive's, not where the character went: a slide (`BF_SLIDE_LOG=1`)
  moves it by the slide's velocity instead, so e05's Red Hand that backs off at (-20.3, -32.2) 23.2 s in, on a slide-flagged slope
  (its slide 23.0-24.2 s), logs its back step climbing from 0.4 to 2.3 m/s while the slide carries it 1.4 m down the slope against
  its step, and runs back up at 4.2-5.4 m/s once the slide is over (#444's third round; the same in round 2's build).

**The pace record** ([brain+0x1a8], `Router::cap`, play_routes.rs `pace_ramp`): FUN_00058530
starts it at the level 1 (a stand) with its timer at 0.3 s; FUN_00058670, each AI frame (0x1b119,
before the route steps), runs the timer and, once it has run out with the level not the mode
asked, steps the level one notch toward it, up (FUN_000589b0 to 2, FUN_00058a60 to 3, FUN_00058aa0
to 4) or down (FUN_00058b10 to 3, FUN_00058aa0 to 2, FUN_00058a20 to 1, that one with 0.3 s), and
starts the timer again at the step: 0.17 s for a squad brain in FOLLOW or WINGMAN or any brain whose
alert state (brain+0x770) is set, an enemy contact identified (#434, `fast_pace`, [brain/alert.md](../brain/alert.md)),
1.0 s for any other, with the end's walk and run distances 2.7 / 4.0 m and 3.2 / 6.0 m. A follower stopping steps down
to a stand and climbs again when it sets off: a walk at
once, a run 0.17 s later, the dash 0.34 s after it; on a Move To, the run after 1 s and the dash
after 2. Then **the hard turn** (FUN_0001ad50, 0x1b16b, `hard_turn`): a route walker at a run or a
dash turning faster than 2.5 rad/s (char+0x488; the demo's: its facing's turn over the last frame)
for over 1 s walks for 1 s. The ramp runs for every AI character the routes' goals move, with a
level's points or not.

**The speed record's timer** (brain+0x8a4, `Avoid::boost_off`): counted down each AI frame
(FUN_00048270, after the goal; the demo's a frame sooner); while it runs the follow's boost isn't
handed to char+0x720 (play_speed.rs `record_boost`). The feelers read char+0x720 as the last AI
frame left it (`Avoid::factor`).

**The demo's choices**, labelled in the code: the push's height test (the two bodies' spans, 1.9
m each, grown by the margin: FUN_00052120's extents aren't read); the push's list, the characters
within 2 m at the frame's start (`routes::near`); no side-step obstacles; the hard turn's rate from
the facing's turn; the move's and the view's ease by the frame's share of the game's frames. Since
#363: a walk from a stand starts its view from the way it faces (the game's standing body follows
its view; the demo's stands face their own way); the squad's route walkers' body turns at the demo's 9 rad/s, not the
game's 400 degrees a second x k (FUN_001195c0's request, the step at 0x11d7fb), as the demo moves a
character along its body: so the body keeps up with the move and the path is the command's (a level
character's brain walk takes the game's step since #444: "A brain's walk" above); a
character the player has had starts its steering afresh when the AI takes it back (the game's
would find the player's last stick in char+0x5e8); the walks' speeds are the clips' (#350).

**Test hooks**: `BF_AVOID_LOG=1` prints each frame a stage before the plain direction steers:
which feelers met what (steep terrain, an object, a blocker) and how far, the response (the
direction, the long rays' slots, the hysteresis' walk), the pace drops and the boost's, the push
and from whom. `BF_AVOID_OFF=1` (a diagnostic, not the game) steers by the plain direction alone,
as before #344. `BF_AVOID_FREE_TURN=1` (a diagnostic, not the game) leaves the move's turn to the
facing's 9 rad/s, as before #344's fix round. `BF_ROUTE_LOG=1` also says each hard turn's walk,
`=2` each step of the pace level. `BF_GAIT_LOG=1` (#363) prints every frame each AI member's
motion after its step: its gait and action, whether it aims and fires, its view, body and
commanded move (degrees, the demo's yaw; `-` for none), `back` in the backward case, the speed its
step made, where it is, its clip layers (clip:weight) and, since #499, its speed factor char+0x720 at the end
of the line (`char+0x720 1.25`: FUN_00048270's, the follow's boost at a run or a dash, else 1.00, which
a cutscene's root step is multiplied by, [script-walks.md](script-walks.md)): to count gait changes and layers and to see
the factor.
