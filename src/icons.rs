//! Phosphor glyphs for shared controls alongside icons supplied by the app.

use egui::epaint::text::{FontInsert, FontPriority, InsertFontFamily};
use egui::{Align2, Color32, FontData, FontFamily, FontId, Painter, Pos2, Rect};
use egui_phosphor::bold;

pub(crate) fn install(ctx: &egui::Context) {
    // Use the same name as egui_phosphor::add_to_fonts, so apps that already
    // supply Phosphor Bold keep their existing font order.
    ctx.add_font(FontInsert::new(
        "phosphor",
        FontData::from_static(egui_phosphor::Variant::Bold.font_bytes()),
        vec![InsertFontFamily {
            family: FontFamily::Proportional,
            priority: FontPriority::Lowest,
        }],
    ));
}

/// A shared Phosphor icon or a glyph supplied by the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph<'a> {
    Icon(Icon),
    Text(&'a str),
}

impl From<Icon> for Glyph<'_> {
    fn from(icon: Icon) -> Self {
        Self::Icon(icon)
    }
}

impl<'a> From<&'a str> for Glyph<'a> {
    fn from(text: &'a str) -> Self {
        Self::Text(text)
    }
}

impl<'a> From<&'a String> for Glyph<'a> {
    fn from(text: &'a String) -> Self {
        Self::Text(text)
    }
}

impl Glyph<'_> {
    /// Draws the glyph centred at `center` with the given font size.
    pub fn paint(self, painter: &Painter, center: Pos2, size: f32, color: Color32) {
        let glyph = match self {
            Self::Icon(icon) => icon.glyph(),
            Self::Text(glyph) => glyph,
        };
        painter.text(
            center,
            Align2::CENTER_CENTER,
            glyph,
            FontId::proportional(size),
            color,
        );
    }

    /// Whether the glyph shows nothing, like an empty text.
    pub fn is_empty(self) -> bool {
        matches!(self, Self::Text(text) if text.is_empty())
    }
}

/// A Phosphor icon used in shared controls. The names describe its role.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Sliders,
    Palette,
    Crop,
    Mask,
    Retouch,
    Export,
    Undo,
    Redo,
    Compare,
    Gear,
    Back,
    More,
    Eye,
    EyeSlash,
    Reset,
    Panel,
    Plus,
    Minus,
    Intersect,
    Check,
    CaretDown,
    CaretLeft,
    CaretRight,
    Collapse,
    Expand,
    Close,
    PopOut,
    Dock,
    Info,
    Copy,
    Paste,
    Histogram,
    FlipH,
    FlipV,
    Sun,
    Triangle,
    Curve,
    Droplet,
    Aperture,
    Sparkle,
    Lens,
    Person,
    Mountains,
    Cloud,
    People,
    Cube,
    Brush,
    Gradient,
    Radial,
    Pen,
    Frame,
    HalfCircle,
    Layers,
    Blur,
    Hexagon,
    Motion,
    Rays,
    TiltShift,
    Sharpen,
    Glow,
    Bulb,
    Neon,
    Beams,
    EdgeGlow,
    Pixelate,
    Fringe,
    Fog,
    Smoke,
    Grain,
    Vignette,
    Camera,
    Film,
    Rectangle,
    RectangleDashed,
    Square,
    Pencil,
    Image,
    Play,
    Pause,
    Trash,
    Share,
    /// Opens a folder of files.
    Folder,
    /// How a grid of thumbnails is laid out.
    Grid,
    /// Picks another random variation.
    Shuffle,
    /// Brings files into the app.
    Import,
    /// A set of colour swatches, such as a channel mixer.
    Swatches,
    /// Merges focus steps into one sharp image.
    FocusStack,
    Panorama,
}

impl Icon {
    /// The Phosphor glyph for this icon.
    pub const fn glyph(self) -> &'static str {
        match self {
            Self::Sliders => bold::SLIDERS_HORIZONTAL,
            Self::Palette => bold::PALETTE,
            Self::Crop => bold::CROP,
            Self::Mask => bold::SELECTION,
            Self::Retouch => bold::BANDAIDS,
            Self::Export => bold::EXPORT,
            Self::Undo => bold::ARROW_U_UP_LEFT,
            Self::Redo => bold::ARROW_U_UP_RIGHT,
            Self::Compare => bold::CIRCLE_HALF,
            Self::Gear => bold::GEAR,
            Self::Back => bold::ARROW_LEFT,
            Self::More => bold::DOTS_THREE,
            Self::Eye => bold::EYE,
            Self::EyeSlash => bold::EYE_SLASH,
            Self::Reset => bold::ARROW_COUNTER_CLOCKWISE,
            Self::Panel => bold::SIDEBAR_SIMPLE,
            Self::Plus => bold::PLUS,
            Self::Minus => bold::MINUS,
            Self::Intersect => bold::INTERSECT,
            Self::Check => bold::CHECK,
            Self::CaretDown => bold::CARET_DOWN,
            Self::CaretLeft => bold::CARET_LEFT,
            Self::CaretRight => bold::CARET_RIGHT,
            Self::Collapse => bold::CARET_DOUBLE_RIGHT,
            Self::Expand => bold::CARET_DOUBLE_LEFT,
            Self::Close => bold::X,
            Self::PopOut => bold::ARROW_SQUARE_OUT,
            Self::Dock => bold::SIDEBAR,
            Self::Info => bold::INFO,
            Self::Copy => bold::COPY,
            Self::Paste => bold::CLIPBOARD_TEXT,
            Self::Histogram => bold::CHART_BAR,
            Self::FlipH => bold::FLIP_HORIZONTAL,
            Self::FlipV => bold::FLIP_VERTICAL,
            Self::Sun => bold::SUN,
            Self::Triangle => bold::TRIANGLE,
            Self::Curve => bold::BEZIER_CURVE,
            Self::Droplet => bold::DROP,
            Self::Aperture => bold::APERTURE,
            Self::Sparkle => bold::SPARKLE,
            Self::Lens => bold::CAMERA,
            Self::Person => bold::USER,
            Self::Mountains => bold::MOUNTAINS,
            Self::Cloud => bold::CLOUD,
            Self::People => bold::USERS,
            Self::Cube => bold::CUBE,
            Self::Brush => bold::PAINT_BRUSH,
            Self::Gradient => bold::GRADIENT,
            Self::Radial => bold::CIRCLE_DASHED,
            Self::Pen => bold::PEN_NIB,
            Self::Frame => bold::FRAME_CORNERS,
            Self::HalfCircle => bold::CIRCLE_HALF_TILT,
            Self::Layers => bold::STACK,
            Self::Blur => bold::CIRCLES_THREE,
            Self::Hexagon => bold::HEXAGON,
            Self::Motion => bold::SPEEDOMETER,
            Self::Rays => bold::SUN_HORIZON,
            Self::TiltShift => bold::FADERS_HORIZONTAL,
            Self::Sharpen => bold::TRIANGLE,
            Self::Glow => bold::STAR_FOUR,
            Self::Bulb => bold::LIGHTBULB,
            Self::Neon => bold::WAVE_SINE,
            Self::Beams => bold::FLASHLIGHT,
            Self::EdgeGlow => bold::SELECTION_FOREGROUND,
            Self::Pixelate => bold::GRID_FOUR,
            Self::Fringe => bold::CIRCLES_FOUR,
            Self::Fog => bold::WAVES,
            Self::Smoke => bold::WIND,
            Self::Grain => bold::DOTS_NINE,
            Self::Vignette => bold::PICTURE_IN_PICTURE,
            Self::Camera => bold::CAMERA,
            Self::Film => bold::FILM_STRIP,
            Self::Rectangle => bold::RECTANGLE,
            Self::RectangleDashed => bold::RECTANGLE_DASHED,
            Self::Square => bold::SQUARE,
            Self::Pencil => bold::PENCIL_SIMPLE,
            Self::Image => bold::IMAGE,
            Self::Play => bold::PLAY,
            Self::Pause => bold::PAUSE,
            Self::Trash => bold::TRASH,
            Self::Share => bold::SHARE_NETWORK,
            Self::Folder => bold::FOLDER_OPEN,
            Self::Grid => bold::SQUARES_FOUR,
            Self::Shuffle => bold::SHUFFLE,
            Self::Import => bold::DOWNLOAD_SIMPLE,
            Self::Swatches => bold::SWATCHES,
            Self::FocusStack => bold::CROSSHAIR_SIMPLE,
            Self::Panorama => bold::PANORAMA,
        }
    }
}

/// Draws the Phosphor icon in the largest square that fits `rect`.
pub fn paint_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    Glyph::from(icon).paint(
        painter,
        rect.center(),
        rect.width().min(rect.height()),
        color,
    );
}
