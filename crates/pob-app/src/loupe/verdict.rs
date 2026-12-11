//! Loupe's verdict: whether equipping the item makes the build better, from the damage and
//! effective health changes of each slot it fits.

use pob_core::{Table, Value};

/// A change smaller than this (1%) counts as no change.
const SIGNIFICANT: f64 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grade {
    Downgrade,
    Sidegrade,
    Upgrade,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SlotChange {
    pub slot: String,
    /// Relative changes: 0.1 is +10%.
    pub dps: f64,
    pub ehp: f64,
    pub grade: Grade,
}

/// Each slot's change, the best first: by grade, then by the summed damage and health changes.
pub fn judge(base: &Table, outputs: &[(String, Table)]) -> Vec<SlotChange> {
    let dps_key = if num(base, "FullDPS") > 0.0 { "FullDPS" } else { "CombinedDPS" };
    let mut changes: Vec<SlotChange> = outputs
        .iter()
        .map(|(slot, output)| {
            let dps = relative(num(base, dps_key), num(output, dps_key));
            let ehp = relative(num(base, "TotalEHP"), num(output, "TotalEHP"));
            SlotChange { slot: slot.clone(), dps, ehp, grade: grade(dps, ehp) }
        })
        .collect();
    changes.sort_by(|a, b| b.grade.cmp(&a.grade).then_with(|| (b.dps + b.ehp).total_cmp(&(a.dps + a.ehp))));
    changes
}

/// Better in one and not worse in the other is an upgrade; worse in one and not better in
/// the other a downgrade; a trade-off, or no real change, a sidegrade.
fn grade(dps: f64, ehp: f64) -> Grade {
    let better = dps >= SIGNIFICANT || ehp >= SIGNIFICANT;
    let worse = dps <= -SIGNIFICANT || ehp <= -SIGNIFICANT;
    match (better, worse) {
        (true, false) => Grade::Upgrade,
        (false, true) => Grade::Downgrade,
        _ => Grade::Sidegrade,
    }
}

/// From nothing to something counts as +100%.
fn relative(base: f64, new: f64) -> f64 {
    if base > 0.0 {
        new / base - 1.0
    } else if new > 0.0 {
        1.0
    } else {
        0.0
    }
}

fn num(table: &Table, key: &str) -> f64 {
    table.get(key).and_then(Value::as_num).unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn output(pairs: &[(&str, f64)]) -> Table {
        let mut table = Table::new();
        for (key, value) in pairs {
            table.map.insert((*key).to_string(), Value::Num(*value));
        }
        table
    }

    #[test]
    fn grades_each_slot_and_puts_the_best_first() {
        let base = output(&[("FullDPS", 1000.0), ("TotalEHP", 10000.0)]);
        let outputs = vec![
            ("Ring 1".to_string(), output(&[("FullDPS", 1200.0), ("TotalEHP", 9000.0)])),
            ("Ring 2".to_string(), output(&[("FullDPS", 1100.0), ("TotalEHP", 10050.0)])),
        ];
        let changes = judge(&base, &outputs);
        assert_eq!(changes.iter().map(|c| (c.slot.as_str(), c.grade)).collect::<Vec<_>>(), [("Ring 2", Grade::Upgrade), ("Ring 1", Grade::Sidegrade)]);
        assert!((changes[0].dps - 0.1).abs() < 1e-9);
        assert!((changes[1].ehp + 0.1).abs() < 1e-9);
    }

    #[test]
    fn small_changes_are_sidegrades_and_losses_downgrades() {
        assert_eq!(grade(0.005, -0.005), Grade::Sidegrade);
        assert_eq!(grade(-0.02, 0.0), Grade::Downgrade);
        assert_eq!(grade(0.0, 0.03), Grade::Upgrade);
    }

    #[test]
    fn uses_combined_dps_without_full_dps() {
        let base = output(&[("CombinedDPS", 100.0), ("TotalEHP", 1000.0)]);
        let outputs = vec![("Helmet".to_string(), output(&[("CombinedDPS", 150.0), ("TotalEHP", 1000.0)]))];
        assert!((judge(&base, &outputs)[0].dps - 0.5).abs() < 1e-9);
        assert_eq!(relative(0.0, 5.0), 1.0);
        assert_eq!(relative(0.0, 0.0), 0.0);
    }
}
