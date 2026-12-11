"""Read-only lookups over the repo's game data (data/*.json).

Usage (run from the repo root, or pass --data <path to data/>):
  python -I pob_data.py gems --char-level 22 [--type Spell] [--tag chaos] [--weapon Bow] [--name arrow]
  python -I pob_data.py gem-levels
  python -I pob_data.py bases --kind ring [--max-level 60] [--name breach]
  python -I pob_data.py mods --base "Ruby Ring" [--max-ilvl 75] [--group Strength] [--all-tiers]
  python -I pob_data.py uniques --kind ring [--name astramentis]   (--name prints the full text)
  python -I pob_data.py quests
  python -I pob_data.py node --name "Lethal Venom" | --id 22050 | --ascendancy Assassin [--tree 1_0]

The data folder is generated from src/Data by pob-export; it is the same data the app uses.
Item, gem and mod data can lag behind the passive tree (see SKILL.md, "Data caveats").
"""

import argparse
import json
import re
import sys
from pathlib import Path

GEM_KINDS = ("act_str", "act_dex", "act_int", "other", "minion")


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser()
    parser.add_argument("--data", default="data")
    sub = parser.add_subparsers(dest="cmd", required=True)

    p = sub.add_parser("gems")
    p.add_argument("--char-level", type=int, default=100)
    p.add_argument("--type", help="gemType: Spell, Attack, Buff, Minion, Support, Warcry, Mark, ...")
    p.add_argument("--tag", action="append", default=[])
    p.add_argument("--weapon", help="a weapon type in weaponRequirements, e.g. Bow (not Crossbow), Two Hand Mace")
    p.add_argument("--name")
    p.add_argument("--supports", action="store_true", help="list support gems instead of skills")

    sub.add_parser("gem-levels")

    p = sub.add_parser("bases")
    p.add_argument("--kind", required=True, help="file under data/bases, e.g. ring, amulet, belt, body, bow")
    p.add_argument("--max-level", type=int, default=100)
    p.add_argument("--name")

    p = sub.add_parser("mods")
    p.add_argument("--base", required=True, help="exact base name, e.g. 'Ruby Ring'")
    p.add_argument("--max-ilvl", type=int, default=100)
    p.add_argument("--group")
    p.add_argument("--all-tiers", action="store_true")

    p = sub.add_parser("uniques")
    p.add_argument("--kind", required=True)
    p.add_argument("--name")

    sub.add_parser("quests")

    p = sub.add_parser("node")
    p.add_argument("--tree", default="1_0")
    p.add_argument("--name")
    p.add_argument("--id")
    p.add_argument("--ascendancy")
    p.add_argument("--keystones", action="store_true")

    args = parser.parse_args()
    data = Path(args.data)
    {
        "gems": cmd_gems,
        "gem-levels": cmd_gem_levels,
        "bases": cmd_bases,
        "mods": cmd_mods,
        "uniques": cmd_uniques,
        "quests": cmd_quests,
        "node": cmd_node,
    }[args.cmd](data, args)


def cmd_gems(data, args):
    gems = load(data / "gems.json")
    effects = {} if args.supports else load_effects(data, GEM_KINDS)
    rows = []
    for gem in gems.values():
        tags = gem.get("tags", {})
        if bool(tags.get("support")) != args.supports:
            continue
        if not args.supports and not tags.get("grants_active_skill"):
            continue
        if args.type and gem.get("gemType") != args.type:
            continue
        if any(not tags.get(t) for t in args.tag):
            continue
        weapons = [w.strip().lower() for w in (gem.get("weaponRequirements") or "").split(",")]
        if args.weapon and args.weapon.lower() not in weapons:
            continue
        if args.name and args.name.lower() not in gem["name"].lower():
            continue
        tier = gem.get("Tier") or 0
        if tier == 0:
            continue
        if args.supports:
            rows.append((tier, gem["name"], tier, "-", "Support", attr_weights(gem), "", gem.get("tagString") or ""))
            continue
        reqs = level_requirements(effects.get(gem.get("grantedEffectId")))
        first = reqs[tier - 1] if reqs and tier <= len(reqs) else None
        if first is None or first > args.char_level:
            continue
        best = max((i + 1 for i, r in enumerate(reqs[:20]) if r <= args.char_level), default=1)
        rows.append((first, gem["name"], tier, best, gem.get("gemType"), attr_weights(gem), gem.get("weaponRequirements") or "", gem.get("tagString") or ""))
    rows.sort()
    first_col = "support tier (Uncut Support Gem level needed)" if args.supports else "first_char_lvl"
    print(f"{first_col} | gem | tier | max_gem_lvl_at_char_lvl | type | attr weights | weapon | tags")
    for r in rows:
        print(" | ".join(str(x) for x in r))


def cmd_gem_levels(data, args):
    effects = load_effects(data, ("act_dex",))
    reqs = level_requirements(effects["PoisonBurstArrowPlayer"])[:20]
    print("gem level -> character level requirement (shared by skill gems)")
    for i, r in enumerate(reqs, 1):
        print(f"{i:2} -> {max(r, 1)}")


def cmd_bases(data, args):
    bases = load(data / "bases" / f"{args.kind}.json")
    for key, b in sorted(bases.items(), key=lambda kv: kv[1].get("req", {}).get("level", 0)):
        if b.get("hidden"):
            continue
        name = b.get("name") or key.rsplit("/", 1)[-1]
        req = b.get("req", {})
        if req.get("level", 0) > args.max_level:
            continue
        if args.name and args.name.lower() not in name.lower():
            continue
        extra = [t for t in b.get("tags", {}) if t in ("demigods", "not_for_sale")]
        defence = b.get("armour") or b.get("weapon") or {}
        implicit = (b.get("implicit") or "").replace("\n", " / ")
        if len(implicit) > 140:
            implicit = implicit[:140] + "..."
        print(f"{name} | lvl {req.get('level', 0)} | str {req.get('str', 0)} dex {req.get('dex', 0)} int {req.get('int', 0)} | {implicit} | {json.dumps(defence)} {' '.join(extra)}")


def cmd_mods(data, args):
    base = find_base(data, args.base)
    tags = set(base.get("tags", {}))
    mods = load(data / "mods" / "item.json")
    groups = {}
    for mod_id, mod in mods.items():
        if mod.get("type") not in ("Prefix", "Suffix"):
            continue
        if weight_for(mod, tags) <= 0 or mod.get("level", 0) > args.max_ilvl:
            continue
        if args.group and args.group.lower() not in mod.get("group", "").lower():
            continue
        groups.setdefault((mod["type"], mod["group"]), []).append((mod.get("level", 0), mod_id, mod))
    print(f"{args.base}: tags {sorted(tags)}")
    print("type | group | tier ilvl | text (mid roll in brackets)")
    for (kind, group), tiers in sorted(groups.items()):
        tiers.sort(key=lambda t: t[0])
        shown = tiers if args.all_tiers else tiers[-1:]
        for level, mod_id, mod in shown:
            text = " / ".join(mod_lines(mod))
            print(f"{kind} | {group} | {level} | {text}   [{mid_roll(text)}]")


def cmd_uniques(data, args):
    uniques = load(data / "uniques" / f"{args.kind}.json")
    for text in uniques:
        lines = text.split("\n")
        name, base = lines[0], lines[1] if len(lines) > 1 else ""
        if args.name and args.name.lower() not in name.lower():
            continue
        if args.name:
            print(text)
        else:
            print(f"{name} | {base}")


def cmd_quests(data, args):
    for q in load(data / "quest_rewards.json"):
        stat = q.get("Stat") or " OR ".join(q.get("Options", []))
        print(f"Act {q['Act']} | {q['Area']} (area {q.get('AreaLevel')}) | {q.get('Info')} | {stat.replace(chr(10), ' ').replace(chr(9), '')}")


def cmd_node(data, args):
    tree = load(data / "tree" / f"{args.tree}.json")
    for node_id, node in sorted(tree["nodes"].items(), key=lambda kv: kv[1].get("name", "")):
        if args.id and node_id != args.id:
            continue
        if args.name and args.name.lower() not in node.get("name", "").lower():
            continue
        if args.ascendancy and node.get("ascendancyName") != args.ascendancy:
            continue
        if args.keystones and not node.get("isKeystone"):
            continue
        kind = "keystone" if node.get("isKeystone") else "notable" if node.get("isNotable") else "small"
        stats = " / ".join(node.get("stats", []))
        print(f"{node_id} | {node.get('name')} | {kind} | {node.get('ascendancyName', '')} | {stats}")


def load(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def load_effects(data, kinds):
    effects = {}
    for kind in kinds:
        path = data / "skills" / f"{kind}.json"
        if path.exists():
            effects.update(load(path))
    return effects


def level_requirements(effect):
    if not effect:
        return []
    return [lvl.get("levelRequirement", 0) for lvl in effect.get("levels", [])]


def find_base(data, name):
    for path in (data / "bases").glob("*.json"):
        for key, b in load(path).items():
            if (b.get("name") or key.rsplit("/", 1)[-1]) == name and not b.get("hidden"):
                return b
    sys.exit(f"no base named {name!r}")


def weight_for(mod, tags):
    for key, value in zip(mod.get("weightKey", []), mod.get("weightVal", [])):
        if key in tags:
            return value
    return 0


def mod_lines(mod):
    lines = mod.get("[]")
    if lines:
        return lines
    return [line for hashes in mod.get("tradeHashes", {}).values() for line in hashes]


def mid_roll(text):
    def mid(m):
        a, b = float(m.group(1)), float(m.group(2))
        v = (a + b) / 2
        return f"{v:.1f}" if "." in m.group(0) else str(int(v))
    return re.sub(r"\((-?[\d.]+)-(-?[\d.]+)\)", mid, text)


def attr_weights(gem):
    return f"S{gem.get('reqStr', 0)}/D{gem.get('reqDex', 0)}/I{gem.get('reqInt', 0)}"


if __name__ == "__main__":
    main()
