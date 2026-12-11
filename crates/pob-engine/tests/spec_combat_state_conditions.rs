//! `spec/System/TestCombatStateConditions_spec.lua` run against the Rust calculations (see `spec_harness`).

mod spec_harness;

spec_harness::spec_cases! { "TestCombatStateConditions_spec.lua";
    does_not_apply_opening_blow_hit_damage_to_pure_dot_skills: "TestCombatStateConditions does not apply Opening Blow hit damage to pure DoT skills",
    gates_and_scales_buried_blade_threshold_and_per_blade_modifiers: "TestCombatStateConditions gates and scales Buried Blade threshold and per-blade modifiers",
    gates_and_toggles_opening_blow_damage_crit_bonus_and_life_on_hit: "TestCombatStateConditions gates and toggles Opening Blow damage, crit bonus, and life on hit",
    gates_and_toggles_readied_skill_modifiers_and_movement_speed_penalty_reduction: "TestCombatStateConditions gates and toggles Readied skill modifiers and movement speed penalty reduction",
    gates_and_toggles_ready_stance_recently_condition_and_implies_usedskillrecently: "TestCombatStateConditions gates and toggles Ready Stance recently condition and implies UsedSkillRecently",
    gates_and_toggles_stealth_movement_speed_mana_regen_and_broken_stealth_evasion: "TestCombatStateConditions gates and toggles Stealth movement speed, mana regen, and broken-stealth evasion",
}
