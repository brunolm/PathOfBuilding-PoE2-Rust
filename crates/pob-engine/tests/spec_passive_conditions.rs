//! `spec/System/TestPassiveConditions_spec.lua` run against the Rust calculations (see `spec_harness`).

mod spec_harness;

spec_harness::spec_cases! { "TestPassiveConditions_spec.lua";
    consumed_charge_in_the_past_seconds_applies_endurance_charge_bonuses_only_when_an_enduranc: "TestPassiveConditions consumed charge in the past # seconds applies Endurance Charge bonuses only when an Endurance Charge can be consumed and caps at 1x",
    consumed_charge_in_the_past_seconds_applies_frenzy_charge_bonuses_when_frenzy_charges_are: "TestPassiveConditions consumed charge in the past # seconds applies Frenzy Charge bonuses when Frenzy Charges are used",
    consumed_charge_in_the_past_seconds_applies_power_charge_bonuses_when_power_charges_are_us: "TestPassiveConditions consumed charge in the past # seconds applies Power Charge bonuses when Power Charges are used",
    used_a_flask_in_the_past_seconds_applies_life_flask_bonuses_including_recover_maximum_life: "TestPassiveConditions used a flask in the past # seconds applies Life Flask bonuses including Recover % maximum Life on Kill and implies UsingFlask",
    used_a_flask_in_the_past_seconds_applies_mana_flask_bonuses_via_config_or_active_mana_flas: "TestPassiveConditions used a flask in the past # seconds applies Mana Flask bonuses via Config or active Mana Flask and implies UsingFlask",
    used_a_flask_in_the_past_seconds_combines_multi_line_mana_flask_passive_stats_in_processst: "TestPassiveConditions used a flask in the past # seconds combines multi-line Mana Flask passive stats in ProcessStats",
    while_wielding_a_martial_weapon_applies_spell_damage_only_while_wielding_a_martial_weapon: "TestPassiveConditions while wielding a Martial Weapon applies Spell Damage only while wielding a Martial Weapon and not unarmed or with caster weapons",
}
