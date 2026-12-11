# poe.ninja recipe (PoE2 builds, time machine)

Verified 2026-12-11 with the patchright browser on the Runes of Aldur (0.5) league. poe.ninja
sits behind Cloudflare: stealth-fetch and WebFetch get a challenge page, so use the
**patchright** MCP and call the APIs with `fetch()` from inside the page. Space API calls
~1.1 s apart. Delete the `.playwright-mcp` folder patchright leaves in the repo root when done.

## 1. Pick the league

Open `https://poe.ninja/poe2/builds`. The page lists challenge leagues with their URL slug
(`/poe2/builds/<slug>`). On 2026-12-11 the newest were `runesofaldur` and `forbiddenrites`
(both "Ended"); the 1.0 league launches that day and gets week-1 data from about 2026-12-18.
Use the newest league that has a `week-1` snapshot; say which one in the report.

## 2. Snapshot version and time-machine labels

On `https://poe.ninja/poe2/builds/<slug>` read the `astro-island` props:

```js
() => [...document.querySelectorAll('astro-island')]
  .map(e => e.getAttribute('props') || '')
  .filter(p => p.includes('snapshotVersions'))
```

Inside: `version` (hash, e.g. `468d4776...8142`), `snapshotName` (e.g. `runes-of-aldur`),
`timeMachineLabels` (`hour-3`, `hour-6`, `hour-12`, `hour-18`, `day-1` ... `day-6`,
`week-1` ... `week-27`), `passiveTree` (e.g. `PassiveTree-0.5`).

## 3. Filtered character list (page URL)

```
https://poe.ninja/poe2/builds/<slug>?class=<Ascendancy>&timemachine=week-1&min-level=90&max-level=95&skills=<Skill+Name>
```

- `class` is the ascendancy name (`Blood%20Mage` style escaping), `timemachine` one of the
  labels (lowercase param on the page), `min-level` / `max-level` are the Level column
  filters, `skills` the main skill. All verified: e.g. Pathfinder week-1 has 775 characters,
  316 at level 90-95, 48 of them Poisonburst Arrow.
- The page itself calls
  `https://poe.ninja/api/protected/poe2/builds/<version>/search?class=...&timemachine=week-1&overview=<snapshotName>`
  (not decoded; read the rendered page instead).
- Panels on the page (`document.body.innerText`): ITEMS (rarity/slot usage, top uniques),
  **MAIN SKILLS** (% of characters, use this for the "recommended skills" list), MAIN SKILL
  MODES, PASSIVES (ascendancy notables and keystones with %), ALL SKILLS (supports and
  buffs), ANOINTED PASSIVES, WEAPON CONFIGURATION.
- Character links: `a[href*="/character/"]`, shaped
  `/poe2/builds/<slug>/character/<account>/<name>?timemachine=week-1#...`.
- The table's Level / Life / ES / EHP / DPS columns are visible but **DPS is unreliable for
  DoT, poison and minion builds** (many show 0.1k-0.6k); recompute from the PoB export.

## 4. Character JSON at a time-machine snapshot

```js
fetch(`https://poe.ninja/api/protected/characters/poe2/builds/${version}/character` +
      `?account=${encodeURIComponent(account)}&name=${encodeURIComponent(name)}` +
      `&overview=${snapshotName}&timeMachine=week-1`).then(r => r.json())
```

`timeMachine=` (camelCase, empty for the latest snapshot) selects the snapshot. Verified: the
same character returned level 97 / 1,623 life at `week-1` and level 99 / 1,739 life latest.

Fields: `level`, `class` (may be missing; tag samples with the ascendancy you queried),
`defensiveStats` (`life`, `energyShield`, `mana`, `spirit`, `movementSpeed`, `evasionRating`,
`armour`, `deflectChance`, `deflectionRating`, `blockChance`, `effectiveHealthPool`,
`lowestMaximumHitTaken`, `<type>MaximumHitTaken`, `<elem>Resistance`,
`<elem>ResistanceOverCap`, `chaosResistance`, `strength`/`dexterity`/`intelligence`),
`items[].itemData` (`inventoryId`, `frameTypeId` Rare/Unique/Magic, `name`, `baseType`,
`ilvl`, `implicitMods`, `explicitMods`, `desecratedMods`, `runeMods`), `skills[].allGems`,
`keystones`, `passiveCounts` (`passives`, `ascendancy`, `bonusPassives`), `questStats`
(the campaign rewards taken), `pathOfBuildingExport` (PoB code: URL-safe base64 of zlib XML;
decode with `pob-cli to-xml` or `target/builds30-tools/save_builds.py`).

## 5. Sampling snippet (save with the `filename` option of browser_evaluate)

Run on the filtered list page; it reads the first 15 characters and returns a compact sample
`scripts/week1_summary.py` understands. Set `ASC`, `version`, `overview`, `tm` first, and pass
`filename: "target/builds-created/<name>/week1-<asc>.json"` (resolved from the repo root) so
the result does not flood the context.

```js
async () => {
  const ASC = 'Pathfinder', version = '<hash>', overview = '<snapshotName>', tm = 'week-1';
  await new Promise(r => setTimeout(r, 3000));
  const links = [...new Set([...document.querySelectorAll('a')].map(a => a.getAttribute('href'))
    .filter(h => h && h.includes('/character/')))].slice(0, 15);
  const out = [];
  for (const h of links) {
    const m = h.match(/character\/([^/]+)\/([^?]+)/);
    const acc = decodeURIComponent(m[1]), name = decodeURIComponent(m[2]);
    try {
      const j = await (await fetch(`https://poe.ninja/api/protected/characters/poe2/builds/${version}/character?account=${encodeURIComponent(acc)}&name=${encodeURIComponent(name)}&overview=${overview}&timeMachine=${tm}`)).json();
      const d = j.defensiveStats || {};
      out.push({ cls: ASC, lvl: j.level, life: d.life, es: d.energyShield, eva: d.evasionRating,
        arm: d.armour, defl: d.deflectChance, block: d.blockChance, ehp: d.effectiveHealthPool,
        minHit: d.lowestMaximumHitTaken, spirit: d.spirit, ms: d.movementSpeed,
        res: [d.fireResistance, d.coldResistance, d.lightningResistance, d.chaosResistance],
        over: [d.fireResistanceOverCap, d.coldResistanceOverCap, d.lightningResistanceOverCap],
        attr: [d.strength, d.dexterity, d.intelligence],
        main: (j.skills || []).map(s => (s.allGems || [])[0]?.name).filter(Boolean).slice(0, 3),
        pob: j.pathOfBuildingExport,
        items: (j.items || []).map(i => { const x = i.itemData; return { slot: x.inventoryId,
          rar: x.frameTypeId, name: x.name, base: x.baseType, ilvl: x.ilvl, imp: x.implicitMods,
          ex: (x.explicitMods || []).concat((x.desecratedMods || []).map(z => '[D] ' + z)),
          rune: x.runeMods }; }) });
    } catch (e) { out.push({ err: String(e), acc, name }); }
    await new Promise(r => setTimeout(r, 1100));
  }
  return out;
}
```

Then: `python -I <skill>/scripts/week1_summary.py target/builds-created/<name>/week1-*.json`.
To get a reference character's real DPS/EHP, write its `pob` code to a file and run
`target/release/pob-cli.exe calc --json <file>`.

Do not send personal data anywhere; the account names are public ladder data and stay in
`target/`.

## Caveats

- Week-1 level-95 characters are the fastest players of the league; many already run
  chase uniques (Headhunter, Mageblood) and catalysed jewellery. Use them for structure and the
  p25-median of stats, not as a gear template.
- Snapshots before the week-1 mark (`day-1` ... `day-6`) show what the build looks like at
  league start: lower levels, fewer uniques. Useful for leveling and early-map checks.
