use egui::{
    self, Align, Color32, Frame, InnerResponse, Layout, Margin, Response, RichText, Stroke, Ui,
    Vec2,
};

use crate::forms::strong_with_help;
use crate::metrics::{
    control_height, Metrics, PANEL_TITLE_HEIGHT, PANEL_TITLE_TEXT_SIZE, SPACE_SM, SPACE_XS,
    TOOLBAR_ICON_EDGE,
};
use crate::responsive::content_margin;

pub fn toolbar_icon_size() -> Vec2 {
    Vec2::splat(TOOLBAR_ICON_EDGE)
}

/// Size of a tool rail button under the metrics in effect.
pub fn tool_rail_icon_size(ui: &Ui) -> Vec2 {
    Vec2::splat(Metrics::of(ui.ctx()).tool_rail_icon_edge)
}

pub fn prepare_toolbar(ui: &mut Ui) {
    ui.set_min_height(Metrics::of(ui.ctx()).toolbar_height);
    ui.spacing_mut().interact_size.y = control_height(ui);
    ui.spacing_mut().item_spacing = egui::vec2(SPACE_SM, SPACE_XS);
}

pub fn toolbar_row<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    let size = egui::vec2(
        ui.available_width().max(1.0),
        Metrics::of(ui.ctx()).toolbar_height,
    );
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        prepare_toolbar(ui);
        add_contents(ui)
    })
}

pub fn toolbar_title(ui: &mut Ui, title: impl Into<RichText>) -> Response {
    ui.label(title.into().strong().size(PANEL_TITLE_TEXT_SIZE))
}

pub fn panel_title(ui: &mut Ui, title: impl Into<RichText>) -> InnerResponse<Response> {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let title = ui
            .allocate_ui_with_layout(
                egui::vec2(ui.available_width().max(1.0), PANEL_TITLE_HEIGHT),
                Layout::left_to_right(Align::Center),
                |ui| ui.label(title.into().strong().size(PANEL_TITLE_TEXT_SIZE)),
            )
            .inner;
        ui.separator();
        title
    })
}

/// The frame of a window's top bar. Where the panels below it are inset
/// [`surface_frame`]s ([`Metrics::card_gap`] above 0: pointer layouts and
/// [`Metrics::tablet`]) the bar sits on the window colour, like the tool
/// rail; a phone's flat layout gives it the panel colour and a divider.
/// Framed so, the bar is [`toolbar_frame_height`] tall.
pub fn toolbar_frame(ui: &Ui) -> Frame {
    let metrics = Metrics::of(ui.ctx());
    let compact = metrics.density.is_compact();
    let inset = metrics.card_gap > 0.0;
    let (fill, stroke) = if inset {
        (ui.visuals().window_fill, Stroke::NONE)
    } else {
        (
            ui.visuals().panel_fill,
            Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color),
        )
    };
    // Pointer layouts centre 34 pt icon buttons (30 at compact density) in
    // a 48 pt bar (40 at compact density); a tablet's 48 pt touch targets
    // fill its 48 pt bar.
    Frame::new()
        .fill(fill)
        .inner_margin(Margin::symmetric(
            if compact { 10 } else { 12 },
            match (metrics.touch_layout, inset, compact) {
                (true, true, _) => 0,
                (true, false, true) => 4,
                (true, false, false) => 8,
                (false, _, true) => 5,
                (false, _, false) => 7,
            },
        ))
        .stroke(stroke)
        .corner_radius(0.0)
}

/// Height of a top bar framed by [`toolbar_frame`] beside inset surfaces:
/// 48 pt, 40 pt at compact density with a pointer, and 48 pt at every
/// density on touch, the height of its touch targets.
pub fn toolbar_frame_height(metrics: Metrics) -> f32 {
    if metrics.density.is_compact() && !metrics.touch_layout {
        40.0
    } else {
        48.0
    }
}

/// The frame of a bar that sits directly on the window colour beside inset
/// surfaces, such as a pointer layout's tool rail.
pub fn window_frame(ui: &Ui) -> Frame {
    Frame::new()
        .fill(ui.visuals().window_fill)
        .inner_margin(Margin::ZERO)
        .stroke(Stroke::NONE)
}

/// A surface inset in the window: `fill` with the surface corner radius
/// ([`Metrics::card_radius`]: 16, 12 or 20 points for comfortable, compact
/// and touch layouts) and no border. Callers set its outer margin to the
/// surface gap ([`Metrics::card_gap`]) on the sides that face other
/// surfaces or the window edge, and its inner margin to suit the content.
pub fn surface_frame(ui: &Ui, fill: Color32) -> Frame {
    Frame::new()
        .fill(fill)
        .corner_radius(Metrics::of(ui.ctx()).card_radius)
        .stroke(Stroke::NONE)
}

pub fn panel_frame(ui: &Ui) -> Frame {
    Frame::new()
        .fill(ui.visuals().panel_fill)
        .inner_margin(Margin::same(content_margin(ui)))
        .stroke(Stroke::NONE)
}

pub fn workspace_frame(ui: &Ui) -> Frame {
    Frame::new()
        .fill(ui.visuals().window_fill)
        .inner_margin(Margin::same(content_margin(ui)))
        .stroke(Stroke::NONE)
}

pub fn card_frame(ui: &Ui) -> Frame {
    let horizontal_margin = content_margin(ui) + 2;
    let vertical_margin = if Metrics::of(ui.ctx()).density.is_compact() {
        6
    } else {
        horizontal_margin
    };
    Frame::new()
        .fill(ui.visuals().faint_bg_color)
        .inner_margin(Margin::symmetric(horizontal_margin, vertical_margin))
        .corner_radius(Metrics::of(ui.ctx()).card_radius)
        .stroke(Stroke::new(
            1.0,
            ui.visuals().widgets.noninteractive.bg_stroke.color,
        ))
}

pub struct Card;

impl Card {
    pub fn frame(ui: &Ui) -> Frame {
        card_frame(ui)
    }

    pub fn show<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        content_card(ui, add_contents)
    }

    pub fn section<R>(
        ui: &mut Ui,
        title: impl Into<RichText>,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        section_card(ui, title, add_contents)
    }
}

pub fn content_card<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    let frame_width = f32::from(content_margin(ui)) * 2.0 + 6.0;
    let inner_width = (ui.available_width() - frame_width).max(1.0);
    card_frame(ui).show(ui, |ui| {
        ui.set_width(inner_width);
        ui.set_max_width(inner_width);
        add_contents(ui)
    })
}

pub fn card_header<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    let inner_width = card_header_inner_width(ui);
    card_header_frame(ui, ui.visuals().faint_bg_color).show(ui, |ui| {
        size_card_header_content(ui, inner_width);
        add_contents(ui)
    })
}

fn card_header_frame(ui: &Ui, fill: Color32) -> Frame {
    let horizontal_margin = content_margin(ui) + 2;
    let vertical_margin = if Metrics::of(ui.ctx()).density.is_compact() {
        4
    } else {
        10
    };
    Frame::new()
        .fill(fill)
        .inner_margin(Margin::symmetric(horizontal_margin, vertical_margin))
        .corner_radius(Metrics::of(ui.ctx()).card_radius)
        .stroke(Stroke::new(
            1.0,
            ui.visuals().widgets.noninteractive.bg_stroke.color,
        ))
}

fn card_header_inner_width(ui: &Ui) -> f32 {
    let frame_width = f32::from(content_margin(ui)) * 2.0 + 6.0;
    (ui.available_width() - frame_width).max(1.0)
}

fn size_card_header_content(ui: &mut Ui, inner_width: f32) {
    ui.set_width(inner_width);
    ui.set_max_width(inner_width);
}

pub fn progress_card_header<R>(
    ui: &mut Ui,
    fraction: f32,
    label: &str,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    let inner_width = card_header_inner_width(ui);
    let (track, fill) = if ui.visuals().dark_mode {
        (
            Color32::from_rgb(31, 43, 57),
            Color32::from_rgb(54, 88, 123),
        )
    } else {
        (
            Color32::from_rgb(221, 234, 247),
            Color32::from_rgb(166, 200, 231),
        )
    };
    let frame = card_header_frame(ui, track);
    let mut prepared = frame.begin(ui);
    let fill_index = ui.painter().add(egui::Shape::Noop);
    let text_index = ui.painter().add(egui::Shape::Noop);
    size_card_header_content(&mut prepared.content_ui, inner_width);
    let inner = add_contents(&mut prepared.content_ui);

    let rect = frame
        .widget_rect(prepared.content_ui.min_rect())
        .shrink(frame.stroke.width);
    let fraction = fraction.clamp(0.0, 1.0);
    if fraction > 0.0 {
        let fill_rect = egui::Rect::from_min_max(
            rect.min,
            egui::pos2(rect.left() + rect.width() * fraction, rect.bottom()),
        );
        let card_radius = frame.corner_radius.nw;
        let radius = if fraction >= 1.0 { card_radius } else { 0 };
        let corners = egui::CornerRadius {
            nw: card_radius,
            ne: radius,
            sw: card_radius,
            se: radius,
        };
        ui.painter().set(
            fill_index,
            egui::Shape::rect_filled(fill_rect, corners, fill),
        );
    }
    let text_color = ui.visuals().text_color();
    let text = ui.ctx().fonts_mut(|fonts| {
        egui::Shape::text(
            fonts,
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(12.0),
            text_color,
        )
    });
    ui.painter().set(text_index, text);
    let response = prepared.end(ui);
    InnerResponse::new(inner, response)
}

/// A flat section titled `title` ([`crate::flat_section`]): no frame, a
/// divider below.
pub fn section_card<R>(
    ui: &mut Ui,
    title: impl Into<RichText>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    crate::flat_section(ui, |ui| {
        section_heading_row(ui, |ui| {
            let size = crate::section_title_size(Metrics::of(ui.ctx()));
            ui.label(title.into().strong().size(size));
        });
        add_contents(ui)
    })
}

/// [`section_card`] whose title carries `help` in a tooltip.
pub fn section_card_with_help<R>(
    ui: &mut Ui,
    title: impl Into<RichText>,
    help: &str,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    crate::flat_section(ui, |ui| {
        section_heading_row(ui, |ui| {
            let size = crate::section_title_size(Metrics::of(ui.ctx()));
            strong_with_help(ui, title.into().size(size), help);
        });
        add_contents(ui)
    })
}

/// The heading of a group of controls without a section around it: its
/// title, strong at [`crate::section_title_size`], in a row
/// [`crate::section_heading_height`] tall. Controls follow directly below.
pub fn section_heading(ui: &mut Ui, title: impl Into<RichText>) -> Response {
    let title = title.into();
    section_heading_row(ui, |ui| {
        let size = crate::section_title_size(Metrics::of(ui.ctx()));
        ui.label(title.strong().size(size))
    })
}

/// A heading row [`crate::section_heading_height`] tall.
fn section_heading_row<R>(ui: &mut Ui, add_title: impl FnOnce(&mut Ui) -> R) -> R {
    let height = crate::section_heading_height(Metrics::of(ui.ctx()));
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), height),
        egui::Layout::left_to_right(egui::Align::Center),
        add_title,
    )
    .inner
}

pub fn section_separator(ui: &mut Ui) -> Response {
    let extra_space = (SPACE_SM - ui.spacing().item_spacing.y).max(0.0);
    ui.add_space(extra_space);
    let response = ui.separator();
    ui.add_space(extra_space);
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_title_text_is_vertically_centered() {
        egui::__run_test_ui(|ui| {
            ui.set_width(320.0);
            let row_top = ui.cursor().top();
            let title = panel_title(ui, "Edit").inner;
            let expected_center = row_top + PANEL_TITLE_HEIGHT * 0.5;
            assert!((title.rect.center().y - expected_center).abs() < 0.001);
        });
    }

    #[test]
    fn toolbar_row_centers_labels_and_actions_on_the_same_axis() {
        egui::__run_test_ui(|ui| {
            ui.set_width(320.0);
            let (label, action) = toolbar_row(ui, |ui| {
                let label = ui.strong("Section");
                let action = ui
                    .with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_sized(toolbar_icon_size(), egui::Button::new("R"))
                    })
                    .inner;
                (label.rect, action.rect)
            })
            .inner;

            assert!((label.center().y - action.center().y).abs() < 0.001);
            assert_eq!(action.size(), toolbar_icon_size());
        });
    }

    #[test]
    fn panel_and_workspace_content_share_the_same_inset() {
        egui::__run_test_ui(|ui| {
            assert_eq!(
                panel_frame(ui).inner_margin,
                workspace_frame(ui).inner_margin
            );
        });
    }

    #[cfg(not(target_os = "android"))]
    #[test]
    fn desktop_toolbar_removes_border_without_removing_padding() {
        egui::__run_test_ui(|ui| {
            let frame = toolbar_frame(ui);
            assert_eq!(frame.inner_margin.left, Metrics::DESKTOP.content_margin);
            assert_eq!(frame.inner_margin.right, Metrics::DESKTOP.content_margin);
            assert_eq!(frame.stroke, Stroke::NONE);
        });
    }
}
