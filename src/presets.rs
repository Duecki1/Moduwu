//! Built-in themes shared by applications using this design system.
use egui::Color32;

use crate::{Palette, TextPalette, Theme};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Design {
    #[default]
    ObsidianBlue,
    ObsidianRed,
    PlainGreyDark,
    Porcelain,
    DaylightBlue,
    PlainGreyLight,
}

impl Design {
    pub const ALL: [Self; 6] = [
        Self::ObsidianBlue,
        Self::ObsidianRed,
        Self::PlainGreyDark,
        Self::Porcelain,
        Self::DaylightBlue,
        Self::PlainGreyLight,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::ObsidianBlue => "Obsidian Blue · Dark",
            Self::ObsidianRed => "Obsidian Red · Dark",
            Self::PlainGreyDark => "Plain Grey · Dark",
            Self::Porcelain => "Porcelain · Light",
            Self::DaylightBlue => "Daylight · Light",
            Self::PlainGreyLight => "Plain Grey · Light",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::ObsidianBlue => "Deep neutral surfaces with a restrained blue accent.",
            Self::ObsidianRed => "Warm near-black surfaces with a restrained ruby accent.",
            Self::Porcelain => "Warm paper-like surfaces with a restrained coral accent.",
            Self::DaylightBlue => "Clean cool surfaces with a focused blue accent.",
            Self::PlainGreyDark | Self::PlainGreyLight => {
                "Neutral grey surfaces and accent, with no colour tint."
            }
        }
    }

    pub const fn is_dark(self) -> bool {
        matches!(
            self,
            Self::ObsidianBlue | Self::ObsidianRed | Self::PlainGreyDark
        )
    }

    pub const fn palette(self) -> Palette {
        match self {
            Self::ObsidianBlue => Palette {
                accent: Color32::from_rgb(68, 119, 171),
                primary: Color32::from_rgb(68, 119, 171),
                on_primary: Color32::WHITE,
                accent_bright: Color32::from_rgb(126, 170, 213),
                hyperlink: Color32::from_rgb(126, 170, 213),
                border: Color32::from_rgb(52, 57, 66),
                panel: Color32::from_rgb(24, 26, 31),
                window: Color32::from_rgb(18, 20, 24),
                faint: Color32::from_rgb(31, 34, 40),
                extreme: Color32::from_rgb(12, 14, 17),
                inactive: Color32::from_rgb(36, 39, 46),
                inactive_stroke: Color32::from_rgb(78, 85, 98),
                hovered: Color32::from_rgb(46, 50, 59),
                hovered_stroke: Color32::from_rgb(98, 106, 121),
                open: Color32::from_rgb(42, 46, 54),
                open_stroke: Color32::from_rgb(88, 96, 110),
            },
            Self::ObsidianRed => Palette {
                accent: Color32::from_rgb(166, 70, 86),
                primary: Color32::from_rgb(166, 70, 86),
                on_primary: Color32::WHITE,
                accent_bright: Color32::from_rgb(211, 111, 125),
                hyperlink: Color32::from_rgb(222, 125, 137),
                border: Color32::from_rgb(60, 49, 53),
                panel: Color32::from_rgb(25, 22, 24),
                window: Color32::from_rgb(18, 16, 18),
                faint: Color32::from_rgb(34, 29, 31),
                extreme: Color32::from_rgb(11, 10, 11),
                inactive: Color32::from_rgb(40, 34, 36),
                inactive_stroke: Color32::from_rgb(92, 72, 78),
                hovered: Color32::from_rgb(52, 43, 46),
                hovered_stroke: Color32::from_rgb(118, 88, 96),
                open: Color32::from_rgb(46, 38, 41),
                open_stroke: Color32::from_rgb(104, 78, 85),
            },
            // Accent text is white in dark themes, so the accent stays
            // mid-dark; a grey primary would read as disabled, so primary
            // buttons take the strong neutral with dark text.
            Self::PlainGreyDark => Palette {
                accent: Color32::from_gray(112),
                primary: Color32::from_gray(236),
                on_primary: Color32::from_gray(27),
                accent_bright: Color32::from_gray(165),
                hyperlink: Color32::from_gray(200),
                border: Color32::from_gray(56),
                panel: Color32::from_gray(27),
                window: Color32::from_gray(20),
                faint: Color32::from_gray(35),
                extreme: Color32::from_gray(13),
                inactive: Color32::from_gray(40),
                inactive_stroke: Color32::from_gray(84),
                hovered: Color32::from_gray(50),
                hovered_stroke: Color32::from_gray(104),
                open: Color32::from_gray(45),
                open_stroke: Color32::from_gray(94),
            },
            Self::Porcelain => Palette {
                accent: Color32::from_rgb(216, 46, 109),
                primary: Color32::from_rgb(216, 46, 109),
                on_primary: Color32::WHITE,
                accent_bright: Color32::from_rgb(240, 128, 168),
                hyperlink: Color32::from_rgb(176, 30, 88),
                border: Color32::from_rgb(214, 204, 208),
                panel: Color32::from_rgb(248, 245, 246),
                window: Color32::from_rgb(255, 252, 253),
                faint: Color32::from_rgb(241, 236, 238),
                extreme: Color32::from_rgb(232, 224, 227),
                inactive: Color32::from_rgb(240, 234, 236),
                inactive_stroke: Color32::from_rgb(160, 142, 150),
                hovered: Color32::from_rgb(232, 222, 226),
                hovered_stroke: Color32::from_rgb(140, 120, 129),
                open: Color32::from_rgb(226, 214, 219),
                open_stroke: Color32::from_rgb(130, 110, 119),
            },
            Self::DaylightBlue => Palette {
                accent: Color32::from_rgb(22, 112, 232),
                primary: Color32::from_rgb(22, 112, 232),
                on_primary: Color32::WHITE,
                accent_bright: Color32::from_rgb(110, 166, 240),
                hyperlink: Color32::from_rgb(18, 90, 190),
                border: Color32::from_rgb(206, 214, 225),
                panel: Color32::from_rgb(244, 247, 251),
                window: Color32::from_rgb(252, 253, 255),
                faint: Color32::from_rgb(236, 241, 247),
                extreme: Color32::from_rgb(225, 232, 241),
                inactive: Color32::from_rgb(235, 240, 247),
                inactive_stroke: Color32::from_rgb(140, 155, 176),
                hovered: Color32::from_rgb(224, 232, 242),
                hovered_stroke: Color32::from_rgb(120, 136, 160),
                open: Color32::from_rgb(216, 226, 239),
                open_stroke: Color32::from_rgb(110, 128, 152),
            },
            // Accent text is near-black in light themes, so the accent stays
            // mid-light; primary buttons take the strong neutral with white text.
            Self::PlainGreyLight => Palette {
                accent: Color32::from_gray(116),
                primary: Color32::from_gray(30),
                on_primary: Color32::WHITE,
                accent_bright: Color32::from_gray(170),
                hyperlink: Color32::from_gray(40),
                border: Color32::from_gray(208),
                panel: Color32::from_gray(242),
                window: Color32::from_gray(251),
                faint: Color32::from_gray(235),
                extreme: Color32::from_gray(226),
                inactive: Color32::from_gray(234),
                inactive_stroke: Color32::from_gray(150),
                hovered: Color32::from_gray(224),
                hovered_stroke: Color32::from_gray(130),
                open: Color32::from_gray(218),
                open_stroke: Color32::from_gray(120),
            },
        }
    }

    pub const fn text_palette(self) -> TextPalette {
        match self {
            Self::ObsidianBlue => TextPalette {
                strong: Color32::from_rgb(244, 246, 250),
                normal: Color32::from_rgb(214, 219, 227),
                weak: Color32::from_rgb(150, 157, 168),
            },
            Self::ObsidianRed => TextPalette {
                strong: Color32::from_rgb(250, 244, 246),
                normal: Color32::from_rgb(226, 214, 218),
                weak: Color32::from_rgb(166, 150, 156),
            },
            Self::PlainGreyDark => TextPalette {
                strong: Color32::from_gray(246),
                normal: Color32::from_gray(218),
                weak: Color32::from_gray(158),
            },
            Self::Porcelain => TextPalette {
                strong: Color32::from_rgb(28, 20, 24),
                normal: Color32::from_rgb(52, 42, 47),
                weak: Color32::from_rgb(104, 90, 97),
            },
            Self::DaylightBlue => TextPalette {
                strong: Color32::from_rgb(16, 24, 36),
                normal: Color32::from_rgb(38, 48, 64),
                weak: Color32::from_rgb(86, 98, 116),
            },
            Self::PlainGreyLight => TextPalette {
                strong: Color32::from_gray(20),
                normal: Color32::from_gray(44),
                weak: Color32::from_gray(98),
            },
        }
    }

    pub const fn theme(self) -> Theme {
        let palette = self.palette();
        if self.is_dark() {
            Theme::dark(palette)
        } else {
            Theme::light(palette)
        }
        .with_text(self.text_palette())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_presets_apply_their_palette_and_mode() {
        let ctx = egui::Context::default();
        for design in Design::ALL {
            design.theme().apply(&ctx);
            let style = ctx.style_of(ctx.theme());
            let palette = design.palette();
            assert_eq!(style.visuals.dark_mode, design.is_dark());
            assert_eq!(style.visuals.panel_fill, palette.panel);
            assert_eq!(style.visuals.window_fill, palette.window);
            assert_eq!(style.visuals.selection.bg_fill, palette.accent);
        }
    }

    /// WCAG contrast of two sRGB colours.
    fn contrast(a: Color32, b: Color32) -> f32 {
        let luminance = |color: Color32| {
            let [r, g, b, _] = color.to_normalized_gamma_f32();
            let linear = |c: f32| {
                if c <= 0.040_45 {
                    c / 12.92
                } else {
                    ((c + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
        };
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn primary_text_keeps_its_contrast_in_every_enabled_state() {
        let ctx = egui::Context::default();
        for design in Design::ALL {
            design.theme().apply(&ctx);
            let colors = crate::theme::PrimaryColors::of(&ctx);
            for (hovered, pressed) in [(false, false), (true, false), (true, true)] {
                let ratio = contrast(colors.fill(hovered, pressed), colors.text);
                assert!(
                    ratio >= 4.6,
                    "{design:?} hovered {hovered} pressed {pressed}: {ratio}"
                );
            }
        }
    }

    #[test]
    fn plain_grey_presets_are_neutral_in_both_modes() {
        assert!(Design::PlainGreyDark.is_dark());
        assert!(!Design::PlainGreyLight.is_dark());
        for design in [Design::PlainGreyDark, Design::PlainGreyLight] {
            let p = design.palette();
            for color in [
                p.accent,
                p.primary,
                p.on_primary,
                p.accent_bright,
                p.hyperlink,
                p.border,
                p.panel,
                p.window,
                p.faint,
                p.extreme,
                p.inactive,
                p.inactive_stroke,
                p.hovered,
                p.hovered_stroke,
                p.open,
                p.open_stroke,
            ] {
                assert!(
                    color.r() == color.g() && color.g() == color.b(),
                    "{design:?} {color:?}"
                );
            }
        }
    }
}
