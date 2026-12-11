"""Summarise poe.ninja character samples saved by the browser snippet in
references/poe-ninja-recipe.md (one JSON array per ascendancy).

Usage: python -I week1_summary.py <sample.json> [<sample.json> ...]

Prints per-ascendancy quartiles (life, ES, armour, evasion, deflect, EHP, lowest max hit,
resistances, spirit), the most used uniques, and the median / range of every rare modifier
per slot. Use the p25-median of these as the "realistic budget" target, not the max.
"""

import json
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

DEFENCE_KEYS = ["lvl", "life", "es", "eva", "arm", "defl", "block", "ehp", "minHit", "spirit", "ms"]


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    rows = []
    for name in sys.argv[1:]:
        for r in json.loads(Path(name).read_text(encoding="utf-8")):
            if "items" in r:
                rows.append(r)
    print(f"{len(rows)} characters")
    for cls in sorted({r.get("cls") or "?" for r in rows}):
        print_class(cls, [r for r in rows if (r.get("cls") or "?") == cls])
    print_mods(rows)


def print_class(cls, rows):
    print(f"\n== {cls} ({len(rows)})")
    for key in DEFENCE_KEYS:
        print(f"  {key:7} {quartiles([r.get(key) for r in rows])}")
    print(f"  chaos   {quartiles([res(r, 3) for r in rows])}")
    print(f"  minEle  {quartiles([min(res(r, i) for i in range(3)) for r in rows])}  all three capped: {sum(1 for r in rows if min(res(r, i) for i in range(3)) >= 75)}")
    print(f"  overcap {quartiles([min(x or 0 for x in r.get('over') or [0]) for r in rows])}")
    print(f"  main    {Counter((r.get('main') or ['?'])[0] for r in rows).most_common(6)}")
    uniques = Counter(i["name"] for r in rows for i in r["items"] if i.get("rar") == "Unique")
    print(f"  uniques {uniques.most_common(20)}")


def print_mods(rows):
    values = defaultdict(list)
    for r in rows:
        for item in r["items"]:
            if item.get("rar") != "Rare":
                continue
            slot = re.sub(r"\d$", "", item.get("slot") or "")
            for mod in item.get("ex") or []:
                text = re.sub(r"\[([^|\]]+\|)?([^\]]+)\]", r"\2", mod)
                nums = [float(x) for x in re.findall(r"\d+(?:\.\d+)?", text)]
                if nums:
                    values[(slot, re.sub(r"\d+(?:\.\d+)?", "#", text))].append(sum(nums) / len(nums))
    print("\n== rare modifiers by slot (seen on >= 4 items; D = desecrated)")
    for (slot, key), vals in sorted(values.items()):
        if len(vals) < 4:
            continue
        vals.sort()
        print(f"{slot:10} {key[:70]:70} n={len(vals):3} p25 {vals[len(vals) // 4]:g} med {vals[len(vals) // 2]:g} range {vals[0]:g}-{vals[-1]:g}")


def res(row, index):
    values = row.get("res") or []
    return (values[index] if index < len(values) else 0) or 0


def quartiles(xs):
    xs = sorted(x for x in xs if x is not None)
    if not xs:
        return "-"
    return f"min {xs[0]:g} p25 {xs[len(xs) // 4]:g} med {xs[len(xs) // 2]:g} p75 {xs[3 * len(xs) // 4]:g} max {xs[-1]:g}"


if __name__ == "__main__":
    main()
