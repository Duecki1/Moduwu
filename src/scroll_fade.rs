//! Edge shades, and the fades scroll areas draw with them where content
//! continues past an edge.
//!
//! egui's own scroll fade is a straight ramp from the background colour to
//! clear, weakened while little content is hidden. The ramp's end shows as a
//! line, and a weakened fade leaves the content visible where it is cut off.
//! [`ScrollFade`] draws [`edge_shade`]s instead and the theme turns egui's
//! fade off.

use egui::scroll_area::ScrollAreaOutput;
use egui::{pos2, Color32, Direction, Mesh, Rect, ScrollArea, Shape, Ui};

/// How far a scroll area's fade reaches into its content, in points, once
/// at least that much content is hidden past the edge. While less is hidden
/// the fade reaches only as far as the hidden content, so it grows from
/// nothing as a list starts to scroll and the content always disappears
/// fully at the edge.
pub const SCROLL_FADE_REACH: f32 = 28.0;

/// Bands an edge shade's curve is drawn with; the triangles between them
/// interpolate linearly.
const SHADE_BANDS: usize = 32;

/// A shade of `color` over `rect`, `color` itself along the edge the
/// `direction` starts from, clearing towards the opposite edge.
///
/// The opacity eases out with smoothstep, whose slope is zero at both ends,
/// so neither end shows an edge; a linear or piecewise-linear ramp shows one
/// at every kink. Painted over content in the colour behind it, the content
/// dissolves into that background.
pub fn edge_shade(rect: Rect, direction: Direction, color: Color32) -> Shape {
    let mut mesh = Mesh::default();
    for band in 0..=SHADE_BANDS {
        let t = band as f32 / SHADE_BANDS as f32;
        let opacity = 1.0 - t * t * (3.0 - 2.0 * t);
        let color = color.gamma_multiply(opacity);
        let (start, end) = match direction {
            Direction::TopDown => {
                let y = egui::lerp(rect.y_range(), t);
                (pos2(rect.left(), y), pos2(rect.right(), y))
            }
            Direction::BottomUp => {
                let y = egui::lerp(rect.bottom()..=rect.top(), t);
                (pos2(rect.left(), y), pos2(rect.right(), y))
            }
            Direction::LeftToRight => {
                let x = egui::lerp(rect.x_range(), t);
                (pos2(x, rect.top()), pos2(x, rect.bottom()))
            }
            Direction::RightToLeft => {
                let x = egui::lerp(rect.right()..=rect.left(), t);
                (pos2(x, rect.top()), pos2(x, rect.bottom()))
            }
        };
        mesh.colored_vertex(start, color);
        mesh.colored_vertex(end, color);
        if band > 0 {
            let first = (2 * band - 2) as u32;
            mesh.add_triangle(first, first + 1, first + 2);
            mesh.add_triangle(first + 1, first + 3, first + 2);
        }
    }
    Shape::mesh(mesh)
}

/// Shows a [`ScrollArea`] whose content fades out at each edge it continues
/// past ([`SCROLL_FADE_REACH`]), into the colour of the frames around the
/// area, as egui's fade would.
///
/// The fades are painted over the content and under the scroll bars. On a
/// surface painted without a frame the colour is unknown and nothing fades;
/// content cannot fade into a translucent surface either, so such a surface
/// leaves its frame out on purpose.
pub trait ScrollFade {
    /// [`ScrollArea::show`], with the edges faded.
    fn show_faded<R>(
        self,
        ui: &mut Ui,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> ScrollAreaOutput<R>;

    /// [`ScrollArea::show_viewport`], with the edges faded.
    fn show_viewport_faded<R>(
        self,
        ui: &mut Ui,
        add_contents: impl FnOnce(&mut Ui, Rect) -> R,
    ) -> ScrollAreaOutput<R>;
}

impl ScrollFade for ScrollArea {
    fn show_faded<R>(
        self,
        ui: &mut Ui,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> ScrollAreaOutput<R> {
        self.show_viewport_faded(ui, |ui, _| add_contents(ui))
    }

    fn show_viewport_faded<R>(
        self,
        ui: &mut Ui,
        add_contents: impl FnOnce(&mut Ui, Rect) -> R,
    ) -> ScrollAreaOutput<R> {
        // Where the fades go is known only once the area has ended, but they
        // belong between the content and the bars the area paints as it
        // ends: a slot is kept after the content and filled in afterwards,
        // with the content's clip.
        let mut slot = None;
        let output = self.show_viewport(ui, |ui, viewport| {
            let painter = ui.painter().clone();
            let inner = add_contents(ui, viewport);
            slot = Some((painter.add(Shape::Noop), painter, ui.stack().bg_color()));
            inner
        });
        if let Some((index, painter, background)) = slot {
            painter.set(index, scroll_fades(&output, background));
        }
        output
    }
}

/// The fades of a shown scroll area over a `background` colour.
fn scroll_fades<R>(output: &ScrollAreaOutput<R>, background: Color32) -> Shape {
    if background == Color32::TRANSPARENT {
        return Shape::Noop;
    }
    let rect = output.inner_rect;
    let before = output.state.offset;
    let after = output.content_size - rect.size() - before;
    let reach = |hidden: f32| hidden.min(SCROLL_FADE_REACH);
    let mut fades = Vec::new();
    if before.y > 0.0 {
        let band = rect.with_max_y(rect.top() + reach(before.y));
        fades.push(edge_shade(band, Direction::TopDown, background));
    }
    if after.y > 0.0 {
        let band = rect.with_min_y(rect.bottom() - reach(after.y));
        fades.push(edge_shade(band, Direction::BottomUp, background));
    }
    if before.x > 0.0 {
        let band = rect.with_max_x(rect.left() + reach(before.x));
        fades.push(edge_shade(band, Direction::LeftToRight, background));
    }
    if after.x > 0.0 {
        let band = rect.with_min_x(rect.right() - reach(after.x));
        fades.push(edge_shade(band, Direction::RightToLeft, background));
    }
    Shape::Vec(fades)
}
