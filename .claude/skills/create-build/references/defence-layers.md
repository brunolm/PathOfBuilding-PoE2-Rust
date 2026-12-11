# PoE2 defence layers (1.0)

Researched 2026-12-11 for patch **1.0.0** (full release, notes posted ~2026-12-07:
https://pathofexile2.com/community/post/683, mirrored at
https://maxroll.gg/poe2/news/path-of-exile-2-1-0-full-release-patch-notes). Core formulas are
unchanged from 0.5 unless stated. poe2wiki.net blocks scrapers, so most citations are
Mobalytics / Maxroll / poe2db guide pages (updated 2026-12-09/10; some text predates 1.0,
flagged below). The repo calculator still runs 0.5-era gem/item data.

## 1.0 changes that matter here

- **Exposure is -30%** (was -20%). Overcap elemental resistances by at least 30%, plus the
  value of any curse you expect (Elemental Weakness level 1 is -23%).
- Charm slots go to a maximum of 6 (belt implicits now +1-2).
- Flask investment roughly 2.5x stronger (life flask recovery nodes 20%, mana 25%).
- Bleed magnitude 30% of the pre-mitigation physical hit (was 15%); poison base duration 4 s,
  ignite 5 s.
- Spirit companions/buffs: Bear, Boar, Ox give 8% reduced damage taken; Stag +3% maximum
  elemental resistances; Primate +3% maximum chaos resistance.
- New/changed keystones: Indomitable Will, Embrace the Night (Nightguard pool, no Spirit),
  Unwavering Stance (cannot be Light Stunned).

## Pools

| Layer | How it works | PoB key |
| --- | --- | --- |
| Life | +12 per level, +2 per Strength, plus gear/tree | `Life` |
| Energy shield | Recharges 12.5%/s after 4 s without taking damage ("faster start of recharge" shortens the delay). Bleed and poison bypass ES; chaos damage removes double ES | `EnergyShield`, `EnergyShieldRecharge` |
| Mana (MoM) | PoE2 Mind Over Matter: all damage taken from mana before life, 50% less mana recovery rate (PoE1's 40% split text is wrong for PoE2) | `Mana` |
| Chaos Inoculation | Maximum life 1, immune to chaos damage and bleeding. Common on ES casters and Monk/Pathfinder | `Life` = 1 |
| Eldritch Battery | Converts max ES to max mana; mana costs doubled | |
| Guard | Absorbs hits before life/ES; one Guard buff at a time, max 200% of life. Sources: Fortifying Cry, Encase in Jade, Molten Shell, charm prefixes | |

Sources: https://maxroll.gg/poe2/getting-started/defence-guide,
https://mobalytics.gg/poe-2/guides/energy-shield, https://poe2db.tw/us/Mind_Over_Matter,
https://poe2db.tw/us/Guard, https://poe2db.tw/us/Keystone

## Mitigation and avoidance

| Layer | How it works | Archetypes | PoB key |
| --- | --- | --- | --- |
| Armour | Physical hit reduction = Armour / (Armour + 10 x Damage) (Mobalytics; Maxroll says 12 x, **conflict**), hard cap 90%. Does not reduce damage over time. Some mods apply a % of armour to elemental hits (before resistances) | Warrior, Titan, Warbringer | `Armour`, `PhysicalMaximumHitTaken` |
| Evasion | Chance to evade = 1 - (Accuracy x 1.25) / (Accuracy + Evasion x 0.3), cap 95%, with an entropy counter (deterministic). Works on attack and spell hits; not on unavoidable boss telegraphs (unless Acrobatics) or DoT | Ranger, Monk, Shadow | `Evasion`, `EvadeChance` |
| Deflection | Chance = 150 x (1 - Accuracy / (Accuracy + 0.12 x Deflection rating)), cap 95%, rolled in addition to evasion. A deflected hit (and its ailments) takes 40% less damage, works even on unavoidable boss hits. Mostly gained as "% of Evasion as Deflection" | evasion builds | `DeflectionRating`, `DeflectChance` |
| Block | Default max 50%, hard cap 90%; all hits including spells can be blocked except red-flash boss attacks; blocked hits still build stun/freeze. Raise Shield blocks frontal non-boss hits | shield users, Warbringer (Turtle Charm 75% max, takes 20% of blocked damage) | `BlockChance` |
| Dodge roll | Avoids strikes and projectiles in the first 80% of the roll, not area damage | everyone | (not calculated) |
| Elemental resistances | Default cap 75%, hard cap 90%. Campaign penalty -10% per act completed, **-60% after Act 6**. Campaign rewards give back +10% per element from Acts 1-3 (Beira cold, Sisters of Garukhan lightning, Blackjaw fire) and +5% per element from the Act 4 tattoo choices (each can be +5 to an attribute instead); Mobalytics totals the 1.0 rewards at +20% to each. `pob_data.py quests` lists what the repo data has. Curses and Exposure subtract from the uncapped total | everyone | `<Elem>Resist`, `<Elem>ResistOverCap`, `<Elem>ResistTotal` |
| Chaos resistance | Same 75% cap, no campaign penalty; optional chaos reward in Act 6 (1.0). Critical for ES (chaos removes double ES) | everyone but CI | `ChaosResist` |
| Damage taken as | e.g. physical taken as fire (Cloak of Flame; Altered Flesh is phys -> fire in 1.0) | niche | |

Sources: https://mobalytics.gg/poe-2/guides/armour, /evasion, /deflection, /block,
/resistances (all `https://mobalytics.gg/poe-2/guides/...`), Maxroll defence guide above.

## Stun and ailments

- **Stun threshold** = maximum life plus flat/increased modifiers; ES builds add a % of ES
  (e.g. Hallowed). Light-stun chances under 15% are ignored; 50% more light stun threshold per
  light stun taken in the last 4 s. Monster melee hits deal 33% more stun, physical 100% more.
  Players being Heavy Stunned: Mobalytics says no, the 1.0 Unwavering Stance text mentions
  player heavy stun buildup while sprinting (**conflict, unverified**).
  Source: https://mobalytics.gg/poe-2/guides/stun
- **Elemental ailment threshold** for players is said to be half of maximum life
  (**unverified**). On players: chill 2 s, shock = 20% increased damage taken for 4 s, freeze
  from buildup 4 s. Source: https://mobalytics.gg/poe-2/guides/ailments (partly pre-1.0)
- **Charms** answer ailments: Thawing (freeze), Stone (stun), Staunching (bleed), Antidote
  (poison), Dousing (ignite), Grounding (shock), Silver (slows); Ruby/Sapphire/Topaz give +25%
  resistance, Amethyst +18% chaos. Oasis keystone disables charms for 30% more flask recovery.
  Source: https://mobalytics.gg/poe-2/guides/charms

## Recovery

- **Leech**: 1 s per instance by default, only the largest instance recovers at a time, stops
  when full, hits count as at most 40,000 damage, monsters have leech resistance; Vaal Pact
  makes leech the only life recovery. Source: https://mobalytics.gg/poe-2/guides/leech
- **Recoup**: damage taken returned over 8 s (1.0 small recoup passives give 4%).
- **Regeneration**: flat and % life regeneration; ES regeneration on some nodes.
- **Flasks**: life and mana flasks (charges from kills; much stronger in 1.0). Bounty gives
  flask and charm charges on kill in 1.0.
- **ES recharge** (see pools) and on-kill recovery (Life/Mana per enemy killed, Assassin's
  "Recover 1% of maximum Life on Kill").

PoB keys: `LifeLeechGainRate`, `LifeRegenRecovery`, `LifeRecoup`, `EnergyShieldRecharge`,
`LifeFlaskRecovery`.

## Effective HP in PoB

PoB shows **Total EHP** (`TotalEHP`: how much raw damage of the configured enemy mix kills
you, counting all pools and mitigation) and **Maximum Hit Taken** per damage type
(`<Type>MaximumHitTaken`). They depend on the Config tab's enemy settings; keep PoB defaults so
numbers compare with poe.ninja (poe.ninja uses PoB's default enemy values:
https://poe.ninja/posts/defensive-stat-breakdowns). The lowest of the max-hit values is the
build's weakest point; fix that type first.

## Targets used by this skill

No published 1.0 life/ES numbers exist from reputable sources (search snippets claiming
"4k+ life for red maps" are untraceable). The skill therefore uses data:

- Elemental resistances 75% each and **>= 30% overcap** at Endgame (hard rule 75%; overcap is a
  warning to fix when the budget allows).
- Chaos resistance: aim at the week-1 class median (Titan 66%, others up to 75%); CI builds
  ignore it.
- `TotalEHP` and the lowest `MaximumHitTaken` at least the week-1 class p25
  (`realistic-gear.md`; general fallback 10,000 EHP and 3,000 max hit), ideally the median.
- At least one answer each to: stun (threshold or Stone charm), freeze, and the build's worst
  DoT (bleed/poison/ignite), plus a sustained recovery source.
- Campaign (Maxroll): keep each elemental resistance >= 30-40% while leveling, cap 75% before
  the first maps. Source: https://maxroll.gg/poe2/resources/path-of-exile-2-survival-guide

## Typical layer stacks by archetype

| Archetype | Main layers | Usual gaps to cover |
| --- | --- | --- |
| Strength melee (Titan, Warbringer, Smith of Kitava) | life + armour + block/Guard, % armour to elemental | evasion-less vs. ranged/elemental hits, chaos res |
| Dex attack (Deadeye, Pathfinder, Amazon) | life or CI-ES + evasion + deflection | big unavoidable hits (deflection helps), physical max hit |
| Int caster (Stormweaver, Chronomancer, Infernalist, Lich) | ES (often CI) or life+ES, MoM/Eldritch Battery variants | chaos (double ES loss), stun threshold on ES |
| Hybrid (Monk, Shadow, Witchhunter, Mercenary) | evasion/ES or armour/evasion with deflection | pick two layers and invest; do not spread thin |
