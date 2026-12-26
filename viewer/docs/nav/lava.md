*Part of [nav/](README.md), the former page `nav.md`.*

## Lava

Nothing in the route code sees lava: the corridor ray passes through liquids, and no world point
lies over a harmful one. The graph's layout keeps routes off it. The tutorial's lava yard: its 42
world points run along the walkways at y 15.8-16 (0.5 m over the floor), the chain between the
two pits h_f5015ea8 (38.1, -29.1) -> h_1862fb9d -> h_0a6c9ab1 -> h_19d4b7b6 (46.4, -20.0) with
links of 3.6-9 m. The walkway's points from h_19d4b7b6 round to h_fe0e9b66 all have h_ed6a7490
(so the walk never skips one) and, on to h_1a6a0ec5, their own 1 m radius; the walkway's edges
are lined with hinters (blockers only the AI meets), which the corridor rays meet when a
character stands off the line of the walk. So a route there goes point by point along the
walkway; the straight line between its ends crosses a pit.

**A made map's liquids** (#720, Reloaded's own, [made-maps.md](made-maps.md)). There the graph is made from the
ground, so it has to see them: no point or link lies in a liquid that burns, nor within 1 m of one along the ground
that goes on from it, nor in one deeper than 1 m; shallow water is walked through. The metre is the levels' own
points' (591 of them on 14 levels have ground in a burning liquid within 4 m: 1 in 100 is nearer). The guard that
holds a character at a shore (play_liquids.rs `burning_ahead`) stays behind it, for one pushed or run wide.
