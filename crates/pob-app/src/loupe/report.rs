//! What Loupe shows for a copied item: a verdict and the open build's item tooltip, whose
//! stat differences are the ones the Items tab shows for an item that isn't stored.

use pob_items::{Item, ModLine, Section};

use super::verdict::{self, Grade, SlotChange};
use crate::build::state::BuildState;
use crate::format::ColorCode;
use crate::settings::Settings;
use crate::tabs::items::db::item_context;
use crate::tabs::items::model::Model;
use crate::tabs::items::tooltip::{ItemOrigin, TipContext, Tooltip, item_tooltip};
use crate::tabs::items::env_flags;
use crate::widgets::tooltip::Doc;

const MAX_WIDTH: f32 = 600.0;
const SECTIONS: [Section; 5] = [Section::Enchant, Section::Rune, Section::ClassRequirement, Section::Implicit, Section::Explicit];

pub struct Report {
    pub verdict: Doc,
    pub item: Doc,
}

pub fn evaluate(build: &BuildState, settings: &Settings, text: &str) -> Report {
    let ctx = item_context(settings);
    let item = Item::new(&ctx, text, None, false);
    let model = Model::load(&ctx, &build.doc.items);
    let flags = env_flags(build);
    let views = model.slot_views(&build.doc.items, &flags, Some(&build.spec()));
    let cx = TipContext {
        build,
        settings,
        item_ctx: &ctx,
        model: &model,
        views: &views,
        flags,
        show_stat_differences: true,
        in_items_tab: false,
        shift: false,
    };
    let tooltip = item_tooltip(&cx, &item, ItemOrigin::Other, None, false);
    let changes = build.compare_base().map(|base| verdict::judge(&base, &tooltip.slot_outputs)).unwrap_or_default();
    Report { verdict: verdict_tooltip(&changes, unsupported_lines(&item)).doc(MAX_WIDTH), item: tooltip.doc(MAX_WIDTH) }
}

/// Mod lines PoB doesn't understand, which the stat changes leave out.
fn unsupported_lines(item: &Item) -> usize {
    SECTIONS.iter().flat_map(|&s| item.section(s)).filter(|line: &&ModLine| line.extra.is_some()).count()
}

fn verdict_tooltip(changes: &[SlotChange], unsupported: usize) -> Tooltip {
    let mut tt = Tooltip::new();
    let doubt = if unsupported > 0 { "?" } else { "" };
    let Some(best) = changes.first() else {
        tt.add_line(20.0, "^7No comparison");
        tt.add_line(14.0, "^8The item doesn't fit a slot of the active item set, or the build can't calculate it.");
        return tt;
    };
    let (color, name) = match best.grade {
        Grade::Upgrade => (ColorCode::Positive.escape(), "Upgrade"),
        Grade::Sidegrade => (ColorCode::Warning.escape(), "Sidegrade"),
        Grade::Downgrade => (ColorCode::Negative.escape(), "Downgrade"),
    };
    tt.add_line(20.0, format!("{color}{name}{doubt}"));
    for change in changes {
        tt.add_line(16.0, format!("^7{}: {} DPS^7, {} EHP", change.slot, signed_percent(change.dps), signed_percent(change.ehp)));
    }
    if unsupported > 0 {
        let (lines, them) = if unsupported == 1 { ("1 mod line isn't".to_string(), "it") } else { (format!("{unsupported} mod lines aren't"), "them") };
        tt.add_line(14.0, format!("{}{lines} supported by PoB, so the changes leave {them} out.", ColorCode::Unsupported.escape()));
    }
    tt.add_line(14.0, "^8Esc or moving the mouse closes this.");
    tt
}

fn signed_percent(change: f64) -> String {
    let percent = change * 100.0;
    if percent.abs() < 0.05 {
        return "^7+0.0%".into();
    }
    let color = if percent > 0.0 { ColorCode::Positive.escape() } else { ColorCode::Negative.escape() };
    format!("{color}{percent:+.1}%")
}
