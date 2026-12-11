# Attribute sources

Plan Strength, Dexterity and Intelligence so every stage meets the requirements of its
weapons, armour and gems (`ReqStr/ReqDex/ReqInt` <= `Str/Dex/Int` in pob-cli output; the
verifier fails a stage otherwise). Gear attributes are cheaper than tree points: each +5
attribute node is a point not spent on damage or defence.

## What needs attributes

- **Weapons and armour**: requirements by base (`pob_data.py bases --kind <kind>` shows
  `str/dex/int`). "#% reduced Attribute Requirements" exists on weapons (week-1 median 30%).
- **Gems**: skill gems have requirements that rise with gem level (e.g. Fireball 14 -> 157 Int,
  Boneshatter 4 -> 157 Str from level 1 to 20; https://poe2db.tw/us/Fireball). In the data
  `reqStr/reqDex/reqInt` on a gem is a weighting (100 = single colour, 50/50 = hybrid), and PoB
  computes the actual requirement from the gem level.
- **Support gems**: PoB adds 5 of the matching attribute per support gem socketed (the
  earlier Assassin build got its whole 103 Str requirement this way). Mobalytics describes the
  game rule as "one support gem of a colour per 5 points of that attribute" (**unverified for
  1.0**).
- What each point gives: Str +2 life, Dex +6 accuracy, Int +2 mana. Starting attributes are
  15/7/7 for pure classes and 11/11/7 for hybrids.
  Source: https://mobalytics.gg/poe-2/guides/attributes (updated 2026-12-10)

## Passive tree

- Small attribute ("highway") nodes let you choose +5 Str, Dex or Int per node
  (`isAttribute` in `data/tree/1_0.json`; stored in the spec's `AttributeOverride`).
  `L.fixAttributes()` assigns them to the largest unmet requirement.
- 1.0: jewel sockets were removed from the attribute highways (63 sockets now sit behind
  notables). Source: Mobalytics attributes guide above.
- Campaign: Act 4 tattoo trials offer +5 to an attribute instead of +5% resistance each
  (`pob_data.py quests`).

## Gear (rolls from `data/mods/item.json`; repo data is 0.5-era)

| Source | Values |
| --- | --- |
| Single attribute suffix (rings, amulets, many armours/weapons) | +5-8 (ilvl 1), 9-12 (11), 13-16 (22), 17-20 (33), 21-24 (44), 25-27 (55), 28-30 (66), 31-33 (74) |
| Strength on belts | adds a +34-36 tier (ilvl 81); belts cannot roll Dex or Int |
| +all Attributes suffix, amulets | +2-4 (1) ... +11-13 (33), 14-16 (44), 17-18 (55), 19-20 (66), 21-22 (75), 23-24 (82) |
| +all Attributes suffix, rings | only up to +11-13 (ilvl 33) |
| Amulet implicits | Amber +10-15 Str, Jade +10-15 Dex, Lapis +10-15 Int (req level 8); Stellar Amulet +5-7 all (req 24) |
| Ring implicit | Golden Hoop +8-12 all attributes (req 12; tagged `demigods`/`not_for_sale` in the data, i.e. a special drop, so do not assume it in a budget set) |
| Belt implicit | Sinew Belt +15-20 Str (req 32) |
| Suffix-heavy bases | Gloam / Tenebrous rings and amulets allow +1 / +2 suffixes (fewer prefixes): room for attributes and resistances on one piece |

Week-1 level-95 rares (see `realistic-gear.md`): rings median +30 Str / +31 Dex / +27 Int
(range 12-46), amulets +21 all attributes or +26 Dex, belts +34 Str. Values above the top tier
(e.g. +46 Dex on a ring) come from catalyst quality.

## Breach Ring and catalysts (verified facts and corrections)

The claim "Breach rings are strong for attributes, and a Breach currency adds quality to rings
to boost one stat category" is **essentially right**, with these specifics:

- **Breach Ring**: ring base, requires level 40, implicit **+20% to Maximum Quality** (both in
  the repo data, `bases/ring.json` `FourRingBreach`, and poe2db), so catalyst quality caps at
  40% instead of 20%. It has no attribute implicit and no extra affix slots.
  **Refined Breach Ring** (0.5.0+): +25% to Maximum Quality (45% cap), `FourRingBreach2`.
  Sources: https://poe2db.tw/us/Breach_Ring, https://www.poe2wiki.net/wiki/Breach_Ring,
  https://www.poe2wiki.net/wiki/Refined_Breach_Ring
- How they are obtained (0.5 wiki, may change in 1.0): no longer from Breach encounters
  since 0.5.0; they come from the Genesis Tree with a Signet Wombgift (Otherworldly Clutch /
  Refined Grip nodes).
- **Catalysts** are the currency that adds quality to rings and amulets. Each quality % gives
  1% increased magnitude to modifiers with the catalyst's tag
  (https://www.poe2wiki.net/wiki/Quality). Types (https://poe2db.tw/us/Catalysts,
  https://www.poe2wiki.net/wiki/Catalyst):

  | Catalyst | Boosts |
  | --- | --- |
  | **Adaptive** | **Attribute** modifiers |
  | Flesh | Life |
  | Neural | Mana |
  | Carapace | Armour / Evasion / Energy Shield |
  | Uul-Netol's | Physical |
  | Xoph's / Tul's / Esh's | Fire / Cold / Lightning |
  | Chayula's | Chaos |
  | Reaver | Attack |
  | Sibilant | Caster |
  | Skittering | Speed |
  | Necrotic | Minion (0.5.2+) |

  There is no resistance catalyst. A different catalyst replaces the existing quality type.
  Jewel versions ("Refined ... Catalyst") exist since 0.5.0. Belts cannot take catalyst
  quality. Since 0.5.0 catalysts come from the Genesis Tree, not monster drops.
- Effect example: a T1 +31-33 Str roll on a 40%-quality Adaptive Breach Ring is about +43-46.
- 1.0 notes (via the official patch notes): item quality hard cap is now 50% (was 40%), and
  **Essence of the Breach** adds a fractured "+20% to Maximum Quality" to jewellery. Whether it
  stacks with the Breach Ring implicit up to 50% is **unverified**.
- **Unverified**: quality added per catalyst use (sources disagree), the exact tooltip text,
  and catalyst stack size (10 on the wiki, 20 on poe2db).

### Budget rule for catalysed jewellery

Allowed in the Endgame set at most once or twice (rings/amulet), at **20% quality on a normal
ring** or **up to 40% on a Breach Ring** with otherwise mid-tier rolls. Model it with
`L.item(..., { catalyst = "Adaptive", catalystQuality = 20 })`: PoB reads the
`Catalyst:` / `CatalystQuality:` lines and scales only mod lines that carry `{tags:...}`, which
`L.item` adds when a catalyst is set (verified: a +32 Dex Breach Ring at 40% Adaptive gave
+44 Dex in the calculation; without the tags the quality did nothing). Note it in the report
as a mid-cost item.

## Planning order

1. List requirements per stage: weapon base, armour bases, highest gem levels, number of
   supports per colour.
2. Cover the main attribute with gear the build wears anyway (amulet implicit, ring suffixes,
   Str belt) and the tree's natural path.
3. Use attribute travel nodes only for what is left; let `L.fixAttributes()` set them.
4. Leveling: early stages rarely fail attributes because gems are low level; the jump comes
   when gems reach level 10-15 (character 36-64) or when swapping to an endgame weapon base.
