"""Add the Shrike ships from one conquest guide to a new editor map file (#974)."""

import argparse
import json
import math
import re
from pathlib import Path

# The two object types in #974, also listed in scenery_groups.tsv.
SHIPS = {"dropship": ("h_efed0932", "Shrike Dropship"), "Ship X": ("h_e5684b16", "Shrike Ship-X")}


def place_ships(text, guide):
    """Keep existing map text and IDs. Use the guide's hover height and yaw, never the boarding pad or route."""
    world = json.loads(text)
    if world.get("format") != "bf_play map" or world["name"] != guide["map"]:
        raise ValueError("Expected a guide for this map")
    placed = world["placed"]
    last = max((obj["id"] for group in ("placed", "lights", "walls") for obj in world.get(group, [])), default=0)
    additions = []
    pads = list(world.get("ship_pads", []))
    for pad in guide["vehicle_pads"]:
        if pad["kind"] not in SHIPS:
            continue
        key, label = SHIPS[pad["kind"]]
        at = [pad["x"], pad["height"], pad["z"]]
        if not pad.get("hovers") or not all(map(math.isfinite, at + [pad["facing"]])):
            raise ValueError(f"Invalid hover position for {pad['id']}")
        existing = next((p for p in placed + additions if p.get("object") == "vehicle" and p["type"] == key and p["at"] == at), None)
        number = existing["id"] if existing else last + len(additions) + 1
        if "boarding_pad" in pad and not any(p["id"] == number for p in pads):
            point = pad["boarding_pad"]
            if len(point) != 3 or not all(map(math.isfinite, point)):
                raise ValueError(f"Invalid boarding pad for {pad['id']}")
            pads.append(dict(id=number, at=point))
        if existing:
            continue
        additions.append(dict(id=last + len(additions) + 1, kind="object", object="vehicle",
                              type=key, label=label, at=at, yaw=pad["facing"], air=True))
    if pads != world.get("ship_pads", []):
        if "ship_pads" in world:
            start = re.search(r'"ship_pads"\s*:\s*\[', text).end() - 1
            _, end = json.JSONDecoder().raw_decode(text, start)
            text = text[:start] + json.dumps(pads) + text[end:]
        else:
            end = text.rindex("}")
            text = text[:end] + ', "ship_pads": ' + json.dumps(pads) + text[end:]
        world["ship_pads"] = pads
        if json.loads(text) != world:
            raise ValueError("Unexpected edits outside the boarding pads")
    if not additions:
        return text

    # Append within the placed array so terrain and existing placements keep their exact representation.
    start = re.search(r'"placed"\s*:\s*\[', text).end() - 1
    _, end = json.JSONDecoder().raw_decode(text, start)
    cut = len(text[:end - 1].rstrip())
    sep = ",\n  " if "\n" in text[start:end] else ", "
    rows = sep.join(json.dumps(row) for row in additions)
    result = text[:cut] + (sep if placed else "") + rows + text[cut:]
    placed.extend(additions)
    if json.loads(result) != world:
        raise ValueError("Unexpected edits outside the new placements")
    return result


def main():
    """Write a separate map from an editor JSON and its vehicles.json or points.json."""
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("map", "guide", "output"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    result = place_ships(args.map.read_bytes().decode("utf-8"), json.loads(args.guide.read_bytes()))
    with args.output.open("xb") as out:
        out.write(result.encode("utf-8"))


if __name__ == "__main__":
    main()
