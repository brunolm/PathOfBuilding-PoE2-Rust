//! `cargo xtask test`: runs the tests of the packages a change affects, without the Lua unless asked.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde_json::Value;

/// `pob_oracle::FORBID_ENV`: makes every Lua oracle boot fail.
const ORACLE_FORBID_ENV: &str = "POB_ORACLE_FORBID";
const PARITY_FEATURE: &str = "parity";

pub struct Options {
    /// Every workspace package, not only the affected ones.
    pub all: bool,
    /// Also build and run the tests that compare against the Lua.
    pub parity: bool,
    /// Compare against the merge base with this revision instead of `HEAD`.
    pub base: Option<String>,
    /// Passed on to `cargo test` unchanged.
    pub cargo_args: Vec<String>,
}

pub fn run(root: &Path, options: &Options) -> Result<()> {
    let workspace = Workspace::load(root)?;
    let packages = if options.all { workspace.names() } else { affected(root, &workspace, options)? };
    if packages.is_empty() {
        println!("No package is affected by the changes; nothing to test.");
        return Ok(());
    }
    let mode = if options.parity { "Rust and Lua parity tests" } else { "Rust tests only" };
    println!("{mode}: {}", packages.iter().cloned().collect::<Vec<_>>().join(", "));

    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut command = Command::new(cargo);
    command.current_dir(root).args(["test", "--release", "--no-fail-fast"]);
    for package in &packages {
        command.args(["-p", package]);
    }
    if options.parity {
        let features: Vec<String> =
            packages.iter().filter(|p| workspace.has_parity(p)).map(|p| format!("{p}/{PARITY_FEATURE}")).collect();
        if !features.is_empty() {
            command.args(["--features", &features.join(",")]);
        }
    } else {
        command.env(ORACLE_FORBID_ENV, "1");
    }
    command.args(&options.cargo_args);
    let status = command.status().context("running cargo test")?;
    if !status.success() {
        bail!("cargo test failed");
    }
    Ok(())
}

/// The packages owning a changed file, plus every package that depends on them.
fn affected(root: &Path, workspace: &Workspace, options: &Options) -> Result<BTreeSet<String>> {
    let mut direct = BTreeSet::new();
    for file in changed_files(root, options.base.as_deref())? {
        match owner(&file, options.parity) {
            Owner::None => {}
            Owner::All => return Ok(workspace.names()),
            Owner::Parity => direct.extend(workspace.names().into_iter().filter(|p| workspace.has_parity(p))),
            Owner::Packages(names) => direct.extend(names.iter().map(|n| n.to_string())),
            Owner::CrateDir(dir) => direct.extend(workspace.package_in(&dir)),
        }
    }
    Ok(workspace.with_dependents(direct))
}

/// Changed, staged and untracked files relative to `HEAD`, or to the merge base with `base`.
fn changed_files(root: &Path, base: Option<&str>) -> Result<Vec<String>> {
    let from = match base {
        Some(base) => git(root, &["merge-base", base, "HEAD"])?.trim().to_string(),
        None => "HEAD".to_string(),
    };
    let mut files: Vec<String> = git(root, &["diff", "--name-only", &from])?.lines().map(String::from).collect();
    files.extend(git(root, &["ls-files", "--others", "--exclude-standard"])?.lines().map(String::from));
    Ok(files)
}

fn git(root: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git").current_dir(root).args(args).output().context("running git")?;
    if !output.status.success() {
        bail!("git {} failed: {}", args.join(" "), String::from_utf8_lossy(&output.stderr).trim());
    }
    Ok(String::from_utf8(output.stdout)?)
}

#[derive(Debug, PartialEq)]
enum Owner {
    None,
    All,
    /// Only the parity tests read it.
    Parity,
    Packages(&'static [&'static str]),
    CrateDir(String),
}

fn owner(file: &str, parity: bool) -> Owner {
    let (top, rest) = file.split_once('/').unwrap_or((file, ""));
    match top {
        "Cargo.toml" | "Cargo.lock" | ".cargo" | "rust-toolchain.toml" => Owner::All,
        "crates" | "game-tools" => rest.split_once('/').map_or(Owner::None, |(dir, _)| Owner::CrateDir(dir.to_string())),
        "data" => Owner::Packages(&["pob-data", "pob-tree", "pob-export"]),
        // pob-export's json_parity converts the Lua data modules with Rust, without running the Lua.
        "src" if parity => Owner::Parity,
        "src" => Owner::Packages(&["pob-export"]),
        "spec" | "runtime" if parity => Owner::Parity,
        _ => Owner::None,
    }
}

struct Workspace {
    /// Package name to its folder name under `crates/` or `game-tools/`.
    dirs: BTreeMap<String, String>,
    parity: BTreeSet<String>,
    /// Package name to the workspace packages that depend on it (normal, dev or build).
    dependents: BTreeMap<String, BTreeSet<String>>,
}

impl Workspace {
    fn load(root: &Path) -> Result<Self> {
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let output = Command::new(cargo)
            .current_dir(root)
            .args(["metadata", "--format-version", "1", "--no-deps"])
            .output()
            .context("running cargo metadata")?;
        if !output.status.success() {
            bail!("cargo metadata failed: {}", String::from_utf8_lossy(&output.stderr).trim());
        }
        let metadata: Value = serde_json::from_slice(&output.stdout)?;
        let packages = metadata["packages"].as_array().context("cargo metadata has no packages")?;
        let mut workspace = Self { dirs: BTreeMap::new(), parity: BTreeSet::new(), dependents: BTreeMap::new() };
        for package in packages {
            let name = package["name"].as_str().context("package without a name")?.to_string();
            let manifest = Path::new(package["manifest_path"].as_str().context("package without a manifest")?);
            let dir = manifest.parent().and_then(Path::file_name).context("manifest without a folder")?;
            workspace.dirs.insert(name.clone(), dir.to_string_lossy().into_owned());
            if package["features"].get(PARITY_FEATURE).is_some() {
                workspace.parity.insert(name.clone());
            }
        }
        for package in packages {
            let name = package["name"].as_str().unwrap_or_default();
            for dependency in package["dependencies"].as_array().into_iter().flatten() {
                let Some(dependency) = dependency["name"].as_str() else { continue };
                if workspace.dirs.contains_key(dependency) {
                    workspace.dependents.entry(dependency.to_string()).or_default().insert(name.to_string());
                }
            }
        }
        Ok(workspace)
    }

    fn names(&self) -> BTreeSet<String> {
        self.dirs.keys().cloned().collect()
    }

    fn has_parity(&self, package: &str) -> bool {
        self.parity.contains(package)
    }

    fn package_in(&self, dir: &str) -> Option<String> {
        self.dirs.iter().find(|(_, d)| *d == dir).map(|(name, _)| name.clone())
    }

    fn with_dependents(&self, mut packages: BTreeSet<String>) -> BTreeSet<String> {
        let mut queue: Vec<String> = packages.iter().cloned().collect();
        while let Some(package) = queue.pop() {
            for dependent in self.dependents.get(&package).into_iter().flatten() {
                if packages.insert(dependent.clone()) {
                    queue.push(dependent.clone());
                }
            }
        }
        packages
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_changed_files_to_their_owners() {
        assert_eq!(owner("crates/pob-calc/src/lib.rs", false), Owner::CrateDir("pob-calc".into()));
        assert_eq!(owner("game-tools/loupe/src/win.rs", false), Owner::CrateDir("loupe".into()));
        assert_eq!(owner("game-tools/README.md", false), Owner::None);
        assert_eq!(owner("Cargo.lock", false), Owner::All);
        assert_eq!(owner("data/gems.json", false), Owner::Packages(&["pob-data", "pob-tree", "pob-export"]));
        assert_eq!(owner("src/Modules/CalcOffence.lua", false), Owner::Packages(&["pob-export"]));
        assert_eq!(owner("src/Modules/CalcOffence.lua", true), Owner::Parity);
        assert_eq!(owner("spec/System/TestOffence_spec.lua", false), Owner::None);
        assert_eq!(owner("spec/System/TestOffence_spec.lua", true), Owner::Parity);
        assert_eq!(owner("docs/port-coverage.md", true), Owner::None);
    }

    #[test]
    fn dependents_are_followed_transitively() {
        let workspace = Workspace {
            dirs: [("a", "a"), ("b", "b"), ("c", "c")].map(|(n, d)| (n.to_string(), d.to_string())).into(),
            parity: BTreeSet::new(),
            dependents: [("a", vec!["b"]), ("b", vec!["c"])]
                .map(|(n, ds)| (n.to_string(), ds.into_iter().map(String::from).collect()))
                .into(),
        };
        assert_eq!(workspace.with_dependents(["a".to_string()].into()), workspace.names());
        assert_eq!(workspace.with_dependents(["c".to_string()].into()), ["c".to_string()].into());
    }
}
