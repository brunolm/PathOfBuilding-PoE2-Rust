//! `spec/System/TestWeaponSetPoints_spec.lua`: which weapon set the "passives available"
//! warning names, from the per-set counts of `CountAllocNodes`.

use pob_oracle::Oracle;

use super::Acts;
use crate::build::state::BuildState;

/// The spec's `warningFor`: fake normal nodes placed straight into `allocNodes`.
const LUA_WARNING_FOR: &str = r#"
newBuild()
local id = 0
for set, used in ipairs(__used) do
    for _ = 1, used do
        id = id + 1
        build.spec.allocNodes["fake" .. id] = { type = "Normal", allocMode = set }
    end
end
build.controls.warnings.lines = { }
build:EstimatePlayerProgress()
for _, line in ipairs(build.controls.warnings.lines) do
    if line:match("passives available") then return line end
end
return false
"#;

#[test]
#[cfg_attr(not(feature = "parity"), ignore = "runs the Lua; needs --features parity")]
fn names_weapon_set_1_when_set_1_has_fewer_points_allocated() {
    assert_eq!(warning_for(&[1, 3]).as_deref(), Some("You have 2 Weapon set 1 passives available"));
}

#[test]
#[cfg_attr(not(feature = "parity"), ignore = "runs the Lua; needs --features parity")]
fn names_weapon_set_2_when_set_2_has_fewer_points_allocated() {
    assert_eq!(warning_for(&[3, 1]).as_deref(), Some("You have 2 Weapon set 2 passives available"));
}

#[test]
#[cfg_attr(not(feature = "parity"), ignore = "runs the Lua; needs --features parity")]
fn names_weapon_set_3_when_set_3_has_fewer_points_allocated() {
    assert_eq!(warning_for(&[3, 3, 1]).as_deref(), Some("You have 2 Weapon set 3 passives available"));
}

#[test]
#[cfg_attr(not(feature = "parity"), ignore = "runs the Lua; needs --features parity")]
fn says_nothing_when_both_sets_have_the_same_number_allocated() {
    assert_eq!(warning_for(&[2, 2]), None);
}

/// Marks `used[set - 1]` normal nodes allocated to each weapon set without pathing, as the
/// spec does, and checks the Rust warning against the Lua one.
fn warning_for(used: &[usize]) -> Option<String> {
    let build = BuildState::new_build(None, 0.0).expect("new build");
    {
        let mut spec = build.spec_mut();
        let total = used.iter().sum();
        let mut ids = spec.nodes.iter().filter(|(_, n)| is_plain_normal(n)).map(|(id, _)| *id).take(total).collect::<Vec<_>>().into_iter();
        for (set, count) in (1..).zip(used) {
            for id in ids.by_ref().take(*count) {
                let node = spec.nodes.get_mut(&id).expect("node");
                node.alloc = true;
                node.alloc_mode = set;
                spec.alloc_nodes.insert(id);
            }
        }
    }
    let counts = build.spec().count_alloc_nodes();
    let got = Acts::load().estimate(&counts, 0.0, 0.0, build.weapon_set_count()).warnings.into_iter().find(|w| w.contains("passives available"));
    assert_eq!(got, lua_warning_for(used), "per-set counts: {used:?}");
    got
}

fn lua_warning_for(used: &[usize]) -> Option<String> {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    oracle.lua().globals().set("__used", used.to_vec()).unwrap();
    oracle.eval_json(LUA_WARNING_FOR).expect("Lua warning").as_str().map(str::to_string)
}

fn is_plain_normal(node: &pob_tree::spec::SpecNode) -> bool {
    node.node_type() == pob_tree::NodeType::Normal && node.ascendancy_name().is_none() && !node.alloc && !node.is_free_allocate()
}
