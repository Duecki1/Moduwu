use egui::{
    self, Atoms, Color32, InnerResponse, IntoAtoms, Response, RichText, Stroke, Ui, Vec2, Widget,
};

use crate::icons::{paint_icon, Glyph, Icon};
use crate::metrics::{
    control_height, Metrics, FLOATING_ACTION_EDGE, FLOATING_ACTION_MARGIN, SPACE_SM,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InteractionVisualState {
    Disabled,
    Active,
    Selected,
    Focused,
    Hovered,
    Inactive,
}

#[derive(Clone, Copy, Debug)]
pub struct InteractionVisuals {
    pub state: InteractionVisualState,
    pub fill: Color32,
    pub weak_fill: Color32,
    pub stroke: Stroke,
    pub foreground: Color32,
}

pub const fn interaction_visual_state(
    enabled: bool,
    selected: bool,
    active: bool,
    hovered: bool,
    focused: bool,
) -> InteractionVisualState {
    if !enabled {
        InteractionVisualState::Disabled
    } else if active {
        InteractionVisualState::Active
    } else if selected {
        InteractionVisualState::Selected
    } else if focused {
        InteractionVisualState::Focused
    } else if hovered {
        InteractionVisualState::Hovered
    } else {
        InteractionVisualState::Inactive
    }
}

pub fn interaction_visuals_for_flags(
    ui: &Ui,
    enabled: bool,
    selected: bool,
    active: bool,
    hovered: bool,
    focused: bool,
) -> InteractionVisuals {
    let state = interaction_visual_state(enabled, selected, active, hovered, focused);
    let visuals = ui.visuals();
    if state == InteractionVisualState::Selected {
        return InteractionVisuals {
            state,
            fill: visuals.selection.bg_fill,
            weak_fill: visuals.selection.bg_fill,
            stroke: visuals.selection.stroke,
            foreground: visuals.selection.stroke.color,
        };
    }

    let widget = match state {
        InteractionVisualState::Disabled => &visuals.widgets.noninteractive,
        InteractionVisualState::Active => &visuals.widgets.active,
        InteractionVisualState::Focused | InteractionVisualState::Hovered => {
            &visuals.widgets.hovered
        }
        InteractionVisualState::Inactive => &visuals.widgets.inactive,
        InteractionVisualState::Selected => unreachable!(),
    };
    InteractionVisuals {
        state,
        fill: widget.bg_fill,
        weak_fill: widget.weak_bg_fill,
        stroke: widget.bg_stroke,
        foreground: widget.fg_stroke.color,
    }
}

pub fn interaction_visuals(ui: &Ui, response: &Response, selected: bool) -> InteractionVisuals {
    interaction_visuals_for_flags(
        ui,
        response.enabled(),
        selected,
        response.is_pointer_button_down_on(),
        response.hovered() || response.highlighted(),
        response.has_focus(),
    )
}

/// Semantic primary action button using the active widget visuals.
pub struct PrimaryButton<'a> {
    label: Atoms<'a>,
    width: Option<f32>,
}

impl<'a> PrimaryButton<'a> {
    pub fn new(label: impl IntoAtoms<'a>) -> Self {
        Self {
            label: label.into_atoms(),
            width: None,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl Widget for PrimaryButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let button = labelled_button(ui, self.label);
        show_action_button(ui, button, ButtonKind::Primary, self.width)
    }
}

/// Size of the icon of an [`icon_text`] label, in points.
pub const BUTTON_ICON_SIZE: f32 = 16.0;
/// Space between the icon and the text of an [`icon_text`] label, in points.
const BUTTON_ICON_GAP: f32 = 6.0;
/// Space on either side of a labelled button's contents, in points.
const BUTTON_PADDING_X: f32 = 11.0;

/// A button label of `icon` at [`BUTTON_ICON_SIZE`] followed by `text`, for
/// the labelled buttons ([`primary_action_button`], [`secondary_button`],
/// [`toggle_button`]).
pub fn icon_text<'a>(icon: &'a str, text: impl Into<egui::WidgetText>) -> Atoms<'a> {
    (RichText::new(icon).size(BUTTON_ICON_SIZE), text.into()).into_atoms()
}

/// A labelled button of the control height, rounded like the other controls,
/// with the padding and icon gap of the labelled buttons. The padding applies
/// when the button is added to a `ui` whose spacing [`with_button_padding`]
/// set.
fn labelled_button<'a>(ui: &Ui, label: impl IntoAtoms<'a>) -> egui::Button<'a> {
    egui::Button::new(label)
        .gap(BUTTON_ICON_GAP)
        .min_size(egui::vec2(0.0, control_height(ui)))
}

/// Adds the widget `add` builds with the labelled buttons' side padding.
fn with_button_padding(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> Response) -> Response {
    let padding = ui.spacing().button_padding;
    ui.spacing_mut().button_padding.x = BUTTON_PADDING_X;
    let response = add(ui);
    ui.spacing_mut().button_padding = padding;
    response
}

/// The visible button is shorter than its hit area on touch layouts.
pub(crate) fn action_surface(ui: &Ui, rect: egui::Rect) -> egui::Rect {
    let metrics = Metrics::of(ui.ctx());
    let height = if metrics.touch_layout {
        32.0
    } else if metrics.density.is_compact() {
        24.0
    } else {
        28.0
    };
    egui::Rect::from_center_size(
        rect.center(),
        egui::vec2(rect.width(), rect.height().min(height)),
    )
}

/// The surface of a large action: the control height, inside a taller hit
/// area on touch layouts.
fn large_action_surface(ui: &Ui, rect: egui::Rect) -> egui::Rect {
    let height = rect.height().min(Metrics::of(ui.ctx()).control_height);
    egui::Rect::from_center_size(rect.center(), egui::vec2(rect.width(), height))
}

pub(crate) fn paint_action(
    ui: &Ui,
    background: egui::layers::ShapeIdx,
    response: &Response,
    kind: ButtonKind,
) {
    paint_action_surface(
        ui,
        background,
        response,
        kind,
        action_surface(ui, response.rect),
    );
}

/// Paints the `kind` surface of the action `response` in `rect`.
fn paint_action_surface(
    ui: &Ui,
    background: egui::layers::ShapeIdx,
    response: &Response,
    kind: ButtonKind,
    rect: egui::Rect,
) {
    if !ui.is_rect_visible(response.rect) {
        return;
    }
    let visuals = ui.visuals();
    let accent = visuals.selection.bg_fill;
    let hovered = response.enabled() && response.hovered();
    let pressed = response.enabled() && response.is_pointer_button_down_on();
    let fill = match kind {
        ButtonKind::Primary => crate::theme::PrimaryColors::of(ui.ctx()).fill(hovered, pressed),
        ButtonKind::Selected => with_alpha(accent, 90),
        ButtonKind::Secondary | ButtonKind::Ghost if pressed => visuals.widgets.active.weak_bg_fill,
        ButtonKind::Secondary | ButtonKind::Ghost if hovered => {
            visuals.widgets.hovered.weak_bg_fill
        }
        ButtonKind::Secondary => visuals.widgets.inactive.weak_bg_fill,
        ButtonKind::Ghost => Color32::TRANSPARENT,
    };
    let radius = Metrics::of(ui.ctx()).control_radius();
    let painter = ui.painter();
    painter.set(background, egui::Shape::rect_filled(rect, radius, fill));
    if response.has_focus() {
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.5, crate::selection_outline(visuals)),
            egui::StrokeKind::Inside,
        );
    }
}

pub(crate) fn show_action_button(
    ui: &mut Ui,
    button: egui::Button<'_>,
    kind: ButtonKind,
    width: Option<f32>,
) -> Response {
    let background = ui.painter().add(egui::Shape::Noop);
    let saved =
        matches!(kind, ButtonKind::Primary | ButtonKind::Selected).then(|| ui.visuals().clone());
    if let Some(saved) = &saved {
        let color = if kind == ButtonKind::Primary {
            crate::theme::PrimaryColors::of(ui.ctx()).text
        } else {
            saved.strong_text_color()
        };
        let visuals = ui.visuals_mut();
        visuals.selection.stroke.color = color;
        for state in [
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
        ] {
            state.fg_stroke.color = color;
        }
    }
    let button = button
        .frame(true)
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::NONE);
    let response = with_button_padding(ui, |ui| {
        if let Some(width) = width {
            ui.add_sized([width, control_height(ui)], button.truncate())
        } else {
            ui.add(button)
        }
    });
    if let Some(saved) = saved {
        *ui.visuals_mut() = saved;
    }
    paint_action(ui, background, &response, kind);
    response
}

pub fn full_width_button(ui: &mut Ui, label: impl Into<egui::WidgetText>) -> Response {
    toolbar_button(ui, label, ui.available_width().max(1.0))
}

/// A full-width add action: a rounded dashed outline around a plus glyph
/// (`icon`) and `label`, centred. Hovering fills it and turns the outline
/// solid. It is the one way to add an item to a list. Its height is the
/// control height plus 4 points.
pub fn dashed_button<'a>(ui: &mut Ui, icon: impl Into<Glyph<'a>>, label: &str) -> Response {
    let height = control_height(ui) + 4.0;
    dashed_button_with_height(ui, icon, label, height)
}

/// [`dashed_button`] `height` points tall, for denser lists such as a
/// card's rows.
pub fn dashed_button_with_height<'a>(
    ui: &mut Ui,
    icon: impl Into<Glyph<'a>>,
    label: &str,
    height: f32,
) -> Response {
    let icon = icon.into();
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width().max(1.0), height),
        egui::Sense::click(),
    );
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
    });
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let visuals = ui.visuals();
    let enabled = ui.is_enabled();
    let outline = visuals.panel_fill.lerp_to_gamma(
        visuals.text_color(),
        if visuals.dark_mode { 0.42 } else { 0.55 },
    );
    let corner = Metrics::of(ui.ctx())
        .control_radius()
        .min(rect.height() * 0.5);
    let painter = ui.painter();
    let hovered = enabled && response.hovered();
    let text_color = if hovered {
        painter.rect(
            rect,
            corner,
            visuals.widgets.hovered.weak_bg_fill,
            Stroke::new(1.0, outline),
            egui::StrokeKind::Inside,
        );
        visuals.strong_text_color()
    } else {
        painter.extend(egui::Shape::dashed_line(
            &rounded_outline(rect.shrink(0.5), corner),
            Stroke::new(1.0, outline),
            5.0,
            4.0,
        ));
        visuals.text_color()
    };
    let text_color = if enabled {
        text_color
    } else {
        text_color.gamma_multiply(0.5)
    };
    if response.has_focus() {
        painter.rect_stroke(
            rect.expand(1.0),
            corner + 1.0,
            visuals.selection.stroke,
            egui::StrokeKind::Outside,
        );
    }
    let font = egui::TextStyle::Button.resolve(ui.style());
    let text = painter.layout_no_wrap(label.to_owned(), font.clone(), text_color);
    let gap = SPACE_SM;
    let glyph_width = match icon {
        Glyph::Icon(_) => DASHED_ICON_SIZE,
        Glyph::Text(glyph) => {
            painter
                .layout_no_wrap(glyph.to_owned(), font.clone(), text_color)
                .size()
                .x
        }
    };
    let total = glyph_width + gap + text.size().x;
    let left = rect.center().x - total * 0.5;
    let glyph_size = match icon {
        Glyph::Icon(_) => DASHED_ICON_SIZE,
        Glyph::Text(_) => font.size,
    };
    icon.paint(
        painter,
        egui::pos2(left + glyph_width * 0.5, rect.center().y),
        glyph_size,
        text_color,
    );
    painter.galley(
        egui::pos2(
            left + glyph_width + gap,
            rect.center().y - text.size().y * 0.5,
        ),
        text,
        text_color,
    );
    response
}

/// Size of a Phosphor icon in a [`dashed_button`], in points.
const DASHED_ICON_SIZE: f32 = 14.0;

/// The outline of `rect` with corners rounded by `radius`, as points for a
/// dashed line: straight sides between quarter arcs.
fn rounded_outline(rect: egui::Rect, radius: f32) -> Vec<egui::Pos2> {
    use std::f32::consts::{FRAC_PI_2, PI};
    const ARC_STEPS: usize = 6;
    let mut points = Vec::with_capacity(4 * (ARC_STEPS + 1) + 1);
    for (center, start) in [
        (rect.left_top() + egui::vec2(radius, radius), PI),
        (rect.right_top() + egui::vec2(-radius, radius), PI * 1.5),
        (rect.right_bottom() + egui::vec2(-radius, -radius), 0.0),
        (rect.left_bottom() + egui::vec2(radius, -radius), FRAC_PI_2),
    ] {
        for step in 0..=ARC_STEPS {
            let angle = start + FRAC_PI_2 * step as f32 / ARC_STEPS as f32;
            points.push(center + radius * egui::vec2(angle.cos(), angle.sin()));
        }
    }
    points.push(points[0]);
    points
}

pub fn tab_button(ui: &mut Ui, label: &str, selected: bool, width: f32) -> Response {
    segmented_button(ui, RichText::new(label).strong(), selected, width)
}

pub fn segmented_button(
    ui: &mut Ui,
    label: impl Into<egui::WidgetText>,
    selected: bool,
    width: f32,
) -> Response {
    let button = labelled_button(ui, label.into()).selected(selected);
    let kind = if selected {
        ButtonKind::Selected
    } else {
        ButtonKind::Ghost
    };
    show_action_button(ui, button, kind, Some(width))
}

pub fn toolbar_button(ui: &mut Ui, label: impl Into<egui::WidgetText>, width: f32) -> Response {
    let button = labelled_button(ui, label.into());
    show_action_button(ui, button, ButtonKind::Secondary, Some(width))
}

/// A framed glyph button `size` wide (and at least the control height tall),
/// like a secondary button without a label.
pub fn icon_button<'a>(
    ui: &mut Ui,
    glyph: impl Into<Glyph<'a>>,
    size: Vec2,
    tooltip: &str,
) -> Response {
    glyph_button(ui, glyph.into(), size, tooltip, GlyphFrame::Framed, None)
}

/// Toggle variant of [`icon_button`]: tinted with the accent while selected.
pub fn icon_toggle_button<'a>(
    ui: &mut Ui,
    glyph: impl Into<Glyph<'a>>,
    selected: bool,
    size: Vec2,
    tooltip: &str,
) -> Response {
    glyph_button(
        ui,
        glyph.into(),
        size,
        tooltip,
        GlyphFrame::Framed,
        Some(selected),
    )
}

/// A frameless [`icon_button`] for secondary actions in dense rows, such as
/// card headers and toolbars: a neutral fill appears only on hover, press and
/// focus. Keep framed buttons for the actions a row is about.
pub fn ghost_icon_button<'a>(
    ui: &mut Ui,
    glyph: impl Into<Glyph<'a>>,
    size: Vec2,
    tooltip: &str,
) -> Response {
    glyph_button(ui, glyph.into(), size, tooltip, GlyphFrame::Ghost, None)
}

/// A frameless close button `edge` points square: a thin cross, filled only
/// on hover, press and focus. Named "Close" for assistive technology.
pub fn close_button(ui: &mut Ui, edge: f32) -> Response {
    ghost_icon_button(ui, Icon::Close, Vec2::splat(edge), "Close")
}

/// Toggle variant of [`ghost_icon_button`]: tinted with the accent while
/// selected, frameless otherwise.
pub fn ghost_icon_toggle_button<'a>(
    ui: &mut Ui,
    glyph: impl Into<Glyph<'a>>,
    selected: bool,
    size: Vec2,
    tooltip: &str,
) -> Response {
    glyph_button(
        ui,
        glyph.into(),
        size,
        tooltip,
        GlyphFrame::Ghost,
        Some(selected),
    )
}

/// Adds a framed widget whose idle frame is transparent, so it looks
/// frameless until hovered, pressed or focused.
///
/// egui's own frameless idle state (`frame_when_inactive(false)`) keeps the
/// padding that makes room for the border but draws no border, so the label
/// moves by the border width when the frame appears. A transparent frame keeps
/// its width and the label stays still.
pub(crate) fn add_with_hidden_idle_frame(
    ui: &mut Ui,
    add: impl FnOnce(&mut Ui) -> Response,
) -> Response {
    with_idle_visuals(
        ui,
        |idle| {
            idle.weak_bg_fill = Color32::TRANSPARENT;
            idle.bg_fill = Color32::TRANSPARENT;
            idle.bg_stroke.color = Color32::TRANSPARENT;
        },
        add,
    )
}

/// Adds a widget with the idle widget visuals changed by `restyle`, then
/// restores them. Unlike `ui.scope`, the widget is laid out in `ui` itself,
/// so wrapping rows still wrap it.
pub(crate) fn with_idle_visuals(
    ui: &mut Ui,
    restyle: impl FnOnce(&mut egui::style::WidgetVisuals),
    add: impl FnOnce(&mut Ui) -> Response,
) -> Response {
    let saved = ui.visuals().widgets.inactive;
    restyle(&mut ui.visuals_mut().widgets.inactive);
    let response = add(ui);
    ui.visuals_mut().widgets.inactive = saved;
    response
}

/// Whether a glyph button has a frame while idle.
#[derive(Clone, Copy, PartialEq, Eq)]
enum GlyphFrame {
    /// Filled like a secondary button.
    Framed,
    /// Filled only on hover, press, focus or selection.
    Ghost,
}

/// Opacity of the accent behind a selected frameless glyph button.
const GHOST_SELECTED_ALPHA: u8 = 80;

/// A glyph button exactly `size` wide and at least the control height tall,
/// sized so both Phosphor and application glyphs share one geometry. A Phosphor
/// icon takes half the shorter edge; a
/// font glyph is sized at 55 % of the height, as its em box has margins.
/// `selected` is `Some` for a toggle.
fn glyph_button(
    ui: &mut Ui,
    glyph: Glyph<'_>,
    size: Vec2,
    tooltip: &str,
    frame: GlyphFrame,
    selected: Option<bool>,
) -> Response {
    let size = egui::vec2(size.x, size.y.max(ui.spacing().interact_size.y));
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| match selected {
        Some(selected) => {
            egui::WidgetInfo::selected(egui::WidgetType::Button, enabled, selected, tooltip)
        }
        None => egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, tooltip),
    });
    if ui.is_rect_visible(rect) {
        let visuals = ui.visuals();
        let selected = selected.unwrap_or(false);
        let hovered = enabled && (response.hovered() || response.has_focus());
        let pressed = enabled && response.is_pointer_button_down_on();
        let neutral_selection = ui.data(|data| {
            data.get_temp::<bool>(neutral_selection_id())
                .unwrap_or(false)
        });
        let accent = visuals.selection.bg_fill;
        let (fill, stroke, color) = if selected {
            let color = visuals.strong_text_color();
            match (frame, neutral_selection) {
                (_, true) => (visuals.widgets.open.weak_bg_fill, Stroke::NONE, color),
                (GlyphFrame::Ghost, false) => (
                    with_alpha(accent, GHOST_SELECTED_ALPHA),
                    Stroke::NONE,
                    color,
                ),
                (GlyphFrame::Framed, false) => {
                    (with_alpha(accent, SELECTED_FILL_ALPHA), Stroke::NONE, color)
                }
            }
        } else if pressed {
            let widget = &visuals.widgets.active;
            (
                widget.weak_bg_fill,
                Stroke::NONE,
                visuals.strong_text_color(),
            )
        } else if hovered {
            let widget = &visuals.widgets.hovered;
            (widget.weak_bg_fill, Stroke::NONE, visuals.text_color())
        } else {
            match frame {
                GlyphFrame::Framed => (
                    visuals.widgets.inactive.weak_bg_fill,
                    Stroke::NONE,
                    visuals.text_color(),
                ),
                GlyphFrame::Ghost => (Color32::TRANSPARENT, Stroke::NONE, visuals.text_color()),
            }
        };
        let color = if enabled {
            color
        } else {
            color.gamma_multiply(0.5)
        };
        let painter = ui.painter();
        let surface = action_surface(ui, rect);
        let fill_rect = egui::Rect::from_center_size(
            surface.center(),
            surface.size().min(Vec2::splat(surface.height())),
        );
        let radius = Metrics::of(ui.ctx()).control_radius();
        painter.rect(fill_rect, radius, fill, stroke, egui::StrokeKind::Inside);
        if response.has_focus() {
            painter.rect_stroke(
                fill_rect,
                radius,
                Stroke::new(1.5, crate::selection_outline(visuals)),
                egui::StrokeKind::Inside,
            );
        }
        let glyph_size = match glyph {
            Glyph::Icon(_) => rect.width().min(rect.height()) * 0.5,
            Glyph::Text(_) => rect.height() * 0.55,
        };
        glyph.paint(painter, rect.center(), glyph_size, color);
    }
    response.on_hover_text(tooltip)
}

fn neutral_selection_id() -> egui::Id {
    egui::Id::new("moduwu-neutral-glyph-selection")
}

/// Runs `add` with selected glyph buttons filled in the neutral open fill
/// rather than tinted with the accent.
pub(crate) fn with_neutral_glyph_selection(
    ui: &mut Ui,
    add: impl FnOnce(&mut Ui) -> Response,
) -> Response {
    let id = neutral_selection_id();
    ui.data_mut(|data| data.insert_temp(id, true));
    let response = add(ui);
    ui.data_mut(|data| data.remove::<bool>(id));
    response
}

pub(crate) fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    let [r, g, b, _] = color.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(r, g, b, alpha)
}

/// Opacity of the accent filling a selected framed button.
const SELECTED_FILL_ALPHA: u8 = 70;

pub fn icon_button_enabled<'a>(
    ui: &mut Ui,
    enabled: bool,
    glyph: impl Into<Glyph<'a>>,
    size: Vec2,
    tooltip: &str,
) -> Response {
    let glyph = glyph.into();
    ui.add_enabled_ui(enabled, |ui| icon_button(ui, glyph, size, tooltip))
        .inner
}

pub fn icon_toggle_button_enabled<'a>(
    ui: &mut Ui,
    enabled: bool,
    glyph: impl Into<Glyph<'a>>,
    selected: bool,
    size: Vec2,
    tooltip: &str,
) -> Response {
    let glyph = glyph.into();
    ui.add_enabled_ui(enabled, |ui| {
        icon_toggle_button(ui, glyph, selected, size, tooltip)
    })
    .inner
}

/// How a [`labelled_icon_button`] looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    /// The screen's one main action: the accent with white text.
    Primary,
    /// Filled and outlined in the neutral control colours.
    Secondary,
    /// A secondary button that is on: tinted and outlined with the accent.
    Selected,
    /// No frame until hovered.
    Ghost,
}

/// The height a [`labelled_icon_button`] takes: its touch target on touch
/// layouts, the control height otherwise. A row that mixes it with icon
/// buttons gives them this height too, so the row keeps one height.
pub fn labelled_icon_button_height(ctx: &egui::Context) -> f32 {
    let metrics = Metrics::of(ctx);
    if metrics.touch_layout {
        48.0
    } else {
        metrics.control_height
    }
}

/// The width a [`labelled_icon_button`] with an icon and `text` takes when
/// given none, for a row that sizes buttons to match each other.
pub fn labelled_icon_button_width(ui: &Ui, text: &str) -> f32 {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER);
    (galley.size().x + BUTTON_ICON_SIZE + BUTTON_ICON_GAP + BUTTON_PADDING_X * 2.0)
        .max(labelled_icon_button_height(ui.ctx()))
}

/// A button of the control height showing an optional Phosphor `icon` at
/// [`BUTTON_ICON_SIZE`] before `text`, centred; `width` defaults to the
/// contents plus the side padding. An empty `text` makes an icon-only button.
pub fn labelled_icon_button(
    ui: &mut Ui,
    kind: ButtonKind,
    icon: Option<Icon>,
    text: &str,
    width: Option<f32>,
) -> Response {
    labelled_action(ui, kind, icon, text, width, ActionSize::Regular, text)
}

/// A [`labelled_icon_button`] whose surface is as tall as a text field (the
/// control height) instead of the shorter action surface: the main action of
/// a bottom bar on touch layouts, where it sits beside a field. It takes the
/// same hit area.
pub fn large_labelled_icon_button(
    ui: &mut Ui,
    kind: ButtonKind,
    icon: Option<Icon>,
    text: &str,
    width: Option<f32>,
) -> Response {
    labelled_action(ui, kind, icon, text, width, ActionSize::Large, text)
}

/// An icon-only [`large_labelled_icon_button`] with a square surface, named
/// `label` for accessibility and its tooltip.
pub fn large_icon_button(ui: &mut Ui, kind: ButtonKind, icon: Icon, label: &str) -> Response {
    labelled_action(ui, kind, Some(icon), "", None, ActionSize::Large, label).on_hover_text(label)
}

/// How tall the painted surface of a [`labelled_action`] is in its hit area.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ActionSize {
    /// [`action_surface`]: shorter than a field on every layout.
    Regular,
    /// [`large_action_surface`]: the control height.
    Large,
}

/// A labelled button showing `text` (possibly empty) named `name`.
fn labelled_action(
    ui: &mut Ui,
    kind: ButtonKind,
    icon: Option<Icon>,
    text: &str,
    width: Option<f32>,
    size: ActionSize,
    name: &str,
) -> Response {
    let height = labelled_icon_button_height(ui.ctx());
    let font = egui::TextStyle::Button.resolve(ui.style());
    let icon_width = match (icon.is_some(), text.is_empty()) {
        (false, _) => 0.0,
        (true, true) => BUTTON_ICON_SIZE,
        (true, false) => BUTTON_ICON_SIZE + BUTTON_ICON_GAP,
    };
    let galley = if let Some(width) = width {
        egui::WidgetText::from(text).into_galley(
            ui,
            Some(egui::TextWrapMode::Truncate),
            (width - icon_width - BUTTON_PADDING_X * 2.0).max(1.0),
            font,
        )
    } else {
        ui.painter()
            .layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER)
    };
    let content = galley.size().x + icon_width;
    let width = width
        .unwrap_or(content + BUTTON_PADDING_X * 2.0)
        .max(height);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| match kind {
        ButtonKind::Selected => {
            egui::WidgetInfo::selected(egui::WidgetType::Button, enabled, true, name)
        }
        _ => egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, name),
    });
    if ui.is_rect_visible(rect) {
        let visuals = ui.visuals();
        let text_color = match kind {
            ButtonKind::Primary => crate::theme::PrimaryColors::of(ui.ctx()).text,
            ButtonKind::Selected => visuals.strong_text_color(),
            ButtonKind::Secondary | ButtonKind::Ghost => visuals.text_color(),
        };
        let text_color = if enabled {
            text_color
        } else {
            text_color.gamma_multiply(0.5)
        };
        let painter = ui.painter();
        let background = painter.add(egui::Shape::Noop);
        let surface = match size {
            ActionSize::Regular => action_surface(ui, rect),
            // A large icon-only button is square, like the field it sits by.
            ActionSize::Large if text.is_empty() => {
                let surface = large_action_surface(ui, rect);
                egui::Rect::from_center_size(
                    surface.center(),
                    surface.size().min(Vec2::splat(surface.height())),
                )
            }
            ActionSize::Large => large_action_surface(ui, rect),
        };
        paint_action_surface(ui, background, &response, kind, surface);
        let left = rect.center().x - content * 0.5;
        if let Some(icon) = icon {
            paint_icon(
                painter,
                egui::Rect::from_min_size(
                    egui::pos2(left, rect.center().y - BUTTON_ICON_SIZE * 0.5),
                    Vec2::splat(BUTTON_ICON_SIZE),
                ),
                icon,
                text_color,
            );
        }
        painter.galley(
            egui::pos2(left + icon_width, rect.center().y - galley.size().y * 0.5),
            galley,
            text_color,
        );
    }
    response
}

pub fn primary_button<'a>(ui: &mut Ui, label: impl IntoAtoms<'a>, width: f32) -> Response {
    ui.add(PrimaryButton::new(label).width(width))
}

pub fn primary_action_button<'a>(ui: &mut Ui, label: impl IntoAtoms<'a>) -> Response {
    ui.add(PrimaryButton::new(label))
}

pub fn secondary_button<'a>(ui: &mut Ui, label: impl IntoAtoms<'a>) -> Response {
    let button = labelled_button(ui, label);
    show_action_button(ui, button, ButtonKind::Secondary, None)
}

pub fn secondary_button_enabled<'a>(
    ui: &mut Ui,
    enabled: bool,
    label: impl IntoAtoms<'a>,
) -> Response {
    ui.add_enabled_ui(enabled, |ui| secondary_button(ui, label))
        .inner
}

pub fn destructive_button(ui: &mut Ui, label: impl Into<egui::WidgetText>) -> Response {
    let color = ui.visuals().error_fg_color;
    secondary_button(ui, label.into().color(color))
}

/// A labelled button that stays on while `selected`, with an accent tint.
pub fn toggle_button<'a>(ui: &mut Ui, label: impl IntoAtoms<'a>, selected: bool) -> Response {
    let button = labelled_button(ui, label).selected(selected);
    let kind = if selected {
        ButtonKind::Selected
    } else {
        ButtonKind::Secondary
    };
    show_action_button(ui, button, kind, None)
}

pub fn navigation_row(
    ui: &mut Ui,
    label: impl Into<egui::WidgetText>,
    selected: bool,
    sense: egui::Sense,
) -> Response {
    let button = egui::Button::new(()).left_text(label.into()).sense(sense);
    navigation_button(ui, button, Some(selected))
}

/// A labelled navigation row with an icon. A category in a split view
/// supplies its selection state. A row opening a separate page shows an arrow.
pub fn navigation_link(ui: &mut Ui, icon: &str, label: &str, selected: Option<bool>) -> Response {
    let mut button =
        egui::Button::new(()).left_text((label, egui::RichText::new(icon).size(BUTTON_ICON_SIZE)));
    if selected.is_none() {
        button = button.right_text(
            egui::RichText::new(Icon::CaretRight.glyph())
                .size(BUTTON_ICON_SIZE)
                .weak(),
        );
    }
    let response = navigation_button(ui, button, selected);
    let enabled = ui.is_enabled();
    response.widget_info(|| match selected {
        Some(selected) => {
            egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, enabled, selected, label)
        }
        None => egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label),
    });
    response
}

fn navigation_button(ui: &mut Ui, button: egui::Button<'_>, selected: Option<bool>) -> Response {
    let metrics = Metrics::of(ui.ctx());
    let mut button = button.truncate().corner_radius(metrics.control_radius());
    if let Some(selected) = selected {
        button = button.selected(selected);
    }
    let height = if metrics.touch_layout {
        48.0
    } else {
        metrics.control_height
    };
    let size = [ui.available_width().max(1.0), height];
    if selected == Some(true) {
        let accent = ui.visuals().selection.bg_fill;
        let saved = ui.visuals().selection;
        ui.visuals_mut().selection.stroke = Stroke::new(1.0, ui.visuals().strong_text_color());
        let response = with_button_padding(ui, |ui| {
            ui.add_sized(
                size,
                button
                    .fill(with_alpha(accent, SELECTED_FILL_ALPHA))
                    .stroke(Stroke::NONE),
            )
        });
        ui.visuals_mut().selection = saved;
        response
    } else {
        add_with_hidden_idle_frame(ui, |ui| {
            with_button_padding(ui, |ui| ui.add_sized(size, button))
        })
    }
}

pub fn action_row<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().interact_size.y = control_height(ui);
        ui.spacing_mut().item_spacing = egui::vec2(SPACE_SM, SPACE_SM);
        add_contents(ui)
    })
}

pub fn floating_action_rect(bounds: egui::Rect) -> egui::Rect {
    let size = Vec2::splat(FLOATING_ACTION_EDGE);
    let inset = Vec2::splat(FLOATING_ACTION_MARGIN);
    egui::Rect::from_min_size(bounds.right_bottom() - inset - size, size)
}

pub fn floating_action_button<'a>(
    ui: &mut Ui,
    rect: egui::Rect,
    glyph: impl Into<Glyph<'a>>,
    tooltip: &str,
) -> Response {
    let glyph = glyph.into();
    let active = &ui.visuals().widgets.active;
    let fill = active.weak_bg_fill;
    let stroke = active.bg_stroke;
    let corner_radius = active.corner_radius;
    let icon_color = active.fg_stroke.color;
    let response = ui
        .put(
            rect,
            egui::Button::new("")
                .min_size(rect.size())
                .corner_radius(corner_radius)
                .fill(fill)
                .stroke(stroke),
        )
        .on_hover_text(tooltip);
    let size = match glyph {
        Glyph::Icon(_) => FLOATING_ACTION_EDGE * 0.4,
        Glyph::Text(_) => FLOATING_ACTION_EDGE * 0.42,
    };
    glyph.paint(ui.painter(), response.rect.center(), size, icon_color);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, response.enabled(), tooltip)
    });
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metrics::CONTROL_HEIGHT;

    #[test]
    fn disabled_interaction_state_overrides_other_flags() {
        assert_eq!(
            interaction_visual_state(false, true, true, true, true),
            InteractionVisualState::Disabled
        );
    }

    #[test]
    fn active_selected_and_focus_states_have_stable_priority() {
        assert_eq!(
            interaction_visual_state(true, true, true, true, true),
            InteractionVisualState::Active
        );
        assert_eq!(
            interaction_visual_state(true, true, false, true, true),
            InteractionVisualState::Selected
        );
        assert_eq!(
            interaction_visual_state(true, false, false, false, true),
            InteractionVisualState::Focused
        );
        assert_eq!(
            interaction_visual_state(true, false, false, true, false),
            InteractionVisualState::Hovered
        );
    }

    #[test]
    fn segmented_buttons_honor_their_assigned_width() {
        egui::__run_test_ui(|ui| {
            let width = 42.0;
            let response = segmented_button(ui, "Long segment label", false, width);
            assert_eq!(response.rect.width(), width);
            assert_eq!(response.rect.height(), CONTROL_HEIGHT);
        });
    }

    #[test]
    fn full_width_buttons_use_standard_control_height() {
        egui::__run_test_ui(|ui| {
            ui.set_width(280.0);
            let response = full_width_button(ui, "Continue");
            assert_eq!(response.rect.height(), CONTROL_HEIGHT);
            assert!((response.rect.width() - 280.0).abs() < 0.001);
        });
    }

    #[test]
    fn icon_buttons_preserve_requested_width_and_themed_minimum_height() {
        egui::__run_test_ui(|ui| {
            ui.spacing_mut().interact_size.y = CONTROL_HEIGHT;
            let size = egui::vec2(26.0, 20.0);
            let response = icon_button(ui, "×", size, "Close");
            assert_eq!(response.rect.width(), size.x);
            assert_eq!(response.rect.height(), CONTROL_HEIGHT);
        });
    }

    #[test]
    fn themed_icon_buttons_are_exactly_the_requested_width() {
        let ctx = egui::Context::default();
        crate::Design::ObsidianBlue.theme().apply(&ctx);
        ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.horizontal_wrapped(|ui| {
                let size = egui::vec2(32.0, 32.0);
                let padding = ui.spacing().button_padding;
                for response in [
                    icon_button(ui, "W", size, "Wide glyph"),
                    icon_toggle_button(ui, "W", true, size, "Wide glyph"),
                    ghost_icon_button(ui, "W", size, "Wide glyph"),
                    ghost_icon_toggle_button(ui, "W", false, size, "Wide glyph"),
                ] {
                    assert_eq!(response.rect.width(), size.x);
                }
                assert_eq!(ui.spacing().button_padding, padding);
            });
        })
        .drop_without_applying_deltas();
    }

    #[test]
    fn ghost_icon_buttons_keep_icon_button_geometry() {
        egui::__run_test_ui(|ui| {
            ui.spacing_mut().interact_size.y = CONTROL_HEIGHT;
            let size = egui::vec2(26.0, 20.0);
            let framed = icon_button(ui, "×", size, "Close").rect.size();
            let ghost = ghost_icon_button(ui, "×", size, "Close").rect.size();
            let toggle = ghost_icon_toggle_button(ui, "×", true, size, "Close")
                .rect
                .size();
            assert_eq!(ghost, framed);
            assert_eq!(toggle, framed);
        });
    }

    #[test]
    fn ghost_icon_toggles_report_their_selected_state() {
        let ctx = egui::Context::default();
        let events = crate::test_support::click(
            &ctx,
            |ui| ghost_icon_toggle_button(ui, "*", true, egui::vec2(32.0, 32.0), "Pin").rect,
            |rect| rect.center(),
        );
        let info = crate::test_support::last_widget_info(&events).expect("click is reported");
        assert_eq!(info.selected, Some(true));
    }

    #[test]
    fn frameless_controls_keep_their_label_still_on_hover() {
        use crate::test_support::label_positions_idle_and_hovered;
        let size = egui::vec2(32.0, 32.0);
        type Show<'a> = Box<dyn FnMut(&mut Ui) -> egui::Rect + 'a>;
        let cases: [(&str, Show<'_>); 6] = [
            (
                "+",
                Box::new(|ui| ghost_icon_button(ui, "+", size, "Add").rect),
            ),
            (
                "*",
                Box::new(|ui| ghost_icon_toggle_button(ui, "*", false, size, "Pin").rect),
            ),
            (
                "Library",
                Box::new(|ui| navigation_row(ui, "Library", false, egui::Sense::click()).rect),
            ),
            (
                "Rename",
                Box::new(|ui| {
                    crate::menus::menu_popup_style().apply(ui.style_mut());
                    ui.add(crate::MenuItem::new("Rename")).rect
                }),
            ),
            ("4:3", Box::new(|ui| crate::chip(ui, "4:3", false).rect)),
            (
                "Brush",
                Box::new(|ui| {
                    crate::menus::menu_popup_style().apply(ui.style_mut());
                    ui.selectable_label(false, "Brush").rect
                }),
            ),
        ];
        for (label, show) in cases {
            let (idle, hovered) = label_positions_idle_and_hovered(label, show);
            assert_eq!(idle, hovered, "{label}");
        }
    }

    #[test]
    fn frameless_controls_wrap_in_wrapping_rows() {
        egui::__run_test_ui(|ui| {
            ui.set_width(100.0);
            let rects = ui
                .horizontal_wrapped(|ui| {
                    let size = egui::vec2(32.0, 32.0);
                    [
                        ghost_icon_button(ui, "a", size, "A").rect,
                        ghost_icon_button(ui, "b", size, "B").rect,
                        ghost_icon_toggle_button(ui, "c", false, size, "C").rect,
                        crate::chip(ui, "d", false).rect,
                    ]
                })
                .inner;
            assert!(rects.iter().all(|rect| rect.right() <= 100.5), "{rects:?}");
            assert!(rects[2].top() > rects[0].top(), "{rects:?}");
        });
    }

    #[test]
    fn floating_actions_use_platform_size_and_standard_inset() {
        let bounds = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(300.0, 400.0));
        let rect = floating_action_rect(bounds);
        assert_eq!(rect.size(), egui::Vec2::splat(FLOATING_ACTION_EDGE));
        assert_eq!(
            rect.right_bottom(),
            bounds.right_bottom() - egui::Vec2::splat(FLOATING_ACTION_MARGIN)
        );
    }
}
