//! A clickable mock of the reworked CalibRaw Develop tab described in
//! CalibRaw's `docs/rework/UI_REWORK_PLAN.md`, in its three layouts: Modern,
//! Compact and Portrait.
//!
//! This is a throwaway preview for judging the plan, not Moduwu API. The photo,
//! the icons, the buttons, the sections and the slider rows are painted here,
//! the edits only tint the painted scene, and nothing is saved. Delete this
//! file to remove it.
//!
//! Run with `cargo run --example develop_preview`. Arguments pick the starting
//! state, for example `-- portrait masks porcelain`. With
//! `DEVELOP_PREVIEW_SCREENSHOT=file.ppm` set, the window saves a screenshot of
//! itself and closes.

use std::collections::BTreeMap;
use std::f32::consts::PI;
use std::path::PathBuf;

use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, CornerRadius, FontId, Layout, Mesh, Painter, Pos2,
    Rect, Response, RichText, Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder, Vec2, Visuals,
};
use moduwu_design::{
    combo_box, dropdown_menu, paint_icon, segmented_control, Density, Design, Icon, MenuItem,
    Metrics, Palette, ScrollFade, Theme,
};

fn main() -> eframe::Result {
    let mut preview = Preview::default();
    for argument in std::env::args().skip(1) {
        preview.apply_argument(&argument);
    }
    preview.screenshot = std::env::var_os("DEVELOP_PREVIEW_SCREENSHOT").map(PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 860.0])
            .with_min_inner_size([960.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        "CalibRaw Develop preview",
        options,
        Box::new(|_| Ok(Box::new(preview))),
    )
}

/// Saves `image` as a binary PPM, which needs no image encoder.
fn save_ppm(path: &std::path::Path, image: &egui::ColorImage) -> std::io::Result<()> {
    let [width, height] = image.size;
    let mut bytes = format!("P6\n{width} {height}\n255\n").into_bytes();
    for pixel in &image.pixels {
        bytes.extend_from_slice(&[pixel.r(), pixel.g(), pixel.b()]);
    }
    std::fs::write(path, bytes)
}

/// The canvas colour around the photo, CalibRaw's dark grey backdrop.
const BACKDROP: Color32 = Color32::from_rgb(22, 23, 26);

// ---------------------------------------------------------------------------
// Layouts

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    #[default]
    Modern,
    Compact,
    Portrait,
}

impl View {
    const ALL: [(Self, &'static str); 3] = [
        (Self::Modern, "Modern"),
        (Self::Compact, "Compact"),
        (Self::Portrait, "Portrait"),
    ];

    const fn metrics(self) -> Metrics {
        match self {
            Self::Modern => Metrics::new(false, Density::Comfortable),
            Self::Compact => Metrics::new(false, Density::Compact),
            Self::Portrait => Metrics::new(true, Density::Compact),
        }
    }

    /// The plan's section 4 table, plus corner radii and gaps.
    const fn spec(self) -> Spec {
        match self {
            Self::Modern => Spec {
                top_bar: 48.0,
                rail: 64.0,
                rail_labels: true,
                panel: 320.0,
                padding: 14.0,
                row: 44.0,
                one_line: false,
                header: 36.0,
                histogram: 88.0,
                filmstrip: 84.0,
                body: 13.0,
                title: 17.0,
                thumb: 7.0,
                value_width: 56.0,
                radius: 10.0,
                surface: 16.0,
                gap: 8.0,
            },
            Self::Compact => Spec {
                top_bar: 40.0,
                rail: 44.0,
                rail_labels: false,
                panel: 284.0,
                padding: 10.0,
                row: 24.0,
                one_line: true,
                header: 28.0,
                histogram: 56.0,
                filmstrip: 62.0,
                body: 12.0,
                title: 15.0,
                thumb: 6.0,
                value_width: 46.0,
                radius: 8.0,
                surface: 12.0,
                gap: 6.0,
            },
            Self::Portrait => Spec {
                top_bar: 52.0,
                rail: 0.0,
                rail_labels: true,
                panel: 0.0,
                padding: 16.0,
                row: 48.0,
                one_line: true,
                header: 44.0,
                histogram: 0.0,
                filmstrip: 0.0,
                body: 15.0,
                title: 17.0,
                thumb: 9.0,
                value_width: 60.0,
                radius: 12.0,
                surface: 20.0,
                gap: 0.0,
            },
        }
    }
}

/// Sizes of one layout, in points.
#[derive(Clone, Copy)]
struct Spec {
    top_bar: f32,
    rail: f32,
    rail_labels: bool,
    panel: f32,
    padding: f32,
    /// Slider row pitch.
    row: f32,
    /// Label, track and value on one line.
    one_line: bool,
    header: f32,
    histogram: f32,
    filmstrip: f32,
    body: f32,
    title: f32,
    thumb: f32,
    value_width: f32,
    /// Corner radius of controls.
    radius: f32,
    /// Corner radius of surfaces: the canvas, the panel, cards and sheets.
    surface: f32,
    /// Space between surfaces.
    gap: f32,
}

impl Spec {
    const fn touch(self) -> bool {
        self.thumb > 8.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tool {
    Edit,
    Presets,
    Crop,
    Masks,
    Retouch,
    Export,
}

/// Editing tools; Export is an action in the top bar.
const RAIL: [Tool; 5] = [
    Tool::Edit,
    Tool::Presets,
    Tool::Crop,
    Tool::Masks,
    Tool::Retouch,
];

impl Tool {
    const fn label(self) -> &'static str {
        match self {
            Self::Edit => "Edit",
            Self::Presets => "Presets",
            Self::Crop => "Crop",
            Self::Masks => "Masks",
            Self::Retouch => "Retouch",
            Self::Export => "Export",
        }
    }

    const fn icon(self) -> Icon {
        match self {
            Self::Edit => Icon::Sliders,
            Self::Presets => Icon::Palette,
            Self::Crop => Icon::Crop,
            Self::Masks => Icon::Mask,
            Self::Retouch => Icon::Retouch,
            Self::Export => Icon::Export,
        }
    }
}

// ---------------------------------------------------------------------------
// Controls and their values

#[derive(Clone, Copy, PartialEq, Eq)]
enum Track {
    /// Centred on zero: fills from the centre and shows a centre mark.
    Centered,
    FromLeft,
    Temperature,
    Tint,
}

#[derive(Clone, Copy)]
struct Param {
    key: &'static str,
    label: &'static str,
    min: f32,
    max: f32,
    default: f32,
    decimals: usize,
    unit: &'static str,
    track: Track,
}

impl Param {
    #[allow(clippy::too_many_arguments)]
    const fn new(
        key: &'static str,
        label: &'static str,
        min: f32,
        max: f32,
        default: f32,
        decimals: usize,
        unit: &'static str,
        track: Track,
    ) -> Self {
        Self {
            key,
            label,
            min,
            max,
            default,
            decimals,
            unit,
            track,
        }
    }

    const fn centered(key: &'static str, label: &'static str) -> Self {
        Self::new(key, label, -100.0, 100.0, 0.0, 0, "", Track::Centered)
    }

    const fn amount(key: &'static str, label: &'static str, default: f32) -> Self {
        Self::new(key, label, 0.0, 100.0, default, 0, "", Track::FromLeft)
    }
}

const LIGHT: [Param; 6] = [
    Param::new(
        "exposure",
        "Exposure",
        -5.0,
        5.0,
        0.0,
        2,
        "",
        Track::Centered,
    ),
    Param::centered("contrast", "Contrast"),
    Param::centered("highlights", "Highlights"),
    Param::centered("shadows", "Shadows"),
    Param::centered("whites", "Whites"),
    Param::centered("blacks", "Blacks"),
];
const CURVE_REGIONS: [Param; 4] = [
    Param::centered("curve_highlights", "Highlights"),
    Param::centered("curve_lights", "Lights"),
    Param::centered("curve_darks", "Darks"),
    Param::centered("curve_shadows", "Shadows"),
];
const COLOR: [Param; 4] = [
    Param::new(
        "temperature",
        "Temperature",
        2000.0,
        12000.0,
        5500.0,
        0,
        " K",
        Track::Temperature,
    ),
    Param::new("tint", "Tint", -100.0, 100.0, 0.0, 0, "", Track::Tint),
    Param::centered("vibrance", "Vibrance"),
    Param::centered("saturation", "Saturation"),
];
const DETAIL: [Param; 3] = [
    Param::new(
        "sharpening",
        "Sharpening",
        0.0,
        150.0,
        40.0,
        0,
        "",
        Track::FromLeft,
    ),
    Param::new("radius", "Radius", 0.5, 3.0, 1.0, 1, " px", Track::FromLeft),
    Param::amount("noise", "Noise reduction", 0.0),
];
const EFFECTS: [Param; 3] = [
    Param::centered("texture", "Texture"),
    Param::centered("vignette", "Vignette"),
    Param::amount("grain", "Grain", 0.0),
];
const LENS: [Param; 2] = [
    Param::centered("distortion", "Distortion"),
    Param::amount("aberration", "Chromatic aberration", 0.0),
];
const MASK_LIGHT: [Param; 4] = [
    Param::new(
        "exposure",
        "Exposure",
        -5.0,
        5.0,
        0.0,
        2,
        "",
        Track::Centered,
    ),
    Param::centered("contrast", "Contrast"),
    Param::centered("highlights", "Highlights"),
    Param::centered("shadows", "Shadows"),
];
const MASK_COLOR: [Param; 3] = [
    Param::new(
        "temperature",
        "Temperature",
        -100.0,
        100.0,
        0.0,
        0,
        "",
        Track::Temperature,
    ),
    Param::new("tint", "Tint", -100.0, 100.0, 0.0, 0, "", Track::Tint),
    Param::centered("saturation", "Saturation"),
];
const FEATHER: [Param; 1] = [Param::new(
    "feather",
    "Feather",
    0.0,
    100.0,
    55.0,
    0,
    " %",
    Track::FromLeft,
)];
const BRUSH: [Param; 3] = [
    Param::new("size", "Size", 0.25, 25.0, 5.5, 1, " %", Track::FromLeft),
    Param::new(
        "feather",
        "Feather",
        0.0,
        100.0,
        50.0,
        0,
        " %",
        Track::FromLeft,
    ),
    Param::new(
        "opacity",
        "Opacity",
        0.0,
        100.0,
        100.0,
        0,
        " %",
        Track::FromLeft,
    ),
];
const STRAIGHTEN: [Param; 1] = [Param::new(
    "straighten",
    "Angle",
    -45.0,
    45.0,
    0.0,
    1,
    "°",
    Track::Centered,
)];
const TRANSFORM: [Param; 2] = [
    Param::centered("vertical", "Vertical"),
    Param::centered("horizontal", "Horizontal"),
];
const QUALITY: [Param; 1] = [Param::amount("quality", "Quality", 90.0)];
const AMOUNT: [Param; 1] = [Param::new(
    "amount",
    "Amount",
    0.0,
    100.0,
    100.0,
    0,
    " %",
    Track::FromLeft,
)];
const AI_COMPONENT: [Param; 1] = [Param::amount("refine", "Refine edges", 30.0)];
const RANGE_COMPONENT: [Param; 2] = [
    Param::amount("range", "Range", 40.0),
    Param::amount("smoothness", "Smoothness", 50.0),
];
const AMOUNT_RADIUS: [Param; 2] = [
    Param::amount("amount", "Amount", 50.0),
    Param::amount("radius", "Radius", 30.0),
];
const FOG: [Param; 2] = [
    Param::amount("density", "Density", 40.0),
    Param::amount("height", "Height", 50.0),
];
const MOTION: [Param; 2] = [
    Param::amount("amount", "Amount", 30.0),
    Param::new(
        "angle",
        "Angle",
        -180.0,
        180.0,
        0.0,
        0,
        "°",
        Track::Centered,
    ),
];
const VIGNETTE_EFFECT: [Param; 2] = [
    Param::centered("amount", "Amount"),
    Param::amount("midpoint", "Midpoint", 50.0),
];
const GRAIN_EFFECT: [Param; 2] = [
    Param::amount("amount", "Amount", 25.0),
    Param::amount("size", "Size", 30.0),
];
const AMOUNT_EFFECT: [Param; 1] = [Param::amount("amount", "Amount", 30.0)];

struct SectionDef {
    title: &'static str,
    /// The tab label in Portrait's second bottom bar.
    short: &'static str,
    icon: Icon,
    params: &'static [Param],
}

const EDIT: [SectionDef; 6] = [
    SectionDef {
        title: "Light",
        short: "Light",
        icon: Icon::Sun,
        params: &LIGHT,
    },
    SectionDef {
        title: "Tone curve",
        short: "Curve",
        icon: Icon::Curve,
        params: &CURVE_REGIONS,
    },
    SectionDef {
        title: "Color",
        short: "Color",
        icon: Icon::Droplet,
        params: &COLOR,
    },
    SectionDef {
        title: "Detail",
        short: "Detail",
        icon: Icon::Aperture,
        params: &DETAIL,
    },
    SectionDef {
        title: "Effects",
        short: "Effects",
        icon: Icon::Sparkle,
        params: &EFFECTS,
    },
    SectionDef {
        title: "Lens corrections",
        short: "Lens",
        icon: Icon::Lens,
        params: &LENS,
    },
];
/// A mask's adjustment, in the same sections as Edit.
const MASK_SECTIONS: [SectionDef; 2] = [
    SectionDef {
        title: "Light",
        short: "Light",
        icon: Icon::Sun,
        params: &MASK_LIGHT,
    },
    SectionDef {
        title: "Color",
        short: "Color",
        icon: Icon::Droplet,
        params: &MASK_COLOR,
    },
];
const CURVE_SECTION: usize = 1;

#[derive(Clone, Copy)]
struct SectionState {
    open: bool,
    enabled: bool,
}

impl SectionState {
    const fn new(open: bool) -> Self {
        Self {
            open,
            enabled: true,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Op {
    Add,
    Subtract,
    Intersect,
}

impl Op {
    const fn icon(self) -> Icon {
        match self {
            Self::Add => Icon::Plus,
            Self::Subtract => Icon::Minus,
            Self::Intersect => Icon::Intersect,
        }
    }

    const fn past(self) -> &'static str {
        match self {
            Self::Add => "Added",
            Self::Subtract => "Subtracted",
            Self::Intersect => "Intersected",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Region {
    Sky,
    Ground,
}

impl Region {
    fn of(kind: &str) -> Self {
        if matches!(kind, "Sky" | "Background") {
            Self::Sky
        } else {
            Self::Ground
        }
    }
}

/// One part of a mask: what it selects and how it combines with the parts
/// above it.
struct Component {
    op: Op,
    kind: &'static str,
    visible: bool,
}

impl Component {
    const fn new(op: Op, kind: &'static str) -> Self {
        Self {
            op,
            kind,
            visible: true,
        }
    }
}

/// An added effect; `id` keys its values.
struct Effect {
    id: u32,
    kind: &'static str,
    state: SectionState,
}

impl Effect {
    const fn new(id: u32, kind: &'static str) -> Self {
        Self {
            id,
            kind,
            state: SectionState::new(true),
        }
    }

    fn def(&self) -> SectionDef {
        SectionDef {
            title: self.kind,
            short: self.kind,
            icon: kind_icon(self.kind),
            params: effect_params(self.kind),
        }
    }

    fn prefix(&self) -> String {
        format!("e{}.", self.id)
    }
}

struct MockMask {
    name: &'static str,
    region: Region,
    components: Vec<Component>,
    effects: Vec<Effect>,
    visible: bool,
}

/// What a picker adds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pick {
    NewMask,
    Component,
    MaskEffect,
    PhotoEffect,
}

/// Where the desktop layouts put the list of masks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MaskPlacement {
    Column,
    #[default]
    Floating,
}

type Groups = [(&'static str, &'static [&'static str])];

const KINDS: [(&str, &[&str]); 3] = [
    (
        "Select",
        &["Subject", "Background", "Sky", "People", "Object"],
    ),
    ("Draw", &["Brush", "Linear", "Radial", "Path", "Fullscreen"]),
    ("Range", &["Color", "Luminance", "Depth"]),
];
/// CalibRaw's mask effects by category, without the legacy ones.
const EFFECT_GROUPS: [(&str, &[&str]); 5] = [
    (
        "Blur & Focus",
        &[
            "Blur",
            "Lens Blur",
            "Motion Blur",
            "Radial Blur",
            "Tilt-Shift",
            "Sharpen",
        ],
    ),
    (
        "Glow & Light",
        &["Glow", "Glowing Area", "Relight", "Neon", "Light Rays"],
    ),
    ("Stylize", &["Edge Glow", "Pixelate", "Color Fringe"]),
    ("Atmosphere", &["Fog", "Smoke"]),
    ("Film & Finish", &["Grain", "Vignette"]),
];
/// Photo-wide pickers also offer these, which change the whole photo.
const PHOTO_EFFECT_GROUPS: [(&str, &[&str]); 6] = [
    ("Photo", &["Camera match", "Film negative"]),
    EFFECT_GROUPS[0],
    EFFECT_GROUPS[1],
    EFFECT_GROUPS[2],
    EFFECT_GROUPS[3],
    EFFECT_GROUPS[4],
];
const OVERLAY_COLORS: [(&str, Color32); 5] = [
    ("Red", Color32::from_rgb(230, 60, 60)),
    ("Green", Color32::from_rgb(60, 200, 90)),
    ("Blue", Color32::from_rgb(70, 130, 255)),
    ("Yellow", Color32::from_rgb(240, 210, 60)),
    ("White", Color32::from_rgb(240, 240, 240)),
];
const ASPECTS: [(&str, Option<f32>); 6] = [
    ("Free", None),
    ("Original", Some(1.5)),
    ("1:1", Some(1.0)),
    ("4:5", Some(0.8)),
    ("3:2", Some(1.5)),
    ("16:9", Some(16.0 / 9.0)),
];
const PRESET_GROUPS: [(&str, [&str; 2]); 3] = [
    ("Everyday", ["Clean and natural", "Soft contrast"]),
    ("Landscape", ["Cool mountain shadows", "Golden hour"]),
    ("Portrait", ["Gentle skin tones", "Window light"]),
];
const INFO: [(&str, &str); 5] = [
    ("Camera", "Sony ILCE-7M4"),
    ("Lens", "FE 24-70mm F2.8 GM II"),
    ("Exposure", "f/5.6 · 1/125 s · ISO 100 · 35 mm"),
    ("Taken", "2026-03-14 16:42"),
    ("Size", "7008 × 4672"),
];

fn preset_values(index: usize) -> &'static [(&'static str, f32)] {
    match index {
        0 => &[("vibrance", 12.0), ("contrast", 6.0)],
        1 => &[("contrast", -22.0), ("highlights", -15.0)],
        2 => &[("temperature", 4700.0), ("shadows", 28.0)],
        3 => &[
            ("temperature", 7400.0),
            ("exposure", 0.2),
            ("vibrance", 18.0),
        ],
        4 => &[("saturation", -10.0), ("temperature", 6100.0)],
        _ => &[("shadows", 40.0), ("exposure", 0.15)],
    }
}

fn component_params(kind: &str) -> &'static [Param] {
    match kind {
        "Brush" | "Path" => &BRUSH,
        "Linear" | "Radial" => &FEATHER,
        "Color" | "Luminance" | "Depth" => &RANGE_COMPONENT,
        "Fullscreen" => &[],
        _ => &AI_COMPONENT,
    }
}

fn effect_params(kind: &str) -> &'static [Param] {
    match kind {
        "Fog" | "Smoke" => &FOG,
        "Glow" | "Glowing Area" | "Neon" | "Relight" | "Light Rays" | "Edge Glow" => &AMOUNT_RADIUS,
        "Motion Blur" | "Radial Blur" => &MOTION,
        "Vignette" => &VIGNETTE_EFFECT,
        "Grain" => &GRAIN_EFFECT,
        _ => &AMOUNT_EFFECT,
    }
}

/// How an effect tints the area it applies to in the painted photo.
fn effect_tint(effect: &Effect, values: &BTreeMap<String, f32>) -> Option<Color32> {
    let value = |key: &str, default: f32| {
        values
            .get(&format!("e{}.{key}", effect.id))
            .copied()
            .unwrap_or(default)
    };
    match effect.kind {
        "Fog" | "Smoke" => Some(Color32::from_white_alpha(
            (value("density", 40.0) * 1.6) as u8,
        )),
        "Glow" | "Glowing Area" | "Neon" | "Relight" | "Light Rays" | "Edge Glow" => Some(
            Color32::from_rgba_unmultiplied(255, 232, 190, (value("amount", 50.0) * 1.2) as u8),
        ),
        "Vignette" => Some(tone(value("amount", 0.0) * 1.4)),
        _ => None,
    }
}

/// White for positive `amount`, black for negative, `|amount|` as alpha.
fn tone(amount: f32) -> Color32 {
    let alpha = amount.abs().min(160.0) as u8;
    if amount > 0.0 {
        Color32::from_white_alpha(alpha)
    } else {
        Color32::from_black_alpha(alpha)
    }
}

fn kind_icon(kind: &str) -> Icon {
    match kind {
        "Subject" => Icon::Person,
        "Background" => Icon::Mountains,
        "Sky" => Icon::Cloud,
        "People" => Icon::People,
        "Object" => Icon::Cube,
        "Brush" => Icon::Brush,
        "Linear" => Icon::Gradient,
        "Radial" => Icon::Radial,
        "Path" => Icon::Pen,
        "Fullscreen" => Icon::Frame,
        "Color" => Icon::Droplet,
        "Luminance" => Icon::HalfCircle,
        "Depth" => Icon::Layers,
        "Blur" => Icon::Blur,
        "Lens Blur" => Icon::Hexagon,
        "Motion Blur" => Icon::Motion,
        "Radial Blur" => Icon::Rays,
        "Tilt-Shift" => Icon::TiltShift,
        "Sharpen" => Icon::Sharpen,
        "Glow" => Icon::Sun,
        "Glowing Area" => Icon::Glow,
        "Relight" => Icon::Bulb,
        "Neon" => Icon::Neon,
        "Light Rays" => Icon::Beams,
        "Edge Glow" => Icon::EdgeGlow,
        "Pixelate" => Icon::Pixelate,
        "Color Fringe" => Icon::Fringe,
        "Fog" => Icon::Fog,
        "Smoke" => Icon::Smoke,
        "Grain" => Icon::Grain,
        "Vignette" => Icon::Vignette,
        "Camera match" => Icon::Camera,
        "Film negative" => Icon::Film,
        _ => Icon::Sparkle,
    }
}

fn is_ai(kind: &str) -> bool {
    matches!(kind, "Sky" | "Subject" | "People" | "Object" | "Background")
}

/// Header and row heights of a mask card.
const fn card_heights(spec: Spec, compact: bool) -> (f32, f32) {
    if spec.touch() {
        (54.0, 42.0)
    } else if compact || spec.one_line {
        (40.0, 26.0)
    } else {
        (48.0, 30.0)
    }
}

fn key(prefix: &str, param: &Param) -> String {
    format!("{prefix}{}", param.key)
}

fn value_of(values: &BTreeMap<String, f32>, prefix: &str, param: &Param) -> f32 {
    values
        .get(&key(prefix, param))
        .copied()
        .unwrap_or(param.default)
}

// ---------------------------------------------------------------------------
// The preview

pub struct Preview {
    design: Design,
    view: View,
    reworked_colors: bool,
    applied: Option<(Design, View, bool)>,
    tool: Tool,
    values: BTreeMap<String, f32>,
    sections: [SectionState; 6],
    /// Effects added to the whole photo.
    photo_effects: Vec<Effect>,
    /// Portrait's Edit tab: an `EDIT` index, then the photo effects.
    category: usize,
    mask_sections: [SectionState; 2],
    /// Portrait's Masks tab: Mask, Light, Color, then the mask's effects.
    mask_tab: usize,
    histogram_open: bool,
    /// Desktop: the histogram floats over the photo instead of the panel.
    histogram_overlay: bool,
    /// Desktop: the tone curve floats over the photo instead of the panel.
    curve_overlay: bool,
    curve_channel: usize,
    clip_shadows: bool,
    clip_highlights: bool,
    compare: bool,
    info_anchor: Option<Pos2>,
    masks: Vec<MockMask>,
    mask: usize,
    /// The selected component of the selected mask.
    component: usize,
    next_effect: u32,
    pending_delete: Option<usize>,
    overlay: bool,
    overlay_color: usize,
    invert: bool,
    mask_placement: MaskPlacement,
    mask_list_collapsed: bool,
    picker: Option<(Pick, Pos2)>,
    /// How the component picker combines what it adds.
    pick_op: Op,
    portrait_menu: bool,
    action_sheet: Option<ActionSheet>,
    alignment: usize,
    color_space: usize,
    /// The phone frame of the Portrait layout, where its sheets open.
    phone: Rect,
    aspect: usize,
    retouch: usize,
    preset: Option<usize>,
    preset_group: usize,
    profile: usize,
    format: usize,
    quality: usize,
    size: usize,
    watermark: bool,
    film: usize,
    /// Where to save a screenshot of the window before closing it.
    screenshot: Option<PathBuf>,
    frames: u32,
}

impl Default for Preview {
    fn default() -> Self {
        let mut values = BTreeMap::new();
        for (key, value) in [
            ("exposure", 0.35),
            ("shadows", 22.0),
            ("vibrance", 10.0),
            ("m0.exposure", -0.4),
            ("m0.saturation", 15.0),
            ("m1.exposure", 0.3),
            ("e2.amount", 35.0),
            ("e3.amount", 18.0),
        ] {
            values.insert(key.to_owned(), value);
        }
        Self {
            design: Design::ObsidianBlue,
            view: View::default(),
            reworked_colors: true,
            applied: None,
            tool: Tool::Edit,
            values,
            sections: [
                SectionState::new(true),
                SectionState::new(false),
                SectionState::new(false),
                SectionState::new(false),
                SectionState::new(false),
                SectionState::new(false),
            ],
            photo_effects: vec![Effect::new(3, "Glow")],
            category: 0,
            mask_sections: [SectionState::new(true), SectionState::new(false)],
            mask_tab: 0,
            histogram_open: true,
            histogram_overlay: false,
            curve_overlay: false,
            curve_channel: 0,
            clip_shadows: false,
            clip_highlights: false,
            compare: false,
            info_anchor: None,
            masks: vec![
                MockMask {
                    name: "Sky",
                    region: Region::Sky,
                    components: vec![
                        Component::new(Op::Add, "Sky"),
                        Component::new(Op::Subtract, "Brush"),
                    ],
                    effects: Vec::new(),
                    visible: true,
                },
                MockMask {
                    name: "Foreground light",
                    region: Region::Ground,
                    components: vec![Component::new(Op::Add, "Radial")],
                    effects: vec![Effect::new(2, "Glow")],
                    visible: true,
                },
            ],
            mask: 0,
            component: 0,
            next_effect: 4,
            pending_delete: None,
            overlay: true,
            overlay_color: 0,
            invert: false,
            mask_placement: MaskPlacement::default(),
            mask_list_collapsed: false,
            picker: None,
            pick_op: Op::Add,
            portrait_menu: false,
            action_sheet: None,
            alignment: 0,
            color_space: 0,
            phone: Rect::NOTHING,
            aspect: 1,
            retouch: 1,
            preset: None,
            preset_group: 0,
            profile: 0,
            format: 0,
            quality: 1,
            size: 0,
            watermark: false,
            film: 3,
            screenshot: None,
            frames: 0,
        }
    }
}

impl eframe::App for Preview {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
        let Some(path) = self.screenshot.clone() else {
            return;
        };
        let ctx = ui.ctx().clone();
        self.frames += 1;
        if self.frames == 20 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        }
        let image = ctx.input(|input| {
            input.events.iter().find_map(|event| match event {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(image) = image {
            if let Err(error) = save_ppm(&path, &image) {
                eprintln!("could not save {}: {error}", path.display());
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ctx.request_repaint();
    }
}

impl Preview {
    /// Sets the starting state from a command-line word.
    fn apply_argument(&mut self, argument: &str) {
        let word = argument.to_lowercase();
        if let Some((view, _)) = View::ALL
            .into_iter()
            .find(|(_, label)| label.to_lowercase() == word)
        {
            self.view = view;
        } else if let Some(tool) = RAIL
            .into_iter()
            .chain([Tool::Export])
            .find(|tool| tool.label().to_lowercase() == word)
        {
            self.tool = tool;
        } else if let Some(design) = Design::ALL
            .into_iter()
            .find(|design| format!("{design:?}").to_lowercase() == word)
        {
            self.design = design;
        } else {
            match word.as_str() {
                "current" => self.reworked_colors = false,
                "column" => self.mask_placement = MaskPlacement::Column,
                "floating" => self.mask_placement = MaskPlacement::Floating,
                "collapsed" => self.mask_list_collapsed = true,
                "clipping" => {
                    self.clip_highlights = true;
                    self.clip_shadows = true;
                }
                "curve" => {
                    self.category = CURVE_SECTION;
                    self.sections[CURVE_SECTION].open = true;
                }
                "curve-overlay" => {
                    self.curve_overlay = true;
                    self.sections[CURVE_SECTION].open = true;
                }
                "histogram-overlay" => self.histogram_overlay = true,
                "menu" => self.portrait_menu = true,
                "preset" => self.apply_preset(1),
                "mask-menu" => self.action_sheet = Some(ActionSheet::Mask(0)),
                "light-tab" => self.mask_tab = 1,
                "add-mask" => self.picker = Some((Pick::NewMask, pos2(700.0, 140.0))),
                "add-component" => self.picker = Some((Pick::Component, pos2(660.0, 300.0))),
                "add-mask-effect" => self.picker = Some((Pick::MaskEffect, pos2(912.0, 660.0))),
                "add-photo-effect" => {
                    self.picker = Some((Pick::PhotoEffect, pos2(912.0, 700.0)));
                }
                _ => eprintln!("unknown argument: {argument}"),
            }
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        let spec = self.view.spec();
        let applied = (self.design, self.view, self.reworked_colors);
        if self.applied != Some(applied) {
            apply_theme(
                ui.ctx(),
                self.design,
                self.view.metrics(),
                self.reworked_colors,
                spec.radius,
            );
            self.applied = Some(applied);
            ui.ctx().request_repaint();
        }
        if let Some(index) = self.pending_delete.take() {
            if self.masks.len() > 1 && index < self.masks.len() {
                self.masks.remove(index);
                self.mask = self.mask.min(self.masks.len() - 1);
                self.component = 0;
                self.mask_tab = 0;
            }
        }
        let full = ui.max_rect();
        ui.painter()
            .rect_filled(full, 0.0, ui.visuals().extreme_bg_color);
        let strip_height = Metrics::of(ui.ctx()).control_height + 12.0;
        let strip = Rect::from_min_size(full.min, vec2(full.width(), strip_height));
        let app = Rect::from_min_max(pos2(full.left(), strip.bottom()), full.max);
        self.demo_strip(ui, strip);
        match self.view {
            View::Portrait => self.portrait(ui, app.shrink(12.0)),
            View::Modern | View::Compact => self.desktop(ui, app),
        }
        self.info_popover(ui.ctx());
        self.picker_popover(ui.ctx());
        if self.view == View::Portrait && self.portrait_menu {
            self.portrait_menu_sheet(ui.ctx());
        }
        if self.view == View::Portrait {
            self.portrait_action_sheet(ui.ctx());
        }
    }

    /// The preview's own controls, outside the mock.
    fn demo_strip(&mut self, ui: &mut Ui, rect: Rect) {
        child(ui, rect.shrink2(vec2(12.0, 0.0)), "demo-strip", |ui| {
            ui.horizontal_centered(|ui| {
                ui.label(RichText::new("Preview").weak());
                segmented_control(ui, &mut self.view, &View::ALL, 270.0);
                ui.add_space(8.0);
                combo_box("demo-design", self.design.label(), 190.0).show_ui(ui, |ui| {
                    for design in Design::ALL {
                        ui.selectable_value(&mut self.design, design, design.label());
                    }
                });
                ui.add_space(8.0);
                ui.label(RichText::new("Colours").weak());
                segmented_control(
                    ui,
                    &mut self.reworked_colors,
                    &[(false, "Current"), (true, "Reworked")],
                    180.0,
                );
                ui.add_space(8.0);
                ui.label(RichText::new("Mask list").weak());
                segmented_control(
                    ui,
                    &mut self.mask_placement,
                    &[
                        (MaskPlacement::Floating, "Floating"),
                        (MaskPlacement::Column, "Column"),
                    ],
                    170.0,
                );
            });
        });
    }

    fn look(&self) -> Look {
        let get = |key: &str, default: f32| self.values.get(key).copied().unwrap_or(default);
        let light = self.sections[0].enabled;
        let color = self.sections[2].enabled;
        let effects = self.sections[4].enabled;
        let l = |key: &str| if light { get(key, 0.0) } else { 0.0 };
        let c = |key: &str| if color { get(key, 0.0) } else { 0.0 };
        Look {
            exposure: l("exposure"),
            contrast: l("contrast") / 100.0,
            highlights: l("highlights") / 100.0,
            shadows: l("shadows") / 100.0,
            whites: l("whites") / 100.0,
            blacks: l("blacks") / 100.0,
            warmth: if color {
                (get("temperature", 5500.0) - 5500.0) / 6500.0
            } else {
                0.0
            },
            tint: c("tint") / 100.0,
            vibrance: c("vibrance") / 100.0,
            saturation: c("saturation") / 100.0,
            vignette: if effects {
                get("vignette", 0.0) / 100.0
            } else {
                0.0
            },
        }
    }

    fn apply_preset(&mut self, index: usize) {
        for def in &EDIT {
            for param in def.params {
                self.values.remove(param.key);
            }
        }
        for (key, value) in preset_values(index) {
            self.values.insert((*key).to_owned(), *value);
        }
        self.preset = Some(index);
    }

    fn reset_all(&mut self) {
        self.values.clear();
        self.preset = None;
    }

    // -----------------------------------------------------------------------
    // Desktop: Modern and Compact

    fn desktop(&mut self, ui: &mut Ui, rect: Rect) {
        let spec = self.view.spec();
        let visuals = ui.visuals().clone();
        let painter = ui.painter().clone();
        painter.rect_filled(rect, 0.0, visuals.window_fill);
        let top = Rect::from_min_size(rect.min, vec2(rect.width(), spec.top_bar));
        let body = Rect::from_min_max(
            pos2(rect.left() + spec.gap, top.bottom()),
            pos2(rect.right(), rect.bottom() - spec.gap),
        );
        let rail = Rect::from_min_max(pos2(body.right() - spec.rail, body.top()), body.max);
        let panel = Rect::from_min_max(
            pos2(rail.left() - spec.panel, body.top()),
            pos2(rail.left(), body.bottom()),
        );
        let masks = self.tool == Tool::Masks;
        let column_width = if masks && self.mask_placement == MaskPlacement::Column {
            if self.mask_list_collapsed {
                64.0
            } else if spec.one_line {
                212.0
            } else {
                244.0
            }
        } else {
            0.0
        };
        let column = Rect::from_min_max(
            pos2(panel.left() - spec.gap - column_width, body.top()),
            pos2(panel.left() - spec.gap, body.bottom()),
        );
        let work_right = if column_width > 0.0 {
            column.left()
        } else {
            panel.left()
        } - spec.gap;
        let work = Rect::from_min_max(body.min, pos2(work_right, body.bottom()));
        painter.rect_filled(work, spec.surface, BACKDROP);
        painter.rect_filled(panel, spec.surface, visuals.panel_fill);
        let film = Rect::from_min_max(pos2(work.left(), work.bottom() - spec.filmstrip), work.max);
        let canvas = Rect::from_min_max(work.min, pos2(work.right(), film.top()));

        self.top_bar(ui, top, spec);
        self.canvas(ui, canvas, spec);
        self.filmstrip(ui, film, spec);
        if column_width > 0.0 {
            painter.rect_filled(column, spec.surface, visuals.panel_fill);
            self.mask_list(ui, column.shrink(spec.padding.min(12.0)), spec, false);
        } else if masks {
            let width = if self.mask_list_collapsed {
                64.0
            } else {
                236.0
            };
            let height = self.mask_list_height(spec).min(canvas.height() - 24.0);
            let card = Rect::from_min_size(
                pos2(canvas.right() - 12.0 - width, canvas.top() + 12.0),
                vec2(width, height),
            );
            let shadow = egui::epaint::Shadow {
                offset: [0, 6],
                blur: 20,
                spread: 0,
                color: Color32::from_black_alpha(70),
            };
            painter.add(shadow.as_shape(card, spec.surface));
            overlay_surface(&painter, card, spec.surface, &visuals);
            self.mask_list(ui, card.shrink(10.0), spec, true);
        }
        self.panel(ui, panel, spec);
        self.rail(ui, rail, spec);
    }

    fn top_bar(&mut self, ui: &mut Ui, rect: Rect, spec: Spec) {
        let edge = if spec.one_line { 30.0 } else { 34.0 };
        child(
            ui,
            rect.shrink2(vec2(spec.gap + 4.0, 0.0)),
            "top-bar",
            |ui| {
                ui.horizontal_centered(|ui| {
                    let mut module = 1_usize;
                    let width = if spec.one_line { 160.0 } else { 190.0 };
                    segmented(ui, &mut module, &[(0, "Library"), (1, "Develop")], width);
                    ui.add_space(spec.padding + 2.0);
                    let name = ui
                        .add(
                            egui::Label::new(
                                RichText::new("DSC08062.ARW").size(spec.body).strong(),
                            )
                            .sense(Sense::click()),
                        )
                        .on_hover_text("Photo info");
                    let summary = ui
                        .add(
                            egui::Label::new(
                                RichText::new("f/5.6 · 1/125 s · ISO 100")
                                    .size(spec.body)
                                    .weak(),
                            )
                            .sense(Sense::click()),
                        )
                        .on_hover_text("Photo info");
                    if name.clicked() || summary.clicked() {
                        self.info_anchor = match self.info_anchor {
                            Some(_) => None,
                            None => Some(name.rect.left_bottom()),
                        };
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        icon_button(ui, Icon::Panel, edge, "Hide panel", false);
                        icon_button(ui, Icon::Gear, edge, "Settings", false);
                        ui.add_space(4.0);
                        if self.tool == Tool::Export {
                            button(ui, ButtonKind::Selected, Some(Icon::Export), "Export", None);
                        } else if button(
                            ui,
                            ButtonKind::Primary,
                            Some(Icon::Export),
                            "Export",
                            None,
                        )
                        .clicked()
                        {
                            self.tool = Tool::Export;
                        }
                        ui.add_space(spec.padding);
                        button(ui, ButtonKind::Ghost, None, "Fit", None).on_hover_text("Zoom");
                        let compare = if self.compare {
                            ButtonKind::Selected
                        } else {
                            ButtonKind::Secondary
                        };
                        if button(ui, compare, Some(Icon::Compare), "Compare", None)
                            .on_hover_text("Show the original (\\)")
                            .clicked()
                        {
                            self.compare = !self.compare;
                        }
                        ui.add_space(spec.padding);
                        icon_button(ui, Icon::Redo, edge, "Redo (Ctrl+Shift+Z)", false);
                        icon_button(ui, Icon::Undo, edge, "Undo (Ctrl+Z)", false);
                        ui.add_space(spec.padding);
                        ui.label(RichText::new("Saved").size(11.0).weak());
                        let (check, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                        paint_icon(
                            ui.painter(),
                            check,
                            Icon::Check,
                            ui.visuals().weak_text_color(),
                        );
                    });
                });
            },
        );
    }

    fn rail(&mut self, ui: &mut Ui, rect: Rect, spec: Spec) {
        let painter = ui.painter().clone();
        let visuals = ui.visuals().clone();
        let accent = visuals.selection.bg_fill;
        let item_height = if spec.rail_labels { 60.0 } else { 42.0 };
        let mut top = rect.top() + 4.0;
        for tool in RAIL {
            let item = Rect::from_min_size(pos2(rect.left(), top), vec2(rect.width(), item_height));
            let response = ui.interact(item, ui.id().with(("rail", tool.label())), Sense::click());
            if response.clicked() {
                self.tool = tool;
            }
            let selected = self.tool == tool;
            let pill = if spec.rail_labels {
                Rect::from_center_size(pos2(item.center().x, item.top() + 19.0), vec2(46.0, 30.0))
            } else {
                Rect::from_center_size(item.center(), vec2(34.0, 34.0))
            };
            if selected {
                painter.rect_filled(pill, pill.height() / 2.0, with_alpha(accent, 90));
            } else if response.hovered() {
                painter.rect_filled(
                    pill,
                    pill.height() / 2.0,
                    visuals.widgets.hovered.weak_bg_fill,
                );
            }
            let color = if selected {
                visuals.strong_text_color()
            } else {
                visuals.text_color()
            };
            paint_icon(
                &painter,
                Rect::from_center_size(pill.center(), Vec2::splat(18.0)),
                tool.icon(),
                color,
            );
            if spec.rail_labels {
                painter.text(
                    pos2(item.center().x, pill.bottom() + 10.0),
                    Align2::CENTER_CENTER,
                    tool.label(),
                    FontId::proportional(11.0),
                    color,
                );
            } else {
                response.on_hover_text(tool.label());
            }
            top += item_height + 2.0;
        }
    }

    fn filmstrip(&mut self, ui: &mut Ui, rect: Rect, spec: Spec) {
        let painter = ui.painter_at(rect);
        let visuals = ui.visuals().clone();
        let height = rect.height() - 20.0;
        let width = height * 1.5;
        let mut left = rect.left() + 12.0;
        for index in 0..12 {
            let thumb = Rect::from_min_size(pos2(left, rect.top() + 8.0), vec2(width, height));
            if thumb.right() > rect.right() - 10.0 {
                break;
            }
            let response = ui.interact(thumb, ui.id().with(("film", index)), Sense::click());
            if response.clicked() {
                self.film = index;
            }
            paint_scene(
                &painter.with_clip_rect(thumb),
                thumb,
                &Look::variant(index),
                16,
                Warn::default(),
            );
            if self.film != index && !response.hovered() {
                painter.rect_filled(thumb, 0.0, Color32::from_black_alpha(80));
            }
            if response.hovered() {
                let strip =
                    Rect::from_min_max(pos2(thumb.left(), thumb.bottom() - 16.0), thumb.max);
                painter.rect_filled(strip, 0.0, Color32::from_black_alpha(170));
                painter.text(
                    strip.center(),
                    Align2::CENTER_CENTER,
                    format!("DSC0806{index}.ARW"),
                    FontId::proportional(10.0),
                    Color32::WHITE,
                );
            }
            round_corners(&painter, thumb, 6.0, BACKDROP);
            if self.film == index {
                paint_selection_ring(&painter, thumb, 6.0, &visuals);
            }
            left += width + if spec.one_line { 6.0 } else { 8.0 };
        }
    }

    fn panel(&mut self, ui: &mut Ui, rect: Rect, spec: Spec) {
        let painter = ui.painter().clone();
        let visuals = ui.visuals().clone();
        let header = Rect::from_min_size(rect.min, vec2(rect.width(), spec.header + 12.0));
        let title = match self.tool {
            Tool::Masks => self.masks.get(self.mask).map_or("Masks", |mask| mask.name),
            tool => tool.label(),
        };
        painter.text(
            pos2(header.left() + spec.padding, header.center().y),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(spec.title),
            visuals.strong_text_color(),
        );
        let more = Rect::from_center_size(
            pos2(header.right() - spec.padding - 14.0, header.center().y),
            Vec2::splat(28.0),
        );
        child(ui, more, "panel-more", |ui| {
            let response = icon_button(ui, Icon::More, 28.0, "More", false);
            self.panel_menu(&response);
        });

        let footer = if self.tool == Tool::Export {
            Metrics::of(ui.ctx()).control_height + spec.padding * 2.0
        } else {
            0.0
        };
        let content = Rect::from_min_max(
            pos2(rect.left(), header.bottom()),
            pos2(rect.right(), rect.bottom() - footer - spec.surface * 0.4),
        );
        faded_child(
            ui,
            content,
            ("panel", self.tool.label()),
            visuals.panel_fill,
            |ui| {
                egui::ScrollArea::vertical()
                    .id_salt(("panel-scroll", self.tool.label()))
                    .auto_shrink([false, false])
                    .show_faded(ui, |ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::symmetric(spec.padding as i8, 2))
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 0.0;
                                self.tool_body(ui, spec, false);
                            });
                    });
            },
        );
        if footer > 0.0 {
            let rect = Rect::from_min_max(
                pos2(
                    rect.left() + spec.padding,
                    rect.bottom() - footer + spec.padding,
                ),
                pos2(rect.right() - spec.padding, rect.bottom() - spec.padding),
            );
            child(ui, rect, "export-button", |ui| {
                button(ui, ButtonKind::Primary, None, "Export…", Some(rect.width()));
            });
        }
        let _ = painter;
    }

    fn panel_menu(&mut self, response: &Response) {
        dropdown_menu(response, |ui| {
            let _ = ui.add(MenuItem::new("Copy edits"));
            let _ = ui.add(MenuItem::new("Paste edits"));
            if ui.add(MenuItem::new("Reset all")).clicked() {
                self.reset_all();
            }
            let histogram = if self.histogram_open {
                "Hide histogram"
            } else {
                "Show histogram"
            };
            if ui.add(MenuItem::new(histogram)).clicked() {
                self.histogram_open = !self.histogram_open;
            }
            let place = if self.histogram_overlay {
                "Show histogram in the panel"
            } else {
                "Show histogram over the photo"
            };
            if ui.add(MenuItem::new(place)).clicked() {
                self.histogram_overlay = !self.histogram_overlay;
                self.histogram_open = true;
            }
        });
    }

    fn info_popover(&mut self, ctx: &egui::Context) {
        let Some(anchor) = self.info_anchor else {
            return;
        };
        egui::Area::new(egui::Id::new("develop-preview-info"))
            .order(egui::Order::Foreground)
            .fixed_pos(anchor + vec2(0.0, 8.0))
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_min_width(280.0);
                    egui::Grid::new("develop-preview-info-grid")
                        .num_columns(2)
                        .spacing(vec2(16.0, 6.0))
                        .show(ui, |ui| {
                            for (label, value) in INFO {
                                ui.label(RichText::new(label).weak());
                                ui.label(value);
                                ui.end_row();
                            }
                        });
                });
            });
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.info_anchor = None;
        }
    }

    /// The picker that New mask, Add component and Add effect open: a popover
    /// of icon buttons on desktop, a full-width sheet in Portrait.
    fn picker_popover(&mut self, ctx: &egui::Context) {
        let Some((pick, anchor)) = self.picker else {
            return;
        };
        let (title, groups): (&str, &Groups) = match pick {
            Pick::NewMask => ("New mask", &KINDS),
            Pick::Component => ("Add component", &KINDS),
            Pick::MaskEffect => ("Add effect", &EFFECT_GROUPS),
            Pick::PhotoEffect => ("Add effect", &PHOTO_EFFECT_GROUPS),
        };
        let mut chosen = None;
        let mut close = ctx.input(|input| input.key_pressed(egui::Key::Escape));
        if self.view == View::Portrait {
            let (picked, dismissed) =
                phone_sheet(ctx, self.phone, "picker-sheet", 0.72, title, None, |ui| {
                    self.picker_contents(ui, pick, None, groups, 4)
                });
            match picked {
                PickerAction::Chosen(kind) => chosen = Some(kind),
                PickerAction::Close => close = true,
                PickerAction::None => {}
            }
            close |= dismissed;
        } else {
            egui::Area::new(egui::Id::new("develop-preview-picker"))
                .order(egui::Order::Foreground)
                .fixed_pos(anchor + vec2(0.0, 6.0))
                .constrain(true)
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.set_width(346.0);
                        match self.picker_contents(ui, pick, Some(title), groups, 4) {
                            PickerAction::Chosen(kind) => chosen = Some(kind),
                            PickerAction::Close => close = true,
                            PickerAction::None => {}
                        }
                    });
                });
        }
        if let Some(kind) = chosen {
            self.add_picked(pick, kind);
            close = true;
        }
        if close {
            self.picker = None;
        }
    }

    fn picker_contents(
        &mut self,
        ui: &mut Ui,
        pick: Pick,
        title: Option<&str>,
        groups: &Groups,
        columns: usize,
    ) -> PickerAction {
        let mut action = PickerAction::None;
        ui.spacing_mut().item_spacing.y = 0.0;
        // The Portrait sheet shows the title in its fixed header instead.
        if let Some(title) = title {
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).strong().size(16.0));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button(ui, Icon::Close, 30.0, "Close", false).clicked() {
                        action = PickerAction::Close;
                    }
                });
            });
            ui.add_space(10.0);
        }
        if pick == Pick::Component {
            let width = ui.available_width();
            segmented(
                ui,
                &mut self.pick_op,
                &[
                    (Op::Add, "Add"),
                    (Op::Subtract, "Subtract"),
                    (Op::Intersect, "Intersect"),
                ],
                width,
            );
        }
        for (group, kinds) in groups {
            ui.add_space(12.0);
            ui.label(RichText::new(*group).weak().size(11.0));
            ui.add_space(6.0);
            if let Some(kind) = tile_grid(ui, kinds, columns) {
                action = PickerAction::Chosen(kind);
            }
        }
        ui.add_space(4.0);
        action
    }

    fn add_picked(&mut self, pick: Pick, kind: &'static str) {
        match pick {
            Pick::NewMask => {
                self.masks.push(MockMask {
                    name: kind,
                    region: Region::of(kind),
                    components: vec![Component::new(Op::Add, kind)],
                    effects: Vec::new(),
                    visible: true,
                });
                self.mask = self.masks.len() - 1;
                self.component = 0;
                self.mask_tab = 0;
            }
            Pick::Component => {
                if let Some(mask) = self.masks.get_mut(self.mask) {
                    mask.components.push(Component::new(self.pick_op, kind));
                    self.component = mask.components.len() - 1;
                }
                self.mask_tab = 0;
            }
            Pick::MaskEffect => {
                let id = self.next_effect;
                self.next_effect += 1;
                if let Some(mask) = self.masks.get_mut(self.mask) {
                    mask.effects.push(Effect::new(id, kind));
                    self.mask_tab = 2 + mask.effects.len();
                }
            }
            Pick::PhotoEffect => {
                let id = self.next_effect;
                self.next_effect += 1;
                self.photo_effects.push(Effect::new(id, kind));
                self.category = EDIT.len() + self.photo_effects.len() - 1;
            }
        }
    }

    // -----------------------------------------------------------------------
    // The photo and what floats over it

    /// Paints the photo in `rect` with the overlays: the histogram and tone
    /// curve when they float, and in Portrait a Compare button.
    fn canvas(&mut self, ui: &mut Ui, rect: Rect, spec: Spec) {
        let portrait = spec.touch();
        let painter = ui.painter_at(rect);
        let photo = fit(rect.shrink(if portrait { 0.0 } else { 18.0 }), 1.5);
        let held_photo = ui
            .interact(photo, ui.id().with("photo"), Sense::click_and_drag())
            .is_pointer_button_down_on();
        let button = portrait.then(|| {
            let size = vec2(104.0, 34.0);
            let min = if self.tool == Tool::Masks {
                pos2(rect.right() - 12.0 - size.x, rect.top() + 12.0)
            } else {
                pos2(rect.left() + 12.0, rect.bottom() - 12.0 - size.y)
            };
            let rect = Rect::from_min_size(min, size);
            let response = ui.interact(rect, ui.id().with("compare"), Sense::click_and_drag());
            (rect, response)
        });
        let held_button = button
            .as_ref()
            .is_some_and(|(_, response)| response.is_pointer_button_down_on());
        let original = self.compare || held_photo || held_button;

        let look = if original {
            Look::default()
        } else {
            self.look()
        };
        let warn = Warn {
            shadows: self.clip_shadows && !original,
            highlights: self.clip_highlights && !original,
        };
        let photo_painter = painter.with_clip_rect(photo);
        paint_scene(&photo_painter, photo, &look, 64, warn);
        if !original {
            for (index, mask) in self.masks.iter().enumerate() {
                if !mask.visible {
                    continue;
                }
                let exposure = self
                    .values
                    .get(&format!("m{index}.exposure"))
                    .copied()
                    .unwrap_or(0.0);
                if exposure != 0.0 {
                    paint_region(&photo_painter, photo, mask.region, tone(exposure * 45.0));
                }
                for effect in mask.effects.iter().filter(|effect| effect.state.enabled) {
                    if let Some(color) = effect_tint(effect, &self.values) {
                        paint_region(&photo_painter, photo, mask.region, color);
                    }
                }
            }
            for effect in self.photo_effects.iter().filter(|e| e.state.enabled) {
                if effect.kind == "Vignette" {
                    let amount = self
                        .values
                        .get(&format!("e{}.amount", effect.id))
                        .copied()
                        .unwrap_or(0.0);
                    paint_vignette(&photo_painter, photo, amount / 100.0);
                } else if let Some(color) = effect_tint(effect, &self.values) {
                    let [r, g, b, a] = color.to_srgba_unmultiplied();
                    photo_painter.rect_filled(
                        photo,
                        0.0,
                        Color32::from_rgba_unmultiplied(r, g, b, a / 3),
                    );
                }
            }
        }

        match self.tool {
            Tool::Masks if self.overlay => {
                if let Some(mask) = self.masks.get(self.mask).filter(|mask| mask.visible) {
                    let color = with_alpha(OVERLAY_COLORS[self.overlay_color].1, 110);
                    paint_region(&photo_painter, photo, mask.region, color);
                }
            }
            Tool::Crop => paint_crop(&painter, photo, ASPECTS[self.aspect].1),
            Tool::Retouch if self.retouch > 0 => {
                let text = if portrait {
                    "Long-press the photo to set a source"
                } else {
                    "Alt-click the photo to set a source"
                };
                status_chip(&painter, photo, text);
            }
            _ => {}
        }
        if original {
            status_chip(&painter, photo, "Original");
        }

        let visuals = ui.visuals().clone();
        let margin = if portrait { 10.0 } else { 14.0 };
        // The free part of the canvas, below the histogram when it floats.
        let mut free = rect;
        if self.histogram_open && (portrait || self.histogram_overlay) {
            let size = if portrait {
                vec2(150.0, 62.0)
            } else {
                vec2(232.0, 92.0)
            };
            let histogram_rect = Rect::from_min_size(rect.min + Vec2::splat(margin), size);
            free.min.y = free.min.y.max(histogram_rect.bottom());
            let dock = (!portrait).then_some(&mut self.histogram_overlay);
            histogram(
                ui,
                histogram_rect,
                &look,
                &mut self.clip_shadows,
                &mut self.clip_highlights,
                dock,
                with_alpha(visuals.extreme_bg_color, 205),
            );
        }
        // Portrait's Compare button sits at the bottom of the canvas; the free
        // part ends above it.
        if let Some((compare, _)) = &button {
            if compare.center().y > free.center().y {
                free.max.y = free.max.y.min(compare.top() - 4.0);
            }
        }
        // The tone curve floats as CalibRaw draws it today: no background, a
        // square centred in the free part of the canvas.
        let curve_tab = portrait && self.tool == Tool::Edit && self.category == CURVE_SECTION;
        let curve_floats = !portrait && self.tool == Tool::Edit && self.curve_overlay;
        if curve_tab || curve_floats {
            let region = free.shrink(CURVE_OVERLAY_INSET);
            let edge = region
                .width()
                .min(region.height())
                .min(CURVE_OVERLAY_MAX_EDGE);
            if edge >= CURVE_OVERLAY_MIN_EDGE {
                let square = Rect::from_center_size(region.center(), Vec2::splat(edge));
                curve_over_photo(
                    &ui.painter().clone(),
                    square,
                    self.sections[CURVE_SECTION].enabled,
                    self.curve_channel,
                );
            }
        }

        if let Some((rect, response)) = button {
            let fill = if held_button {
                with_alpha(visuals.selection.bg_fill, 230)
            } else {
                Color32::from_black_alpha(if response.hovered() { 200 } else { 150 })
            };
            painter.rect_filled(rect, rect.height() / 2.0, fill);
            paint_icon(
                &painter,
                Rect::from_min_size(rect.left_center() + vec2(12.0, -8.0), Vec2::splat(16.0)),
                Icon::Compare,
                Color32::WHITE,
            );
            painter.text(
                rect.left_center() + vec2(35.0, 0.0),
                Align2::LEFT_CENTER,
                "Compare",
                FontId::proportional(13.0),
                Color32::WHITE,
            );
        }
    }

    // -----------------------------------------------------------------------
    // Tool contents, shared by the panel and the Portrait sheet

    fn tool_body(&mut self, ui: &mut Ui, spec: Spec, portrait: bool) {
        match self.tool {
            Tool::Edit => self.edit_body(ui, spec, portrait),
            Tool::Presets => self.presets_body(ui, spec, portrait),
            Tool::Crop => self.crop_body(ui, spec),
            Tool::Masks => self.masks_body(ui, spec, portrait),
            Tool::Retouch => self.retouch_body(ui, spec),
            Tool::Export => self.export_body(ui, spec, portrait),
        }
    }

    fn panel_histogram(&mut self, ui: &mut Ui, spec: Spec) {
        if !self.histogram_open || self.histogram_overlay {
            return;
        }
        let look = self.look();
        let (rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), spec.histogram), Sense::hover());
        let background = ui.visuals().extreme_bg_color;
        histogram(
            ui,
            rect,
            &look,
            &mut self.clip_shadows,
            &mut self.clip_highlights,
            Some(&mut self.histogram_overlay),
            background,
        );
        ui.add_space(spec.padding * 0.75);
    }

    fn edit_body(&mut self, ui: &mut Ui, spec: Spec, portrait: bool) {
        if portrait {
            let index = self.category;
            if index == CURVE_SECTION {
                let channel = &mut self.curve_channel;
                section_full(
                    ui,
                    spec,
                    &EDIT[index],
                    "",
                    &mut self.sections[index],
                    &mut self.values,
                    false,
                    false,
                    |ui, _| {
                        let width = ui.available_width();
                        channel_choice(ui, channel, width);
                        ui.add_space(6.0);
                    },
                );
            } else if index < EDIT.len() {
                section(
                    ui,
                    spec,
                    &EDIT[index],
                    "",
                    &mut self.sections[index],
                    &mut self.values,
                    false,
                );
            } else if let Some(effect) = self.photo_effects.get_mut(index - EDIT.len()) {
                let def = effect.def();
                let prefix = effect.prefix();
                let (id, kind) = (effect.id, effect.kind);
                let action = section_full(
                    ui,
                    spec,
                    &def,
                    &prefix,
                    &mut effect.state,
                    &mut self.values,
                    false,
                    true,
                    |_, _| {},
                );
                match action {
                    SectionAction::Remove => self.remove_effect(None, id),
                    SectionAction::Menu => {
                        self.action_sheet = Some(ActionSheet::Effect {
                            mask: None,
                            id,
                            kind,
                        });
                    }
                    SectionAction::None => {}
                }
            }
            return;
        }
        self.panel_histogram(ui, spec);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Profile").size(spec.body).weak());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let names = ["Adobe Color", "Adobe Standard", "Camera Standard"];
                combo_box("profile", names[self.profile], 160.0).show_ui(ui, |ui| {
                    for (index, name) in names.into_iter().enumerate() {
                        ui.selectable_value(&mut self.profile, index, name);
                    }
                });
            });
        });
        ui.add_space(spec.padding * 0.75);
        divider(ui);
        for (index, def) in EDIT.iter().enumerate() {
            if index == CURVE_SECTION {
                let (overlay, channel) = (&mut self.curve_overlay, &mut self.curve_channel);
                section_full(
                    ui,
                    spec,
                    def,
                    "",
                    &mut self.sections[index],
                    &mut self.values,
                    true,
                    false,
                    |ui, enabled| {
                        ui.horizontal(|ui| {
                            let width = ui.available_width() - 40.0;
                            channel_choice(ui, channel, width);
                            let (icon, tooltip) = if *overlay {
                                (Icon::Dock, "Show in the panel")
                            } else {
                                (Icon::PopOut, "Show over the photo")
                            };
                            if icon_button(ui, icon, 32.0, tooltip, *overlay).clicked() {
                                *overlay = !*overlay;
                            }
                        });
                        ui.add_space(6.0);
                        if !*overlay {
                            let height = if spec.one_line { 120.0 } else { 150.0 };
                            let (rect, _) = ui.allocate_exact_size(
                                vec2(ui.available_width(), height),
                                Sense::hover(),
                            );
                            let visuals = ui.visuals().clone();
                            curve_box(
                                ui.painter(),
                                rect,
                                &visuals,
                                enabled,
                                *channel,
                                visuals.extreme_bg_color,
                            );
                            ui.add_space(6.0);
                        }
                    },
                );
            } else {
                section(
                    ui,
                    spec,
                    def,
                    "",
                    &mut self.sections[index],
                    &mut self.values,
                    true,
                );
            }
        }
        self.effect_sections(ui, spec, None);
        ui.add_space(spec.padding * 0.75);
        let (_, row) = card_heights(spec, false);
        let add = add_row(ui, "Add effect", row + 6.0);
        if add.clicked() {
            self.picker = Some((Pick::PhotoEffect, add.rect.left_bottom()));
        }
        ui.add_space(spec.padding);
    }

    /// The added effects of the photo (`mask` is `None`) or of a mask, as
    /// removable sections.
    fn effect_sections(&mut self, ui: &mut Ui, spec: Spec, mask: Option<usize>) {
        let Self {
            photo_effects,
            masks,
            values,
            ..
        } = self;
        let effects = match mask {
            Some(index) => match masks.get_mut(index) {
                Some(mask) => &mut mask.effects,
                None => return,
            },
            None => photo_effects,
        };
        let mut remove = None;
        for (position, effect) in effects.iter_mut().enumerate() {
            let def = effect.def();
            let prefix = effect.prefix();
            if section_full(
                ui,
                spec,
                &def,
                &prefix,
                &mut effect.state,
                values,
                true,
                true,
                |_, _| {},
            ) == SectionAction::Remove
            {
                remove = Some(position);
            }
        }
        if let Some(position) = remove {
            effects.remove(position);
        }
    }

    /// The selected mask's settings. The list of masks floats over the photo
    /// (or sits in a column) on desktop and over the photo in Portrait.
    fn masks_body(&mut self, ui: &mut Ui, spec: Spec, portrait: bool) {
        if portrait {
            match self.mask_tab {
                0 => {
                    self.mask_card(ui, spec, self.mask, false);
                    ui.add_space(spec.padding * 0.75);
                    self.component_settings(ui, spec);
                    divider(ui);
                    ui.add_space(spec.padding * 0.5);
                    self.overlay_controls(ui, spec);
                    ui.add_space(spec.padding);
                }
                tab @ (1 | 2) => {
                    let prefix = format!("m{}.", self.mask);
                    section(
                        ui,
                        spec,
                        &MASK_SECTIONS[tab - 1],
                        &prefix,
                        &mut self.mask_sections[tab - 1],
                        &mut self.values,
                        false,
                    );
                }
                tab => {
                    let Self { masks, values, .. } = self;
                    let mut chosen = None;
                    if let Some(effect) = masks
                        .get_mut(self.mask)
                        .and_then(|mask| mask.effects.get_mut(tab - 3))
                    {
                        let def = effect.def();
                        let prefix = effect.prefix();
                        let action = section_full(
                            ui,
                            spec,
                            &def,
                            &prefix,
                            &mut effect.state,
                            values,
                            false,
                            true,
                            |_, _| {},
                        );
                        chosen = Some((action, effect.id, effect.kind));
                    }
                    match chosen {
                        Some((SectionAction::Remove, id, _)) => {
                            self.remove_effect(Some(self.mask), id);
                        }
                        Some((SectionAction::Menu, id, kind)) => {
                            self.action_sheet = Some(ActionSheet::Effect {
                                mask: Some(self.mask),
                                id,
                                kind,
                            });
                        }
                        _ => {}
                    }
                }
            }
            return;
        }
        self.panel_histogram(ui, spec);
        self.component_settings(ui, spec);
        divider(ui);
        let prefix = format!("m{}.", self.mask);
        for (index, def) in MASK_SECTIONS.iter().enumerate() {
            section(
                ui,
                spec,
                def,
                &prefix,
                &mut self.mask_sections[index],
                &mut self.values,
                true,
            );
        }
        self.effect_sections(ui, spec, Some(self.mask));
        ui.add_space(spec.padding * 0.75);
        let (_, row) = card_heights(spec, false);
        let add = add_row(ui, "Add effect", row + 6.0);
        if add.clicked() {
            self.picker = Some((Pick::MaskEffect, add.rect.left_bottom()));
        }
        ui.add_space(spec.padding);
    }

    fn component_settings(&mut self, ui: &mut Ui, spec: Spec) {
        let Some(mask) = self.masks.get(self.mask) else {
            return;
        };
        let index = self.component.min(mask.components.len().saturating_sub(1));
        let Some(component) = mask.components.get(index) else {
            return;
        };
        let (op, kind) = (component.op, component.kind);
        ui.horizontal(|ui| {
            ui.set_height(spec.header);
            let (icon, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
            paint_icon(ui.painter(), icon, op.icon(), ui.visuals().text_color());
            ui.label(RichText::new(kind).size(spec.body + 1.0).strong());
            ui.label(RichText::new(op.past()).size(spec.body).weak());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                switch(ui, &mut self.invert, spec);
                ui.label(RichText::new("Invert").size(spec.body));
            });
        });
        let prefix = format!("m{}c{index}.", self.mask);
        self.sliders(ui, spec, &prefix, component_params(kind));
        ui.add_space(spec.padding * 0.5);
    }

    /// The list of masks on desktop: header with New and collapse, one card
    /// per mask, then the overlay settings in one row.
    fn mask_list(&mut self, ui: &mut Ui, rect: Rect, spec: Spec, compact: bool) {
        let collapsed = self.mask_list_collapsed;
        // The floating list is translucent, so only the column fades its edges.
        let fill = if compact {
            Color32::TRANSPARENT
        } else {
            ui.visuals().panel_fill
        };
        faded_child(ui, rect, "mask-list", fill, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if collapsed {
                self.mask_thumbnails(ui);
                return;
            }
            ui.horizontal(|ui| {
                ui.set_height(32.0);
                ui.label(RichText::new("Masks").size(spec.body + 2.0).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button(ui, Icon::Collapse, 28.0, "Show thumbnails only", false)
                        .clicked()
                    {
                        self.mask_list_collapsed = true;
                    }
                    let new = button(ui, ButtonKind::Secondary, Some(Icon::Plus), "New", None)
                        .on_hover_text("New mask");
                    if new.clicked() {
                        self.picker = Some((Pick::NewMask, new.rect.left_bottom()));
                    }
                });
            });
            ui.add_space(8.0);
            let footer = 44.0;
            egui::ScrollArea::vertical()
                .id_salt("mask-list-scroll")
                .auto_shrink([false, true])
                .max_height((ui.available_height() - footer).max(60.0))
                .show_faded(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for index in 0..self.masks.len() {
                        self.mask_card(ui, spec, index, compact);
                        ui.add_space(6.0);
                    }
                });
            ui.add_space(4.0);
            divider(ui);
            ui.add_space(6.0);
            self.overlay_controls(ui, spec);
        });
    }

    /// The overlay colour and switch, in one row.
    fn overlay_controls(&mut self, ui: &mut Ui, spec: Spec) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 1.0;
            let edge = if spec.touch() { 32.0 } else { 20.0 };
            for (index, (name, color)) in OVERLAY_COLORS.into_iter().enumerate() {
                let (rect, response) = ui.allocate_exact_size(Vec2::splat(edge), Sense::click());
                if response.clicked() {
                    self.overlay_color = index;
                }
                let painter = ui.painter();
                painter.circle_filled(rect.center(), edge * 0.3, color);
                painter.circle_stroke(
                    rect.center(),
                    edge * 0.3,
                    Stroke::new(1.0, track_color(ui.visuals())),
                );
                if self.overlay_color == index {
                    painter.circle_stroke(
                        rect.center(),
                        edge * 0.46,
                        Stroke::new(1.5, ui.visuals().strong_text_color()),
                    );
                }
                response.on_hover_text(name);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                switch(ui, &mut self.overlay, spec);
                ui.label(RichText::new("Overlay").size(spec.body));
            });
        });
    }

    /// The collapsed list: expand, New mask and one thumbnail per mask.
    fn mask_thumbnails(&mut self, ui: &mut Ui) {
        ui.vertical_centered(|ui| {
            if icon_button(ui, Icon::Expand, 32.0, "Show names", false).clicked() {
                self.mask_list_collapsed = false;
            }
            ui.add_space(4.0);
            let new = icon_button(ui, Icon::Plus, 32.0, "New mask", false);
            if new.clicked() {
                self.picker = Some((Pick::NewMask, new.rect.left_bottom()));
            }
            ui.add_space(8.0);
            for index in 0..self.masks.len() {
                let (rect, response) = ui.allocate_exact_size(vec2(42.0, 30.0), Sense::click());
                if response.clicked() {
                    self.mask = index;
                    self.component = 0;
                }
                self.paint_mask_thumbnail(ui, rect, index, true);
                response.on_hover_text(self.masks[index].name);
                ui.add_space(10.0);
            }
        });
    }

    fn paint_mask_thumbnail(&self, ui: &Ui, rect: Rect, index: usize, ring: bool) {
        let mask = &self.masks[index];
        let painter = ui.painter().with_clip_rect(rect);
        paint_scene(&painter, rect, &Look::default(), 10, Warn::default());
        paint_region(
            &painter,
            rect,
            mask.region,
            with_alpha(OVERLAY_COLORS[self.overlay_color].1, 150),
        );
        if !mask.visible {
            painter.rect_filled(rect, 0.0, Color32::from_black_alpha(140));
        }
        if ring && self.mask == index {
            paint_selection_ring(ui.painter(), rect, 6.0, ui.visuals());
        } else {
            ui.painter().rect_stroke(
                rect.expand(1.0),
                6.0,
                Stroke::new(1.0, with_alpha(Color32::WHITE, 60)),
                StrokeKind::Outside,
            );
        }
    }

    /// One mask: thumbnail, name, overlay toggle and menu. The selected mask
    /// also lists its components and ends with an Add component row.
    fn mask_card(&mut self, ui: &mut Ui, spec: Spec, index: usize, compact: bool) {
        let Some(mask) = self.masks.get(index) else {
            return;
        };
        let selected = self.mask == index;
        let (header_height, row) = card_heights(spec, compact);
        let components = if selected { mask.components.len() } else { 0 };
        let height = header_height
            + if selected {
                components as f32 * row + row + 14.0
            } else {
                0.0
            };
        let (card, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
        if response.clicked() && !selected {
            self.mask = index;
            self.component = 0;
        }
        let painter = ui.painter().clone();
        let visuals = ui.visuals().clone();
        let accent = visuals.selection.bg_fill;
        let radius = spec.surface * 0.75;
        if selected {
            painter.rect(
                card,
                radius,
                with_alpha(accent, 40),
                Stroke::new(1.0, with_alpha(accent, 150)),
                StrokeKind::Inside,
            );
        } else {
            let fill = if response.hovered() {
                visuals.widgets.hovered.weak_bg_fill
            } else {
                with_alpha(visuals.faint_bg_color, 230)
            };
            painter.rect_filled(card, radius, fill);
        }

        let header = Rect::from_min_size(card.min, vec2(card.width(), header_height));
        let thumb_height = header_height - 14.0;
        let thumb = Rect::from_min_size(
            pos2(header.left() + 7.0, header.top() + 7.0),
            vec2(thumb_height * 1.4, thumb_height),
        );
        self.paint_mask_thumbnail(ui, thumb, index, false);
        let mask = &self.masks[index];
        let edge = header_height - 16.0;
        let menu_rect = Rect::from_center_size(
            pos2(header.right() - 6.0 - edge / 2.0, header.center().y),
            Vec2::splat(edge),
        );
        let eye_rect = menu_rect.translate(vec2(-edge - 2.0, 0.0));
        let name_rect = Rect::from_min_max(
            pos2(thumb.right() + 9.0, header.center().y - 10.0),
            pos2(eye_rect.left() - 4.0, header.center().y + 10.0),
        );
        let name = RichText::new(mask.name)
            .size(spec.body)
            .color(visuals.strong_text_color());
        child(ui, name_rect, ("mask-name", index), |ui| {
            ui.add(egui::Label::new(name).truncate());
        });
        let visible = mask.visible;
        let eye = ui
            .interact(eye_rect, ui.id().with(("mask-eye", index)), Sense::click())
            .on_hover_text(if visible { "Hide mask" } else { "Show mask" });
        let menu = ui
            .interact(
                menu_rect,
                ui.id().with(("mask-menu", index)),
                Sense::click(),
            )
            .on_hover_text("More");
        for (rect, response) in [(eye_rect, &eye), (menu_rect, &menu)] {
            if response.hovered() {
                painter.rect_filled(rect, edge / 2.0, visuals.widgets.hovered.weak_bg_fill);
            }
        }
        paint_eye(&painter, eye_rect.shrink(edge * 0.2), visible, &visuals);
        paint_icon(
            &painter,
            menu_rect.shrink(edge * 0.25),
            Icon::More,
            visuals.text_color(),
        );
        if eye.clicked() {
            self.masks[index].visible = !visible;
        }
        if spec.touch() {
            if menu.clicked() {
                self.action_sheet = Some(ActionSheet::Mask(index));
            }
        } else {
            dropdown_menu(&menu, |ui| {
                let _ = ui.add(MenuItem::new("Rename"));
                let _ = ui.add(MenuItem::new("Duplicate"));
                let _ = ui.add(MenuItem::new("Invert"));
                if ui.add(MenuItem::new("Delete mask").destructive()).clicked() {
                    self.pending_delete = Some(index);
                }
            });
        }
        if !selected {
            return;
        }

        let mut top = header.bottom();
        for position in 0..components {
            let component = &self.masks[index].components[position];
            let (op, kind, visible) = (component.op, component.kind, component.visible);
            let rect =
                Rect::from_min_size(pos2(card.left() + 7.0, top), vec2(card.width() - 14.0, row));
            let row_response = ui.interact(
                rect,
                ui.id().with(("component", index, position)),
                Sense::click(),
            );
            if row_response.clicked() {
                self.component = position;
            }
            if self.component == position {
                painter.rect_filled(rect, spec.radius, with_alpha(accent, 70));
            } else if row_response.hovered() {
                painter.rect_filled(rect, spec.radius, visuals.widgets.hovered.weak_bg_fill);
            }
            paint_icon(
                &painter,
                Rect::from_center_size(
                    pos2(rect.left() + 14.0, rect.center().y),
                    Vec2::splat(12.0),
                ),
                op.icon(),
                visuals.text_color(),
            );
            paint_icon(
                &painter,
                Rect::from_center_size(
                    pos2(rect.left() + 34.0, rect.center().y),
                    Vec2::splat(15.0),
                ),
                kind_icon(kind),
                visuals.text_color(),
            );
            painter.text(
                pos2(rect.left() + 50.0, rect.center().y),
                Align2::LEFT_CENTER,
                kind,
                FontId::proportional(spec.body),
                visuals.text_color(),
            );
            let eye_rect = Rect::from_center_size(
                pos2(rect.right() - row / 2.0, rect.center().y),
                Vec2::splat(row - 6.0),
            );
            if is_ai(kind) {
                painter.text(
                    pos2(eye_rect.left() - 6.0, rect.center().y),
                    Align2::RIGHT_CENTER,
                    "AI",
                    FontId::proportional(10.0),
                    visuals.weak_text_color(),
                );
            }
            let eye = ui
                .interact(
                    eye_rect,
                    ui.id().with(("component-eye", index, position)),
                    Sense::click(),
                )
                .on_hover_text(if visible {
                    "Hide component"
                } else {
                    "Show component"
                });
            if eye.clicked() {
                self.masks[index].components[position].visible = !visible;
            }
            paint_eye(&painter, eye_rect.shrink(row * 0.18), visible, &visuals);
            top += row;
        }
        let add_rect = Rect::from_min_size(
            pos2(card.left() + 7.0, top + 4.0),
            vec2(card.width() - 14.0, row + 2.0),
        );
        child(ui, add_rect, ("add-component", index), |ui| {
            let add = add_row(ui, "Add component", row + 2.0);
            if add.clicked() {
                self.picker = Some((Pick::Component, add.rect.left_bottom()));
            }
        });
    }

    /// The estimated height of the floating list's contents.
    fn mask_list_height(&self, spec: Spec) -> f32 {
        if self.mask_list_collapsed {
            return 120.0 + self.masks.len() as f32 * 40.0;
        }
        let (header, row) = card_heights(spec, true);
        let components = self
            .masks
            .get(self.mask)
            .map_or(0, |mask| mask.components.len());
        let cards = self.masks.len() as f32 * (header + 6.0) + (components + 1) as f32 * row + 14.0;
        20.0 + 40.0 + cards + 56.0
    }

    fn crop_body(&mut self, ui: &mut Ui, spec: Spec) {
        heading(ui, spec, "Aspect ratio");
        ratio_tiles(ui, spec, &mut self.aspect);
        ui.add_space(spec.padding * 0.5);
        divider(ui);
        heading(ui, spec, "Straighten");
        ui.horizontal(|ui| {
            button(ui, ButtonKind::Secondary, Some(Icon::Sparkle), "Auto", None)
                .on_hover_text("Level the photo from its horizon");
            button(
                ui,
                ButtonKind::Secondary,
                Some(Icon::Pen),
                "Draw line",
                None,
            )
            .on_hover_text("Drag along a horizon or an edge in the photo");
        });
        ui.add_space(4.0);
        self.sliders(ui, spec, "", &STRAIGHTEN);
        ui.add_space(spec.padding * 0.5);
        divider(ui);
        heading(ui, spec, "Rotate and flip");
        ui.horizontal(|ui| {
            for (icon, tooltip) in [
                (Icon::Undo, "Rotate left"),
                (Icon::Redo, "Rotate right"),
                (Icon::FlipH, "Flip horizontal"),
                (Icon::FlipV, "Flip vertical"),
            ] {
                button(ui, ButtonKind::Secondary, Some(icon), "", None).on_hover_text(tooltip);
            }
        });
        ui.add_space(spec.padding);
        divider(ui);
        heading(ui, spec, "Transform");
        ui.horizontal(|ui| {
            button(ui, ButtonKind::Secondary, Some(Icon::Sparkle), "Auto", None)
                .on_hover_text("Make vertical lines parallel");
            button(
                ui,
                ButtonKind::Secondary,
                Some(Icon::Gradient),
                "Guided",
                None,
            )
            .on_hover_text("Draw up to four lines that should be straight");
        });
        ui.add_space(4.0);
        self.sliders(ui, spec, "", &TRANSFORM);
        ui.add_space(spec.padding);
    }

    fn retouch_body(&mut self, ui: &mut Ui, spec: Spec) {
        ui.add_space(4.0);
        let width = ui.available_width();
        segmented(
            ui,
            &mut self.retouch,
            &[(0, "Remove"), (1, "Clone"), (2, "Heal")],
            width,
        );
        ui.add_space(spec.padding * 0.5);
        heading(ui, spec, "Brush");
        self.sliders(ui, spec, "brush.", &BRUSH);
        if self.retouch > 0 {
            ui.add_space(spec.padding * 0.5);
            divider(ui);
            heading(ui, spec, "Source");
            let width = ui.available_width();
            let names = ["Aligned", "Fixed"];
            if spec.touch() {
                segmented(
                    ui,
                    &mut self.alignment,
                    &[(0, names[0]), (1, names[1])],
                    width,
                );
            } else {
                combo_box("alignment", names[self.alignment], width).show_ui(ui, |ui| {
                    for (index, name) in names.into_iter().enumerate() {
                        ui.selectable_value(&mut self.alignment, index, name);
                    }
                });
            }
        }
        ui.add_space(spec.padding);
    }

    fn presets_body(&mut self, ui: &mut Ui, spec: Spec, portrait: bool) {
        if portrait {
            ui.add_space(4.0);
            let width = ui.available_width();
            segmented(
                ui,
                &mut self.preset_group,
                &[(0, "Everyday"), (1, "Landscape"), (2, "Portrait")],
                width,
            );
            ui.add_space(spec.padding * 0.75);
        }
        if self.preset.is_some() {
            self.sliders(ui, spec, "preset.", &AMOUNT);
            ui.add_space(spec.padding * 0.5);
            divider(ui);
            ui.add_space(spec.padding * 0.5);
        }
        let height = if spec.touch() {
            58.0
        } else if spec.one_line {
            40.0
        } else {
            50.0
        };
        for (group_index, (group, names)) in PRESET_GROUPS.into_iter().enumerate() {
            if portrait && group_index != self.preset_group {
                continue;
            }
            if !portrait {
                heading(ui, spec, group);
            }
            if spec.one_line && !spec.touch() {
                // Compact: one outlined list per group, short rows, no thumbnails.
                let rows: Vec<(usize, &str)> = names
                    .into_iter()
                    .enumerate()
                    .map(|(offset, name)| (group_index * 2 + offset, name))
                    .collect();
                if let Some(index) = preset_list(ui, spec, &rows, self.preset) {
                    self.apply_preset(index);
                }
                ui.add_space(spec.padding * 0.5);
                continue;
            }
            for (offset, name) in names.into_iter().enumerate() {
                let index = group_index * 2 + offset;
                if preset_row(ui, spec, name, index, self.preset == Some(index), height).clicked() {
                    self.apply_preset(index);
                }
                ui.add_space(6.0);
            }
            ui.add_space(spec.padding * 0.5);
        }
        let (_, row) = card_heights(spec, false);
        add_row(ui, "New preset", row + 6.0);
        ui.add_space(spec.padding);
    }

    fn export_body(&mut self, ui: &mut Ui, spec: Spec, portrait: bool) {
        heading(ui, spec, "File");
        let width = ui.available_width();
        segmented(
            ui,
            &mut self.format,
            &[(0, "JPEG"), (1, "PNG"), (2, "TIFF"), (3, "JXL")],
            width,
        );
        ui.add_space(spec.padding);
        ui.label(RichText::new("Quality").size(spec.body).weak());
        ui.add_space(4.0);
        segmented(
            ui,
            &mut self.quality,
            &[(0, "Small"), (1, "Default"), (2, "Max"), (3, "Custom")],
            width,
        );
        if self.quality == 3 {
            ui.add_space(4.0);
            self.sliders(ui, spec, "export.", &QUALITY);
        }
        ui.add_space(spec.padding);
        divider(ui);
        heading(ui, spec, "Size");
        segmented(
            ui,
            &mut self.size,
            &[(0, "Original"), (1, "2048 px"), (2, "4096 px")],
            width,
        );
        ui.add_space(spec.padding);
        divider(ui);
        heading(ui, spec, "Color space");
        let spaces = ["sRGB", "Display P3", "Adobe RGB"];
        if spec.touch() {
            segmented(
                ui,
                &mut self.color_space,
                &[(0, spaces[0]), (1, spaces[1]), (2, spaces[2])],
                width,
            );
        } else {
            combo_box("color-space", spaces[self.color_space], width).show_ui(ui, |ui| {
                for (index, name) in spaces.into_iter().enumerate() {
                    ui.selectable_value(&mut self.color_space, index, name);
                }
            });
        }
        ui.add_space(spec.padding);
        divider(ui);
        ui.horizontal(|ui| {
            ui.set_height(spec.header);
            ui.label(RichText::new("Watermark").size(spec.body + 1.0).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                switch(ui, &mut self.watermark, spec);
            });
        });
        if portrait {
            ui.add_space(spec.padding);
            button(ui, ButtonKind::Primary, None, "Export…", Some(width));
        }
        ui.add_space(spec.padding);
    }

    /// Slider rows without a section header.
    fn sliders(&mut self, ui: &mut Ui, spec: Spec, prefix: &str, params: &[Param]) {
        let labels = label_column(ui, spec, params);
        for param in params {
            let value = self
                .values
                .entry(key(prefix, param))
                .or_insert(param.default);
            slider_row(ui, spec, param, value, labels, true);
        }
    }

    // -----------------------------------------------------------------------
    // Portrait

    fn portrait(&mut self, ui: &mut Ui, area: Rect) {
        let spec = View::Portrait.spec();
        let height = area.height().min(915.0);
        let width = (height * 412.0 / 915.0).min(area.width());
        let phone = Rect::from_center_size(area.center(), vec2(width, height));
        self.phone = phone;
        let painter = ui.painter().clone();
        let visuals = ui.visuals().clone();
        painter.rect_filled(phone.expand(8.0), 34.0, Color32::from_gray(6));
        painter.rect_filled(phone, 26.0, visuals.panel_fill);

        let tabs = matches!(self.tool, Tool::Edit | Tool::Masks);
        let top = Rect::from_min_size(phone.min, vec2(width, spec.top_bar));
        let nav = Rect::from_min_max(pos2(phone.left(), phone.bottom() - 66.0), phone.max);
        let context = Rect::from_min_max(
            pos2(phone.left(), nav.top() - if tabs { 62.0 } else { 0.0 }),
            pos2(phone.right(), nav.top()),
        );
        let sheet = Rect::from_min_max(
            pos2(phone.left(), context.top() - (height * 0.34).round()),
            pos2(phone.right(), context.top()),
        );
        let photo = Rect::from_min_max(
            pos2(phone.left(), top.bottom()),
            pos2(phone.right(), sheet.top()),
        );
        painter.rect_filled(
            Rect::from_min_max(
                photo.min,
                pos2(photo.right(), photo.bottom() + spec.surface),
            ),
            0.0,
            BACKDROP,
        );
        self.portrait_top(ui, top);
        self.canvas(ui, photo, spec);
        if self.tool == Tool::Masks {
            let strip = Rect::from_min_max(
                pos2(photo.left() + 8.0, photo.bottom() - 8.0 - 76.0),
                pos2(photo.right() - 8.0, photo.bottom() - 8.0),
            );
            self.mask_strip(ui, strip);
        }
        painter.rect_filled(
            sheet,
            CornerRadius {
                nw: spec.surface as u8,
                ne: spec.surface as u8,
                sw: 0,
                se: 0,
            },
            visuals.panel_fill,
        );
        self.portrait_sheet(ui, sheet, spec);
        if tabs {
            self.context_bar(ui, context);
        }
        self.portrait_nav(ui, nav);
    }

    fn portrait_top(&mut self, ui: &mut Ui, rect: Rect) {
        child(ui, rect.shrink2(vec2(10.0, 0.0)), "portrait-top", |ui| {
            ui.horizontal_centered(|ui| {
                icon_button(ui, Icon::Back, 40.0, "Back to Library", false);
                icon_button(ui, Icon::Undo, 40.0, "Undo", false);
                icon_button(ui, Icon::Redo, 40.0, "Redo", false);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button(ui, Icon::More, 40.0, "More", self.portrait_menu).clicked() {
                        self.portrait_menu = !self.portrait_menu;
                    }
                    ui.add_space(4.0);
                    if self.tool == Tool::Export {
                        button(ui, ButtonKind::Selected, Some(Icon::Export), "Export", None);
                    } else if button(ui, ButtonKind::Primary, Some(Icon::Export), "Export", None)
                        .clicked()
                    {
                        self.tool = Tool::Export;
                    }
                });
            });
        });
    }

    /// The horizontal list of masks that floats over the bottom of the photo.
    fn mask_strip(&mut self, ui: &mut Ui, rect: Rect) {
        let painter = ui.painter().clone();
        let visuals = ui.visuals().clone();
        overlay_surface(&painter, rect, 18.0, &visuals);
        child(ui, rect.shrink2(vec2(10.0, 8.0)), "mask-strip", |ui| {
            egui::ScrollArea::horizontal()
                .id_salt("mask-strip-scroll")
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .auto_shrink([false, false])
                .show_faded(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        let (item, response) =
                            ui.allocate_exact_size(vec2(48.0, 60.0), Sense::click());
                        let tile = Rect::from_min_size(item.min, vec2(48.0, 42.0));
                        let fill = if response.hovered() {
                            visuals.widgets.hovered.weak_bg_fill
                        } else {
                            visuals.widgets.inactive.weak_bg_fill
                        };
                        ui.painter().rect(
                            tile,
                            12.0,
                            fill,
                            visuals.widgets.inactive.bg_stroke,
                            StrokeKind::Inside,
                        );
                        paint_icon(
                            ui.painter(),
                            Rect::from_center_size(tile.center(), Vec2::splat(18.0)),
                            Icon::Plus,
                            visuals.strong_text_color(),
                        );
                        ui.painter().text(
                            pos2(item.center().x, item.bottom() - 6.0),
                            Align2::CENTER_CENTER,
                            "New",
                            FontId::proportional(11.0),
                            visuals.text_color(),
                        );
                        if response.clicked() {
                            self.picker = Some((Pick::NewMask, item.left_top()));
                        }
                        for index in 0..self.masks.len() {
                            let (item, response) =
                                ui.allocate_exact_size(vec2(60.0, 60.0), Sense::click());
                            let thumb = Rect::from_min_size(item.min, vec2(60.0, 42.0));
                            self.paint_mask_thumbnail(ui, thumb, index, true);
                            let name = Rect::from_min_max(
                                pos2(item.left(), thumb.bottom() + 2.0),
                                item.max,
                            );
                            let color = if self.mask == index {
                                visuals.strong_text_color()
                            } else {
                                visuals.text_color()
                            };
                            let font = FontId::proportional(11.0);
                            let text =
                                elide(ui.painter(), self.masks[index].name, &font, name.width());
                            ui.painter().text(
                                name.center(),
                                Align2::CENTER_CENTER,
                                text,
                                font,
                                color,
                            );
                            if response.clicked() {
                                self.mask = index;
                                self.component = 0;
                                self.mask_tab = 0;
                            }
                        }
                    });
                });
        });
    }

    fn portrait_sheet(&mut self, ui: &mut Ui, sheet: Rect, spec: Spec) {
        let painter = ui.painter().clone();
        let visuals = ui.visuals().clone();
        painter.rect_filled(
            Rect::from_center_size(pos2(sheet.center().x, sheet.top() + 10.0), vec2(36.0, 4.0)),
            2.0,
            visuals.weak_text_color(),
        );
        let content = Rect::from_min_max(pos2(sheet.left(), sheet.top() + 20.0), sheet.max);
        faded_child(
            ui,
            content,
            ("portrait-content", self.tool.label()),
            visuals.panel_fill,
            |ui| {
                egui::ScrollArea::vertical()
                    .id_salt(("portrait-scroll", self.tool.label()))
                    .auto_shrink([false, false])
                    .show_faded(ui, |ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin::symmetric(spec.padding as i8, 0))
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 0.0;
                                self.tool_body(ui, spec, true);
                            });
                    });
            },
        );
    }

    /// The second bottom bar: the tool's tabs, with an Add tab at the end.
    fn context_bar(&mut self, ui: &mut Ui, rect: Rect) {
        let visuals = ui.visuals().clone();
        ui.painter().line_segment(
            [rect.left_top(), rect.right_top()],
            Stroke::new(1.0, divider_color(&visuals)),
        );
        let mut items: Vec<(Icon, &'static str)> = Vec::new();
        let selected = match self.tool {
            Tool::Edit => {
                items.extend(EDIT.iter().map(|def| (def.icon, def.short)));
                items.extend(
                    self.photo_effects
                        .iter()
                        .map(|e| (kind_icon(e.kind), e.kind)),
                );
                self.category
            }
            _ => {
                items.push((Icon::Mask, "Mask"));
                items.extend(MASK_SECTIONS.iter().map(|def| (def.icon, def.short)));
                if let Some(mask) = self.masks.get(self.mask) {
                    items.extend(mask.effects.iter().map(|e| (kind_icon(e.kind), e.kind)));
                }
                self.mask_tab
            }
        };
        items.push((Icon::Plus, "Add"));
        let add_index = items.len() - 1;
        let mut clicked = None;
        let add_width = 66.0;
        let add_rect = Rect::from_min_max(
            pos2(rect.right() - add_width - 4.0, rect.top() + 3.0),
            pos2(rect.right() - 4.0, rect.bottom() - 3.0),
        );
        ui.painter().line_segment(
            [
                pos2(add_rect.left(), add_rect.top() + 10.0),
                pos2(add_rect.left(), add_rect.bottom() - 10.0),
            ],
            Stroke::new(1.0, divider_color(&visuals)),
        );
        child(ui, add_rect, "context-add", |ui| {
            if nav_item(ui, add_rect.size(), Icon::Plus, "Add", false).clicked() {
                clicked = Some(add_index);
            }
        });
        let tabs_rect = Rect::from_min_max(
            pos2(rect.left() + 4.0, rect.top() + 3.0),
            pos2(add_rect.left() - 2.0, rect.bottom() - 3.0),
        );
        faded_child(ui, tabs_rect, "context-bar", visuals.panel_fill, |ui| {
            egui::ScrollArea::horizontal()
                .id_salt(("context-bar-scroll", self.tool.label()))
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .auto_shrink([false, false])
                .show_faded(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        for (index, (icon, label)) in items[..add_index].iter().enumerate() {
                            if nav_item(ui, vec2(66.0, 56.0), *icon, label, selected == index)
                                .clicked()
                            {
                                clicked = Some(index);
                            }
                        }
                    });
                });
        });
        match clicked {
            Some(index) if index == add_index => {
                let pick = if self.tool == Tool::Edit {
                    Pick::PhotoEffect
                } else {
                    Pick::MaskEffect
                };
                self.picker = Some((pick, rect.left_top()));
            }
            Some(index) if self.tool == Tool::Edit => self.category = index,
            Some(index) => self.mask_tab = index,
            None => {}
        }
    }

    fn portrait_nav(&mut self, ui: &mut Ui, rect: Rect) {
        let visuals = ui.visuals().clone();
        ui.painter().line_segment(
            [rect.left_top(), rect.right_top()],
            Stroke::new(1.0, divider_color(&visuals)),
        );
        let width = rect.width() / RAIL.len() as f32;
        for (index, tool) in RAIL.into_iter().enumerate() {
            let item = Rect::from_min_size(
                pos2(rect.left() + width * index as f32, rect.top() + 4.0),
                vec2(width, 58.0),
            );
            let mut child_ui =
                ui.new_child(UiBuilder::new().max_rect(item).id_salt(("nav", index)));
            if nav_item(
                &mut child_ui,
                item.size(),
                tool.icon(),
                tool.label(),
                self.tool == tool,
            )
            .clicked()
            {
                self.tool = tool;
            }
        }
    }

    /// A mask's or an effect's menu, as a full-width sheet.
    fn portrait_action_sheet(&mut self, ctx: &egui::Context) {
        let Some(sheet) = self.action_sheet else {
            return;
        };
        let (title, rows): (&str, &[(Icon, &str, bool)]) = match sheet {
            ActionSheet::Mask(index) => (
                self.masks.get(index).map_or("Mask", |mask| mask.name),
                &[
                    (Icon::Pen, "Rename", false),
                    (Icon::Copy, "Duplicate", false),
                    (Icon::HalfCircle, "Invert", false),
                    (Icon::Trash, "Delete mask", true),
                ],
            ),
            ActionSheet::Effect { kind, .. } => (
                kind,
                &[
                    (Icon::Copy, "Duplicate", false),
                    (Icon::Trash, "Remove effect", true),
                ],
            ),
        };
        let fraction = 0.13 + rows.len() as f32 * 0.065;
        let mut chosen = None;
        let mut close = false;
        let (_, dismissed) = phone_sheet(
            ctx,
            self.phone,
            "action-sheet",
            fraction,
            title,
            None,
            |ui| {
                for (icon, label, danger) in rows {
                    if menu_row(ui, *icon, label, *danger).clicked() {
                        chosen = Some(*label);
                    }
                }
            },
        );
        if let Some(label) = chosen {
            match (sheet, label) {
                (ActionSheet::Mask(index), "Delete mask") => self.pending_delete = Some(index),
                (ActionSheet::Effect { mask, id, .. }, "Remove effect") => {
                    self.remove_effect(mask, id);
                }
                _ => {}
            }
            close = true;
        }
        if close || dismissed {
            self.action_sheet = None;
        }
    }

    fn remove_effect(&mut self, mask: Option<usize>, id: u32) {
        match mask {
            Some(index) => {
                if let Some(mask) = self.masks.get_mut(index) {
                    mask.effects.retain(|effect| effect.id != id);
                }
                self.mask_tab = 0;
            }
            None => {
                self.photo_effects.retain(|effect| effect.id != id);
                self.category = 0;
            }
        }
    }

    fn portrait_menu_sheet(&mut self, ctx: &egui::Context) {
        let mut close = false;
        let (_, dismissed) = phone_sheet(
            ctx,
            self.phone,
            "portrait-menu",
            0.52,
            "DSC08062.ARW",
            Some("Saved"),
            |ui| {
                for (icon, label) in [
                    (Icon::Info, "Photo info"),
                    (Icon::Copy, "Copy edits"),
                    (Icon::Paste, "Paste edits"),
                    (Icon::Reset, "Reset all"),
                ] {
                    if menu_row(ui, icon, label, false).clicked() {
                        if label == "Reset all" {
                            self.reset_all();
                        }
                        close = true;
                    }
                }
                ui.horizontal(|ui| {
                    ui.set_height(48.0);
                    ui.add_space(10.0);
                    let (icon, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                    paint_icon(
                        ui.painter(),
                        icon,
                        Icon::Histogram,
                        ui.visuals().text_color(),
                    );
                    ui.add_space(8.0);
                    ui.label(RichText::new("Histogram").size(15.0));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        switch(ui, &mut self.histogram_open, View::Portrait.spec());
                    });
                });
                if menu_row(ui, Icon::Gear, "Settings", false).clicked() {
                    close = true;
                }
            },
        );
        if close || dismissed {
            self.portrait_menu = false;
        }
    }
}

/// The menus that open as a full-width sheet in Portrait.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ActionSheet {
    Mask(usize),
    Effect {
        /// The mask, or `None` for the photo's own effects.
        mask: Option<usize>,
        id: u32,
        kind: &'static str,
    },
}

/// What the user chose from a section's menu.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SectionAction {
    None,
    Remove,
    /// Touch layouts: the menu opens as a sheet, which the caller shows.
    Menu,
}

/// What the user did in a picker.
enum PickerAction {
    None,
    Close,
    Chosen(&'static str),
}

// ---------------------------------------------------------------------------
// Shared widgets

/// Runs `add` in a child placed at `rect`, without taking space in `ui`.
fn child<R>(
    ui: &mut Ui,
    rect: Rect,
    salt: impl egui::AsIdSalt,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(salt)
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    add(&mut child)
}

/// [`child`] in a frame filled with `fill`: the colour that scroll areas
/// inside fade their edges into, where content continues.
fn faded_child<R>(
    ui: &mut Ui,
    rect: Rect,
    salt: impl egui::AsIdSalt,
    fill: Color32,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    child(ui, rect, salt, |ui| {
        egui::Frame::new()
            .fill(fill)
            .show(ui, |ui| {
                ui.set_min_size(rect.size());
                add(ui)
            })
            .inner
    })
}

/// The corner radius of controls under the current style.
fn radius(ui: &Ui) -> f32 {
    f32::from(ui.visuals().widgets.inactive.corner_radius.nw)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ButtonKind {
    /// The screen's one main action.
    Primary,
    Secondary,
    /// A secondary button that is on.
    Selected,
    /// No frame until hovered.
    Ghost,
}

/// A rounded button with an optional icon; an empty `text` makes an icon
/// button of the control height.
fn button(
    ui: &mut Ui,
    kind: ButtonKind,
    icon: Option<Icon>,
    text: &str,
    width: Option<f32>,
) -> Response {
    let height = Metrics::of(ui.ctx()).control_height;
    let visuals = ui.visuals().clone();
    let text_color = match kind {
        ButtonKind::Primary => Color32::WHITE,
        ButtonKind::Selected => visuals.strong_text_color(),
        ButtonKind::Secondary | ButtonKind::Ghost => visuals.text_color(),
    };
    let font = egui::TextStyle::Button.resolve(ui.style());
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, text_color);
    let icon_width = match (icon.is_some(), text.is_empty()) {
        (false, _) => 0.0,
        (true, true) => 16.0,
        (true, false) => 22.0,
    };
    let content = galley.size().x + icon_width;
    let width = width.unwrap_or(content + 26.0).max(height);
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let accent = visuals.selection.bg_fill;
    let hovered = response.hovered();
    let (fill, stroke) = match kind {
        ButtonKind::Primary => (
            if hovered {
                lerp_color(accent, Color32::WHITE, 0.12)
            } else {
                accent
            },
            Stroke::NONE,
        ),
        ButtonKind::Secondary if hovered => (
            visuals.widgets.hovered.weak_bg_fill,
            visuals.widgets.hovered.bg_stroke,
        ),
        ButtonKind::Secondary => (
            visuals.widgets.inactive.weak_bg_fill,
            visuals.widgets.inactive.bg_stroke,
        ),
        ButtonKind::Selected => (
            with_alpha(accent, 70),
            Stroke::new(1.0, with_alpha(accent, 200)),
        ),
        ButtonKind::Ghost => (
            if hovered {
                visuals.widgets.hovered.weak_bg_fill
            } else {
                Color32::TRANSPARENT
            },
            Stroke::NONE,
        ),
    };
    let painter = ui.painter();
    painter.rect(rect, radius(ui), fill, stroke, StrokeKind::Inside);
    let left = rect.center().x - content / 2.0;
    if let Some(icon) = icon {
        paint_icon(
            painter,
            Rect::from_min_size(pos2(left, rect.center().y - 8.0), Vec2::splat(16.0)),
            icon,
            text_color,
        );
    }
    painter.galley(
        pos2(left + icon_width, rect.center().y - galley.size().y / 2.0),
        galley,
        text_color,
    );
    response
}

/// One choice among a few, in a rounded track.
fn segmented<T: PartialEq + Copy>(
    ui: &mut Ui,
    value: &mut T,
    options: &[(T, &str)],
    width: f32,
) -> Response {
    let height = Metrics::of(ui.ctx()).control_height;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let visuals = ui.visuals().clone();
    let outer = radius(ui);
    let inner = (outer - 3.0).max(2.0);
    let painter = ui.painter().clone();
    painter.rect_filled(rect, outer, visuals.widgets.inactive.weak_bg_fill);
    let font = egui::TextStyle::Button.resolve(ui.style());
    let segment_width = width / options.len().max(1) as f32;
    for (index, (option, label)) in options.iter().enumerate() {
        let segment = Rect::from_min_size(
            rect.min + vec2(segment_width * index as f32, 0.0),
            vec2(segment_width, height),
        )
        .shrink(3.0);
        let segment_response = ui.interact(segment, response.id.with(index), Sense::click());
        if segment_response.clicked() {
            *value = *option;
        }
        let selected = *option == *value;
        if selected {
            painter.rect_filled(segment, inner, visuals.selection.bg_fill);
        } else if segment_response.hovered() {
            painter.rect_filled(segment, inner, visuals.widgets.hovered.weak_bg_fill);
        }
        let color = if selected {
            visuals.selection.stroke.color
        } else {
            visuals.text_color()
        };
        painter.with_clip_rect(segment).text(
            segment.center(),
            Align2::CENTER_CENTER,
            *label,
            font.clone(),
            color,
        );
    }
    response
}

/// A preset: a thumbnail of the photo in the preset's look, and its name.
fn preset_row(
    ui: &mut Ui,
    spec: Spec,
    name: &str,
    index: usize,
    selected: bool,
    height: f32,
) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let visuals = ui.visuals().clone();
    let accent = visuals.selection.bg_fill;
    // Opaque fills, so the thumbnail's corners can be rounded with them.
    let fill = if selected {
        lerp_color(visuals.panel_fill, accent, 0.28)
    } else if response.hovered() {
        visuals.widgets.hovered.weak_bg_fill
    } else {
        visuals.widgets.inactive.weak_bg_fill
    };
    let stroke = if selected {
        Stroke::new(2.0, selection_color(&visuals))
    } else if response.hovered() {
        visuals.widgets.hovered.bg_stroke
    } else {
        visuals.widgets.inactive.bg_stroke
    };
    let corner = spec.surface * 0.75;
    let painter = ui.painter().clone();
    painter.rect(rect, corner, fill, stroke, StrokeKind::Inside);
    let thumb_height = height - 14.0;
    let thumb = Rect::from_min_size(
        rect.min + vec2(7.0, 7.0),
        vec2(thumb_height * 1.5, thumb_height),
    );
    paint_scene(
        &painter.with_clip_rect(thumb),
        thumb,
        &preset_look(index),
        16,
        Warn::default(),
    );
    round_corners(&painter, thumb, (corner - 7.0).max(3.0), fill);
    let color = if selected {
        visuals.strong_text_color()
    } else {
        visuals.text_color()
    };
    painter.text(
        pos2(thumb.right() + 12.0, rect.center().y),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(spec.body),
        color,
    );
    if selected {
        paint_icon(
            &painter,
            Rect::from_center_size(
                pos2(rect.right() - 20.0, rect.center().y),
                Vec2::splat(16.0),
            ),
            Icon::Check,
            color,
        );
    }
    response
}

/// Compact's presets: one outlined list with short rows separated by dividers
/// and no thumbnails. Returns the preset clicked.
fn preset_list(
    ui: &mut Ui,
    spec: Spec,
    rows: &[(usize, &str)],
    selected: Option<usize>,
) -> Option<usize> {
    let row = 28.0;
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), row * rows.len() as f32),
        Sense::hover(),
    );
    let visuals = ui.visuals().clone();
    let painter = ui.painter().clone();
    let corner = spec.radius;
    painter.rect(
        rect,
        corner,
        visuals.widgets.inactive.weak_bg_fill,
        visuals.widgets.inactive.bg_stroke,
        StrokeKind::Inside,
    );
    let mut clicked = None;
    for (position, (index, name)) in rows.iter().enumerate() {
        let item = Rect::from_min_size(
            rect.min + vec2(0.0, row * position as f32),
            vec2(rect.width(), row),
        );
        let response = ui.interact(item, ui.id().with(("preset", *index)), Sense::click());
        if response.clicked() {
            clicked = Some(*index);
        }
        let is_selected = selected == Some(*index);
        if is_selected {
            painter.rect_filled(
                item.shrink(2.0),
                corner - 2.0,
                with_alpha(visuals.selection.bg_fill, 80),
            );
        } else if response.hovered() {
            painter.rect_filled(
                item.shrink(2.0),
                corner - 2.0,
                visuals.widgets.hovered.weak_bg_fill,
            );
        }
        if position > 0 && !is_selected && selected != Some(rows[position - 1].0) {
            painter.line_segment(
                [
                    pos2(item.left() + 10.0, item.top()),
                    pos2(item.right() - 10.0, item.top()),
                ],
                Stroke::new(1.0, divider_color(&visuals)),
            );
        }
        let color = if is_selected {
            visuals.strong_text_color()
        } else {
            visuals.text_color()
        };
        painter.text(
            pos2(item.left() + 10.0, item.center().y),
            Align2::LEFT_CENTER,
            *name,
            FontId::proportional(spec.body),
            color,
        );
        if is_selected {
            paint_icon(
                &painter,
                Rect::from_center_size(
                    pos2(item.right() - 16.0, item.center().y),
                    Vec2::splat(13.0),
                ),
                Icon::Check,
                color,
            );
        }
    }
    clicked
}

/// The look a preset gives the painted photo.
fn preset_look(index: usize) -> Look {
    let mut look = Look::default();
    for (key, value) in preset_values(index) {
        match *key {
            "exposure" => look.exposure = *value,
            "contrast" => look.contrast = value / 100.0,
            "highlights" => look.highlights = value / 100.0,
            "shadows" => look.shadows = value / 100.0,
            "temperature" => look.warmth = (value - 5500.0) / 6500.0,
            "vibrance" => look.vibrance = value / 100.0,
            "saturation" => look.saturation = value / 100.0,
            _ => {}
        }
    }
    look
}

/// The tone curve's channel.
fn channel_choice(ui: &mut Ui, channel: &mut usize, width: f32) {
    segmented(
        ui,
        channel,
        &[(0, "RGB"), (1, "Red"), (2, "Green"), (3, "Blue")],
        width,
    );
}

/// A tab with an icon above its label, for both Portrait bottom bars.
fn nav_item(ui: &mut Ui, size: Vec2, icon: Icon, label: &str, selected: bool) -> Response {
    let (item, response) = ui.allocate_exact_size(size, Sense::click());
    let visuals = ui.visuals().clone();
    let pill = Rect::from_center_size(pos2(item.center().x, item.top() + 17.0), vec2(52.0, 30.0));
    let painter = ui.painter();
    if selected {
        painter.rect_filled(pill, 15.0, with_alpha(visuals.selection.bg_fill, 90));
    } else if response.hovered() {
        painter.rect_filled(pill, 15.0, visuals.widgets.hovered.weak_bg_fill);
    }
    let color = if selected {
        visuals.strong_text_color()
    } else {
        visuals.text_color()
    };
    paint_icon(
        painter,
        Rect::from_center_size(pill.center(), Vec2::splat(20.0)),
        icon,
        color,
    );
    let name = Rect::from_min_max(pos2(item.left() + 2.0, pill.bottom()), item.max);
    painter.with_clip_rect(name).text(
        pos2(item.center().x, pill.bottom() + 11.0),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(12.0),
        color,
    );
    response
}

/// A grid of icon buttons, `columns` wide; returns the item clicked.
fn tile_grid(ui: &mut Ui, items: &[&'static str], columns: usize) -> Option<&'static str> {
    let gap = 8.0;
    let width = (ui.available_width() - gap * (columns as f32 - 1.0)) / columns as f32;
    let height = if Metrics::of(ui.ctx()).touch_layout {
        64.0
    } else {
        62.0
    };
    let mut chosen = None;
    for row in items.chunks(columns) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for item in row {
                if tile(ui, vec2(width, height), kind_icon(item), item).clicked() {
                    chosen = Some(*item);
                }
            }
        });
        ui.add_space(gap);
    }
    chosen
}

/// An icon above a label, in a rounded square.
fn tile(ui: &mut Ui, size: Vec2, icon: Icon, label: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let visuals = ui.visuals().clone();
    let painter = ui.painter();
    let fill = if response.hovered() {
        visuals.widgets.hovered.weak_bg_fill
    } else {
        visuals.widgets.inactive.weak_bg_fill
    };
    painter.rect(
        rect,
        radius(ui) + 2.0,
        fill,
        if response.hovered() {
            visuals.widgets.hovered.bg_stroke
        } else {
            Stroke::NONE
        },
        StrokeKind::Inside,
    );
    paint_icon(
        painter,
        Rect::from_center_size(
            pos2(rect.center().x, rect.top() + rect.height() * 0.38),
            Vec2::splat(22.0),
        ),
        icon,
        visuals.strong_text_color(),
    );
    let label_rect = rect.shrink2(vec2(3.0, 0.0));
    painter.with_clip_rect(label_rect).text(
        pos2(rect.center().x, rect.bottom() - 14.0),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(11.0),
        visuals.text_color(),
    );
    response
}

/// Crop ratio buttons.
fn ratio_tiles(ui: &mut Ui, spec: Spec, selected: &mut usize) {
    let gap = if spec.touch() { 4.0 } else { 6.0 };
    let per_row = if spec.touch() { ASPECTS.len() } else { 3 };
    let width = (ui.available_width() - gap * (per_row as f32 - 1.0)) / per_row as f32;
    let height = if spec.touch() {
        50.0
    } else if spec.one_line {
        46.0
    } else {
        54.0
    };
    for (row, chunk) in ASPECTS.chunks(per_row).enumerate() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (offset, (label, _)) in chunk.iter().enumerate() {
                let index = row * per_row + offset;
                let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
                if response.clicked() {
                    *selected = index;
                }
                let visuals = ui.visuals().clone();
                let accent = visuals.selection.bg_fill;
                let is_selected = *selected == index;
                let (fill, stroke) = if is_selected {
                    (with_alpha(accent, 70), Stroke::new(1.0, accent))
                } else if response.hovered() {
                    (
                        visuals.widgets.hovered.weak_bg_fill,
                        visuals.widgets.hovered.bg_stroke,
                    )
                } else {
                    (visuals.widgets.inactive.weak_bg_fill, Stroke::NONE)
                };
                let painter = ui.painter();
                painter.rect(rect, radius(ui), fill, stroke, StrokeKind::Inside);
                let color = if is_selected {
                    visuals.strong_text_color()
                } else {
                    visuals.text_color()
                };
                let icon = match index {
                    0 => Icon::RectangleDashed,
                    1 => Icon::Image,
                    2 => Icon::Square,
                    _ => Icon::Rectangle,
                };
                let size = if spec.touch() { 17.0 } else { 20.0 };
                paint_icon(
                    painter,
                    Rect::from_center_size(
                        pos2(rect.center().x, rect.top() + height * 0.36),
                        Vec2::splat(size),
                    ),
                    icon,
                    color,
                );
                painter.text(
                    pos2(rect.center().x, rect.bottom() - height * 0.24),
                    Align2::CENTER_CENTER,
                    *label,
                    FontId::proportional(if spec.touch() { 11.0 } else { spec.body - 1.0 }),
                    color,
                );
            }
        });
        ui.add_space(gap);
    }
}

/// A full-width sheet over the Portrait phone, `fraction` of its height,
/// over a scrim that closes it. The title and close button stay fixed above
/// the scrolling contents. Returns `add`'s result and whether the sheet was
/// dismissed (scrim or close button).
fn phone_sheet<R>(
    ctx: &egui::Context,
    phone: Rect,
    id: &str,
    fraction: f32,
    title: &str,
    subtitle: Option<&str>,
    add: impl FnOnce(&mut Ui) -> R,
) -> (R, bool) {
    let mut dismissed = false;
    let result = egui::Area::new(egui::Id::new(id))
        .order(egui::Order::Foreground)
        .fixed_pos(phone.min)
        .show(ctx, |ui| {
            ui.set_min_size(phone.size());
            let scrim = ui.interact(phone, egui::Id::new((id, "scrim")), Sense::click());
            ui.painter()
                .rect_filled(phone, 26.0, Color32::from_black_alpha(130));
            let height = (phone.height() * fraction).max(1.0);
            let sheet = Rect::from_min_max(pos2(phone.left(), phone.bottom() - height), phone.max);
            let _ = ui.interact(sheet, egui::Id::new((id, "sheet")), Sense::click());
            ui.painter().rect_filled(
                sheet,
                CornerRadius {
                    nw: 22,
                    ne: 22,
                    sw: 26,
                    se: 26,
                },
                ui.visuals().panel_fill,
            );
            ui.painter().rect_filled(
                Rect::from_center_size(pos2(sheet.center().x, sheet.top() + 10.0), vec2(36.0, 4.0)),
                2.0,
                ui.visuals().weak_text_color(),
            );
            if scrim.clicked() {
                dismissed = true;
            }
            let header = Rect::from_min_max(
                pos2(sheet.left() + 16.0, sheet.top() + 20.0),
                pos2(sheet.right() - 12.0, sheet.top() + 56.0),
            );
            child(ui, header, (id, "header"), |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new(title).strong().size(16.0));
                    if let Some(subtitle) = subtitle {
                        ui.label(RichText::new(subtitle).weak().size(13.0));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon_button(ui, Icon::Close, 32.0, "Close", false).clicked() {
                            dismissed = true;
                        }
                    });
                });
            });
            let content = Rect::from_min_max(
                pos2(sheet.left() + 16.0, header.bottom() + 6.0),
                pos2(sheet.right() - 16.0, sheet.bottom() - 16.0),
            );
            let fill = ui.visuals().panel_fill;
            faded_child(ui, content, (id, "content"), fill, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt((id, "scroll"))
                    .auto_shrink([false, false])
                    .show_faded(ui, add)
                    .inner
            })
        })
        .inner;
    (result, dismissed)
}

/// A row of a Portrait menu sheet; `danger` colours a destructive action.
fn menu_row(ui: &mut Ui, icon: Icon, label: &str, danger: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::click());
    let visuals = ui.visuals().clone();
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, radius(ui), visuals.widgets.hovered.weak_bg_fill);
    }
    let color = if danger {
        visuals.error_fg_color
    } else {
        visuals.text_color()
    };
    paint_icon(
        ui.painter(),
        Rect::from_center_size(pos2(rect.left() + 20.0, rect.center().y), Vec2::splat(20.0)),
        icon,
        color,
    );
    ui.painter().text(
        pos2(rect.left() + 46.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(15.0),
        color,
    );
    response
}

/// A collapsible section: arrow, title, edit dot, switch and reset, then its
/// rows. Portrait shows one section at a time, without the arrow.
fn section(
    ui: &mut Ui,
    spec: Spec,
    def: &SectionDef,
    prefix: &str,
    state: &mut SectionState,
    values: &mut BTreeMap<String, f32>,
    collapsible: bool,
) {
    section_full(
        ui,
        spec,
        def,
        prefix,
        state,
        values,
        collapsible,
        false,
        |_, _| {},
    );
}

/// [`section`] with a menu to remove it when `removable`, and `extra` drawn
/// above the rows when open. Returns what the user chose from the menu; on
/// touch layouts the menu is a sheet the caller shows ([`SectionAction::Menu`]).
#[allow(clippy::too_many_arguments)]
fn section_full(
    ui: &mut Ui,
    spec: Spec,
    def: &SectionDef,
    prefix: &str,
    state: &mut SectionState,
    values: &mut BTreeMap<String, f32>,
    collapsible: bool,
    removable: bool,
    extra: impl FnOnce(&mut Ui, bool),
) -> SectionAction {
    let width = ui.available_width();
    let id = ui.id().with(("section", prefix, def.title));
    let (rect, header) = ui.allocate_exact_size(vec2(width, spec.header), Sense::click());
    let modified = def
        .params
        .iter()
        .any(|param| (value_of(values, prefix, param) - param.default).abs() > 1e-4);
    let painter = ui.painter().clone();
    let visuals = ui.visuals().clone();
    let mut left = rect.left();
    if collapsible {
        chevron(
            &painter,
            pos2(left + 5.0, rect.center().y),
            state.open,
            visuals.text_color(),
        );
        left += 16.0;
    }
    let title = painter.text(
        pos2(left, rect.center().y),
        Align2::LEFT_CENTER,
        def.title,
        FontId::proportional(spec.body + 1.0),
        visuals.strong_text_color(),
    );
    if modified {
        painter.circle_filled(
            pos2(title.right() + 7.0, rect.center().y),
            3.0,
            visuals.strong_text_color(),
        );
    }
    let switch_size = if spec.touch() {
        vec2(36.0, 20.0)
    } else {
        vec2(28.0, 16.0)
    };
    let edge = switch_size.y + 8.0;
    let reset_rect = Rect::from_center_size(
        pos2(rect.right() - edge / 2.0, rect.center().y),
        Vec2::splat(edge),
    );
    let switch_rect = Rect::from_center_size(
        pos2(
            reset_rect.left() - 6.0 - switch_size.x / 2.0,
            rect.center().y,
        ),
        switch_size,
    );
    let mut action = SectionAction::None;
    if removable {
        let menu_rect = Rect::from_center_size(
            pos2(switch_rect.left() - 6.0 - edge / 2.0, rect.center().y),
            Vec2::splat(edge),
        );
        let menu = ui
            .interact(menu_rect, id.with("menu"), Sense::click())
            .on_hover_text("More");
        if menu.hovered() {
            painter.rect_filled(menu_rect, edge / 2.0, visuals.widgets.hovered.weak_bg_fill);
        }
        paint_icon(
            &painter,
            menu_rect.shrink(edge * 0.25),
            Icon::More,
            visuals.text_color(),
        );
        if spec.touch() {
            if menu.clicked() {
                action = SectionAction::Menu;
            }
        } else {
            dropdown_menu(&menu, |ui| {
                let _ = ui.add(MenuItem::new("Duplicate"));
                if ui
                    .add(MenuItem::new("Remove effect").destructive())
                    .clicked()
                {
                    action = SectionAction::Remove;
                }
            });
        }
    }
    let switch_response = ui
        .interact(switch_rect, id.with("switch"), Sense::click())
        .on_hover_text(if state.enabled { "Turn off" } else { "Turn on" });
    if switch_response.clicked() {
        state.enabled = !state.enabled;
    }
    paint_switch(&painter, switch_rect, state.enabled, &visuals);
    if modified {
        let reset = ui
            .interact(reset_rect, id.with("reset"), Sense::click())
            .on_hover_text("Reset");
        if reset.hovered() {
            painter.rect_filled(reset_rect, edge / 2.0, visuals.widgets.hovered.weak_bg_fill);
        }
        paint_icon(
            &painter,
            reset_rect.shrink(edge * 0.22),
            Icon::Reset,
            visuals.text_color(),
        );
        if reset.clicked() {
            for param in def.params {
                values.insert(key(prefix, param), param.default);
            }
        }
    }
    if collapsible && header.clicked() {
        state.open = !state.open;
    }
    if state.open || !collapsible {
        extra(ui, state.enabled);
        let labels = label_column(ui, spec, def.params);
        for param in def.params {
            let value = values.entry(key(prefix, param)).or_insert(param.default);
            slider_row(ui, spec, param, value, labels, state.enabled);
        }
        ui.add_space(spec.padding * 0.5);
    }
    if collapsible {
        divider(ui);
    }
    action
}

/// Largest and smallest edge of the floating curve, and its inset from the
/// free part of the canvas (CalibRaw's `OVERLAY_MAX_EDGE`, `OVERLAY_MIN_EDGE`
/// and `OVERLAY_INSET`).
const CURVE_OVERLAY_MAX_EDGE: f32 = 400.0;
const CURVE_OVERLAY_MIN_EDGE: f32 = 140.0;
const CURVE_OVERLAY_INSET: f32 = 16.0;

fn channel_color(channel: usize) -> Option<Color32> {
    match channel {
        1 => Some(Color32::from_rgb(235, 90, 90)),
        2 => Some(Color32::from_rgb(90, 200, 110)),
        3 => Some(Color32::from_rgb(90, 140, 245)),
        _ => None,
    }
}

/// The tone curve over the photo, without a background: light frame and grid
/// and a curve with a dark outline, so both read on any image.
fn curve_over_photo(painter: &Painter, rect: Rect, enabled: bool, channel: usize) {
    painter.rect_stroke(
        rect,
        4.0,
        Stroke::new(1.0, Color32::from_white_alpha(90)),
        StrokeKind::Inside,
    );
    let grid = Stroke::new(1.0, Color32::from_white_alpha(40));
    for step in 1..4 {
        let t = step as f32 / 4.0;
        let x = rect.left() + t * rect.width();
        let y = rect.bottom() - t * rect.height();
        painter.line_segment([pos2(x, rect.top()), pos2(x, rect.bottom())], grid);
        painter.line_segment([pos2(rect.left(), y), pos2(rect.right(), y)], grid);
    }
    painter.line_segment(
        [rect.left_bottom(), rect.right_top()],
        Stroke::new(1.0, Color32::from_white_alpha(60)),
    );
    let curve = |x: f32| x - 0.06 * (2.0 * PI * x).sin();
    let to_screen = |x: f32, y: f32| {
        pos2(
            rect.left() + x * rect.width(),
            rect.bottom() - y * rect.height(),
        )
    };
    let line: Vec<Pos2> = (0..=128)
        .map(|sample| {
            let x = sample as f32 / 128.0;
            to_screen(x, curve(x).clamp(0.0, 1.0))
        })
        .collect();
    let color = channel_color(channel).unwrap_or(Color32::WHITE);
    let color = if enabled {
        color
    } else {
        color.gamma_multiply(0.45)
    };
    painter.add(Shape::line(
        line.clone(),
        Stroke::new(4.0, Color32::from_black_alpha(110)),
    ));
    painter.add(Shape::line(line, Stroke::new(2.0, color)));
    for x in [0.0_f32, 0.25, 0.75, 1.0] {
        let center = to_screen(x, curve(x).clamp(0.0, 1.0));
        painter.circle_filled(center, 5.0, Color32::WHITE);
        painter.circle_stroke(center, 5.0, Stroke::new(1.5, color));
    }
}

/// The tone curve in `rect`, coloured by its channel.
fn curve_box(
    painter: &Painter,
    rect: Rect,
    visuals: &Visuals,
    enabled: bool,
    channel: usize,
    background: Color32,
) {
    painter.rect_filled(rect, 8.0, background);
    let grid = Stroke::new(1.0, divider_color(visuals));
    for k in 1..4 {
        let t = k as f32 / 4.0;
        let x = rect.left() + t * rect.width();
        let y = rect.top() + t * rect.height();
        painter.line_segment([pos2(x, rect.top()), pos2(x, rect.bottom())], grid);
        painter.line_segment([pos2(rect.left(), y), pos2(rect.right(), y)], grid);
    }
    painter.line_segment(
        [rect.left_bottom(), rect.right_top()],
        Stroke::new(1.0, with_alpha(visuals.weak_text_color(), 90)),
    );
    let inner = rect.shrink(6.0);
    let curve = |x: f32| x - 0.06 * (2.0 * PI * x).sin();
    let points: Vec<Pos2> = (0..=48)
        .map(|i| {
            let x = i as f32 / 48.0;
            pos2(
                inner.left() + x * inner.width(),
                inner.bottom() - curve(x).clamp(0.0, 1.0) * inner.height(),
            )
        })
        .collect();
    let color = channel_color(channel).unwrap_or(visuals.strong_text_color());
    let color = if enabled {
        color
    } else {
        color.gamma_multiply(0.4)
    };
    painter.add(Shape::line(points, Stroke::new(2.0, color)));
    for x in [0.25_f32, 0.75] {
        painter.circle(
            pos2(
                inner.left() + x * inner.width(),
                inner.bottom() - curve(x) * inner.height(),
            ),
            5.0,
            visuals.panel_fill,
            Stroke::new(2.0, color),
        );
    }
}

/// The histogram in `rect`: clipping toggles in its top corners, the channel
/// in the top left, and with `dock` a button that moves it between the panel
/// and the photo.
fn histogram(
    ui: &mut Ui,
    rect: Rect,
    look: &Look,
    shadows: &mut bool,
    highlights: &mut bool,
    dock: Option<&mut bool>,
    background: Color32,
) {
    let painter = ui.painter().clone();
    let visuals = ui.visuals().clone();
    painter.rect_filled(rect, 10.0, background);
    let plot = rect.shrink2(vec2(10.0, 8.0));
    for k in 1..4 {
        let x = plot.left() + plot.width() * k as f32 / 4.0;
        painter.line_segment(
            [pos2(x, plot.top()), pos2(x, plot.bottom())],
            Stroke::new(1.0, divider_color(&visuals)),
        );
    }
    let bins = histogram_bins(look);
    let mut mesh = Mesh::default();
    let fill = with_alpha(
        lerp_color(visuals.text_color(), visuals.extreme_bg_color, 0.3),
        210,
    );
    let column = plot.width() / bins.len() as f32;
    for (index, bin) in bins.iter().enumerate() {
        let x = plot.left() + index as f32 * column;
        let top = plot.bottom() - bin * plot.height();
        let base = mesh.vertices.len() as u32;
        mesh.colored_vertex(pos2(x, top), fill);
        mesh.colored_vertex(pos2(x + column, top), fill);
        mesh.colored_vertex(pos2(x, plot.bottom()), fill);
        mesh.colored_vertex(pos2(x + column, plot.bottom()), fill);
        mesh.add_triangle(base, base + 1, base + 2);
        mesh.add_triangle(base + 1, base + 3, base + 2);
    }
    painter.add(Shape::mesh(mesh));

    for (left, on, color, tooltip) in [
        (
            true,
            shadows,
            Color32::from_rgb(90, 150, 255),
            "Shadow clipping",
        ),
        (
            false,
            highlights,
            Color32::from_rgb(255, 90, 90),
            "Highlight clipping",
        ),
    ] {
        let corner = if left {
            Rect::from_min_size(rect.min + vec2(4.0, 4.0), Vec2::splat(18.0))
        } else {
            Rect::from_min_size(
                pos2(rect.right() - 22.0, rect.top() + 4.0),
                Vec2::splat(18.0),
            )
        };
        let response = ui
            .interact(
                corner,
                ui.id().with((tooltip, rect.min.x as i32)),
                Sense::click(),
            )
            .on_hover_text(tooltip);
        if response.clicked() {
            *on = !*on;
        }
        let color = if *on {
            color
        } else {
            visuals.weak_text_color()
        };
        paint_icon(&painter, corner.shrink(1.0), Icon::Triangle, color);
    }
    let channel = painter.text(
        pos2(rect.left() + 26.0, rect.top() + 13.0),
        Align2::LEFT_CENTER,
        "RGB",
        FontId::proportional(10.0),
        visuals.weak_text_color(),
    );
    chevron(
        &painter,
        pos2(channel.right() + 8.0, channel.center().y),
        true,
        visuals.weak_text_color(),
    );
    if let Some(dock) = dock {
        let (icon, tooltip) = if *dock {
            (Icon::Dock, "Show in the panel")
        } else {
            (Icon::PopOut, "Show over the photo")
        };
        let rect = Rect::from_min_size(rect.right_bottom() - vec2(28.0, 28.0), Vec2::splat(24.0));
        child(ui, rect, ("histogram-dock", rect.min.x as i32), |ui| {
            if icon_button(ui, icon, 24.0, tooltip, false).clicked() {
                *dock = !*dock;
            }
        });
    }
}

/// The colour that marks a selected photo or item: the accent, lighter in
/// dark themes so it stands out against dark surfaces and photos.
fn selection_color(visuals: &Visuals) -> Color32 {
    let accent = visuals.selection.bg_fill;
    if visuals.dark_mode {
        lerp_color(accent, Color32::WHITE, 0.35)
    } else {
        accent
    }
}

/// The ring around a selected photo: a small gap, then a thick bright line.
fn paint_selection_ring(painter: &Painter, rect: Rect, radius: f32, visuals: &Visuals) {
    painter.rect_stroke(
        rect.expand(5.0),
        radius + 5.0,
        Stroke::new(3.0, selection_color(visuals)),
        StrokeKind::Inside,
    );
}

/// A translucent surface for what floats over the photo.
fn overlay_surface(painter: &Painter, rect: Rect, radius: f32, visuals: &Visuals) {
    painter.rect(
        rect,
        radius,
        with_alpha(visuals.panel_fill, 214),
        Stroke::new(1.0, with_alpha(divider_color(visuals), 220)),
        StrokeKind::Inside,
    );
}

/// Rounds `rect`'s corners by painting `background` over them.
fn round_corners(painter: &Painter, rect: Rect, radius: f32, background: Color32) {
    let mut mesh = Mesh::default();
    for (corner, center, start) in [
        (rect.left_top(), rect.left_top() + vec2(radius, radius), PI),
        (
            rect.right_top(),
            rect.right_top() + vec2(-radius, radius),
            PI * 1.5,
        ),
        (
            rect.right_bottom(),
            rect.right_bottom() + vec2(-radius, -radius),
            0.0,
        ),
        (
            rect.left_bottom(),
            rect.left_bottom() + vec2(radius, -radius),
            PI * 0.5,
        ),
    ] {
        let base = mesh.vertices.len() as u32;
        mesh.colored_vertex(corner, background);
        for step in 0..=8 {
            let angle = start + PI * 0.5 * step as f32 / 8.0;
            mesh.colored_vertex(center + radius * vec2(angle.cos(), angle.sin()), background);
        }
        for step in 0..8 {
            mesh.add_triangle(base, base + 1 + step, base + 2 + step);
        }
    }
    painter.add(Shape::mesh(mesh));
}

fn heading(ui: &mut Ui, spec: Spec, text: &str) {
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), spec.header.min(36.0)),
        Sense::hover(),
    );
    ui.painter().text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(spec.body + 1.0),
        ui.visuals().strong_text_color(),
    );
}

fn divider(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().line_segment(
        [rect.left_center(), rect.right_center()],
        Stroke::new(1.0, divider_color(ui.visuals())),
    );
}

/// A small switch; on uses the strong neutral colour, not the accent.
fn switch(ui: &mut Ui, on: &mut bool, spec: Spec) -> Response {
    let size = if spec.touch() {
        vec2(36.0, 20.0)
    } else {
        vec2(28.0, 16.0)
    };
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
    }
    paint_switch(ui.painter(), rect, *on, ui.visuals());
    response
}

fn paint_switch(painter: &Painter, rect: Rect, on: bool, visuals: &Visuals) {
    let radius = rect.height() / 2.0;
    let knob = radius - 3.0;
    if on {
        painter.rect_filled(rect, radius, visuals.strong_text_color());
        painter.circle_filled(
            pos2(rect.right() - radius, rect.center().y),
            knob,
            visuals.panel_fill,
        );
    } else {
        let outline = track_color(visuals);
        painter.rect_stroke(rect, radius, Stroke::new(1.2, outline), StrokeKind::Inside);
        painter.circle_filled(pos2(rect.left() + radius, rect.center().y), knob, outline);
    }
}

/// The one way to add another item to a list: a full-width row with a dashed
/// outline, a plus and a label. It turns solid on hover.
fn add_row(ui: &mut Ui, text: &str, height: f32) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let visuals = ui.visuals().clone();
    let corner = radius(ui);
    let painter = ui.painter();
    let outline = track_color(&visuals);
    let color = if response.hovered() {
        painter.rect(
            rect,
            corner,
            visuals.widgets.hovered.weak_bg_fill,
            Stroke::new(1.0, outline),
            StrokeKind::Inside,
        );
        visuals.strong_text_color()
    } else {
        let r = rect.shrink(0.5);
        let k = corner.min(r.height() / 2.0);
        // Rounded dashes: straight sides between quarter arcs.
        let mut points = Vec::new();
        for (center, start) in [
            (r.left_top() + vec2(k, k), PI),
            (r.right_top() + vec2(-k, k), PI * 1.5),
            (r.right_bottom() + vec2(-k, -k), 0.0),
            (r.left_bottom() + vec2(k, -k), PI * 0.5),
        ] {
            for step in 0..=6 {
                let angle = start + PI * 0.5 * step as f32 / 6.0;
                points.push(center + k * vec2(angle.cos(), angle.sin()));
            }
        }
        points.push(points[0]);
        painter.extend(Shape::dashed_line(
            &points,
            Stroke::new(1.0, outline),
            5.0,
            4.0,
        ));
        visuals.text_color()
    };
    let font = egui::TextStyle::Button.resolve(ui.style());
    let galley = painter.layout_no_wrap(text.to_owned(), font, color);
    let total = 14.0 + 8.0 + galley.size().x;
    let left = rect.center().x - total / 2.0;
    paint_icon(
        painter,
        Rect::from_min_size(pos2(left, rect.center().y - 7.0), Vec2::splat(14.0)),
        Icon::Plus,
        color,
    );
    painter.galley(
        pos2(left + 22.0, rect.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
    response
}

/// An icon button that shows a frame only on hover or selection.
fn icon_button(ui: &mut Ui, icon: Icon, edge: f32, tooltip: &str, selected: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(edge), Sense::click());
    let visuals = ui.visuals();
    let corner = radius(ui).min(edge / 2.0);
    if selected {
        ui.painter()
            .rect_filled(rect, corner, with_alpha(visuals.selection.bg_fill, 80));
    } else if response.hovered() {
        ui.painter()
            .rect_filled(rect, corner, visuals.widgets.hovered.weak_bg_fill);
    }
    paint_icon(
        ui.painter(),
        Rect::from_center_size(rect.center(), Vec2::splat(edge * 0.5)),
        icon,
        visuals.text_color(),
    );
    response.on_hover_text(tooltip)
}

/// An eye, struck through and weak when hidden.
fn paint_eye(painter: &Painter, rect: Rect, visible: bool, visuals: &Visuals) {
    let color = if visible {
        visuals.text_color()
    } else {
        visuals.weak_text_color()
    };
    let icon = if visible { Icon::Eye } else { Icon::EyeSlash };
    paint_icon(painter, rect, icon, color);
}

/// `text`, shortened with an ellipsis to fit `width`.
fn elide(painter: &Painter, text: &str, font: &FontId, width: f32) -> String {
    let fits = |candidate: &str| {
        painter
            .layout_no_wrap(candidate.to_owned(), font.clone(), Color32::WHITE)
            .size()
            .x
            <= width
    };
    if fits(text) {
        return text.to_owned();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let candidate = format!("{}…", chars.iter().collect::<String>().trim_end());
        if fits(&candidate) {
            return candidate;
        }
    }
    "…".to_owned()
}

fn status_chip(painter: &Painter, photo: Rect, text: &str) {
    let galley =
        painter.layout_no_wrap(text.to_owned(), FontId::proportional(13.0), Color32::WHITE);
    let size = galley.size() + vec2(24.0, 12.0);
    let rect = Rect::from_center_size(
        pos2(photo.center().x, photo.top() + 14.0 + size.y / 2.0),
        size,
    );
    painter.rect_filled(rect, size.y / 2.0, Color32::from_black_alpha(170));
    painter.galley(rect.min + vec2(12.0, 6.0), galley, Color32::WHITE);
}

fn chevron(painter: &Painter, center: Pos2, open: bool, color: Color32) {
    moduwu_design::paint_disclosure_triangle(painter, center, if open { 1.0 } else { 0.0 }, color);
}

// ---------------------------------------------------------------------------
// Colours

fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    let [r, g, b, _] = color.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(r, g, b, alpha)
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let a = a.to_srgba_unmultiplied();
    let b = b.to_srgba_unmultiplied();
    let mix = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(mix(0), mix(1), mix(2), mix(3))
}

/// Dividers between sections.
fn divider_color(visuals: &Visuals) -> Color32 {
    lerp_color(visuals.panel_fill, visuals.text_color(), 0.14)
}

/// Slider tracks and switch outlines, kept at about 3:1 against the panel.
fn track_color(visuals: &Visuals) -> Color32 {
    let amount = if visuals.dark_mode { 0.42 } else { 0.55 };
    lerp_color(visuals.panel_fill, visuals.text_color(), amount)
}

/// Text colours, which Moduwu's palettes leave to egui's defaults.
struct TextColors {
    strong: Color32,
    normal: Color32,
    weak: Color32,
}

/// Applies `design` with Moduwu's palette or with the reworked colours (the
/// same hues, text at 12:1 or more, weak text at 5.4:1 or more, an accent
/// dark enough for white text at 4.6:1 or more), and rounder corners.
fn apply_theme(ctx: &egui::Context, design: Design, metrics: Metrics, reworked: bool, corner: f32) {
    let colors = reworked.then(|| reworked_colors(design));
    let theme = match &colors {
        Some((palette, _)) if design.is_dark() => Theme::dark(*palette),
        Some((palette, _)) => Theme::light(*palette),
        None => design.theme(),
    };
    theme.apply_with_metrics(ctx, metrics);
    let egui_theme = ctx.theme();
    let mut style = (*ctx.style_of(egui_theme)).clone();
    if let Some((_, text)) = &colors {
        let widgets = &mut style.visuals.widgets;
        widgets.noninteractive.fg_stroke.color = text.normal;
        widgets.inactive.fg_stroke.color = text.normal;
        widgets.hovered.fg_stroke.color = text.strong;
        widgets.active.fg_stroke.color = text.strong;
        widgets.open.fg_stroke.color = text.strong;
        style.visuals.weak_text_color = Some(text.weak);
        // Text on the accent (selected segments) is white in every theme.
        style.visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    }
    let round = CornerRadius::same(corner as u8);
    let widgets = &mut style.visuals.widgets;
    widgets.noninteractive.corner_radius = round;
    widgets.inactive.corner_radius = round;
    widgets.hovered.corner_radius = round;
    widgets.active.corner_radius = round;
    widgets.open.corner_radius = round;
    let fade = style.spacing.scroll.fade;
    style.spacing.scroll = egui::style::ScrollStyle::solid();
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.bar_inner_margin = 6.0;
    style.spacing.scroll.bar_outer_margin = 2.0;
    style.spacing.scroll.fade = fade;
    style.visuals.menu_corner_radius = CornerRadius::same((corner + 4.0) as u8);
    style.visuals.window_corner_radius = CornerRadius::same((corner + 6.0) as u8);
    ctx.set_style_of(egui_theme, style);
}

/// The label column of a section's one-line rows: as wide as its longest
/// label, up to 45% of the row. `None` means two-line rows, also when a label
/// would not fit, since a dragged control cannot show a cut-off label in a
/// tooltip.
fn label_column(ui: &Ui, spec: Spec, params: &[Param]) -> Option<f32> {
    if !spec.one_line {
        return None;
    }
    let font = FontId::proportional(spec.body);
    let widest = params
        .iter()
        .map(|param| {
            ui.painter()
                .layout_no_wrap(param.label.to_owned(), font.clone(), Color32::WHITE)
                .size()
                .x
        })
        .fold(0.0, f32::max);
    (widest <= ui.available_width() * 0.45).then_some(widest + 4.0)
}

/// A slider row: plain value text, an always visible track, a centre mark for
/// values centred on zero. Double-click the label or the thumb to reset.
fn slider_row(
    ui: &mut Ui,
    spec: Spec,
    param: &Param,
    value: &mut f32,
    label_width: Option<f32>,
    enabled: bool,
) {
    let visuals = ui.visuals().clone();
    let fade = |color: Color32| {
        if enabled {
            color
        } else {
            color.gamma_multiply(0.4)
        }
    };
    let accent = fade(visuals.selection.bg_fill);
    let width = ui.available_width();
    let height = if label_width.is_some() {
        spec.row
    } else {
        spec.row.max(44.0)
    };
    let (row, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let (label_rect, value_rect, track_rect) = if let Some(label_width) = label_width {
        let label = Rect::from_min_size(row.min, vec2(label_width, row.height()));
        let value = Rect::from_min_max(pos2(row.right() - spec.value_width, row.top()), row.max);
        let track = Rect::from_min_max(
            pos2(label.right() + 8.0, row.top()),
            pos2(value.left() - 8.0, row.bottom()),
        );
        (label, value, track)
    } else {
        let line = 18.0;
        let top = row.top() + 3.0;
        let label = Rect::from_min_size(pos2(row.left(), top), vec2(row.width() * 0.7, line));
        let value = Rect::from_min_max(
            pos2(row.right() - spec.value_width, top),
            pos2(row.right(), top + line),
        );
        let track = Rect::from_min_max(pos2(row.left(), label.bottom()), row.max);
        (label, value, track)
    };
    let id = ui.id().with(("slider", param.key, row.min.y as i32));
    let label_response = ui.interact(label_rect, id.with("label"), Sense::click());
    let track_response = ui.interact(track_rect, id.with("track"), Sense::click_and_drag());
    let radius = spec.thumb;
    let start = track_rect.left() + radius;
    let end = track_rect.right() - radius;
    if enabled {
        if track_response.dragged() || track_response.clicked() {
            if let Some(pointer) = track_response.interact_pointer_pos() {
                let t = ((pointer.x - start) / (end - start)).clamp(0.0, 1.0);
                *value = param.min + t * (param.max - param.min);
            }
        }
        if label_response.double_clicked() || track_response.double_clicked() {
            *value = param.default;
        }
    }

    let painter = ui.painter().clone();
    let font = FontId::proportional(spec.body);
    let modified = (*value - param.default).abs() > 1e-4;
    painter.text(
        label_rect.left_center(),
        Align2::LEFT_CENTER,
        param.label,
        font.clone(),
        fade(visuals.text_color()),
    );
    painter.text(
        value_rect.right_center(),
        Align2::RIGHT_CENTER,
        format_value(param, *value),
        font,
        fade(if modified {
            visuals.strong_text_color()
        } else {
            visuals.weak_text_color()
        }),
    );

    let center_y = track_rect.center().y;
    let x_of = |v: f32| start + (v - param.min) / (param.max - param.min) * (end - start);
    let thumb_x = x_of(*value);
    let track = Rect::from_min_max(pos2(start, center_y - 2.0), pos2(end, center_y + 2.0));
    let base = fade(track_color(&visuals));
    match param.track {
        Track::Temperature => gradient_track(&painter, track, enabled, |t| {
            lerp_color(
                Color32::from_rgb(80, 140, 255),
                Color32::from_rgb(255, 176, 60),
                t,
            )
        }),
        Track::Tint => gradient_track(&painter, track, enabled, |t| {
            lerp_color(
                Color32::from_rgb(80, 200, 110),
                Color32::from_rgb(220, 90, 220),
                t,
            )
        }),
        Track::Centered => {
            painter.rect_filled(track, 2.0, base);
            let zero = x_of(0.0);
            let (a, b) = if thumb_x < zero {
                (thumb_x, zero)
            } else {
                (zero, thumb_x)
            };
            painter.rect_filled(
                Rect::from_min_max(pos2(a, track.top()), pos2(b, track.bottom())),
                2.0,
                accent,
            );
            painter.line_segment(
                [pos2(zero, center_y - 6.0), pos2(zero, center_y + 6.0)],
                Stroke::new(1.5, base),
            );
        }
        Track::FromLeft => {
            painter.rect_filled(track, 2.0, base);
            painter.rect_filled(
                Rect::from_min_max(track.min, pos2(thumb_x, track.bottom())),
                2.0,
                accent,
            );
        }
    }
    let thumb = pos2(thumb_x, center_y);
    if enabled && (track_response.hovered() || track_response.dragged()) {
        painter.circle_filled(
            thumb,
            radius + 5.0,
            with_alpha(visuals.selection.bg_fill, 60),
        );
    }
    let (fill, border) = if visuals.dark_mode {
        (Color32::from_gray(232), Color32::from_gray(60))
    } else {
        (Color32::WHITE, Color32::from_gray(140))
    };
    painter.circle(thumb, radius, fade(fill), Stroke::new(1.0, fade(border)));

    // The finger covers the value field, so touch shows the value above it.
    if spec.touch() && track_response.dragged() {
        let text = format_value(param, *value);
        let bubble = Rect::from_center_size(thumb - vec2(0.0, 34.0), vec2(64.0, 28.0));
        painter.rect_filled(bubble, 14.0, visuals.selection.bg_fill);
        painter.text(
            bubble.center(),
            Align2::CENTER_CENTER,
            text,
            FontId::proportional(14.0),
            Color32::WHITE,
        );
    }
}

fn format_value(param: &Param, value: f32) -> String {
    let step = 10_f32.powi(-(param.decimals as i32));
    let value = if value.abs() < step / 2.0 { 0.0 } else { value };
    let text = format!("{value:.*}", param.decimals);
    let sign = if param.track == Track::Centered && value > 0.0 {
        "+"
    } else {
        ""
    };
    format!("{sign}{text}{}", param.unit)
}

fn gradient_track(
    painter: &Painter,
    track: Rect,
    enabled: bool,
    color_at: impl Fn(f32) -> Color32,
) {
    let steps = 24;
    let mut mesh = Mesh::default();
    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        let x = track.left() + t * track.width();
        let color = if enabled {
            color_at(t)
        } else {
            color_at(t).gamma_multiply(0.4)
        };
        mesh.colored_vertex(pos2(x, track.top()), color);
        mesh.colored_vertex(pos2(x, track.bottom()), color);
    }
    for step in 0..steps as u32 {
        let a = step * 2;
        mesh.add_triangle(a, a + 1, a + 2);
        mesh.add_triangle(a + 1, a + 3, a + 2);
    }
    painter.add(Shape::mesh(mesh));
}

/// The reworked colours of each design. Contrast ratios against the panel are
/// in `apply_theme`'s documentation.
fn reworked_colors(design: Design) -> (Palette, TextColors) {
    let rgb = Color32::from_rgb;
    let gray = Color32::from_gray;
    match design {
        Design::ObsidianBlue => (
            Palette {
                accent: rgb(68, 119, 171),
                primary: rgb(68, 119, 171),
                on_primary: Color32::WHITE,
                accent_bright: rgb(126, 170, 213),
                hyperlink: rgb(126, 170, 213),
                border: rgb(52, 57, 66),
                panel: rgb(24, 26, 31),
                window: rgb(18, 20, 24),
                faint: rgb(31, 34, 40),
                extreme: rgb(12, 14, 17),
                inactive: rgb(36, 39, 46),
                inactive_stroke: rgb(78, 85, 98),
                hovered: rgb(46, 50, 59),
                hovered_stroke: rgb(98, 106, 121),
                open: rgb(42, 46, 54),
                open_stroke: rgb(88, 96, 110),
            },
            TextColors {
                strong: rgb(244, 246, 250),
                normal: rgb(214, 219, 227),
                weak: rgb(150, 157, 168),
            },
        ),
        Design::ObsidianRed => (
            Palette {
                accent: rgb(166, 70, 86),
                primary: rgb(166, 70, 86),
                on_primary: Color32::WHITE,
                accent_bright: rgb(211, 111, 125),
                hyperlink: rgb(222, 125, 137),
                border: rgb(60, 49, 53),
                panel: rgb(25, 22, 24),
                window: rgb(18, 16, 18),
                faint: rgb(34, 29, 31),
                extreme: rgb(11, 10, 11),
                inactive: rgb(40, 34, 36),
                inactive_stroke: rgb(92, 72, 78),
                hovered: rgb(52, 43, 46),
                hovered_stroke: rgb(118, 88, 96),
                open: rgb(46, 38, 41),
                open_stroke: rgb(104, 78, 85),
            },
            TextColors {
                strong: rgb(250, 244, 246),
                normal: rgb(226, 214, 218),
                weak: rgb(166, 150, 156),
            },
        ),
        Design::PlainGreyDark => (
            Palette {
                accent: gray(112),
                primary: gray(236),
                on_primary: gray(27),
                accent_bright: gray(165),
                hyperlink: gray(200),
                border: gray(56),
                panel: gray(27),
                window: gray(20),
                faint: gray(35),
                extreme: gray(13),
                inactive: gray(40),
                inactive_stroke: gray(84),
                hovered: gray(50),
                hovered_stroke: gray(104),
                open: gray(45),
                open_stroke: gray(94),
            },
            TextColors {
                strong: gray(246),
                normal: gray(218),
                weak: gray(158),
            },
        ),
        Design::Porcelain => (
            Palette {
                accent: rgb(216, 46, 109),
                primary: rgb(216, 46, 109),
                on_primary: Color32::WHITE,
                accent_bright: rgb(240, 128, 168),
                hyperlink: rgb(176, 30, 88),
                border: rgb(214, 204, 208),
                panel: rgb(248, 245, 246),
                window: rgb(255, 252, 253),
                faint: rgb(241, 236, 238),
                extreme: rgb(232, 224, 227),
                inactive: rgb(240, 234, 236),
                inactive_stroke: rgb(160, 142, 150),
                hovered: rgb(232, 222, 226),
                hovered_stroke: rgb(140, 120, 129),
                open: rgb(226, 214, 219),
                open_stroke: rgb(130, 110, 119),
            },
            TextColors {
                strong: rgb(28, 20, 24),
                normal: rgb(52, 42, 47),
                weak: rgb(104, 90, 97),
            },
        ),
        Design::DaylightBlue => (
            Palette {
                accent: rgb(22, 112, 232),
                primary: rgb(22, 112, 232),
                on_primary: Color32::WHITE,
                accent_bright: rgb(110, 166, 240),
                hyperlink: rgb(18, 90, 190),
                border: rgb(206, 214, 225),
                panel: rgb(244, 247, 251),
                window: rgb(252, 253, 255),
                faint: rgb(236, 241, 247),
                extreme: rgb(225, 232, 241),
                inactive: rgb(235, 240, 247),
                inactive_stroke: rgb(140, 155, 176),
                hovered: rgb(224, 232, 242),
                hovered_stroke: rgb(120, 136, 160),
                open: rgb(216, 226, 239),
                open_stroke: rgb(110, 128, 152),
            },
            TextColors {
                strong: rgb(16, 24, 36),
                normal: rgb(38, 48, 64),
                weak: rgb(86, 98, 116),
            },
        ),
        Design::PlainGreyLight => (
            Palette {
                accent: gray(116),
                primary: gray(30),
                on_primary: Color32::WHITE,
                accent_bright: gray(170),
                hyperlink: gray(40),
                border: gray(208),
                panel: gray(242),
                window: gray(251),
                faint: gray(235),
                extreme: gray(226),
                inactive: gray(234),
                inactive_stroke: gray(150),
                hovered: gray(224),
                hovered_stroke: gray(130),
                open: gray(218),
                open_stroke: gray(120),
            },
            TextColors {
                strong: gray(20),
                normal: gray(44),
                weak: gray(98),
            },
        ),
    }
}

// ---------------------------------------------------------------------------
// The painted photo

/// An edit applied to the painted scene. Values are normalised to -1..1,
/// except exposure in stops.
#[derive(Clone, Copy, Default)]
struct Look {
    exposure: f32,
    contrast: f32,
    highlights: f32,
    shadows: f32,
    whites: f32,
    blacks: f32,
    warmth: f32,
    tint: f32,
    vibrance: f32,
    saturation: f32,
    vignette: f32,
}

impl Look {
    /// The filmstrip's other photos.
    fn variant(index: usize) -> Self {
        Self {
            exposure: (index % 3) as f32 * 0.35 - 0.35,
            warmth: ((index * 37) % 10) as f32 / 10.0 - 0.5,
            saturation: ((index * 53) % 7) as f32 / 10.0 - 0.3,
            ..Self::default()
        }
    }

    fn rgb(&self, color: [u8; 3]) -> [f32; 3] {
        let mut rgb = color.map(|channel| channel as f32 / 255.0);
        let gain = 2_f32.powf(self.exposure);
        for channel in &mut rgb {
            *channel *= gain;
        }
        rgb[0] *= 1.0 + self.warmth * 0.35;
        rgb[2] *= 1.0 - self.warmth * 0.35;
        rgb[1] *= 1.0 - self.tint * 0.12;
        for channel in &mut rgb {
            let x = *channel;
            let mut y = (x - 0.5) * (1.0 + self.contrast * 0.6) + 0.5;
            y += self.shadows * 0.25 * (1.0 - x).clamp(0.0, 1.0).powi(2);
            y += self.highlights * 0.25 * x.clamp(0.0, 1.0).powi(2);
            y += self.whites * 0.12 * x + self.blacks * 0.08 * (1.0 - x);
            *channel = y;
        }
        let luma = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
        let max = rgb.iter().copied().fold(f32::MIN, f32::max);
        let min = rgb.iter().copied().fold(f32::MAX, f32::min);
        let amount = 1.0 + self.saturation + self.vibrance * (1.0 - (max - min)).max(0.0);
        rgb.map(|channel| luma + (channel - luma) * amount)
    }

    /// The graded colour, and whether it clips in the highlights or shadows.
    fn grade(&self, color: [u8; 3]) -> (Color32, bool, bool) {
        let rgb = self.rgb(color);
        let to_u8 = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        (
            Color32::from_rgb(to_u8(rgb[0]), to_u8(rgb[1]), to_u8(rgb[2])),
            rgb.iter().any(|&v| v >= 1.0),
            rgb.iter().all(|&v| v <= 0.02),
        )
    }
}

/// Which clipping warnings the photo shows.
#[derive(Clone, Copy, Default)]
struct Warn {
    shadows: bool,
    highlights: bool,
}

const SKY_TOP: [u8; 3] = [48, 128, 200];
const SKY_BOTTOM: [u8; 3] = [146, 188, 226];
const SUN: [u8; 3] = [252, 250, 238];
const FAR_TOP: [u8; 3] = [74, 116, 140];
const FAR_BOTTOM: [u8; 3] = [60, 98, 120];
const NEAR_TOP: [u8; 3] = [72, 142, 92];
const NEAR_BOTTOM: [u8; 3] = [52, 112, 70];
const GROUND_TOP: [u8; 3] = [96, 162, 72];
const GROUND_BOTTOM: [u8; 3] = [64, 128, 52];

fn far_ridge(t: f32) -> f32 {
    0.42 + 0.08 * (t * 7.0).sin() + 0.04 * (t * 13.0 + 1.0).sin()
}

fn near_ridge(t: f32) -> f32 {
    0.64 + 0.05 * (t * 4.0 + 2.0).sin() + 0.02 * (t * 11.0).sin()
}

fn ground_ridge(t: f32) -> f32 {
    0.83 + 0.02 * (t * 3.0 + 0.5).sin()
}

/// Adds the area between two edges (fractions of `rect`'s height, by
/// horizontal position) with a vertical colour gradient.
fn band(
    mesh: &mut Mesh,
    rect: Rect,
    steps: usize,
    top: impl Fn(f32) -> f32,
    bottom: impl Fn(f32) -> f32,
    top_color: Color32,
    bottom_color: Color32,
) {
    let base = mesh.vertices.len() as u32;
    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        let x = rect.left() + t * rect.width();
        mesh.colored_vertex(pos2(x, rect.top() + top(t) * rect.height()), top_color);
        mesh.colored_vertex(
            pos2(x, rect.top() + bottom(t) * rect.height()),
            bottom_color,
        );
    }
    for step in 0..steps as u32 {
        let a = base + step * 2;
        mesh.add_triangle(a, a + 1, a + 2);
        mesh.add_triangle(a + 1, a + 3, a + 2);
    }
}

fn paint_scene(painter: &Painter, rect: Rect, look: &Look, steps: usize, warn: Warn) {
    let (sky_top, ..) = look.grade(SKY_TOP);
    let (sky_bottom, sky_clips, _) = look.grade(SKY_BOTTOM);
    let (sun, sun_clips, _) = look.grade(SUN);
    let (far_top, ..) = look.grade(FAR_TOP);
    let (far_bottom, ..) = look.grade(FAR_BOTTOM);
    let (near_top, ..) = look.grade(NEAR_TOP);
    let (near_bottom, ..) = look.grade(NEAR_BOTTOM);
    let (ground_top, ..) = look.grade(GROUND_TOP);
    let (ground_bottom, _, ground_crushed) = look.grade(GROUND_BOTTOM);

    let mut sky = Mesh::default();
    band(&mut sky, rect, 1, |_| 0.0, |_| 1.0, sky_top, sky_bottom);
    painter.add(Shape::mesh(sky));
    if warn.highlights && sky_clips {
        paint_region(
            painter,
            rect,
            Region::Sky,
            Color32::from_rgba_unmultiplied(255, 40, 40, 150),
        );
    }
    let sun_color = if warn.highlights && sun_clips {
        Color32::from_rgb(255, 50, 50)
    } else {
        sun
    };
    painter.circle_filled(
        pos2(
            rect.left() + 0.73 * rect.width(),
            rect.top() + 0.22 * rect.height(),
        ),
        0.06 * rect.height(),
        sun_color,
    );
    let mut land = Mesh::default();
    band(
        &mut land,
        rect,
        steps,
        far_ridge,
        |_| 1.0,
        far_top,
        far_bottom,
    );
    band(
        &mut land,
        rect,
        steps,
        near_ridge,
        |_| 1.0,
        near_top,
        near_bottom,
    );
    band(
        &mut land,
        rect,
        steps,
        ground_ridge,
        |_| 1.0,
        ground_top,
        ground_bottom,
    );
    painter.add(Shape::mesh(land));
    if warn.shadows && ground_crushed {
        paint_region(
            painter,
            rect,
            Region::Ground,
            Color32::from_rgba_unmultiplied(60, 120, 255, 150),
        );
    }
    if look.vignette.abs() > 0.01 {
        paint_vignette(painter, rect, look.vignette);
    }
}

fn paint_region(painter: &Painter, rect: Rect, region: Region, color: Color32) {
    let mut mesh = Mesh::default();
    match region {
        Region::Sky => band(&mut mesh, rect, 48, |_| 0.0, far_ridge, color, color),
        Region::Ground => band(&mut mesh, rect, 48, near_ridge, |_| 1.0, color, color),
    }
    painter.add(Shape::mesh(mesh));
}

fn paint_vignette(painter: &Painter, rect: Rect, amount: f32) {
    let (columns, rows) = (16_u32, 12_u32);
    let mut mesh = Mesh::default();
    for row in 0..=rows {
        for column in 0..=columns {
            let u = column as f32 / columns as f32;
            let v = row as f32 / rows as f32;
            let d = ((u - 0.5).powi(2) + (v - 0.5).powi(2)).sqrt() / 0.707;
            let strength = ((d - 0.45) / 0.55).clamp(0.0, 1.0).powi(2);
            let alpha = (strength * amount.abs() * 230.0) as u8;
            let color = if amount < 0.0 {
                Color32::from_black_alpha(alpha)
            } else {
                Color32::from_white_alpha(alpha)
            };
            mesh.colored_vertex(
                pos2(
                    rect.left() + u * rect.width(),
                    rect.top() + v * rect.height(),
                ),
                color,
            );
        }
    }
    for row in 0..rows {
        for column in 0..columns {
            let a = row * (columns + 1) + column;
            let b = a + columns + 1;
            mesh.add_triangle(a, a + 1, b);
            mesh.add_triangle(a + 1, b + 1, b);
        }
    }
    painter.add(Shape::mesh(mesh));
}

fn paint_crop(painter: &Painter, photo: Rect, aspect: Option<f32>) {
    let inner = photo.shrink(photo.height() * 0.06);
    let crop = fit(inner, aspect.unwrap_or(inner.aspect_ratio()));
    let shade = Color32::from_black_alpha(130);
    for rect in [
        Rect::from_min_max(photo.min, pos2(photo.right(), crop.top())),
        Rect::from_min_max(pos2(photo.left(), crop.bottom()), photo.max),
        Rect::from_min_max(
            pos2(photo.left(), crop.top()),
            pos2(crop.left(), crop.bottom()),
        ),
        Rect::from_min_max(
            pos2(crop.right(), crop.top()),
            pos2(photo.right(), crop.bottom()),
        ),
    ] {
        painter.rect_filled(rect, 0.0, shade);
    }
    let thin = Stroke::new(1.0, Color32::from_white_alpha(110));
    for k in 1..3 {
        let t = k as f32 / 3.0;
        let x = crop.left() + t * crop.width();
        let y = crop.top() + t * crop.height();
        painter.line_segment([pos2(x, crop.top()), pos2(x, crop.bottom())], thin);
        painter.line_segment([pos2(crop.left(), y), pos2(crop.right(), y)], thin);
    }
    painter.rect_stroke(
        crop,
        0.0,
        Stroke::new(1.5, Color32::WHITE),
        StrokeKind::Middle,
    );
    for x in [crop.left(), crop.center().x, crop.right()] {
        for y in [crop.top(), crop.center().y, crop.bottom()] {
            if x != crop.center().x || y != crop.center().y {
                painter.circle_filled(pos2(x, y), 5.0, Color32::WHITE);
            }
        }
    }
}

/// A 72-bin luminance histogram of the painted scene under `look`.
fn histogram_bins(look: &Look) -> [f32; 72] {
    let regions = [
        (SKY_TOP, SKY_BOTTOM, 0.40),
        (FAR_TOP, FAR_BOTTOM, 0.22),
        (NEAR_TOP, NEAR_BOTTOM, 0.20),
        (GROUND_TOP, GROUND_BOTTOM, 0.18),
    ];
    let mut bins = [0.0_f32; 72];
    let luma =
        |rgb: [f32; 3]| (0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]).clamp(0.0, 1.0);
    for (top, bottom, weight) in regions {
        let a = luma(look.rgb(top));
        let b = luma(look.rgb(bottom));
        for k in 0..16 {
            let center = a + (b - a) * k as f32 / 15.0;
            for (index, bin) in bins.iter_mut().enumerate() {
                let x = index as f32 / 71.0;
                *bin += weight / 16.0 * (-((x - center) / 0.035).powi(2)).exp();
            }
        }
    }
    let max = bins.iter().copied().fold(0.0, f32::max).max(1e-6);
    bins.map(|bin| bin / max * 0.92)
}

fn fit(bounds: Rect, aspect: f32) -> Rect {
    let size = if bounds.width() / bounds.height() > aspect {
        vec2(bounds.height() * aspect, bounds.height())
    } else {
        vec2(bounds.width(), bounds.width() / aspect)
    };
    Rect::from_center_size(bounds.center(), size)
}
