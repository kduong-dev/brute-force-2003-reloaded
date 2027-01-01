*Part of [nav/](README.md), the former page `nav.md`.*

## The own point (FUN_0014f860)

A character's world point (char+0x24c) is where its routes start and where routes to it end.
The character update keeps it every frame once it's wanted (+0x250 bit 0: the first time a
place of the character is made, at a spawn, at a route's start), for a living character with a
brain, outside a deathmatch arena:

* no point yet, a forced refresh due (+0x250 bit 6 and 2 s), or its point over 20 m away (3D):
  FUN_0014f7a0: kept within 5 m, else the nearest valid point of all (FUN_000ab260, 3D, any kind);
* else, while it isn't in a jump (FUN_00126a90: MT_JUMP_CROUCH, _FALL, _LAND, _LAUNCH): the
  nearest to its position of its point and the valid points one link on (two every eighth frame,
  by a frame count in +0x250 bits 3-5; FUN_0004bf30). When that's another point, or the point's
  height is off (more than 1.5 m under the character's position less 0.25, or 0.5 m over), and
  0.25 s have passed since the last deeper search, the deeper search decides: 6 links deep from
  the current point, the nearest (FUN_0014f5c0); after 1 s with the height off by over 2.5 /
  1.5 m, 10 links deep and the first of the 6 nearest the sight ray reaches. It keeps the point
  when it finds none. Within the 0.25 s the near walk's pick is taken as it is.

A landing looks for it at once (FUN_0012b740): more than 0.1 m off the height the character left, up
or down, the 6-link search from the own point, more than 1 m off the 10-link one; and with nothing
found +0x250 bit 6 asks for the forced refresh, the nearest valid point of all. Reloaded doesn't have
this yet (`OwnPoint::FORCE` is never set): after a fall the upkeep above goes on from the point it had.

On a deathmatch arena (#858, Reloaded's own, [graph.md](graph.md#the-teleporter-pads-858-reloadeds-own))
a teleporter pad's point and its entry are never a character's own point (`Graph::pad_node`): the
near walk and the deeper searches go through them but don't take them, and FUN_000ab260's pick
passes over them, so one standing on a pad, or just warped onto one, has a point beside it, and a
route to a character never ends where only the pair's warp goes.

The position is the character's transform's (vtable +0x40), read as its hips, the skeleton's
origin (FUN_000bf2f0's row calls that position the node, the hips; inferred): bf_play's
`Player::position`, which stands 1.05 m over the feet. `OwnPoint` carries the point, its flags
and its three timers; nothing keeps one per character yet (#335 does, for the squad and its
leader).

**A deathmatch bot's own point off its level** (#915, Reloaded's own: play_routes.rs `relevel`): the
game runs none of this on an arena, and after a fall the upkeep's searches, 10 links at most, can miss
the floor below (mp1's platform: 15 to 17 links round by the stairs). A bot whose own point has been
off its level by the widest search's bounds (2.5 m under, 1.5 m over) for over 1 s gets the nearest
point in sight on its level that it can walk to and that the upkeep keeps it on the level of (never a
teleporter pad's point or entry, #858, nor a point the arena's patch left off the graph's big strong
component, which has no route on), and the route it walks, if any, is planned again from it, since #943
within the budget it was found in (`plan_again`). One it
can't walk to is picked again too (`unreachable_own`), at a plan that can't go straight on past it
either and at a stuck short of it: the nearest in sight can be up on a walkway the bot stands beside
([brain/bots.md](../brain/bots.md#stuck-at-ledges-and-deck-edges-915)). Where there is none on its level, and none of the 12 nearest on
any level is one it can walk to (`nowhere_to_walk`), look after look for 3 s, the bot is put at its own point as the stuck rule's
third stuck would put it (#942, FUN_000425b0): mp6's pit and mp1's ledge have no point on their level
([brain/bots.md](../brain/bots.md#a-slide-off-a-deck-and-a-place-with-no-way-out-942)).

**On a made map** (#720, Reloaded's own: `OwnPoint::on_made`, [made-maps.md](made-maps.md)) the own point is
the point of the floor under the feet, each frame, not the nearest in 3D: its points stand every 4 m, so the
nearest is as often behind a wall or on the floor above. Off that ground (against a wall, on a crate, on a bank too steep
for the graph) it is looked for every 0.25 s, every 2 s by one standing still, and **only a point the character can walk to
is taken**, its body moved along the way as the movement moves it (play_nav.rs `body_way`), the first of:

* one its ray reaches, of the nearest floor within 1.5 m (a point of the graph's part it is on already is taken by the ray
  alone, a step or two off its ground);
* the one it has, while that is within 5 m;
* the nearest six in sight within 6 m round it;
* the nearest point of all, within 20 m, or the one it has while that is less than 2 m farther: on the middle of a hill's top the
  points at its foot either side are as near.

With none it has no own point, and walks as on a map without a graph; the nearest point of all is kept beside it
(`OwnPoint::near`) for whoever comes to it. The first build took the nearest of all with no such question, as FUN_0014f7a0 does
(`keep_near`): on Deep Relay a hound on the ground had a point on a tower's top 90 m off, ran for it, was held on its way and put
up there. In the air of a jump it keeps the one it has however far off, until the character is down again.
