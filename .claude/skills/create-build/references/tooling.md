# Tooling

All commands run from the repo root `B:\games\poe\PathOfBuilding-PoE2-Rust`. Bash-tool syntax
unless marked PowerShell.

## How the earlier Assassin builds were made (2026-12-10 session)

The reference for this skill is `target/ggg/Assassin-1_0.xml` (Shadow / Assassin, poison bow,
level 100, 1.0 tree) and its "Budget (rares)" item set:

1. **Checked what the calculator understands.** A Lua script listed every Assassin ascendancy
   node with `OK`/`XX` per stat line (parsed or not) by loading tree `1_0` in the headless app.
   Several notables only grant skills or unlock mechanics (`Into the Shadows`,
   `Marked for Death`, `Prospero's Blade`, `Dark Fortune`), so the calculator gives them no
   value. The skill was chosen from what calculates: no dagger gems exist in the data, so the
   build used a bow + poison (`Poisonburst Arrow`), referenced against a top Ritualist
   poison character from `target/builds30/Ritualist/`.
2. **Started from a seed XML** (`target/ggg/assassin-start-solnail.xml`): class, ascendancy,
   the reference character's gear and gems, empty tree.
3. **Greedy tree generator** (`target/ggg/gen-assassin.lua`, run with the oracle's
   `eval.exe`): spend 8 ascendancy points, then 123 tree points (level 100), each step taking
   the path (<= 6 nodes) with the best score per point, where
   score = relative DPS gain + relative EHP gain + 0.04 x resistance-deficit closed
   + 0.02 x attribute-deficit closed. Attribute nodes along a path pick the attribute with the
   biggest unmet requirement; `fixAttributes` rebalances all of them after each step.
   It took about 8 minutes. `build:SaveDB("code")` returned the XML.
4. **User feedback "gear should be realistic, get attributes from rings/amulet"**: the
   requirement sources were traced (Str 103 came from PoB's 5 Str per red support gem; Dex and
   Int from items), a ring with attributes replaced tree attribute points, and the tree was
   regenerated.
5. **Budget item set** (`target/ggg/budget-final.lua` + `craftlib.lua`): for every slot, a rare
   built from the game's mod data: for each chosen mod group, the best tier available at item
   level 60, rolled at the middle of its range, at most 3 prefixes and 3 suffixes. Added as a
   second item set `Budget (rares)` on the same tree and gems.
6. **Verified** with `pob-cli calc` (`--stat CombinedDPS,TotalPoisonDPS,TotalEHP,Life,
   EnergyShield,FireResist,ColdResist,LightningResist,ChaosResist,Str,Dex,Int`...) and opened
   in the desktop app, which showed the same numbers.

What this skill changes: level 95 instead of 100 (118 points, not 123), one loadout per
campaign stage plus Endgame, quest rewards and resistance penalty set per stage, required
non-power nodes allocated before the greedy, gear calibrated against week-1 poe.ninja data,
and `verify_build.py` instead of ad-hoc `--stat` lists.

## pob-cli (Rust calculator)

```
target/release/pob-cli.exe calc --json <build.xml|code|-> [--skill <group label|gem|index>[:<n>]]
target/release/pob-cli.exe calc <xml> --stat CombinedDPS,TotalEHP,FireResist
target/release/pob-cli.exe to-xml <code>      # decode a PoB code (e.g. poe.ninja export)
target/release/pob-cli.exe to-code <xml>
target/release/pob-cli.exe paths              # where data/assets are loaded from
```

- It calculates the **active** spec, item set, skill set and config set, at the `<Build level>`.
  `verify_build.py` writes a temp copy per loadout with the right `active*` ids and level.
- It also accepts a PoE API character JSON (imports it like the app).
- Useful output keys (748 in total): `CombinedDPS`, `FullDPS`, `Life`, `EnergyShield`,
  `Mana`, `Spirit`, `SpiritUnreserved`, `Armour`, `Evasion`, `EvadeChance`,
  `DeflectionRating`, `DeflectChance`, `BlockChance`, `<Elem>Resist`, `<Elem>ResistTotal`
  (uncapped), `<Elem>ResistOverCap`, `ChaosResist`, `TotalEHP`,
  `<Type>MaximumHitTaken`, `Str/Dex/Int`, `ReqStr/ReqDex/ReqInt`, `StunThreshold`,
  `LifeRegenRecovery`, `LifeLeechGainRate`, `MovementSpeedMod`, `ManaCost`.
  An unknown `--stat` name is an error; list keys from `--json`.

## The Lua oracle (`eval.exe`)

`target/release/examples/eval.exe <file.lua>` boots the headless Lua PoB from `src/` (the
repo root is baked in at compile time from `crates/pob-oracle`), runs the chunk and prints its
return value as JSON. It needs `runtime/` on `PATH` for `lua51.dll`:

```bash
PATH="$PWD/runtime:$PATH" ./target/release/examples/eval.exe "$(cygpath -m target/builds-created/<name>/build.lua)" \
  > target/builds-created/<name>/result.json 2> target/builds-created/<name>/eval.err
```

- Boot takes ~8 s. stderr always has "missing asset" lines; real errors contain `Error:`.
- Pass arguments by prepending a line `__args = { ... }` to the script (Lua long strings
  `[[B:/path]]` for Windows paths with forward slashes).
- It is the Lua original, not the Rust port. Always confirm final numbers with pob-cli
  (the Rust app) via `verify_build.py`; report any disagreement.
- Rebuild only when missing or stale and the build lock is free:
  `cargo build --release -p pob-oracle --example eval`.

### createlib.lua API (`scripts/lua/createlib.lua`)

| Function | Does |
| --- | --- |
| `L.start(class, ascendancy, level)` | `newBuild()`, select class and ascendancy, fixed level |
| `L.stage(title)` | first call renames the default sets; later calls copy the active spec/items/skills/config into a new loadout named `title` and activate it |
| `L.setLevel(n)` | character level (auto level off) |
| `L.config{ resistancePenalty = -30, ... }` | config inputs (any ConfigOptions `var`) |
| `L.questsThrough(act, choices)` | turn on fixed quest rewards through `act`, off after it; `choices[Info] = option text` for choice rewards (exact text from `data/quest_rewards.json`, it contains `\n\t`) |
| `L.allocNames({names}, ascendancy?)` / `L.allocIds({ids})` | allocate nodes and their shortest paths |
| `L.greedy(filter, budget, maxPath, weights, log)` | greedy point spending; `L.isTreeNode`, `L.isAscendancyNode(name)`; weights `{dps, ehp, res, attr}` |
| `L.fixAttributes()` | point every attribute node at the largest unmet requirement |
| `L.item(title, base, {"Prefix:Group", "Suffix:Group"}, {ilvl, roll, rarity, tierDrop, quality, catalyst, catalystQuality})` | rare/magic item text from mod data; honours "+N Suffix Modifiers allowed" implicits; catalyst lines get `{tags:}` so quality applies |
| `L.equip(slot, text)` | add and equip item text (also unique text from `data/uniques/*.json`) |
| `L.setGroups({texts})` | replace the active skill set's gem groups (PoB copy/paste text) |
| `L.summary(label)` / `L.pointsUsed()` / `L.save(path)` | stats table, points, write XML |

Gotchas found while building it:

- `new("Item"):Item(text)`, not `new("Item", text)` (extra constructor args raise).
- Magic item text has a single name line (the base); rares have name + base lines.
- Fixed quest rewards default to ON in PoB; a leveling stage that skips `questsThrough`
  silently counts later acts' resistances.
- `mainSocketGroup` is global, not per skill set: label each stage's damage group `Main`
  and pass `--skill Main` (the verifier's default).
- Mod group keys are `"<Prefix|Suffix>:<group>"`; list them with
  `pob_data.py mods --base "<base>" --max-ilvl <n>`.
- Attribute nodes (`isAttribute`) need `SwitchAttributeNode(id, 1|2|3)` = Str/Dex/Int.
- Greedy cost grows with the budget: an endgame fill of ~100 points takes several minutes.
  Start from required nodes and a planned route (week-1 heatmap) so the greedy only fills.

## PoB XML structure (what the loadouts look like)

```xml
<PathOfBuilding2>
  <Build level="95" className="Ranger" ascendClassName="Pathfinder" mainSocketGroup="1" characterLevelAutoMode="false" .../>
  <Tree activeSpec="3">
    <Spec title="Lv 1-15 Act 1" treeVersion="1_0" classId=".." ascendClassId=".." nodes="id,id,...">
      <WeaponSet1 nodes="..."/>            <!-- weapon-set specific points, optional -->
      <Overrides><AttributeOverride strNodes=".." dexNodes=".." intNodes=".."/></Overrides>
    </Spec> ...
  </Tree>
  <Items activeItemSet="3"> <Item id="1">raw item text</Item> ... <ItemSet id="1" title="Lv 1-15 Act 1"><Slot name="Weapon 1" itemId="1"/>...</ItemSet></Items>
  <Skills activeSkillSet="3"> <SkillSet id="1" title="Lv 1-15 Act 1"><Skill label="Main" ...><Gem nameSpec="..." level=".."/></Skill></SkillSet></Skills>
  <Config activeConfigSet="3"> <ConfigSet id="1" title="Lv 1-15 Act 1"><Input name="resistancePenalty" number="0"/>...</ConfigSet></Config>
</PathOfBuilding2>
```

Loadout rule (`buildMode:SyncLoadouts`, also in the Rust app): a spec title is a loadout when an
item set, skill set and config set have the exact same title (a type with only one set
matches everything).

## Point budget (PoB's `EstimatePlayerProgress`)

- Normal passive points allowed = `99 + quest points` at level 100, i.e.
  `(level - 1) + quest points` at a given level. Quest points are the `questPoints` of
  `data/quest_rewards.json`: 2 each from 12 quests, 24 total (Acts 1-6).
- Weapon-set points: each weapon set may allocate up to the quest points; only the most-used
  set's extra nodes cost normal points (shared ones do not).
- Ascendancy: 8 points max. Class start, ascendancy start and free-allocate nodes are free.
- Level 95 endgame: 118 normal points. The Rust app warns when over budget.

## Data lookups (`scripts/pob_data.py`)

```
python -I <skill>/scripts/pob_data.py gems --char-level 30 --weapon Bow --tag chaos
python -I <skill>/scripts/pob_data.py gems --supports --tag chaos
python -I <skill>/scripts/pob_data.py gem-levels
python -I <skill>/scripts/pob_data.py bases --kind ring
python -I <skill>/scripts/pob_data.py mods --base "Prismatic Ring" --max-ilvl 75 [--group Strength --all-tiers]
python -I <skill>/scripts/pob_data.py uniques --kind belt [--name "Name"]
python -I <skill>/scripts/pob_data.py quests
python -I <skill>/scripts/pob_data.py node --ascendancy Assassin | --keystones | --name "..."
```

- Skill gem tier = the uncut gem level needed; `first_char_lvl` is that gem level's character
  requirement (gem levels need character 1, 3, 6, 10, 14, 18, 22, 26, 31, 36, 41, 46, 52, 58,
  64, 66, 72, 78, 84, 90 for gem level 1-20).
- Support gems have tiers 1-5 (I/II/III...) and no level requirement in the data; when
  uncut support gems of each tier start dropping is **unverified**. Use tier 1-2 supports
  early, tier 3+ from Act 3 on, and check guides.
- Mod `level` is the item level needed for the tier; `[mid roll]` is the halfway value.
