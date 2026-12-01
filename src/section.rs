//! Flat panel sections: a header row, the section's controls without a frame,
//! and a divider below. Panels stack sections; cards stay for things the user
//! selects and for dialogs.
//!
//! A section header shows, left to right, the title, a dot while the section
//! has edits, then the caller's controls laid out from the right edge: the
//! switch last, so it lines up with the values below and never moves, then
//! optionally a menu ([`section_menu_button`]) and reset
//! ([`section_reset_button`], only while there are edits). Clicking the row
//! outside those controls folds the section
//! ([`SectionHeaderRow::background_clicked`]).
//!
//! A group that folds inside a section, a dialog or a settings page is a
//! [`disclosure`]: a lighter row with the same chevron.

use egui::{
    self, Align, Color32, InnerResponse, Layout, Rect, Response, RichText, Sense, Stroke, Ui, Vec2,
};

use crate::buttons::ghost_icon_button;
use crate::icons::{Glyph, Icon};
use crate::menus::dropdown_menu;
use crate::metrics::Metrics;

/// Size of the title of a section, in points.
pub const SECTION_TITLE_TEXT_SIZE: f32 = 14.0;
/// Size of the title of a section on touch layouts, in points.
const SECTION_TITLE_TEXT_SIZE_TOUCH: f32 = 16.0;
/// Size of the title of a section at compact pointer density, in points.
const SECTION_TITLE_TEXT_SIZE_COMPACT: f32 = 13.0;
/// Radius of the dot that marks a section with edits, in points.
const EDIT_DOT_RADIUS: f32 = 3.0;
/// Space between the controls at the end of a header row, in points.
const HEADER_CONTROL_GAP: f32 = 6.0;
/// Width of the place before a section title that holds its disclosure
/// triangle, in points.
pub const SECTION_DISCLOSURE_WIDTH: f32 = 16.0;

/// The colour of the 1 pt line between sections: a 14 % blend from the panel
/// towards the text colour. Decorative, so it may stay below 3:1.
pub fn divider_color(visuals: &egui::Visuals) -> Color32 {
    visuals.panel_fill.lerp_to_gamma(visuals.text_color(), 0.14)
}

/// A 1 pt divider across the available width.
pub fn section_divider(ui: &mut Ui) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(1.0, divider_color(ui.visuals())),
    );
    response
}

/// A section without fill, border or rounding: `add_contents` at the full
/// available width, then a divider directly below it. The next section's
/// header starts right below the divider, since a header row is tall enough
/// to stand clear, so folded sections stack at the header height plus one
/// point. Contents that end in controls leave their own space before the
/// divider ([`SECTION_BOTTOM_SPACE`]).
pub fn flat_section<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    let width = ui.available_width().max(1.0);
    let inner =
        ui.allocate_ui_with_layout(egui::vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(width);
            add_contents(ui)
        });
    ui.add_space(-ui.spacing().item_spacing.y);
    section_divider(ui);
    ui.add_space(-ui.spacing().item_spacing.y);
    inner
}

/// Space between the last control of an open section and its divider: half
/// the panel padding.
pub const SECTION_BOTTOM_SPACE: f32 = 6.0;

/// Height of a heading over a group of controls under `metrics`: a section
/// header's height, at most 36 points.
pub const fn section_heading_height(metrics: Metrics) -> f32 {
    let height = section_header_height(metrics);
    if height > 36.0 {
        36.0
    } else {
        height
    }
}

/// The size of a section title under `metrics`, in points: one point above
/// the body text, so 14 points, 13 at compact density and 16 on touch layouts.
pub const fn section_title_size(metrics: Metrics) -> f32 {
    if metrics.touch_layout {
        SECTION_TITLE_TEXT_SIZE_TOUCH
    } else if metrics.density.is_compact() {
        SECTION_TITLE_TEXT_SIZE_COMPACT
    } else {
        SECTION_TITLE_TEXT_SIZE
    }
}

/// The title of a section's header, strong at [`section_title_size`].
pub fn section_title(ui: &mut Ui, title: impl Into<String>) -> Response {
    let size = section_title_size(Metrics::of(ui.ctx()));
    ui.add(egui::Label::new(RichText::new(title.into()).strong().size(size)).truncate())
}

/// What a section header row reported.
pub struct SectionHeaderRow {
    pub title: Response,
    /// The row was clicked outside its title controls: fold the section.
    pub background_clicked: bool,
}

/// A section header row: `title`, a dot while `edited`, then the controls
/// `add_controls` lays out from the right edge, returning their rects. Call
/// it inside the header of a collapsing state or alone for a fixed section.
pub fn section_header_row(
    ui: &mut Ui,
    title: &str,
    edited: bool,
    add_controls: impl FnOnce(&mut Ui) -> Vec<Rect>,
) -> SectionHeaderRow {
    let available = ui.available_rect_before_wrap();
    let title_response = section_title(ui, title);
    if edited {
        let center = egui::pos2(
            title_response.rect.right() + EDIT_DOT_RADIUS + 4.0,
            title_response.rect.center().y,
        );
        ui.allocate_exact_size(egui::vec2(EDIT_DOT_RADIUS * 2.0 + 6.0, 1.0), Sense::hover());
        ui.painter()
            .circle_filled(center, EDIT_DOT_RADIUS, ui.visuals().strong_text_color());
    }
    let controls = ui
        .with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = HEADER_CONTROL_GAP;
            add_controls(ui)
        })
        .inner;
    SectionHeaderRow {
        background_clicked: header_background_clicked(ui, available, &controls),
        title: title_response,
    }
}

/// Shows a Phosphor disclosure caret for egui's collapsing state, near the
/// start of a [`SECTION_DISCLOSURE_WIDTH`] place.
pub fn section_disclosure_icon(ui: &mut Ui, openness: f32, response: &Response) {
    let color = ui.style().interact(response).fg_stroke.color;
    let center = egui::pos2(response.rect.center().x - 3.0, response.rect.center().y);
    paint_disclosure_triangle(ui.painter(), center, openness, color);
}

/// A Phosphor disclosure caret pointing right when closed and down when open.
pub fn paint_disclosure_triangle(
    painter: &egui::Painter,
    center: egui::Pos2,
    openness: f32,
    color: Color32,
) {
    let icon = if openness >= 0.5 {
        Icon::CaretDown
    } else {
        Icon::CaretRight
    };
    Glyph::from(icon).paint(painter, center, 12.0, color);
}

/// The edge of a [`reset_button`] and of a section header's menu button,
/// whose icon is half of it: 40 pt on touch layouts, 28 pt at compact density
/// and 32 pt otherwise.
pub fn reset_button_edge(metrics: Metrics) -> f32 {
    if !metrics.touch_layout && metrics.density.is_compact() {
        28.0
    } else {
        metrics.control_height
    }
}

/// The reset button: every reset beside what it resets, in a section header
/// or in a row of controls, is this ghost icon, so they all look the same.
/// `label` names what it resets. Whole-panel resets are menu items, and
/// resets of a settings page or dialog are labelled buttons.
pub fn reset_button(ui: &mut Ui, label: &str) -> Response {
    let edge = reset_button_edge(Metrics::of(ui.ctx()));
    ghost_icon_button(ui, Icon::Reset, Vec2::splat(edge), label)
}

/// [`reset_button`] in a section header: shown while `edited`, otherwise
/// nothing. Add it after the switch and menu, which the header lays out from
/// the right edge, so they stay in place when it comes and goes. Returns the
/// button's response while it shows.
pub fn section_reset_button(ui: &mut Ui, edited: bool, label: &str) -> Option<Response> {
    edited.then(|| reset_button(ui, label))
}

/// What a [`disclosure`] reported.
pub struct DisclosureResponse<R> {
    /// The heading row; a click on it folds or unfolds the body.
    pub header: Response,
    /// What the body returned, while it shows.
    pub body: Option<R>,
}

/// A group that folds inside a section, a dialog or a settings page: a
/// sub-heading row with the section chevron before `label`, lighter than a
/// section header (body-size text), and `add_body` below it, unindented,
/// while open. The whole row toggles, by pointer or keyboard. The open state
/// is kept under `id_salt`, starting at `default_open`.
pub fn disclosure<R>(
    ui: &mut Ui,
    id_salt: impl egui::AsIdSalt,
    label: &str,
    default_open: bool,
    add_body: impl FnOnce(&mut Ui) -> R,
) -> DisclosureResponse<R> {
    let id = ui.make_persistent_id(id_salt);
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
        ui.ctx(),
        id,
        default_open,
    );
    let height = section_heading_height(Metrics::of(ui.ctx()));
    let font = egui::TextStyle::Body.resolve(ui.style());
    let width = ui.available_width().max(1.0);
    let galley = ui.painter().layout(
        label.to_owned(),
        font,
        Color32::PLACEHOLDER,
        (width - SECTION_DISCLOSURE_WIDTH).max(1.0),
    );
    let row_height = height.max(galley.size().y + 8.0);
    let (rect, header) = ui.allocate_exact_size(egui::vec2(width, row_height), Sense::click());
    header.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::CollapsingHeader, ui.is_enabled(), label)
    });
    if header.clicked() {
        state.toggle(ui);
    }
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact(&header);
        let color = if header.hovered() || header.has_focus() {
            ui.visuals().strong_text_color()
        } else {
            ui.visuals().text_color()
        };
        paint_disclosure_triangle(
            ui.painter(),
            egui::pos2(
                rect.left() + SECTION_DISCLOSURE_WIDTH * 0.5 - 3.0,
                rect.center().y,
            ),
            state.openness(ui.ctx()),
            visuals.fg_stroke.color.lerp_to_gamma(color, 0.5),
        );
        ui.painter().galley(
            egui::pos2(
                rect.left() + SECTION_DISCLOSURE_WIDTH,
                rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            color,
        );
        if header.has_focus() {
            ui.painter().rect_stroke(
                rect,
                4.0,
                Stroke::new(2.0, crate::selection_outline(ui.visuals())),
                egui::StrokeKind::Inside,
            );
        }
    }
    let body = state
        .show_body_unindented(ui, add_body)
        .map(|inner| inner.inner);
    DisclosureResponse { header, body }
}

/// The menu of a section header: a ghost button showing `glyph` (a ⋯ icon),
/// labelled `label`, that opens `add_contents`.
pub fn section_menu_button<'a>(
    ui: &mut Ui,
    glyph: impl Into<Glyph<'a>>,
    label: &str,
    add_contents: impl FnOnce(&mut Ui),
) -> Response {
    let edge = reset_button_edge(Metrics::of(ui.ctx()));
    let response = ghost_icon_button(ui, glyph, Vec2::splat(edge), label);
    dropdown_menu(&response, add_contents);
    response
}

/// Height of a section header row under `metrics`: 36 pt, 28 pt at compact
/// density and 44 pt on touch layouts.
pub const fn section_header_height(metrics: Metrics) -> f32 {
    if metrics.touch_layout {
        44.0
    } else if metrics.density.is_compact() {
        28.0
    } else {
        36.0
    }
}

/// Whether the header row `available` was clicked outside its `controls`,
/// which may come in any order. The click areas are added after the controls,
/// so egui would give them a click on a control they overlap; they only span
/// the gaps between controls.
fn header_background_clicked(ui: &mut Ui, available: Rect, controls: &[Rect]) -> bool {
    let mut controls: Vec<Rect> = controls.iter().copied().filter(Rect::is_positive).collect();
    controls.sort_by(|a, b| a.left().total_cmp(&b.left()));
    let (top, bottom) = controls
        .first()
        .map_or((available.top(), available.bottom()), |first| {
            (first.top(), first.bottom())
        });
    let mut left = available.left();
    let mut clicked = false;
    for (index, right) in controls
        .iter()
        .map(Rect::left)
        .chain(std::iter::once(available.right()))
        .enumerate()
    {
        if right > left {
            let rect = Rect::from_min_max(egui::pos2(left, top), egui::pos2(right, bottom));
            clicked |= ui
                .interact(
                    rect,
                    ui.id().with(("section-header", index)),
                    Sense::click(),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked();
        }
        if let Some(control) = controls.get(index) {
            left = control.right();
        }
    }
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divider_sits_between_panel_and_text() {
        for dark in [true, false] {
            let visuals = if dark {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            };
            let divider = divider_color(&visuals);
            assert_ne!(divider, visuals.panel_fill);
            assert_ne!(divider, visuals.text_color());
        }
    }

    #[test]
    fn reset_shows_only_with_edits() {
        egui::__run_test_ui(|ui| {
            assert!(section_reset_button(ui, false, "Reset").is_none());
            assert!(section_reset_button(ui, true, "Reset").is_some());
        });
    }

    #[test]
    fn disclosure_row_toggles_its_body() {
        let ctx = egui::Context::default();
        ctx.all_styles_mut(|style| style.animation_time = 0.0);
        let shown = std::cell::Cell::new(false);
        let mut show = |ui: &mut Ui| {
            let response = disclosure(ui, "details", "Texture details", false, |_| ());
            shown.set(response.body.is_some());
            response.header.rect
        };
        let events = crate::test_support::click(&ctx, &mut show, |rect| rect.center());
        crate::test_support::run_frame(&ctx, Vec::new(), &mut show);
        assert!(shown.get());
        let info = crate::test_support::last_widget_info(&events).expect("the row reports itself");
        assert_eq!(info.typ, egui::WidgetType::CollapsingHeader);
        assert_eq!(info.label.as_deref(), Some("Texture details"));
    }

    #[test]
    fn header_background_click_folds_but_control_clicks_do_not() {
        let ctx = egui::Context::default();
        let control = std::cell::Cell::new(Rect::NOTHING);
        let folded = std::cell::Cell::new(false);
        let mut show = |ui: &mut Ui| {
            let row = section_header_row(ui, "Light", true, |ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), Sense::click());
                control.set(rect);
                vec![rect]
            });
            folded.set(folded.get() || row.background_clicked);
            row.title.rect.union(control.get())
        };
        crate::test_support::click(&ctx, &mut show, |_| control.get().center());
        assert!(!folded.get());
        crate::test_support::click(&ctx, &mut show, |rect| {
            egui::pos2(
                (rect.center().x + control.get().left()) * 0.5,
                control.get().center().y,
            )
        });
        assert!(folded.get());
    }
}
