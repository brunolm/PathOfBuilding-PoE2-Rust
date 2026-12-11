//! `buildMode:AddStatComparesToTooltip` / `CompareStatList`: the stat differences listed in
//! node and item tooltips.

use std::collections::BTreeSet;

use pob_core::lua_format::lua_format;
use pob_core::{Table, Value};

use super::lua_ops::num;
use super::table::{DISPLAY_STATS, DisplayStat, MINION_DISPLAY_STATS};
use crate::format::{ColorCode, NumberFormat, format_num_sep};

/// The main skill flags that gate which stats are compared.
pub struct CompareContext<'a> {
    pub player_flags: &'a BTreeSet<String>,
    /// Set when the main skill summons a minion.
    pub minion_flags: Option<&'a BTreeSet<String>>,
    pub fmt: &'a NumberFormat,
}

/// The tooltip lines for every display stat that differs between the two outputs, headed
/// by `header`; empty when nothing changed. `node_count` adds the per-point figures.
pub fn compare_lines(ctx: &CompareContext, base: &Table, compare: &Table, header: &str, node_count: Option<f64>) -> Vec<String> {
    let mut lines = Vec::new();
    let mut header = header.to_string();
    let minion_outputs = (base.get("Minion").and_then(Value::as_table), compare.get("Minion").and_then(Value::as_table));
    if let (Some(flags), (Some(base_minion), Some(compare_minion))) = (ctx.minion_flags, minion_outputs) {
        let before = lines.len();
        compare_list(&mut lines, MINION_DISPLAY_STATS, flags, base_minion, compare_minion, &format!("{header}\n^7Minion:"), node_count, ctx.fmt);
        header = if lines.len() > before { "^7Player:".into() } else { format!("{header}\n^7Player:") };
    }
    compare_list(&mut lines, DISPLAY_STATS, ctx.player_flags, base, compare, &header, node_count, ctx.fmt);
    lines
}

#[allow(clippy::too_many_arguments)]
fn compare_list(
    lines: &mut Vec<String>,
    list: &[DisplayStat],
    flags: &BTreeSet<String>,
    base: &Table,
    compare: &Table,
    header: &str,
    node_count: Option<f64>,
    fmt: &NumberFormat,
) {
    let mut count = 0;
    for stat in list {
        let Some(name) = stat.stat else { continue };
        if stat.flag.is_some_and(|f| !flags.contains(f)) || stat.child_stat.is_some() || name == "SkillDPS" {
            continue;
        }
        let new = num(compare, name).unwrap_or(0.0);
        let old = num(base, name).unwrap_or(0.0);
        let mut diff = new - old;
        if name == "FullDPS" && compare.get(name).is_none() {
            diff = 0.0;
        }
        // Written as the Lua's `diff > 0.001 or diff < -0.001`, which drops a NaN difference
        // (an infinite stat on both sides, as Chaos Inoculation's chaos max hit).
        if !(diff > 0.001 || diff < -0.001) {
            continue;
        }
        if let Some(cond) = stat.cond
            && !cond(new, compare)
            && !cond(old, base)
        {
            continue;
        }
        if count == 0 {
            lines.push(header.to_string());
        }
        lines.push(compare_line(stat, diff, new, old, node_count, fmt));
        count += 1;
    }
}

fn compare_line(stat: &DisplayStat, diff: f64, new: f64, old: f64, node_count: Option<f64>, fmt: &NumberFormat) -> String {
    let better = if stat.lower_is_better { diff < 0.0 } else { diff > 0.0 };
    let color = if better { ColorCode::Positive.escape() } else { ColorCode::Negative.escape() };
    let scale = if stat.pc || stat.is_mod { 100.0 } else { 1.0 };
    let signed_fmt = format!("%+{}", stat.fmt);
    let value = format_num_sep(&lua_format(&signed_fmt, &[Value::Num(diff * scale)]).unwrap_or_default(), fmt);
    let mut line = format!("{color}{value} {}", stat.label.unwrap_or_default());
    let mut pc_per_point = String::new();
    if stat.comp_percent && new != 0.0 && old != 0.0 {
        let pc = new / old * 100.0 - 100.0;
        line.push_str(&lua_format(" (%+.1f%%)", &[Value::Num(pc)]).unwrap_or_default());
        if let Some(n) = node_count {
            pc_per_point = lua_format(" (%+.1f%%)", &[Value::Num(pc / n)]).unwrap_or_default();
        }
    }
    if let Some(n) = node_count {
        let per_point = lua_format(&format!(" ^8[{signed_fmt}%s per point]"), &[Value::Num(diff * scale / n), Value::Str(pc_per_point)]);
        line.push_str(&per_point.unwrap_or_default());
    }
    line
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
    fn skips_an_infinite_stat_on_both_sides() {
        let flags = BTreeSet::new();
        let fmt = NumberFormat::default();
        let ctx = CompareContext { player_flags: &flags, minion_flags: None, fmt: &fmt };
        let base = output(&[("ChaosMaximumHitTaken", f64::INFINITY), ("Life", 100.0)]);
        let compare = output(&[("ChaosMaximumHitTaken", f64::INFINITY), ("Life", 150.0)]);
        let lines = compare_lines(&ctx, &base, &compare, "header", None);
        assert!(lines.iter().any(|l| l.contains("Life")), "{lines:?}");
        assert!(!lines.iter().any(|l| l.contains("nan")), "{lines:?}");
    }
}
