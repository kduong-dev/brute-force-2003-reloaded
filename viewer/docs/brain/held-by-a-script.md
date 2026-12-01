*Part of [brain/](README.md), the former page `brain.md`.*

## Held by a script

A character a cutscene holds (119, the script's start, a 105 walk: [cutscenes.md](../cutscenes.md))
has no brain meanwhile (char+0x834 bit 0): its walk stops, and it takes its goal up again once
let go. The grenade lesson holds the first patrol's two while it plays. A 105's walk that hasn't
arrived when the script stops is cut where the character stands (the end callback of its event,
#391, cutscenes.md "Clips, looks and the end of a script"): the brain's goal is taken up from
there, not after the script's walk is finished.
