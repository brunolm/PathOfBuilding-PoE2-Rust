//! `spec/System/TestTreeTab_spec.lua`, plus `TreeTab:CopyTree` and `CalculatePowerStat`
//! against the Lua on the same inputs.

use eframe::egui::{self, Pos2, RawInput, Rect, pos2};
use pob_build::sections::TreeSpec;
use pob_core::{Table, Value};
use pob_oracle::Oracle;
use pob_tree::{NodeId, NodeType, PassiveSpec};

use super::manage_specs::copy_tree;
use super::overlay::{CompareNode, CompareSpec, compare_node_color};
use super::popups::{choose_variant, selected_variant, variant_labels, variant_tip_lines};
use super::power::stats::{PowerStat, calculate_power_stat, power_stats};
use super::power::test_build::{TestBuild, load_state};
use super::{AppContext, Tab, TreeTab};
use crate::build::state::BuildState;
use crate::settings::Settings;

const SCREEN: Rect = Rect { min: Pos2::ZERO, max: pos2(1920.0, 1080.0) };
const BLUE: egui::Color32 = egui::Color32::from_rgb(0, 0, 255);

fn new_build() -> BuildState {
    BuildState::new_build(None, 0.0).expect("new build")
}

/// Draws the Tree tab for one frame.
fn draw(tab: &mut TreeTab, build: &mut BuildState, ctx: &egui::Context) {
    let settings = Settings::default();
    let input = RawInput { screen_rect: Some(SCREEN), ..Default::default() };
    ctx.run_ui(input, |ui| tab.ui(ui, &AppContext { settings: &settings }, build)).drop_without_applying_deltas();
}

/// The saved spec `index` (1-based) as a passive spec.
fn saved(build: &BuildState, index: usize) -> PassiveSpec {
    pob_engine::load_saved_spec(&build.doc.tree.specs[index - 1]).expect("load saved spec")
}

/// A normal, non-ascendancy node linked to the class start (`curClass.startNodeId`).
fn start_neighbour(spec: &PassiveSpec) -> NodeId {
    let start = start_node(spec);
    spec.node(start).expect("start node").linked.iter().copied().find(|id| spec.node(*id).is_some_and(|n| n.node_type() == NodeType::Normal && n.ascendancy_name().is_none())).expect("a normal neighbour")
}

fn start_node(spec: &PassiveSpec) -> NodeId {
    spec.cur_class_id.and_then(|c| spec.tree.class(c)).and_then(|c| c.start_node_id).expect("class start")
}

#[test]
fn draws_after_switching_between_tree_versions() {
    let mut build = new_build();
    let ctx = egui::Context::default();
    let mut tab = TreeTab::new(&build);
    tab.view.zoom_level = -3.8;
    draw(&mut tab, &mut build, &ctx);
    let old = PassiveSpec::new(pob_engine::passive_tree("0_1").expect("0_1 tree"), build.spec().ctx.clone());
    build.add_spec(&old);
    assert_eq!(build.spec().tree_version, "0_1");
    draw(&mut tab, &mut build, &ctx);
    build.switch_spec(1);
    draw(&mut tab, &mut build, &ctx);
    assert_eq!(build.spec().tree_version, pob_engine::LATEST_TREE_VERSION);
}

#[test]
fn chooses_and_changes_a_multiple_choice_variant_through_the_popup() {
    let mut build = new_build();
    {
        let mut spec = build.spec_mut();
        let tree = spec.tree.clone();
        spec.select_class(tree.class_name_map["Ranger"]);
        spec.select_ascend_class(tree.ascend_name_map["Pathfinder"].ascend_class_id);
    }
    let id = 16433;
    let node = build.spec().node(id).expect("Path Seeker").base.clone();
    assert_eq!(variant_labels(&node), ["Path of the Sorceress", "Path of the Warrior"]);
    choose_variant(&mut build, id, 1, None);
    assert!(build.spec().is_allocated(id));
    assert_eq!(build.spec().node(id).unwrap().dn(), "Path of the Warrior");

    assert_eq!(selected_variant(&build.spec(), id), Some(1));
    assert_eq!(build.spec().node(id).unwrap().dn(), "Path of the Warrior", "cancelling keeps the choice");

    choose_variant(&mut build, id, 0, None);
    assert_eq!(build.spec().node(id).unwrap().dn(), "Path of the Sorceress");
}

#[test]
#[cfg_attr(not(feature = "parity"), ignore = "runs the Lua; needs --features parity")]
fn distinguishes_variants_with_the_same_name() {
    let build = new_build();
    let options = variant_labels(&build.spec().node(15622).expect("variant node").base);
    assert_eq!(options.len(), 4);
    for (option, name) in options.iter().zip(["Leylines", "Remnants of Kalguur", "Conductive Runes", "Fragments Of The Past"]) {
        assert!(option.contains(name), "{option} names {name}");
    }
    assert_eq!(lua_variant_popup()["options"], serde_json::json!(options));
}

#[test]
#[cfg_attr(not(feature = "parity"), ignore = "runs the Lua; needs --features parity")]
fn shows_the_hovered_or_selected_variant_s_stats_in_the_dropdown_tooltip() {
    let build = new_build();
    let node = build.spec().node(16433).expect("Path Seeker").base.clone();
    let first = variant_tip_lines(&node, 0);
    assert_eq!(first[0], "^7Can Allocate Passive Skills from the Sorceress's starting point");
    assert_eq!(first[1], "^7Grants 4 Passive Skill Points");
    let second = variant_tip_lines(&node, 1);
    assert_eq!(second[0], "^7Can Allocate Passive Skills from the Warrior's starting point");
    assert_eq!(second.len(), 2);
    assert_eq!(lua_variant_popup()["tips"], serde_json::json!([first, second]));
}

/// The Lua popup's dropdown entries for node 15622 and the tooltips of node 16433's options.
fn lua_variant_popup() -> serde_json::Value {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    oracle.new_build().expect("new build");
    oracle.eval_json(LUA_VARIANT_POPUP).expect("Lua ModifyVariantPopup")
}

const LUA_VARIANT_POPUP: &str = r#"
build.treeTab:ModifyVariantPopup(build.spec.nodes[15622])
local options = main.popups[1].controls.variantSelect.list
main:ClosePopup()
build.treeTab:ModifyVariantPopup(build.spec.nodes[16433])
local dropdown = main.popups[1].controls.variantSelect
local tips = { }
for i = 1, 2 do
    dropdown.tooltipFunc(dropdown.tooltip, "HOVER", i)
    local lines = { }
    for j, line in ipairs(dropdown.tooltip.lines) do
        lines[j] = line.text
    end
    tips[i] = lines
end
main:ClosePopup()
return { options = options, tips = tips }
"#;

#[test]
fn compare_overlay_highlights_a_node_in_another_weapon_set() {
    let mut build = new_build();
    let id = start_neighbour(&build.spec());
    {
        let mut spec = build.spec_mut();
        spec.alloc_mode = 1;
        spec.alloc_node(id, None);
        spec.alloc_mode = 0;
    }
    build.modified();
    let node = build.spec().node(id).cloned().expect("node");
    assert!(node.alloc);
    assert_eq!(node.alloc_mode, 1);
    build.sync_spec_to_doc();
    copy_tree(&mut build, 1, Some("Compare"));
    let copied = saved(&build, 2);
    let compared = copied.node(id).expect("copied node");
    assert!(compared.alloc);
    let mut other = CompareNode { alloc: true, alloc_mode: 0, sd: compared.sd().to_vec() };
    assert_eq!(compare_node_color(&node, Some(&other), None, None), BLUE);
    other.alloc_mode = 1;
    assert_eq!(compare_node_color(&node, Some(&other), None, None), egui::Color32::WHITE);

    let mut compare = CompareSpec::new(&copied, |_| None);
    compare.nodes.get_mut(&id).expect("compared node").alloc_mode = 0;
    let ctx = egui::Context::default();
    let mut tab = TreeTab::new(&build);
    let settings = Settings::default();
    let input = RawInput { screen_rect: Some(SCREEN), ..Default::default() };
    ctx.run_ui(input, |ui| tab.show_primary(ui, SCREEN, &mut build, &settings, Some(&compare))).drop_without_applying_deltas();
}

#[test]
fn copy_tree_copies_the_spec_under_a_new_name() {
    let mut build = new_build();
    copy_tree(&mut build, 1, Some("Copied Tree"));
    let specs = &build.doc.tree.specs;
    assert_eq!(specs.len(), 2, "appended to the spec list, as spec 2");
    assert_eq!(specs[1].title.as_deref(), Some("Copied Tree"));
    assert_ne!(specs[0], specs[1]);
    assert_eq!(specs[0].tree_version, specs[1].tree_version);
    assert_eq!(specs[0].sockets, specs[1].sockets, "same jewels");
}

#[test]
fn copy_tree_copies_the_default_spec_with_a_suffix() {
    let mut build = new_build();
    copy_tree(&mut build, 1, None);
    assert_eq!(build.doc.tree.specs[1].title.as_deref(), Some("Default (Copy)"));
}

#[test]
fn copy_tree_appends_suffix_to_source_title_when_no_name_provided() {
    let mut build = new_build();
    build.spec_mut().title = Some("My Tree".into());
    build.sync_spec_to_doc();
    copy_tree(&mut build, 1, None);
    assert_eq!(build.doc.tree.specs[1].title.as_deref(), Some("My Tree (Copy)"));
}

#[test]
fn copy_tree_copies_jewels_independently() {
    let mut build = new_build();
    build.doc.tree.specs[0].sockets = vec![("26725".into(), "1".into())];
    copy_tree(&mut build, 1, Some("Copy Test"));
    build.doc.tree.specs[0].sockets.push(("33989".into(), "2".into()));
    assert_eq!(build.doc.tree.specs[1].sockets, vec![("26725".to_string(), "1".to_string())]);

    let mut empty = new_build();
    empty.doc.tree.specs[0].sockets.clear();
    copy_tree(&mut empty, 1, Some("Copy Test"));
    assert!(empty.doc.tree.specs[1].sockets.is_empty());
}

#[test]
fn copy_tree_keeps_allocations_weapon_sets_class_and_notes() {
    let mut build = new_build();
    let start = start_node(&build.spec());
    let id = start_neighbour(&build.spec());
    {
        let mut spec = build.spec_mut();
        spec.alloc_mode = 1;
        spec.alloc_node(id, None);
        spec.alloc_mode = 0;
        spec.node_notes.insert(start, "Keep this note".into());
    }
    build.modified();
    build.sync_spec_to_doc();
    copy_tree(&mut build, 1, Some("Copy Test"));
    let (source, copy) = (saved(&build, 1), saved(&build, 2));
    assert_eq!(copy.node(id).map(|n| n.alloc_mode), Some(1));
    assert_eq!(copy.alloc_nodes, source.alloc_nodes);
    assert_eq!((copy.cur_class_id, copy.cur_ascend_class_id), (source.cur_class_id, source.cur_ascend_class_id));
    assert_eq!(copy.node_notes.get(&start).map(String::as_str), Some("Keep this note"));
    build.doc.tree.specs[0].notes.clear();
    assert_eq!(saved(&build, 2).node_notes.get(&start).map(String::as_str), Some("Keep this note"), "notes are the copy's own");
}

#[test]
fn copy_tree_of_a_tree_without_allocations() {
    let mut build = new_build();
    build.doc.tree.specs[0].nodes = Some(String::new());
    copy_tree(&mut build, 1, Some("Copy Test"));
    assert_eq!(build.doc.tree.specs.len(), 2);
}

#[test]
fn copies_get_the_next_ids_and_copy_from_copies() {
    let mut build = new_build();
    copy_tree(&mut build, 1, Some("Copy 1"));
    copy_tree(&mut build, 1, Some("Copy 2"));
    assert_eq!(build.doc.tree.specs[1].title.as_deref(), Some("Copy 1"));
    assert_eq!(build.doc.tree.specs[2].title.as_deref(), Some("Copy 2"));
    copy_tree(&mut build, 2, Some("Copy 3"));
    assert_eq!(build.doc.tree.specs[3].title.as_deref(), Some("Copy 3"));
    assert_eq!(build.doc.tree.specs[3].tree_version, build.doc.tree.specs[1].tree_version);
}

#[test]
fn switching_trees_keeps_each_trees_allocations_and_undo() {
    let mut build = new_build();
    copy_tree(&mut build, 1, Some("Copy 1"));
    let first = start_neighbour(&build.spec());
    build.push_undo();
    build.spec_mut().alloc_node(first, None);
    build.modified();
    build.switch_spec(2);
    let second = {
        let spec = build.spec();
        let start = start_node(&spec);
        spec.node(start).expect("start").linked.iter().copied().filter(|id| *id != first).find(|id| spec.node(*id).is_some_and(|n| n.node_type() == NodeType::Normal && n.ascendancy_name().is_none())).expect("another neighbour")
    };
    build.push_undo();
    build.spec_mut().alloc_node(second, None);
    build.modified();
    build.switch_spec(1);
    assert!(build.spec().alloc_nodes.contains(&first));
    assert!(!build.spec().alloc_nodes.contains(&second));
    assert!(build.undo(), "the first tree's history is back");
    assert!(!build.spec().alloc_nodes.contains(&first));
    build.switch_spec(2);
    assert!(build.spec().alloc_nodes.contains(&second));
    assert!(build.undo(), "and the second tree's");
    assert!(!build.spec().alloc_nodes.contains(&second));
}

const LUA_COPY_TREE: &str = r#"
local spec = build.spec
local ids = { }
for id, node in pairs(spec.nodes) do
    if node.type == "Normal" and not node.alloc and not node.ascendancyName and node.path and #node.path == 1 then table.insert(ids, id) end
end
table.sort(ids)
spec.allocMode = 1
spec:AllocNode(spec.nodes[ids[1]])
spec.allocMode = 0
spec.nodeNotes[spec.curClass.startNodeId] = "<b>{Keep} this note"
spec.title = "Source"
spec:AddUndoState()
build.buildFlag = true
runCallback("OnFrame")
local before = build:SaveDB("x")
build.treeTab:CopyTree(1, "Copied")
build.treeTab:CopyTree(2, "Copy of copy")
return { before = before, after = build:SaveDB("x") }
"#;

#[test]
#[cfg_attr(not(feature = "parity"), ignore = "runs the Lua; needs --features parity")]
fn copy_tree_matches_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let xml = TestBuild { class_id: 6, spread: 15, groups: &[], near_keystone: false }.make(&oracle);
    oracle.load_build_xml(&xml).expect("load build");
    let lua = oracle.eval_json(LUA_COPY_TREE).expect("Lua CopyTree");
    let mut build = load_state(lua["before"].as_str().expect("before"));
    copy_tree(&mut build, 1, Some("Copied"));
    copy_tree(&mut build, 2, Some("Copy of copy"));
    let want = pob_build::BuildDocument::load(lua["after"].as_str().expect("after")).expect("parse Lua build");
    assert_eq!(build.doc.tree.specs.len(), want.tree.specs.len());
    for (i, (got, want)) in build.doc.tree.specs.iter().zip(&want.tree.specs).enumerate() {
        assert_eq!(spec_summary(got), spec_summary(want), "spec {}", i + 1);
    }
}

/// What a saved spec holds, independent of the order Lua writes nodes in.
fn spec_summary(saved: &TreeSpec) -> String {
    let spec = pob_engine::load_saved_spec(saved).expect("load spec");
    let modes: Vec<(NodeId, u8)> = spec.alloc_nodes.iter().filter_map(|id| spec.node(*id).map(|n| (*id, n.alloc_mode))).collect();
    format!(
        "{:?} {} {:?} {:?} {:?} {modes:?} {:?} {:?}",
        spec.title, spec.tree_version, spec.cur_class_id, spec.cur_ascend_class_id, spec.cur_secondary_ascend_class_id, spec.node_notes, spec.jewels
    )
}

const LUA_POWER_STAT: &str = r#"
local cases = {
    { "AverageDamage", { AverageDamage = 10, Minion = { AverageDamage = 250 } }, { AverageDamage = 10, Minion = { AverageDamage = 100 } } },
    { "FullDPS", { FullDPS = 250, Minion = { FullDPS = 1000 } }, { FullDPS = 100, Minion = { FullDPS = 1000 } } },
}
local out = { }
for _, case in ipairs(cases) do
    out[#out + 1] = build.calcsTab:CalculatePowerStat({ stat = case[1] }, case[2], case[3])
end
return out
"#;

#[test]
#[cfg_attr(not(feature = "parity"), ignore = "runs the Lua; needs --features parity")]
fn power_stat_uses_minion_output_except_for_full_dps() {
    let table = |own: f64, minion: f64, stat: &str| {
        let mut m = Table::default();
        m.set(stat, Value::Num(minion));
        let mut t = Table::default();
        t.set(stat, Value::Num(own));
        t.set("Minion", Value::Table(m.into()));
        t
    };
    let stat = |name: &str| -> &PowerStat { power_stats().iter().find(|s| s.stat() == Some(name)).expect("power stat") };
    let average = calculate_power_stat(stat("AverageDamage"), &table(10.0, 250.0, "AverageDamage"), &table(10.0, 100.0, "AverageDamage"));
    let full = calculate_power_stat(stat("FullDPS"), &table(250.0, 1000.0, "FullDPS"), &table(100.0, 1000.0, "FullDPS"));
    assert_eq!((average, full), (150.0, 150.0));

    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    oracle.new_build().expect("new build");
    let lua = oracle.eval_json(LUA_POWER_STAT).expect("Lua CalculatePowerStat");
    assert_eq!(lua, serde_json::json!([150, 150]));
}
