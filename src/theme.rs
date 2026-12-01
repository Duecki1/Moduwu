use egui::{self, Color32, Margin, Stroke};

use crate::metrics::{Metrics, METRICS, SPACE_LG, SPACE_SM};

/// How scroll areas fade their edges where content continues beyond them:
/// the content dissolves into the background over [`SCROLL_FADE`]'s size,
/// fully at the edge, so people can tell there is more to scroll to. The
/// fade grows as the hidden content does and disappears at either end.
pub const SCROLL_FADE: egui::style::ScrollFadeStyle = egui::style::ScrollFadeStyle {
    strength: 1.0,
    size: 28.0,
};

/// A solid scroll bar beside the content, for lists that should show they
/// scroll, keeping the theme's edge fade ([`SCROLL_FADE`]).
pub fn solid_scroll_style(ui: &egui::Ui) -> egui::style::ScrollStyle {
    solid_scroll(ui.spacing().scroll.fade)
}

fn solid_scroll(fade: egui::style::ScrollFadeStyle) -> egui::style::ScrollStyle {
    egui::style::ScrollStyle {
        bar_width: 6.0,
        bar_inner_margin: 6.0,
        bar_outer_margin: 2.0,
        fade,
        ..egui::style::ScrollStyle::solid()
    }
}

/// A scroll bar drawn over the content that shows only while it scrolls, as
/// touch platforms draw theirs: it takes no gutter, so content keeps even
/// edges. Keeps the current edge fade.
pub fn overlay_scroll_style(ui: &egui::Ui) -> egui::style::ScrollStyle {
    egui::style::ScrollStyle {
        bar_width: 4.0,
        bar_outer_margin: 2.0,
        fade: ui.spacing().scroll.fade,
        ..egui::style::ScrollStyle::floating()
    }
}

/// The colours of a primary button under the installed theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PrimaryColors {
    pub(crate) fill: Color32,
    pub(crate) text: Color32,
}

impl PrimaryColors {
    /// Those of the theme last applied to `ctx`; before any, the accent
    /// with white text, as the visuals' selection colours give.
    pub(crate) fn of(ctx: &egui::Context) -> Self {
        ctx.data(|data| data.get_temp::<Self>(primary_colors_id()))
            .unwrap_or_else(|| Self {
                fill: ctx.global_style().visuals.selection.bg_fill,
                text: Color32::WHITE,
            })
    }

    fn install(self, ctx: &egui::Context) {
        ctx.data_mut(|data| data.insert_temp(primary_colors_id(), self));
    }

    /// The fill while `hovered` or `pressed`. A dark fill lightens towards
    /// its text, which still clears 4.6:1; any other fill darkens, since
    /// lightening a mid-tone accent under white text would not.
    pub(crate) fn fill(self, hovered: bool, pressed: bool) -> Color32 {
        let amount = if pressed {
            0.16
        } else if hovered {
            0.08
        } else {
            0.0
        };
        let [r, g, b, _] = self.fill.to_normalized_gamma_f32();
        let luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let toward = if luminance < 0.2 {
            self.text
        } else {
            Color32::BLACK
        };
        self.fill.lerp_to_gamma(toward, amount)
    }
}

fn primary_colors_id() -> egui::Id {
    egui::Id::new("moduwu-primary-colors")
}

/// Outline for selected photos and presets on the current surface.
pub fn selection_outline(visuals: &egui::Visuals) -> Color32 {
    let accent = visuals.selection.bg_fill;
    if visuals.dark_mode {
        accent.lerp_to_gamma(Color32::WHITE, 0.35)
    } else {
        accent
    }
}

/// Width of a selected card's outline, in points. Thinner outlines blur
/// into the card's tinted fill at fractional zoom factors.
const SELECTED_CARD_OUTLINE_WIDTH: f32 = 2.0;

/// The outline of a selected card, such as a preset or a mask: an opaque
/// [`selection_outline`] drawn inside the card's rect.
pub fn selected_card_stroke(visuals: &egui::Visuals) -> egui::Stroke {
    egui::Stroke::new(SELECTED_CARD_OUTLINE_WIDTH, selection_outline(visuals))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

impl ThemeMode {
    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// Selection fill, slider fill and focus rings.
    pub accent: Color32,
    /// The fill of a primary button. The accent where it carries white
    /// text well; neutral themes use their strong neutral, so the one
    /// primary action of a screen does not read as disabled.
    pub primary: Color32,
    /// Text and icons on [`Self::primary`], at least 4.6:1 against it in
    /// every enabled state.
    pub on_primary: Color32,
    pub accent_bright: Color32,
    pub hyperlink: Color32,
    pub border: Color32,
    pub panel: Color32,
    pub window: Color32,
    pub faint: Color32,
    pub extreme: Color32,
    pub inactive: Color32,
    pub inactive_stroke: Color32,
    pub hovered: Color32,
    pub hovered_stroke: Color32,
    pub open: Color32,
    pub open_stroke: Color32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextPalette {
    pub strong: Color32,
    pub normal: Color32,
    pub weak: Color32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub mode: ThemeMode,
    pub palette: Palette,
    text: Option<TextPalette>,
}

impl Theme {
    pub const fn new(mode: ThemeMode, palette: Palette) -> Self {
        Self {
            mode,
            palette,
            text: None,
        }
    }

    pub const fn with_text(mut self, text: TextPalette) -> Self {
        self.text = Some(text);
        self
    }

    pub const fn dark(palette: Palette) -> Self {
        Self::new(ThemeMode::Dark, palette)
    }

    pub const fn light(palette: Palette) -> Self {
        Self::new(ThemeMode::Light, palette)
    }

    /// Applies the theme with the build platform's [`METRICS`].
    pub fn apply(self, ctx: &egui::Context) {
        self.apply_with_metrics(ctx, METRICS);
    }

    /// Applies the theme with `metrics`, which Moduwu controls then use in
    /// place of the build platform's. Galleries use this to preview another
    /// platform's layout.
    pub fn apply_with_metrics(self, ctx: &egui::Context, metrics: Metrics) {
        crate::icons::install(ctx);
        metrics.install(ctx);
        let palette = self.palette;
        PrimaryColors {
            fill: palette.primary,
            text: palette.on_primary,
        }
        .install(ctx);
        let egui_theme = if self.mode.is_dark() {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        };

        let mut visuals = if self.mode.is_dark() {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };

        visuals.panel_fill = palette.panel;
        visuals.window_fill = palette.window;
        visuals.faint_bg_color = palette.faint;
        visuals.extreme_bg_color = palette.extreme;
        visuals.code_bg_color = palette.faint;
        visuals.selection.bg_fill = palette.accent;
        visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
        if let Some(text) = self.text {
            visuals.widgets.noninteractive.fg_stroke.color = text.normal;
            visuals.widgets.inactive.fg_stroke.color = text.normal;
            visuals.widgets.hovered.fg_stroke.color = text.strong;
            visuals.widgets.active.fg_stroke.color = text.strong;
            visuals.widgets.open.fg_stroke.color = text.strong;
            visuals.weak_text_color = Some(text.weak);
        }
        visuals.hyperlink_color = palette.hyperlink;
        visuals.window_stroke = Stroke::new(1.0, palette.border);
        visuals.window_corner_radius = metrics.card_radius.into();
        visuals.window_shadow = egui::epaint::Shadow {
            offset: [0, 6],
            blur: 18,
            spread: 0,
            color: Color32::from_black_alpha(if self.mode.is_dark() { 72 } else { 30 }),
        };
        visuals.popup_shadow = egui::epaint::Shadow {
            offset: [0, 4],
            blur: 14,
            spread: 0,
            color: Color32::from_black_alpha(if self.mode.is_dark() { 82 } else { 34 }),
        };
        visuals.menu_corner_radius = metrics.card_radius.into();

        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.border);
        visuals.widgets.noninteractive.corner_radius = metrics.control_radius().into();
        visuals.widgets.inactive.bg_fill = palette.inactive;
        visuals.widgets.inactive.weak_bg_fill = palette.inactive;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, palette.inactive_stroke);
        visuals.widgets.inactive.corner_radius = metrics.control_radius().into();
        visuals.widgets.hovered.bg_fill = palette.hovered;
        visuals.widgets.hovered.weak_bg_fill = palette.hovered;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, palette.hovered_stroke);
        visuals.widgets.hovered.corner_radius = metrics.control_radius().into();
        visuals.widgets.active.bg_fill = palette.open;
        visuals.widgets.active.weak_bg_fill = palette.open;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, palette.accent_bright);
        visuals.widgets.active.corner_radius = metrics.control_radius().into();
        visuals.widgets.open.bg_fill = palette.open;
        visuals.widgets.open.weak_bg_fill = palette.open;
        visuals.widgets.open.bg_stroke = Stroke::new(1.0, palette.open_stroke);
        visuals.widgets.open.corner_radius = metrics.control_radius().into();
        visuals.interact_cursor = Some(egui::CursorIcon::PointingHand);

        // Body and caption text: 15 and 12 points on touch layouts, 12 and
        // 11 at compact pointer density, 13 and 11 otherwise. Buttons keep
        // 13 points, so short controls fit at every size.
        let (body_size, caption_size) = if metrics.touch_layout {
            (15.0, 12.0)
        } else if metrics.density.is_compact() {
            (12.0, 11.0)
        } else {
            (13.0, 11.0)
        };
        let mut style = (*ctx.style_of(egui_theme)).clone();
        style.visuals = visuals;
        #[cfg(all(target_os = "android", debug_assertions))]
        {
            style.debug.warn_if_rect_changes_id = false;
            style.debug.show_unaligned = false;
        }
        style
            .text_styles
            .insert(egui::TextStyle::Heading, egui::FontId::proportional(17.0));
        style
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(body_size));
        style
            .text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(13.0));
        style.text_styles.insert(
            egui::TextStyle::Small,
            egui::FontId::proportional(caption_size),
        );
        style.spacing.slider_width = 220.0;
        style.spacing.item_spacing = egui::vec2(SPACE_SM, SPACE_SM);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.interact_size.y = metrics.control_height;
        style.spacing.window_margin = Margin::same(metrics.window_margin);
        style.spacing.menu_margin = Margin::same(SPACE_SM as i8);
        style.spacing.indent = SPACE_LG;
        style.spacing.scroll = solid_scroll(SCROLL_FADE);
        style.animation_time = 0.15;
        ctx.set_style_of(egui_theme, style);
        ctx.set_theme(egui_theme);
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DARK: Palette = Palette {
        accent: Color32::from_rgb(79, 132, 185),
        primary: Color32::from_rgb(79, 132, 185),
        on_primary: Color32::WHITE,
        accent_bright: Color32::from_rgb(126, 170, 213),
        hyperlink: Color32::from_rgb(111, 162, 210),
        border: Color32::from_rgb(48, 52, 60),
        panel: Color32::from_rgb(24, 26, 31),
        window: Color32::from_rgb(18, 20, 24),
        faint: Color32::from_rgb(31, 34, 40),
        extreme: Color32::from_rgb(12, 14, 17),
        inactive: Color32::from_rgb(34, 37, 43),
        inactive_stroke: Color32::from_rgb(58, 63, 72),
        hovered: Color32::from_rgb(43, 47, 55),
        hovered_stroke: Color32::from_rgb(79, 86, 98),
        open: Color32::from_rgb(39, 43, 50),
        open_stroke: Color32::from_rgb(69, 76, 88),
    };

    #[test]
    fn applying_theme_updates_global_style_metrics() {
        let ctx = egui::Context::default();
        Theme::dark(DARK).apply(&ctx);
        let style = ctx.style_of(ctx.theme());
        assert_eq!(style.spacing.interact_size.y, METRICS.control_height);
        assert_eq!(
            style.spacing.window_margin,
            Margin::same(METRICS.window_margin)
        );
        assert_eq!(style.visuals.selection.bg_fill, DARK.accent);
        assert_eq!(style.spacing.scroll.fade, SCROLL_FADE);
    }

    #[test]
    fn explicit_metrics_size_controls_for_another_platform() {
        let ctx = egui::Context::default();
        let other = Metrics::new(!METRICS.touch_layout, crate::Density::Compact);
        Theme::dark(DARK).apply_with_metrics(&ctx, other);
        let style = ctx.style_of(ctx.theme());
        assert_eq!(style.spacing.interact_size.y, other.control_height);
        assert_eq!(Metrics::of(&ctx), other);
        ctx.run_ui(egui::RawInput::default(), |ui| {
            let response = crate::secondary_button(ui, "Button");
            assert_eq!(response.rect.height(), other.control_height);
        })
        .drop_without_applying_deltas();
    }
}
