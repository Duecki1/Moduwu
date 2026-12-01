/// How tightly panels, cards and sliders are packed. Control heights stay
/// with the input method ([`Metrics::touch_layout`]); density changes the
/// space around them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Density {
    /// Roomy margins, card gaps and slider rows.
    #[default]
    Comfortable,
    /// Tighter margins, card gaps, card headers, tool rails and slider rows,
    /// and single-row sliders in portrait viewports.
    Compact,
}

impl Density {
    pub const fn is_compact(self) -> bool {
        matches!(self, Self::Compact)
    }
}

/// Shared layout and control metrics for the design system.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    pub control_height: f32,
    pub toolbar_height: f32,
    pub toolbar_icon_edge: f32,
    pub tool_rail_icon_edge: f32,
    pub space_xxs: f32,
    pub space_xs: f32,
    pub space_sm: f32,
    pub space_md: f32,
    pub space_lg: f32,
    pub card_gap: f32,
    pub content_margin: i8,
    pub card_radius: f32,
    pub help_button_edge: f32,
    pub panel_title_height: f32,
    pub panel_title_text_size: f32,
    pub floating_action_edge: f32,
    pub floating_action_margin: f32,
    pub window_margin: i8,
    /// Touch-first input: finger-sized controls, menus as bottom sheets and
    /// long presses for context menus (Android).
    pub touch_layout: bool,
    pub density: Density,
}

pub const DESKTOP_CONTROL_HEIGHT: f32 = 32.0;
pub const ANDROID_CONTROL_HEIGHT: f32 = 40.0;

impl Metrics {
    pub const DESKTOP: Self = Self::new(false, Density::Comfortable);
    pub const ANDROID: Self = Self::new(true, Density::Compact);

    /// Metrics for touch or pointer input at `density`.
    pub const fn new(touch: bool, density: Density) -> Self {
        let control_height = if touch {
            ANDROID_CONTROL_HEIGHT
        } else {
            DESKTOP_CONTROL_HEIGHT
        };
        let compact = density.is_compact();
        Self {
            control_height,
            toolbar_height: control_height,
            toolbar_icon_edge: control_height,
            // Touch keeps finger-sized rail buttons at every density.
            tool_rail_icon_edge: if compact && !touch { 32.0 } else { 40.0 },
            space_xxs: 2.0,
            space_xs: 4.0,
            space_sm: 8.0,
            space_md: 12.0,
            space_lg: 16.0,
            card_gap: if touch {
                0.0
            } else if compact {
                6.0
            } else {
                8.0
            },
            content_margin: if touch {
                16
            } else if compact {
                8
            } else {
                12
            },
            card_radius: if touch {
                20.0
            } else if compact {
                12.0
            } else {
                16.0
            },
            help_button_edge: if touch { control_height } else { 28.0 },
            panel_title_height: 40.0,
            panel_title_text_size: 17.0,
            floating_action_edge: if touch { 52.0 } else { 46.0 },
            floating_action_margin: 12.0,
            window_margin: if touch { 16 } else { 12 },
            touch_layout: touch,
            density,
        }
    }

    /// Touch metrics for a roomy touch screen, such as a tablet, laid out
    /// like a pointer screen at `density`: finger-sized controls, with the
    /// pointer layouts' gaps and corner radii between surfaces and cards.
    pub const fn tablet(density: Density) -> Self {
        let pointer = Self::new(false, density);
        Self {
            card_gap: pointer.card_gap,
            card_radius: pointer.card_radius,
            ..Self::new(true, density)
        }
    }

    /// Corner radius of buttons and other interactive controls, in points.
    pub const fn control_radius(self) -> f32 {
        if self.touch_layout {
            12.0
        } else if self.density.is_compact() {
            8.0
        } else {
            10.0
        }
    }

    /// The build platform's metrics: [`Self::ANDROID`] on Android, otherwise
    /// [`Self::DESKTOP`].
    pub const fn for_build_platform() -> Self {
        if cfg!(target_os = "android") {
            Self::ANDROID
        } else {
            Self::DESKTOP
        }
    }

    /// The metrics in effect for `ctx`: those installed by
    /// [`crate::Theme::apply_with_metrics`], otherwise [`METRICS`].
    pub fn of(ctx: &egui::Context) -> Self {
        ctx.data(|data| data.get_temp::<Self>(metrics_id()))
            .unwrap_or(METRICS)
    }

    pub(crate) fn install(self, ctx: &egui::Context) {
        ctx.data_mut(|data| data.insert_temp(metrics_id(), self));
    }
}

fn metrics_id() -> egui::Id {
    egui::Id::new("moduwu-metrics")
}

/// Height of a standard control under the metrics in effect.
pub(crate) fn control_height(ui: &egui::Ui) -> f32 {
    Metrics::of(ui.ctx()).control_height
}

pub const METRICS: Metrics = Metrics::for_build_platform();
pub const CONTROL_HEIGHT: f32 = METRICS.control_height;
pub const TOOLBAR_HEIGHT: f32 = METRICS.toolbar_height;
pub const TOOLBAR_ICON_EDGE: f32 = METRICS.toolbar_icon_edge;
pub const TOOL_RAIL_ICON_EDGE: f32 = METRICS.tool_rail_icon_edge;
pub const SPACE_XXS: f32 = METRICS.space_xxs;
pub const SPACE_XS: f32 = METRICS.space_xs;
pub const SPACE_SM: f32 = METRICS.space_sm;
pub const SPACE_MD: f32 = METRICS.space_md;
pub const SPACE_LG: f32 = METRICS.space_lg;
pub const CARD_GAP: f32 = METRICS.card_gap;
pub const CONTENT_MARGIN: i8 = METRICS.content_margin;
pub const CARD_RADIUS: f32 = METRICS.card_radius;
pub const HELP_BUTTON_EDGE: f32 = METRICS.help_button_edge;
pub const PANEL_TITLE_HEIGHT: f32 = METRICS.panel_title_height;
pub const PANEL_TITLE_TEXT_SIZE: f32 = METRICS.panel_title_text_size;
pub const FLOATING_ACTION_EDGE: f32 = METRICS.floating_action_edge;
pub const FLOATING_ACTION_MARGIN: f32 = METRICS.floating_action_margin;
pub const WINDOW_MARGIN: i8 = METRICS.window_margin;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installed_metrics_override_the_build_platform() {
        let ctx = egui::Context::default();
        assert_eq!(Metrics::of(&ctx), METRICS);
        Metrics::ANDROID.install(&ctx);
        assert_eq!(Metrics::of(&ctx), Metrics::ANDROID);
    }

    #[test]
    fn platform_metrics_preserve_touch_targets() {
        assert_eq!(Metrics::ANDROID.control_height, ANDROID_CONTROL_HEIGHT);
        assert_eq!(Metrics::DESKTOP.control_height, DESKTOP_CONTROL_HEIGHT);
        const {
            assert!(Metrics::ANDROID.floating_action_edge > ANDROID_CONTROL_HEIGHT);
            assert!(Metrics::DESKTOP.floating_action_edge > DESKTOP_CONTROL_HEIGHT);
        }
    }

    #[test]
    fn density_changes_spacing_but_not_control_heights() {
        for touch in [false, true] {
            let comfortable = Metrics::new(touch, Density::Comfortable);
            let compact = Metrics::new(touch, Density::Compact);
            assert_eq!(compact.control_height, comfortable.control_height);
            assert_eq!(compact.toolbar_icon_edge, comfortable.toolbar_icon_edge);
            if touch {
                assert_eq!(compact.content_margin, comfortable.content_margin);
                assert_eq!(compact.card_gap, comfortable.card_gap);
            } else {
                assert!(compact.content_margin < comfortable.content_margin);
                assert!(compact.card_gap < comfortable.card_gap);
            }
        }
        assert!(
            Metrics::new(false, Density::Compact).tool_rail_icon_edge
                < Metrics::DESKTOP.tool_rail_icon_edge
        );
        assert_eq!(
            Metrics::new(true, Density::Compact).tool_rail_icon_edge,
            Metrics::new(true, Density::Comfortable).tool_rail_icon_edge
        );
    }
}
