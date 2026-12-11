//! `spec/System/TestOffence_spec.lua` run against the Rust calculations (see `spec_harness`).

mod spec_harness;

spec_harness::spec_cases! { "TestOffence_spec.lua";
    keeps_below_zero_armour_break_within_its_hypothetical_full_dps_calculation: "TestOffence keeps below-zero armour break within its hypothetical Full DPS calculation",
    keeps_converted_damage_fractional_until_destination_calculation: "TestOffence keeps converted damage fractional until destination calculation",
    rounds_each_scaled_damage_conversion_to_a_whole_percent: "TestOffence rounds each scaled damage conversion to a whole percent",
}
