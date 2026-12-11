//! Loupe's overlay: a window without a frame beside the cursor, over the game, that never
//! takes the focus or the mouse.

use eframe::egui::{Context, Pos2, Rect, Vec2, ViewportBuilder, ViewportCommand, ViewportId, pos2, vec2};

use super::report::Report;
use crate::widgets::tooltip::{measure, show_at};

const GAP: f32 = 4.0;
/// Where the overlay goes when the monitor under the cursor is unknown.
const FALLBACK: [i32; 2] = [100, 100];

/// The overlay's size in points and position in physical pixels, worked out once per item.
pub struct Layout {
    size: Vec2,
    pos: [i32; 2],
    /// Points to physical pixels on the overlay's monitor.
    scale: f32,
    /// The height the item tooltip may take before it splits into columns.
    item_height: f32,
    verdict_height: f32,
}

impl Layout {
    pub fn new(ctx: &Context, report: &Report, cursor: Option<[i32; 2]>) -> Self {
        let monitor = cursor.and_then(pob_loupe::monitor_at);
        let scale = monitor.map_or(1.0, |m| m.scale) * ctx.zoom_factor();
        let area_height = monitor.map_or(1000.0, |m| (m.bottom - m.top) as f32 / scale);
        let verdict = measure(ctx, &report.verdict, tall(area_height));
        let item_height = area_height - verdict.y - GAP;
        let item = if report.item.is_empty() { Vec2::ZERO } else { measure(ctx, &report.item, tall(item_height)) };
        let size = vec2(verdict.x.max(item.x), (verdict.y + GAP + item.y).min(area_height));
        let pos = match (cursor, monitor) {
            (Some(cursor), Some(monitor)) => pob_loupe::place_overlay(cursor, [(size.x * scale) as i32, (size.y * scale) as i32], &monitor),
            _ => FALLBACK,
        };
        Self { size, pos, scale, item_height, verdict_height: verdict.y }
    }

    /// Physical pixels per point on the overlay's monitor.
    pub fn scale(&self) -> f32 {
        self.scale
    }

    fn position(&self, pixels_per_point: f32) -> Pos2 {
        pos2(self.pos[0] as f32 / pixels_per_point, self.pos[1] as f32 / pixels_per_point)
    }
}

pub fn show(ctx: &Context, report: &Report, layout: &Layout) {
    let builder = ViewportBuilder::default()
        .with_title("Loupe")
        .with_decorations(false)
        .with_resizable(false)
        .with_always_on_top()
        .with_mouse_passthrough(true)
        .with_taskbar(false)
        .with_active(false)
        .with_inner_size(layout.size)
        .with_position(layout.position(layout.scale));
    ctx.show_viewport_immediate(ViewportId::from_hash_of("loupe_overlay"), builder, |ui, _| {
        let ctx = ui.ctx().clone();
        // The window opens with the scale of the cursor's monitor; one on another monitor
        // is moved by its own scale.
        let ppp = ctx.pixels_per_point();
        if (ppp - layout.scale).abs() > 0.01 {
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(layout.position(ppp)));
        }
        show_at(&ctx, &report.verdict, tall(layout.verdict_height), |_| Pos2::ZERO);
        show_at(&ctx, &report.item, tall(layout.item_height), |_| pos2(0.0, layout.verdict_height + GAP));
    });
}

/// A viewport of `height`, wide enough that only the height decides the columns.
fn tall(height: f32) -> Rect {
    Rect::from_min_size(Pos2::ZERO, vec2(10_000.0, height))
}
