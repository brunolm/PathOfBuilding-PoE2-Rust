# Leveling plan

## Campaign facts (1.0)

- **6 acts, no Interludes** (removed in 1.0, their content moved into the acts). Acts 5-6 add
  24 areas and 18 bosses; campaign XP was adjusted so characters are not underleveled.
  Source: Maxroll 1.0 patch notes mirror,
  https://maxroll.gg/poe2/news/path-of-exile-2-1-0-full-release-patch-notes
- **Character level per act is not published for 1.0** (Maxroll's Act 5/6 sections say "will be
  updated"). Use the repo's area levels (`pob_data.py quests` lists rewards with area level):
  Act 1 areas up to 15, Act 2 up to 30, Act 3 up to 44, Act 4 51-52, Act 5 61-64, Act 6 from 62.
  Character level roughly tracks area level. Treat the stage ranges as estimates and say so.
  Maxroll's gear hints put the end of Act 1 around level 15-16 and the end of Act 2 around 30.
- **Resistance penalty**: -10% elemental resistance per completed act, -60% after Act 6; chaos
  is not penalised (https://mobalytics.gg/poe-2/guides/resistances, updated 2026-12-09). PoB
  config `resistancePenalty`: 0 (Act 1), -10 (Act 2), ... -50 (Act 6), -60 (Endgame).
- **Rewards** (repo data, 0.5-era list; 1.0 locations of the former Interlude rewards are
  unconfirmed): +10% cold (Beira, A1), +30 Spirit (King in the Mists, A1), +20 life
  (Candlemass, A1), +10% lightning (Sisters of Garukhan, A2), charm choice (Medallion, A2),
  +30 Spirit (Ignagduk, A3), stun/ailment threshold/mana regen choice (Venom Draught, A3),
  +10% fire (Blackjaw, A3), Act 4 tattoo trials (+5% resistance or +5 attribute each),
  defence choice (Tribal Medicine, A4), flask choice (Goddess of Justice, A4),
  +5% max life (A5), +40 Spirit (Lythara, A5), 2 passive points from each of 12 quests (24).
  Mobalytics lists an optional chaos resistance reward in Act 6 for 1.0 (not in repo data).
  The repo still has the 0.5 "Seven Pillars" (Qimah) choice; the 1.0 notes say that bonus was
  removed, so leave it at "None".
  Use `L.questsThrough(act, choices)` so each stage only counts rewards it can have.
- **Ascendancy trials** (Maxroll, 1.0): Act 2 Trial of the Sekhemas (Balbala's Barya) ->
  points 1-2; Act 3 Trial of Chaos (Chimeral Inscribed Ultimatum) -> 3-4; a level 60+ Djinn
  Barya -> 5-6; level 75+ Sekhemas or level 65+ Trial of Chaos with all three Fates -> 7-8.
  The Act 4 trial is "not implemented, planned post-1.0". Fubgun mentions a "third lab" at
  Act 6 (**conflict, unverified**). https://maxroll.gg/poe2/getting-started/trials-of-ascendancy

## Gem availability

Skill gems come from Uncut Skill Gems; a gem's **tier** is the uncut gem level needed, and a
gem level needs a character level:

| Gem level | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16-20 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Character level | 1 | 3 | 6 | 10 | 14 | 18 | 22 | 26 | 31 | 36 | 41 | 46 | 52 | 58 | 64 | 66, 72, 78, 84, 90 |

So tier 1 skills are usable from level 1, tier 3 from 6, tier 5 from 14, tier 7 from 22,
tier 9 from 31, tier 11 from 41, tier 13 from 52 (spirit gems: tier 4 from 10, 8 from 26,
14 from 58). `pob_data.py gems --char-level <L>` applies this (repo data, 0.5-era list).
Uncut gems of a level only drop once the area level allows it, so in a stage use gem
level <= the max for the stage's upper level, and usually 1-2 below while leveling.
Support gem tiers (I/II/III, 1-5) have no level data in the repo; when each tier drops is
**unverified**: use tier 1-2 supports in Acts 1-2 and higher tiers later.

## Stage design

1. **Start skill**: the first tier-1 skill that clears for the weapon type the build wants,
   plus a single-target option. Guides often level with a different skill than the endgame
   one (e.g. Fubgun's Sorceress: Essence Drain + Contagion in Act 1, Ember Fusillade at 14,
   Frost Wall at 31; Maxroll's Titan: Mace Strike / Boneshatter early, Earthshatter and
   Hammer of the Gods later).
2. **Swap points**: put a stage boundary where the main skill or weapon changes, where the
   endgame skill unlocks (its tier level), where ascendancy points arrive (Acts 2 and 3), and
   at each act end (resistance penalty changes).
3. **Tree**: each stage's spec extends the previous one (createlib copies it); point budget
   = `(upper level - 1) + quest points through that act`. Early points go to the main damage
   cluster and life; route toward the endgame tree so nothing needs a respec except
   leveling-only nodes. Respecs cost gold; keep them few and say which nodes to refund.
4. **Items**: weapon upgrades first (largest damage gain), life + resistances on every slot,
   movement speed boots, resistance rings by level (Ruby 8, Sapphire 12, Topaz 16, Prismatic
   35), Solar amulet (+Spirit) when available. Magic items with 2 good mods beat bad rares.
5. **Defence while leveling**: keep each elemental resistance >= 30-40% from Act 3 on and
   aim at 75% before maps (Maxroll defence guide). Fubgun: the campaign "is not balanced
   around resistance cap", so do not sacrifice a needed weapon upgrade for resistances.
   The verifier only warns for leveling resistances; read the warnings and fix stages that
   fall below 30%.
6. **Spirit**: persistent buffs and companions need Spirit (+30 Act 1, +30 Act 3 rewards,
   amulet/body/sceptre mods). Check `SpiritUnreserved` >= 0 per stage.

## Typical stage list

| Stage | What changes |
| --- | --- |
| `Lv 1-7 Act 1` (optional) | starting skill, first supports |
| `Lv 8-15 Act 1` | tier 3 skills, first rare weapon, life/res magic gear |
| `Lv 16-30 Act 2` | tier 5-7 skills, 2 ascendancy points after Sekhemas, movement speed 15-20% |
| `Lv 31-44 Act 3` | tier 9 skills (often the main skill), points 3-4 after Trial of Chaos |
| `Lv 45-54 Act 4` | tier 11, endgame weapon base type, more resistances |
| `Lv 55-62 Act 5` | tier 13, Act 4 tattoo choices counted |
| `Lv 63-68 Act 6` | final campaign gear, resistances toward 75% |
| `Endgame Lv 95` | full budget gear, 118 points, 8 ascendancy, all rewards |
