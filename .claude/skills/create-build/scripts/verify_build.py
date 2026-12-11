"""Calculate every loadout of a PoB build with pob-cli and check the create-build rules.

Usage (from the repo root):
  python -I verify_build.py <build.xml> [--cli target/release/pob-cli.exe] [--skill Main]
                            [--only "Endgame"] [--json]

A loadout is a passive tree spec plus the item set, skill set and config set with the same
title (PoB's loadout rule). For each one the script writes a temporary copy of the build with
those sets active and the character level taken from the title, runs `pob-cli calc --json`,
and prints the stats plus rule checks:

- elemental resistances >= 75 (Endgame: also reports overcap, wants >= 30 for Exposure)
- Str/Dex/Int >= the requirements of the equipped items and gems
- passive points used <= (level - 1) + quest points (PoB's EstimatePlayerProgress formula)
- ascendancy points used <= the points the stage can have
- unreserved spirit >= 0

Title conventions it parses: "Lv 1-12 Act 1 ...", "Lv 45-54 ...", "Endgame Lv 95".
The upper level of a range is the level the stage is checked at.
"""

import argparse
import json
import re
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET
from pathlib import Path

STATS = [
    "CombinedDPS", "FullDPS", "Life", "EnergyShield", "Mana", "Spirit", "SpiritUnreserved",
    "Armour", "Evasion", "EvadeChance", "DeflectChance", "BlockChance",
    "FireResist", "ColdResist", "LightningResist", "ChaosResist",
    "FireResistOverCap", "ColdResistOverCap", "LightningResistOverCap",
    "TotalEHP", "PhysicalMaximumHitTaken", "FireMaximumHitTaken", "ColdMaximumHitTaken",
    "LightningMaximumHitTaken", "ChaosMaximumHitTaken",
    "Str", "Dex", "Int", "ReqStr", "ReqDex", "ReqInt", "MovementSpeedMod", "ManaCost",
]
# Trials: Act 2 Sekhemas -> 2, Act 3 Trial of Chaos -> 4, level 60+ trial -> 6, level 75+ -> 8
# (Maxroll "Trials of Ascendancy", 1.0). Act 2 and Act 3 stages may already include their trial.
ASCENDANCY_POINTS_BY_ACT = {1: 0, 2: 2, 3: 4, 4: 4, 5: 4, 6: 4}
ASCENDANCY_POINTS_BY_LEVEL = [(1, 4), (60, 6), (75, 8)]
# Lower quartile of level 90-95 characters one week into Runes of Aldur (0.5), poe.ninja.
MIN_ENDGAME_EHP = 10000
MIN_ENDGAME_MAX_HIT = 3000


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser()
    parser.add_argument("build")
    parser.add_argument("--cli", default="target/release/pob-cli.exe")
    parser.add_argument("--data", default="data")
    parser.add_argument("--skill", default="Main", help="main socket group label, gem name or index")
    parser.add_argument("--only", help="substring of the loadout titles to check")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()

    root = ET.parse(args.build).getroot()
    tree_data = json.loads((Path(args.data) / "tree" / f"{spec_tree_version(root)}.json").read_text(encoding="utf-8"))
    quest_points = quest_points_by_act(Path(args.data))
    results = []
    for loadout in loadouts(root):
        if args.only and args.only.lower() not in loadout["title"].lower():
            continue
        level, act = stage_level(loadout["title"])
        output = calc(args, root, loadout, level)
        points = count_points(loadout["spec"], tree_data)
        results.append(check(loadout["title"], level, act, output, points, quest_points))
    if args.json:
        print(json.dumps(results, indent=2))
        return
    for r in results:
        print_result(r)
    failed = [r["title"] for r in results if r["failures"]]
    print(f"\n{len(results)} loadouts checked, {len(failed)} with failures: {failed}")


def loadouts(root):
    specs = root.find("Tree").findall("Spec")
    items = sets_by_title(root.find("Items"), "ItemSet")
    skills = sets_by_title(root.find("Skills"), "SkillSet")
    configs = sets_by_title(root.find("Config"), "ConfigSet")
    out = []
    for index, spec in enumerate(specs, 1):
        title = spec.get("title") or "Default"
        out.append({
            "title": title,
            "spec_index": index,
            "spec": spec,
            "item_set": pick(items, title),
            "skill_set": pick(skills, title),
            "config_set": pick(configs, title),
        })
    return out


def sets_by_title(parent, tag):
    if parent is None:
        return {}
    return {(s.get("title") or "Default"): s.get("id") for s in parent.findall(tag)}


def pick(sets, title):
    if title in sets:
        return sets[title]
    if len(sets) == 1:
        return next(iter(sets.values()))
    return None


def stage_level(title):
    rng = re.search(r"Lv\s*(\d+)\s*-\s*(\d+)", title)
    single = re.search(r"Lv\s*(\d+)", title)
    act = re.search(r"Act\s*(\d+)", title)
    level = int(rng.group(2)) if rng else int(single.group(1)) if single else 95
    return level, int(act.group(1)) if act else None


def calc(args, root, loadout, level):
    copy = ET.fromstring(ET.tostring(root))
    build = copy.find("Build")
    build.set("level", str(level))
    build.set("characterLevelAutoMode", "false")
    copy.find("Tree").set("activeSpec", str(loadout["spec_index"]))
    if loadout["item_set"]:
        copy.find("Items").set("activeItemSet", loadout["item_set"])
    if loadout["skill_set"]:
        copy.find("Skills").set("activeSkillSet", loadout["skill_set"])
    if loadout["config_set"]:
        copy.find("Config").set("activeConfigSet", loadout["config_set"])
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "stage.xml"
        path.write_bytes(ET.tostring(copy, encoding="utf-8", xml_declaration=True))
        cmd = [str(Path(args.cli).resolve()), "calc", "--json", str(path)]
        if args.skill:
            cmd += ["--skill", args.skill]
        run = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8")
        if run.returncode != 0 and args.skill:
            run = subprocess.run(cmd[:-2], capture_output=True, text=True, encoding="utf-8")
    if run.returncode != 0:
        return {"error": run.stderr.strip()[-400:]}
    full = json.loads(run.stdout)
    return {k: full.get(k) for k in STATS} | {"resistancePenalty": config_penalty(root, loadout)}


def config_penalty(root, loadout):
    config = root.find("Config")
    if config is None:
        return None
    for cs in config.findall("ConfigSet"):
        if cs.get("id") != (loadout["config_set"] or config.get("activeConfigSet", "1")):
            continue
        for inp in cs.findall("Input"):
            if inp.get("name") == "resistancePenalty":
                return float(inp.get("number"))
    return -60.0


def count_points(spec, tree_data):
    nodes = tree_data["nodes"]
    ids = [i for i in (spec.get("nodes") or "").split(",") if i]
    normal = ascendancy = 0
    for node_id in ids:
        node = nodes.get(node_id, {})
        if node.get("classesStart") or node.get("isAscendancyStart") or node.get("isFreeAllocate"):
            continue
        if node.get("ascendancyName"):
            if not node.get("isMultipleChoiceOption"):
                ascendancy += 1
            continue
        normal += 1
    weapon_sets = [len([i for i in (ws.get("nodes") or "").split(",") if i]) for ws in spec if ws.tag.startswith("WeaponSet")]
    shared = sum(weapon_sets) - max(weapon_sets, default=0)
    return {"normal": normal - shared, "ascendancy": ascendancy, "weapon_sets": weapon_sets}


def quest_points_by_act(data):
    rewards = json.loads((data / "quest_rewards.json").read_text(encoding="utf-8"))
    by_act = {}
    for q in rewards:
        by_act[q["Act"]] = by_act.get(q["Act"], 0) + (q.get("questPoints") or 0)
    total, cumulative = 0, {}
    for act in sorted(by_act):
        total += by_act[act]
        cumulative[act] = total
    cumulative[None] = total
    return cumulative


def check(title, level, act, out, points, quest_points):
    failures, warnings = [], []
    if "error" in out:
        return {"title": title, "level": level, "failures": [out["error"]], "warnings": [], "stats": {}, "points": points}
    endgame = act is None
    for element in ("Fire", "Cold", "Lightning"):
        res = out.get(f"{element}Resist") or 0
        if res < 75:
            (failures if endgame else warnings).append(f"{element} res {res:g} < 75")
        over = out.get(f"{element}ResistOverCap") or 0
        if endgame and over < 30:
            warnings.append(f"{element} overcap {over:g} < 30 (Exposure is -30% in 1.0)")
    for attr in ("Str", "Dex", "Int"):
        have, need = out.get(attr) or 0, out.get(f"Req{attr}") or 0
        if have < need:
            failures.append(f"{attr} {have:g} < required {need:g}")
    if (out.get("SpiritUnreserved") or 0) < 0:
        failures.append(f"Spirit over-reserved ({out['SpiritUnreserved']:g})")
    budget = (level - 1) + quest_points.get(act, quest_points[None])
    if points["normal"] > budget:
        failures.append(f"{points['normal']} passive points > budget {budget} (level {level}, quests through act {act or 'all'})")
    elif points["normal"] < budget - 2:
        warnings.append(f"{budget - points['normal']} passive points unspent")
    max_weapon_set = quest_points.get(act, quest_points[None])
    for i, used in enumerate(points["weapon_sets"], 1):
        if used > max_weapon_set:
            failures.append(f"weapon set {i} uses {used} > {max_weapon_set}")
    by_level = max(p for lvl, p in ASCENDANCY_POINTS_BY_LEVEL if level >= lvl)
    asc_max = ASCENDANCY_POINTS_BY_ACT.get(act, by_level) if act else by_level
    if points["ascendancy"] > asc_max:
        failures.append(f"{points['ascendancy']} ascendancy points; this stage can have {asc_max} (check trial timing)")
    elif endgame and points["ascendancy"] < asc_max:
        warnings.append(f"only {points['ascendancy']} of {asc_max} ascendancy points spent")
    if endgame:
        ehp = out.get("TotalEHP") or 0
        hits = [out.get(f"{t}MaximumHitTaken") for t in ("Physical", "Fire", "Cold", "Lightning", "Chaos")]
        lowest = min((h for h in hits if h), default=0)
        if ehp < MIN_ENDGAME_EHP:
            warnings.append(f"EHP {ehp:,.0f} < {MIN_ENDGAME_EHP:,} (week-1 level-95 p25, references/realistic-gear.md)")
        if lowest < MIN_ENDGAME_MAX_HIT:
            warnings.append(f"lowest max hit {lowest:,.0f} < {MIN_ENDGAME_MAX_HIT:,} (week-1 level-95 p25)")
    return {"title": title, "level": level, "act": act, "stats": out, "points": points, "budget": budget, "failures": failures, "warnings": warnings}


def print_result(r):
    s = r["stats"]
    print(f"\n=== {r['title']} (checked at level {r['level']})")
    if s:
        print(f"  DPS {fmt(s.get('CombinedDPS'))} | Life {fmt(s.get('Life'))} ES {fmt(s.get('EnergyShield'))} Mana {fmt(s.get('Mana'))} | EHP {fmt(s.get('TotalEHP'))}")
        print(f"  Res F/C/L/Ch {fmt(s.get('FireResist'))}/{fmt(s.get('ColdResist'))}/{fmt(s.get('LightningResist'))}/{fmt(s.get('ChaosResist'))}"
              f" overcap {fmt(s.get('FireResistOverCap'))}/{fmt(s.get('ColdResistOverCap'))}/{fmt(s.get('LightningResistOverCap'))}"
              f" (penalty {fmt(s.get('resistancePenalty'))})")
        print(f"  Armour {fmt(s.get('Armour'))} Evasion {fmt(s.get('Evasion'))} ({fmt(s.get('EvadeChance'))}%) Deflect {fmt(s.get('DeflectChance'))}% Block {fmt(s.get('BlockChance'))}%")
        print(f"  Max hit phys/fire/cold/light/chaos {fmt(s.get('PhysicalMaximumHitTaken'))}/{fmt(s.get('FireMaximumHitTaken'))}/{fmt(s.get('ColdMaximumHitTaken'))}/{fmt(s.get('LightningMaximumHitTaken'))}/{fmt(s.get('ChaosMaximumHitTaken'))}")
        print(f"  Attr {fmt(s.get('Str'))}/{fmt(s.get('Dex'))}/{fmt(s.get('Int'))} of {fmt(s.get('ReqStr'))}/{fmt(s.get('ReqDex'))}/{fmt(s.get('ReqInt'))} | Spirit free {fmt(s.get('SpiritUnreserved'))} of {fmt(s.get('Spirit'))}")
    p = r["points"]
    print(f"  Points {p['normal']}/{r.get('budget')} asc {p['ascendancy']} weapon sets {p['weapon_sets']}")
    for f in r["failures"]:
        print(f"  FAIL {f}")
    for w in r["warnings"]:
        print(f"  warn {w}")


def spec_tree_version(root):
    spec = root.find("Tree").find("Spec")
    return spec.get("treeVersion") or "1_0"


def fmt(v):
    if v is None:
        return "-"
    if isinstance(v, float):
        return f"{v:,.0f}" if abs(v) >= 100 else f"{v:g}"
    return str(v)


if __name__ == "__main__":
    main()
