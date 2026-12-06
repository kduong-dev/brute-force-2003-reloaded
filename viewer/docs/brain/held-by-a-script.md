*Part of [brain/](README.md), the former page `brain.md`.*

## Held by a script

A character a cutscene holds (119, the script's start: [cutscenes.md](../cutscenes.md))
has no brain meanwhile (char+0x834 bit 0, bit 1 clear): its walk stops, and it takes its goal up again once
let go. A 105 hands it to the script's movement instead (bits 0 and 1): its brain is on for the
script, in mode 7, walking the event's points as a route ([nav/script-walks.md](../nav/script-walks.md),
#337); a 119 hold that clears bit 1 under that walk switches the brain off and cuts it where the character stands (#500, `script_walk::cut`). The grenade lesson holds the first patrol's two while it plays. A 105's walk that hasn't
arrived when the script stops is cut where the character stands (the end callback of its event,
#391, cutscenes.md "Clips, looks and the end of a script"): the brain's goal is taken up from
there, not after the script's walk is finished.
