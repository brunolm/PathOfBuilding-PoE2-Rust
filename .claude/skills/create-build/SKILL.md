---
name: create-build
description: Use this skill when the user wants a Path of Exile 2 build or leveling guide created as a Path of Building file in this repo. Triggers include "create a build for <ascendancy>", "make a <skill> <ascendancy> build", "leveling guide for <ascendancy>", "what are the recommended skills for <ascendancy>", or any request pairing a PoE2 ascendancy (and optionally a main skill) with producing a build. Produces one PoB XML with a loadout (tree spec + item set + skill set + config set) per campaign level range plus a budget, level-95 "Endgame" loadout, checked with pob-cli for capped resistances, met attribute requirements, point budget and DPS/EHP sanity.
---

# create-build

Build a complete, openable PoB2 build: leveling loadouts through the campaign, then a realistic
budget endgame at level 95. Damage AND survivability, never a glass cannon.

Repo root: `B:\games\poe\PathOfBuilding-PoE2-Rust`. Skill folder: this file's folder
(`scripts/`, `references/`). Work files go under `target/builds-created/<build-name>/`
(gitignored). Never commit build files.

## Tools

| Tool | Use |
| --- | --- |
| `target/release/pob-cli.exe calc --json <xml> [--skill <label>]` | Rust app's numbers for the active sets |
| `scripts/verify_build.py <xml>` | runs pob-cli once per loadout and checks the rules below |
| `scripts/pob_data.py` | gem availability by level, bases, mod tiers, uniques, quest rewards, tree nodes |
| `target/release/examples/eval.exe <lua>` + `scripts/lua/createlib.lua` | authors the build in the headless Lua app (loadouts, node paths, items, gems, greedy tree) |
| patchright browser MCP | poe.ninja (Cloudflare blocks plain fetches) |
| `target/release/pob.exe --build <xml>` | open the result in the desktop app for the user |

Details, API and gotchas: `references/tooling.md`. Do not run `cargo` while another job holds
the build lock; if `eval.exe` is missing, ask before building it
(`cargo build --release -p pob-oracle --example eval`).

### Data caveats (state them in the report)

- The repo has the **1.0 passive tree** (`data/tree/1_0.json`), but gems, bases, mods and
  uniques are still the 0.5-era data. 1.0-only skills (e.g. dagger skills for Shadow) and
  items are missing; the calculator cannot score what is not in the data.
- Some ascendancy lines do not parse. Check with `pob_data.py node --ascendancy <Name>` and the
  app's tree tooltip; an unparsed node is still allocated if it is identity-defining (step 5).
- poe.ninja week-1 data for the 1.0 league exists only from one week after launch
  (launch 2026-12-11). Until then use the last 0.5 league and say so.

## Workflow

### 1. Gather ascendancy and main skill

- Ascendancy is required. Resolve its class from `data/tree/1_0.json` `classes`.
- If the user gave no skill, or asked "what are the recommended skills", build the list
  (step 2 data), then use AskUserQuestion with 3-4 options: skill name, one-line playstyle,
  week-1 popularity %, damage type, and whether the repo data supports it. Mention when a
  popular skill is missing from the data.
- Ask nothing else unless something blocks; defaults: trade league, softcore, level 95, budget.

### 2. Research (keep notes in `target/builds-created/<name>/research.md`)

1. **poe.ninja week-1** (`references/poe-ninja-recipe.md`): for the ascendancy, read the MAIN
   SKILLS panel at `timemachine=week-1` (and `day-3`, `day-6` for early-league picks); sample
   10-20 characters at level 90-95 with the chosen skill; summarise with
   `scripts/week1_summary.py`. Record life/ES/EHP/max-hit quartiles, resists, common
   uniques, keystones, ascendancy order, gem setups. Drop glass cannons (lowest max hit under
   the class p25, or uncapped resistances) from the reference set.
2. **Guides** (`references/creator-guidance.md`): look for a current Maxroll / Mobalytics
   (Fubgun) / creator guide for the same skill; take leveling skills, swap points, tree stages,
   gem links. Cite every guide used.
3. **Repo data**: confirm every gem exists and when it unlocks
   (`pob_data.py gems --char-level <L> --weapon <W> --tag <t>`), and every base/unique.

### 3. Plan the stages

Default ranges follow the act's highest area level in `data/quest_rewards.json` (estimates;
1.0 per-act levels are not published yet). Split a range where the skill plan changes
(skill gem tiers unlock at character level 1, 6, 14, 22, 31, 41, 52), e.g. `Lv 1-7` /
`Lv 8-15`. See `references/leveling.md`.

| Loadout title | Level checked | `resistancePenalty` | `questsThrough` |
| --- | --- | --- | --- |
| `Lv 1-15 Act 1` | 15 | 0 | 1 |
| `Lv 16-30 Act 2` | 30 | -10 | 2 |
| `Lv 31-44 Act 3` | 44 | -20 | 3 |
| `Lv 45-54 Act 4` | 54 | -30 | 4 |
| `Lv 55-62 Act 5` | 62 | -40 | 5 |
| `Lv 63-68 Act 6` | 68 | -50 | 6 |
| `Endgame Lv 95` | 95 | -60 | 6 |

- Titles must contain `Lv <a>-<b>` and `Act <n>` (campaign) or `Endgame Lv 95`; the verifier
  parses them. The same title on spec, item set, skill set and config set makes one loadout.
- Per stage: skills available by the stage's upper level only (gem level requirement table:
  `pob_data.py gem-levels`), weapon/armour bases with `req.level` <= stage level, item level
  about the area level, magic/low rares while leveling, ascendancy points only after the trial
  that grants them (Act 2: 2, Act 3: 4, level 60+: 6, 75+: 8).
- Endgame point budget: `(95 - 1) + 24 quest points = 118` passives, 8 ascendancy. Weapon-set
  points (up to the quest points per set) are extra; see `references/tooling.md`.

### 4. Choose the endgame defence plan before the tree

Read `references/defence-layers.md`. Pick the archetype's layers (e.g. armour+life+block,
evasion+deflection+ES hybrid, CI+ES), then set targets:

- Fire/cold/lightning at 75% each, **overcapped by about 30%** (1.0 Exposure is -30%;
  more if the build has no curse immunity). Chaos resistance as high as gear allows
  (week-1 median 66-75%); 0% only with CI.
- EHP and lowest max hit at least the week-1 class p25 (`references/realistic-gear.md`),
  ailment answer (charms or tree), stun threshold, a recovery source (leech, regen, recoup,
  flasks), movement speed boots.

### 5. Required non-power nodes

Before any optimisation list the ascendancy notables and nearby keystones
(`pob_data.py node --ascendancy <Name>`, `node --keystones`). Mark as **required** the ones
that grant a skill or define the playstyle even with no calculated value (e.g. Assassin:
`Into the Shadows` grants the stealth skill; `Marked for Death` grants Assassin's Mark), plus
any the week-1 data shows on >50% of characters. Allocate them first (`L.allocNames`), then let
the greedy fill the rest. Explain each required pick in the report.

### 6. Gear

- **Endgame**: budget rares and common uniques only (`references/realistic-gear.md`): mod tiers
  up to item level ~75 at a 0.4-0.5 roll position, 2-3 good affixes on the important slots
  and a weaker one elsewhere (`tierDrop`), no chase uniques (Mageblood, Headhunter, ...).
  Cross-check each slot's values against the week-1 p25-median table.
- **Attributes**: plan Str/Dex/Int from gear first (rings, amulet, belt), tree second
  (`references/attribute-sources.md`). Breach Ring / catalyst quality is allowed only at
  realistic values.
- **Leveling**: magic items with life + resistance, a recent weapon, movement speed boots.

### 7. Author the XML

Write one Lua driver from `scripts/lua/example_build.lua` (stages in order; each stage copies
the previous loadout, then sets level, `resistancePenalty`, `questsThrough`, items, gem groups
with the main group labelled `Main`, required nodes, greedy fill). Run it with `eval.exe`
(Bash recipe in the example header). The greedy is slow at high budgets (minutes); run
endgame stages in the background and log progress.

### 8. Verify every loadout

```
python -I <skill>/scripts/verify_build.py target/builds-created/<name>/build.xml
```

It must report **0 failures**: endgame resists >= 75, attributes met in every stage,
points within budget, spirit not over-reserved. Treat warnings as work items: overcap < 30,
EHP or max hit below week-1 p25, unspent points, leveling resists far below the
`references/leveling.md` targets. Also sanity-check DPS: compare with week-1 characters
using the same skill (recompute their PoB exports with pob-cli; poe.ninja's DPS column is
unreliable for DoT and minions) and with the previous stage (each stage should not lose
damage).

### 9. Iterate

Fix in this order: resistances, attributes, life/ES pool, ailment/stun, damage. Prefer
changing gear affixes over tree points for resists and attributes. Rerun the driver and the
verifier until clean. Never "fix" a check by editing numbers in the XML by hand.

### 10. Report and open

- Open it when the user wants to see it (PowerShell tool):
  `Start-Process target\release\pob.exe -ArgumentList '--build', '<absolute xml path>'`.
  Tell the user it opens in a new window; numbers there must match the verifier's.
- Report: file path; a table per loadout (level, main skill + links, DPS, life/ES, EHP,
  lowest max hit, res + overcap, chaos res, attributes vs requirement, points); required
  nodes and why; gear budget notes and the attribute plan; sources (poe.ninja snapshot +
  guides); everything unverified and every data caveat that affected the build.
