# AGENTS.md

This repository holds two implementations of Path of Building for Path of Exile 2:

- `src/`, `spec/`, `runtime/`: the original Lua application, merged in from upstream
  [PathOfBuildingCommunity/PathOfBuilding-PoE2](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2).
- `crates/`: the Rust port. `data/` holds the JSON the crates load, generated from the Lua data modules.

The Lua is the specification. A Rust change is correct when it gives the Lua's numbers, text and
behaviour; the parity tests run the Lua headlessly (`crates/pob-oracle`) and compare against it.

## External sources

- [grindinggear/poe2-skilltree-export](https://github.com/grindinggear/poe2-skilltree-export): GGG's passive
  tree export (`data.json` plus `assets/`). It is the input of the `passivetree_ggg` export script, which
  writes `src/TreeData/<version>/`. Check it for a newer commit whenever a patch or a preview ships.
- [Full Release Item Filter Information](https://pathofexile2.com/news/1420): GGG's list of item class
  changes and new items for the 1.0 launch (Shields split into Tower Shields, Crest Shields and Targes;
  new currency, skill gems, support gems, augments and weapon bases). Use it as a checklist that the
  data, the item classes and the base types cover what the game ships. The page needs JavaScript.

## Crates

| Crate | Ports |
| --- | --- |
| `pob-core` | Modifiers, tags, flags, skill types, Lua-compatible formatting (`Data/Global.lua`, `Modules/Common.lua`) |
| `pob-lua-pattern` | Lua 5.1 string patterns, byte for byte |
| `pob-data` | Typed views of `data/*.json` plus the post-processing of `Modules/Data.lua` |
| `pob-modparser` | `Modules/ModParser.lua` |
| `pob-items` | `Classes/Item.lua`, `Modules/ItemTools.lua` |
| `pob-tree` | `Classes/PassiveTree.lua`, `Classes/PassiveSpec.lua` (no rendering) |
| `pob-build` | Build file I/O, build codes, skill groups, config options (`Modules/ConfigOptions.lua`) |
| `pob-calc` | `Modules/Calc*.lua` |
| `pob-engine` | Assembles a calculation build from a build document (the glue the Lua tabs provide) |
| `pob-trade` | `Classes/TradeQuery*.lua` |
| `pob-app` | The egui desktop app (every tab, popup and control) |
| `pob-export` | `src/Export`: GGPK extraction, the export scripts, and `json` (Lua data modules to `data/`) |
| `pob-oracle` | Runs the Lua application headlessly for parity tests |
| `pob-cli`, `pob-compare` | Command-line calculator; Lua-against-Rust comparison of real builds |
| `pob-update`, `xtask` | Standalone release updates and packaging |
| `pob-loupe` (`game-tools/loupe`) | Loupe's in-game hotkey and item copy; the overlay lives in `pob-app/src/loupe` |

`docs/port-coverage.md` maps every Lua function to its Rust counterpart. Ported code cites the Lua name
in its doc comment (`calcs.offence`, `PassiveSpecClass:BuildAllDependsAndPaths`), so grepping the crates
for a Lua function name finds its port.

## Syncing with upstream

1. Fetch and merge without committing, so the port lands in the same merge commit:

   ```powershell
   git fetch upstream
   git log --oneline HEAD..upstream/dev
   git merge --no-ff --no-commit upstream/dev
   ```

2. Resolve conflicts. Take upstream for `src/`, `spec/` and `runtime/`. Keep ours for
   `.github/workflows/beta.yml`, which publishes the weekly Rust beta from `rust-v*` tags.
3. Read every upstream commit (`git show <sha> -- src spec`) and port each Lua change to the crate that owns
   that file (see the table above). Typical changes and where they land:
   - a new mod line in `ModParser.lua`: the tables under `crates/pob-modparser/src/tables/`
     (`mod_names`, `mod_tags`, `pre_flags`, `special/partNN`), in the Lua's order.
   - a new config option in `ConfigOptions.lua`: `crates/pob-build/src/config/options/`, in the Lua's order.
   - calculation changes: the matching module under `crates/pob-calc/src/`.
   - a UI change: `crates/pob-app/src/tabs/<tab>/`.
4. Regenerate the data (next section).
5. Register the new and renamed busted cases (see [Specs](#specs)).
6. Run the checks (see [Checks](#checks)), then commit the merge.

## Regenerating data

`data/README.md` describes every generated file. After a merge that touches `src/Data/` or `src/TreeData/`:

```powershell
cargo run -p pob-export --release -- json --from src
```

`constants.json` and `uniques_generated.json` have no data module to convert from. When upstream changes the
inline constants of `Modules/Data.lua` or `Data/Uniques/Special/Generated.lua`, rewrite them from the Lua with
`cargo run -p pob-oracle --release --bin dump-data` and keep only those two files from its output.
`crates/pob-export/tests/json_parity.rs` fails when `data/` and `src/` disagree.

### The passive tree

`src/TreeData/<version>/tree.lua` is generated from the GGG export by `src/Export/Scripts/passivetree_ggg.lua`;
`crates/pob-export/src/scripts/passivetree_ggg.rs` is its port. To regenerate a tree, put the export's
`data.json` and `assets/` under `<out>/TreeData/`, then run the converter:

```powershell
cargo run -p pob-export --release -- run passivetree_ggg --out <out>
cargo run -p pob-export --release --features lua-ref -- lua-ref passivetree_ggg --out <out>
```

The second command runs the Lua script for reference; both must write the same `tree.lua`. After an upstream
tree update, diff the new `tree.lua` against the previous one. Upstream's 1.0 regeneration dropped the anoint
`recipe` lists and the `applyToArmour` flags; our converter keeps them, so a tree that loses either breaks
anointing and the Body Armour notables. Then regenerate `data/tree/<version>.json` with `pob-export json`.

## Specs

`spec/System/*_spec.lua` are upstream's busted tests. The spec harness in `crates/pob-engine/tests/spec_harness/`
runs a case in the Lua oracle, recalculates each build in Rust, and hands the Rust values to the spec's own
assertions. Each value is also compared with the Lua's, so a case fails when they differ or when the spec read
no Rust value. `rust_calcs.lua` holds the hooks that swap in Rust results; a case that reads something without a
hook needs a new one.

Register a case in the `crates/pob-engine/tests/spec_<topic>.rs` file for its spec file (a new file also needs a
`[[test]]` entry with `required-features = ["parity"]` in `crates/pob-engine/Cargo.toml`):

```rust
spec_harness::spec_cases! { "TestOffence_spec.lua";
    keeps_below_zero_armour_break_within_its_hypothetical_full_dps_calculation: "TestOffence keeps below-zero armour break within its hypothetical Full DPS calculation",
}
```

The string is the `describe` and `it` names joined by spaces. The identifier is that string lowercased, without a
leading `Test…` describe, with every run of non-alphanumeric characters turned into `_`, cut to 90 characters.
Cases about the passive spec run in `crates/pob-tree/tests/spec_passive_spec.rs`, and cases about UI state run as
native tests next to the `pob-app` code (`spec_tests.rs`, `spec_*.rs`). When the harness can't run a case, port
it natively and keep the case name in the test name.

## Checks

```powershell
cargo xtask test                       # Rust tests of the packages the uncommitted changes affect
cargo xtask test --base origin/dev     # ... the changes since the merge base with origin/dev
cargo xtask test --all                 # every package, Rust only (about 80 s once built)
cargo xtask test --parity [--all]      # also the Lua parity tests (about an hour for --all)
target/release/pob-compare.exe --quiet <build.xml or folder>
```

- Tests that run the Lua build and run only with a package's `parity` feature: whole test files through
  `required-features = ["parity"]` in the package's `Cargo.toml`, single tests through
  `#[cfg_attr(not(feature = "parity"), ignore = "runs the Lua; needs --features parity")]`. A new test that
  boots the oracle needs one of the two. `cargo xtask test` sets `POB_ORACLE_FORBID`, which makes every oracle
  boot fail, so an ungated Lua test fails instead of running the Lua.
- CI (`.github/workflows/test.yml`) runs every package with its parity tests.

- `pob-compare` compares the Lua `mainOutput` of real builds with `pob-cli calc --json`. Run it on a varied set
  of builds after calculation changes; minion output is not compared.
- `cargo run -p pob-oracle --release --example eval -- <file.lua>` runs a Lua chunk in the booted application and
  prints its JSON result. It is the quickest way to ask the Lua what a value should be. Put `runtime/` on `PATH`
  and pass absolute paths. The chunk reaches the calculation modules through `build.calcsTab.calcs`.
- `pob-trade`'s `generated_queries_match_lua` fails on its Radius jewel case with the 1.0 tree: the Lua side is
  nondeterministic there and weighs mods that don't apply.
- `crates/pob-modparser/tests/parity.rs` lists in `KNOWN_EXCEPTIONS` the lines where the Lua answers from its
  stale `Data/ModCache.lua` rather than from `ModParser.lua`; the Rust follows `ModParser.lua`.

## Conventions

- Don't run `cargo fmt`.
- Keep the Lua's order when porting ordered tables: the mod parser tries patterns in order and the first match
  wins, and config options and stat lists are shown in table order.
- Doc comments name the Lua function or table being ported. Comments state constraints, not history.
