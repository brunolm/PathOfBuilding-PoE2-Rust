# Realistic budget gear

The Endgame loadout assumes a level-95 character with **budget** gear: rares with decent but
not perfect rolls, and only common uniques. Calibrate against week-1 poe.ninja data, then aim
at or slightly below its lower half.

## Calibration sample (week 1, level 90-95)

Source: poe.ninja, league Runes of Aldur (0.5), snapshot `week-1`, level filter 90-95 (all
sampled characters were level 95), first 15 characters each of Pathfinder, Titan and
Stormweaver (45 characters), pulled 2026-12-11 with the recipe in `poe-ninja-recipe.md`.
These are the fastest players of that league; treat them as an upper reference.

| Stat (p25 / median / p75) | Pathfinder | Titan | Stormweaver |
| --- | --- | --- | --- |
| Life | 1 (CI) / 1,481 / 1,689 | 2,198 / 2,681 / 3,055 | 1 (CI) / 1 / 1,628 |
| Energy shield | 0 / 732 / 3,444 | 0 / 17 / 159 | 1,604 / 5,752 / 7,178 |
| Armour | 0 / 0 / 3,208 | 11,592 / 17,345 / 25,420 | 0 / 0 / 0 |
| Evasion | 59 / 1,542 / 2,359 | 174 / 360 / 462 | 131 / 263 / 286 |
| EHP (poe.ninja) | 10,120 / 13,836 / 17,149 | 12,064 / 18,476 / 24,734 | 11,433 / 13,647 / 17,011 |
| Lowest max hit | 3,022 / 3,601 / 5,537 | 3,652 / 4,495 / 5,171 | 5,498 / 6,349 / 7,760 |
| Chaos res | 53 / 75 / 100 (CI) | 37 / 66 / 70 | 44 / 100 / 100 (CI) |
| All 3 ele res capped | 9 of 15 | 6 of 15 | 6 of 15 |
| Min ele overcap (median) | 0 | 0 | 0 |
| Spirit | 144 / 215 / 293 | 100 / 100 / 148 | 152 / 198 / 275 |
| Movement speed (x100) | 124 / 142 / 143 | 126 / 145 / 163 | 126 / 131 / 138 |

Observations:

- Even fast players often leave a resistance uncapped and almost none overcap. This build
  must do better on resists (rule: 75% capped, ~30% overcap) while landing near the median
  pool/EHP; that trade is what "not glass cannon on a budget" means.
- 11 of 45 characters already wore Headhunter or Mageblood at week 1. Never copy those.
- Common uniques at week 1 (cheap-to-mid): Shavronne's Satchel, Astramentis, Alpha's Howl,
  Ryslatha's Coil, The Brass Dome, Constricting Command, Adonia's Ego, Maligaro's Virtuosity,
  Morior Invictus, Kalandra's Touch. Price and availability change per league: check the
  poe.ninja ITEMS panel percentages at `day-3`/`week-1` (a unique on 30%+ of characters by
  day 3 is a common one) and the user's league economy before using one.

## Rare modifier values seen at week 1 (median, range)

Same sample, rares only. `D` = desecrated modifier. Values above the data's top tier come
from catalyst quality on jewellery.

| Slot | Modifier | Median | Range |
| --- | --- | --- | --- |
| Ring | +# to maximum Life | 98 | 28-140 |
| Ring | +#% to Fire / Cold / Lightning Resistance | 36 / 36 / 29 | 13-51 |
| Ring | +#% to all Elemental Resistances | 16 | 12-19 |
| Ring | +#% to Chaos Resistance | 22 | 17-40 |
| Ring | +# to Strength / Dexterity / Intelligence | 30 / 31 / 27 | 12-46 |
| Ring | +# to maximum Mana | 159 | 29-213 |
| Ring | #% increased Cast Speed | 23 | 14-29 |
| Ring | Adds # to # Physical Damage to Attacks (avg) | 15 | 4-26 |
| Amulet | +# to maximum Life | 98 | 65-145 |
| Amulet | +# to all Attributes | 21 | 15-23 |
| Amulet | +# to Dexterity | 26 | 18-29 |
| Amulet | +# to Spirit | 45 | 30-50 |
| Amulet | +# to Level of all Spell / Melee Skills | 3 / 3 | 1-4 |
| Amulet | +#% to Cold / Fire Resistance | 31 / 25 | 11-40 |
| Belt | +# to maximum Life | 149 | 60-162 |
| Belt | +#% to Fire / Cold / Lightning Resistance | 33 / 38 / 33 | 10-55 |
| Belt | +# to Armour | 294 | 35-347 |
| Belt | +# to Strength | 34 | 23-34 |
| Boots | #% increased Movement Speed | 35 | 25-35 |
| Boots | +# to maximum Life | 123 | 96-149 |
| Boots | +#% to Fire / Cold / Lightning Resistance | 38 / 39 / 38 | 16-45 |
| Boots | +# to maximum Energy Shield | 54 | 18-58 |
| Gloves | +# to maximum Life | 133 | 26-150 |
| Gloves | +#% to Fire / Lightning Resistance | 29 / 38 | 19-39 |
| Gloves | #% increased Energy Shield | 92 | 74-99 |
| Helmet | +# to maximum Life | 165 | 31-192 |
| Helmet | +#% to Fire / Cold / Lightning Resistance | 32 / 30 / 39 | 19-45 |
| Helmet | #% increased Energy Shield | 78 | 40-140 |
| Body | +# to maximum Life | 137 | 11-213 |
| Body | #% increased Energy Shield / Armour | 108 / 106 | 28-149 |
| Body | +# to maximum Energy Shield | 88 | 19-116 |
| Body | +#% to Fire / Cold / Lightning Resistance | 36 / 27 / 37 | 7-45 |
| Body | +# to Spirit | 52 | 32-55 |
| Weapon (attack) | #% increased Physical Damage | 148 | 42-199 |
| Weapon (attack) | Adds # to # Physical Damage (avg) | 44 | 20-45 |
| Weapon (attack) | #% increased Attack Speed | 15 | 10-26 |
| Weapon (caster) | +# to Level of all Spell Skills | 6 | 4-6 |
| Weapon (caster) | #% increased Spell Damage | 86 | 46-219 |
| Weapon (caster) | #% increased Cast Speed | 42 | 19-50 |
| Off-hand (focus) | #% increased Energy Shield | 79 | 35-138 |

Rerun the sample for the chosen ascendancy (and skill) and replace this table's numbers in
the build notes; the table above is a general fallback.

## Rules for the Endgame item set

1. **Tiers**: build rares with `L.item(..., { ilvl = 75, roll = 0.4 })` or `roll = 0.5`. Never
   `roll = 1` and never tiers above item level 75-80 (`pob_data.py mods --base <b>
   --max-ilvl 75` shows the best tier allowed).
2. **Affix count**: per item at most 3 prefixes and 3 suffixes, and budget pieces are not
   "six good mods". Give the key slots (weapon, body, boots, the jewellery that fixes
   attributes) 4-5 useful affixes; give the rest 3-4 and use `tierDrop` (1-2 tiers lower) on
   one or two of them.
3. **Check against the table**: every important value should sit between the week-1 p25 and
   median for its slot. A value above the observed median needs a reason (e.g. it is the build's
   one investment piece).
4. **Uniques**: only common ones (see above); verify the unique exists in
   `data/uniques/<kind>.json` and use the PoB text from there with mid rolls. Name the price
   tier in the report as unknown unless checked on the user's league.
5. **Jewels**: rare jewels with 2-3 relevant mods at mid rolls; no corrupted/"Megalomaniac"
   style chase jewels.
6. **Quality**: 20% quality on weapons and armour is normal (cheap currency). Jewellery
   catalyst quality only as described in `attribute-sources.md`.
7. **Flasks and charms**: one life flask, one mana flask (unless the build needs none), and
   charms for the build's worst ailment (freeze/stun/bleed/poison). Magic, mid rolls.
8. **Runes / soul cores**: resistance or attribute runes in armour sockets are cheap and
   realistic; use them to close small resistance gaps.

## Leveling gear

Leveling item sets use magic items (`rarity = "MAGIC"`, 1 prefix + 1 suffix) or low rares
whose base `req.level` and mod tiers fit the stage (`ilvl` about the stage's upper level).
Priorities (Maxroll leveling guide): weapon damage first, then life and resistances on every
slot, movement speed boots (10% at 1, 15% at 16, 20% at 33, 25% at 46 are the tier levels
Maxroll lists), resistance rings (Ruby 8, Sapphire 12, Topaz 16, Prismatic 35) and a
Solar/Stellar amulet once available. Source:
https://maxroll.gg/poe2/getting-started/comprehensive-league-start-leveling-guide
