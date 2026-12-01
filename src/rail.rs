//! Tool rail destinations and the neutral toggles that sit beside panels.
//!
//! A rail item is a glyph over an optional short label. The selected item
//! sits in a pill tinted with the accent and draws its glyph and label in the
//! strong text colour; hovering tints the pill neutrally. Panel toggles
//! (show or hide a panel) are never filled with the accent: they are on/off
//! states, not selections, so [`neutral_icon_toggle_button`] marks them with a
//! neutral fill.

use egui::{self, Align2, FontId, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::buttons::{ghost_icon_toggle_button, with_neutral_glyph_selection};
use crate::icons::Glyph;
use crate::metrics::Metrics;

/// Size of a rail item's glyph, in points.
const RAIL_GLYPH_SIZE: f32 = 18.0;
/// Size of a rail item's label, in points.
const RAIL_LABEL_SIZE: f32 = 11.0;
/// Opacity of the accent tint behind the selected item.
const SELECTED_ALPHA: u8 = 90;

/// Width of a tool rail under `metrics`: 64 pt with labels, 44 pt for the
/// icon-only rail at compact pointer density.
pub const fn tool_rail_width(metrics: Metrics) -> f32 {
    if metrics.density.is_compact() && !metrics.touch_layout {
        44.0
    } else {
        64.0
    }
}

/// Height of a [`rail_item`], in points: taller when it is `labelled`. A
/// labelled item in a `touch` layout's bottom bar packs its larger pill and
/// label tighter, so the bar leaves the photo more room.
pub const fn rail_item_height(labelled: bool, touch: bool) -> f32 {
    match (labelled, touch) {
        (true, true) => 52.0,
        (true, false) => 60.0,
        (false, _) => 42.0,
    }
}

/// Height of the row a [`rail_chip`] fills: the 48 pt touch target around
/// its 40 pt chip.
pub const RAIL_CHIP_ROW_HEIGHT: f32 = 48.0;
/// Height of a [`rail_chip`]'s visible chip.
const RAIL_CHIP_HEIGHT: f32 = 40.0;
/// Space before a chip's glyph and after its label.
const RAIL_CHIP_PADDING: f32 = 12.0;
/// Space between a chip's glyph and its label.
const RAIL_CHIP_GAP: f32 = 6.0;
/// Size of a chip's label, in points.
const RAIL_CHIP_LABEL_SIZE: f32 = 13.0;

/// A tool rail destination showing `glyph` and, when given, `label` below
/// it, filling the available width. `name` is its accessible name; an item
/// without a label shows it as the tooltip too, which callers may extend
/// with a shortcut through the returned response.
pub fn rail_item<'a>(
    ui: &mut Ui,
    glyph: impl Into<Glyph<'a>>,
    label: Option<&str>,
    name: &str,
    selected: bool,
) -> Response {
    let glyph = glyph.into();
    let width = ui.available_width().max(1.0);
    // Touch layouts use the bottom bars' larger pill, glyph and label.
    let touch = Metrics::of(ui.ctx()).touch_layout;
    let height = rail_item_height(label.is_some(), touch);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, enabled, selected, name)
    });
    if ui.is_rect_visible(rect) {
        let (pill_size, pill_center, glyph_size, label_size, label_gap) = if touch {
            (egui::vec2(52.0, 30.0), 17.0, 20.0, 12.0, 10.0)
        } else {
            (
                egui::vec2(46.0, 30.0),
                19.0,
                RAIL_GLYPH_SIZE,
                RAIL_LABEL_SIZE,
                10.0,
            )
        };
        let pill = if label.is_some() {
            Rect::from_center_size(
                egui::pos2(rect.center().x, rect.top() + pill_center),
                pill_size,
            )
        } else {
            Rect::from_center_size(rect.center(), Vec2::splat(34.0))
        };
        let visuals = ui.visuals();
        let radius = pill.height() * 0.5;
        let painter = ui.painter();
        if selected {
            painter.rect_filled(
                pill,
                radius,
                crate::buttons::with_alpha(visuals.selection.bg_fill, SELECTED_ALPHA),
            );
        } else if response.hovered() {
            painter.rect_filled(pill, radius, visuals.widgets.hovered.weak_bg_fill);
        }
        if response.has_focus() {
            painter.rect_stroke(
                pill.expand(2.0),
                radius + 2.0,
                Stroke::new(2.0, crate::selection_outline(visuals)),
                StrokeKind::Outside,
            );
        }
        let color = if selected {
            visuals.strong_text_color()
        } else {
            visuals.text_color()
        };
        let color = if enabled {
            color
        } else {
            color.gamma_multiply(0.5)
        };
        glyph.paint(painter, pill.center(), glyph_size, color);
        if let Some(label) = label {
            let name = Rect::from_min_max(
                egui::pos2(rect.left() + 2.0, pill.bottom()),
                egui::pos2(rect.right() - 2.0, rect.bottom()),
            );
            painter.with_clip_rect(name).text(
                egui::pos2(rect.center().x, pill.bottom() + label_gap),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(label_size),
                color,
            );
        }
    }
    if label.is_none() {
        response.on_hover_text(name)
    } else {
        response
    }
}

/// The width a [`rail_chip`] showing `label` takes, in points: a square
/// touch target without a label.
pub fn rail_chip_width(ui: &Ui, label: Option<&str>) -> f32 {
    match label {
        Some(label) => {
            let text = ui.fonts_mut(|fonts| {
                fonts
                    .layout_no_wrap(
                        label.to_owned(),
                        FontId::proportional(RAIL_CHIP_LABEL_SIZE),
                        egui::Color32::PLACEHOLDER,
                    )
                    .size()
                    .x
            });
            (2.0 * RAIL_CHIP_PADDING + RAIL_GLYPH_SIZE + RAIL_CHIP_GAP + text).ceil()
        }
        None => RAIL_CHIP_ROW_HEIGHT,
    }
}

/// A rail destination laid out sideways for a row of tabs: `glyph` before
/// `label`, or the glyph alone when no label is given, in a 40 pt chip
/// centred in a [`RAIL_CHIP_ROW_HEIGHT`] row and as wide as its content
/// ([`rail_chip_width`]). Selection, hover and focus look as on a
/// [`rail_item`]; `name` is the accessible name, and the tooltip of a chip
/// without a label.
pub fn rail_chip<'a>(
    ui: &mut Ui,
    glyph: impl Into<Glyph<'a>>,
    label: Option<&str>,
    name: &str,
    selected: bool,
) -> Response {
    let glyph = glyph.into();
    let size = egui::vec2(rail_chip_width(ui, label), RAIL_CHIP_ROW_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, enabled, selected, name)
    });
    if ui.is_rect_visible(rect) {
        let chip =
            Rect::from_center_size(rect.center(), egui::vec2(rect.width(), RAIL_CHIP_HEIGHT));
        let visuals = ui.visuals();
        let radius = chip.height() * 0.5;
        let painter = ui.painter();
        if selected {
            painter.rect_filled(
                chip,
                radius,
                crate::buttons::with_alpha(visuals.selection.bg_fill, SELECTED_ALPHA),
            );
        } else if response.hovered() {
            painter.rect_filled(chip, radius, visuals.widgets.hovered.weak_bg_fill);
        }
        if response.has_focus() {
            painter.rect_stroke(
                chip.shrink(1.0),
                radius,
                Stroke::new(2.0, crate::selection_outline(visuals)),
                StrokeKind::Inside,
            );
        }
        let color = match (selected, enabled) {
            (true, true) => visuals.strong_text_color(),
            (false, true) => visuals.text_color(),
            (true, false) => visuals.strong_text_color().gamma_multiply(0.5),
            (false, false) => visuals.text_color().gamma_multiply(0.5),
        };
        match label {
            Some(label) => {
                let glyph_center = egui::pos2(
                    chip.left() + RAIL_CHIP_PADDING + RAIL_GLYPH_SIZE * 0.5,
                    chip.center().y,
                );
                glyph.paint(painter, glyph_center, RAIL_GLYPH_SIZE, color);
                painter.text(
                    egui::pos2(
                        glyph_center.x + RAIL_GLYPH_SIZE * 0.5 + RAIL_CHIP_GAP,
                        chip.center().y,
                    ),
                    Align2::LEFT_CENTER,
                    label,
                    FontId::proportional(RAIL_CHIP_LABEL_SIZE),
                    color,
                );
            }
            None => glyph.paint(painter, chip.center(), RAIL_GLYPH_SIZE, color),
        }
    }
    if label.is_none() {
        response.on_hover_text(name)
    } else {
        response
    }
}

/// A ghost icon button that toggles a panel or bar: while `on` it has a
/// neutral fill instead of the accent, which marks selections.
pub fn neutral_icon_toggle_button<'a>(
    ui: &mut Ui,
    glyph: impl Into<Glyph<'a>>,
    on: bool,
    size: Vec2,
    tooltip: &str,
) -> Response {
    let glyph = glyph.into();
    with_neutral_glyph_selection(ui, |ui| {
        ghost_icon_toggle_button(ui, glyph, on, size, tooltip)
    })
}

/// A labelled button that shows a panel, with a neutral fill while `on`:
/// the panel then holds the screen's primary action, so the button that
/// opened it must not look like a second one.
pub fn neutral_toggle_button<'a>(
    ui: &mut Ui,
    label: impl egui::IntoAtoms<'a>,
    on: bool,
) -> Response {
    with_neutral_selection(ui, |ui| crate::buttons::toggle_button(ui, label, on))
}

/// Runs `add` with the selection drawn in the neutral open fill.
fn with_neutral_selection(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> Response) -> Response {
    ui.scope(|ui| {
        let visuals = ui.visuals_mut();
        visuals.selection.bg_fill = visuals.widgets.open.weak_bg_fill;
        visuals.selection.stroke = Stroke::new(1.0, visuals.strong_text_color());
        add(ui)
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{click, last_widget_info};
    use egui::Color32;

    #[test]
    fn rail_item_reports_its_selection_and_clicks() {
        let ctx = egui::Context::default();
        let mut clicked = false;
        let events = click(
            &ctx,
            |ui| {
                let response = rail_item(ui, "E", Some("Edit"), "Edit", true);
                clicked |= response.clicked();
                response.rect
            },
            |rect| rect.center(),
        );
        assert!(clicked);
        let info = last_widget_info(&events).expect("the click reports the item");
        assert_eq!(info.label.as_deref(), Some("Edit"));
        assert_eq!(info.selected, Some(true));
    }

    #[test]
    fn rail_chip_fits_its_label_and_reports_its_selection() {
        let ctx = egui::Context::default();
        let mut clicked = false;
        let mut sizes = Vec::new();
        let events = click(
            &ctx,
            |ui| {
                let response = rail_chip(ui, "C", Some("Kopierstempel"), "Kopierstempel", true);
                clicked |= response.clicked();
                let icon_only = rail_chip(ui, "C", None, "Curve", false);
                sizes.push((response.rect.size(), icon_only.rect.size()));
                response.rect
            },
            |rect| rect.center(),
        );
        assert!(clicked);
        let (labelled, icon_only) = sizes[0];
        assert_eq!(labelled.y, RAIL_CHIP_ROW_HEIGHT);
        assert!(labelled.x > icon_only.x, "the chip grows with its label");
        assert_eq!(icon_only, Vec2::splat(RAIL_CHIP_ROW_HEIGHT));
        let info = last_widget_info(&events).expect("the click reports the chip");
        assert_eq!(info.label.as_deref(), Some("Kopierstempel"));
        assert_eq!(info.selected, Some(true));
    }

    #[test]
    fn neutral_toggle_keeps_the_accent_for_selections() {
        let ctx = egui::Context::default();
        crate::Design::ObsidianBlue.theme().apply(&ctx);
        let mut accent = Color32::TRANSPARENT;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            accent = ui.visuals().selection.bg_fill;
            let _ = neutral_icon_toggle_button(ui, "S", true, Vec2::splat(28.0), "Sidebar");
            assert_eq!(ui.visuals().selection.bg_fill, accent);
        });
        output.textures_delta.clear();
        let filled_with_accent = output
            .shapes
            .iter()
            .any(|shape| matches!(&shape.shape, egui::Shape::Rect(rect) if rect.fill == accent));
        assert!(!filled_with_accent);
    }
}
