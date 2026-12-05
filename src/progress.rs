//! A progress bar: a pill-shaped track whose accent fill eases towards each
//! new value, with a soft sheen sweeping along the fill while work runs, or a
//! sweeping segment while the amount of work is unknown.

use egui::{self, Color32, Id, Pos2, Rect, Response, Sense, Ui};
use std::time::Duration;

/// Height of a [`progress_bar`] in points.
pub const PROGRESS_BAR_HEIGHT: f32 = 8.0;

/// Seconds the fill takes to catch up with a larger value, so steps of a few
/// percent read as steady progress.
const CATCH_UP_SECONDS: f32 = 0.35;
/// Seconds the sheen takes to cross the fill.
const SHEEN_PERIOD: f64 = 1.8;
/// Seconds the segment of an indeterminate bar takes to cross the track.
const SWEEP_PERIOD: f64 = 1.4;
/// Width of an indeterminate bar's segment, as a share of the track.
const SEGMENT_SHARE: f32 = 0.32;
/// Time between the frames of a running bar's animation: 30 a second, which
/// keeps its motion smooth without repainting a 120 Hz display at its full
/// rate for as long as the work runs.
const ANIMATION_FRAME: Duration = Duration::from_nanos(1_000_000_000 / 30);

/// A progress bar as wide as the available space. `progress` is the completed
/// share in `0..=1`, or `None` while it cannot be measured. `label` names the
/// task for assistive technology, which sees a progress indicator with its
/// whole percent.
///
/// The bar animates (the fill easing towards a new value, the sheen and the
/// indeterminate sweep) only while the style's `animation_time` is above
/// zero, so turning animations off leaves a still bar. A running animation
/// repaints at most [`ANIMATION_FRAME`] apart.
pub fn progress_bar(ui: &mut Ui, progress: Option<f32>, label: &str) -> Response {
    let width = ui.available_width().max(PROGRESS_BAR_HEIGHT * 4.0);
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, PROGRESS_BAR_HEIGHT), Sense::hover());
    let progress = progress.map(|progress| {
        if progress.is_finite() {
            progress.clamp(0.0, 1.0)
        } else {
            0.0
        }
    });
    let enabled = ui.is_enabled();
    response.widget_info(|| {
        let mut info =
            egui::WidgetInfo::labeled(egui::WidgetType::ProgressIndicator, enabled, label);
        info.value = progress.map(|progress| (f64::from(progress) * 100.0).floor());
        info
    });
    if progress.is_some() {
        ui.ctx().accesskit_node_builder(response.id, |builder| {
            builder.set_min_numeric_value(0.0);
            builder.set_max_numeric_value(100.0);
        });
    }
    if !ui.is_rect_visible(rect) {
        return response;
    }

    let animated = ui.style().animation_time > 0.0 && enabled;
    let visuals = ui.visuals();
    let radius = rect.height() * 0.5;
    let painter = ui.painter();
    painter.rect_filled(rect, radius, track_color(visuals));
    let accent = if enabled {
        visuals.selection.bg_fill
    } else {
        visuals.selection.bg_fill.gamma_multiply(0.4)
    };
    let time = ui.input(|input| input.time);

    let Some(progress) = progress else {
        let phase = if animated {
            request_animation_frame(ui);
            ease_in_out((time / SWEEP_PERIOD).fract() as f32)
        } else {
            0.5
        };
        let segment = rect.width() * SEGMENT_SHARE;
        let left = egui::lerp((rect.left() - segment)..=rect.right(), phase);
        let span = Rect::from_x_y_ranges(
            left.max(rect.left())..=(left + segment).min(rect.right()),
            rect.y_range(),
        );
        if span.width() > 0.5 {
            painter.rect_filled(span, radius, accent);
        }
        return response;
    };

    let ctx = ui.ctx();
    let shown = FillEase::shown(ctx, response.id.with("fill"), progress, time, animated);
    if animated && (shown < progress || progress < 1.0) {
        request_animation_frame(ui);
    }
    if shown <= 0.0 {
        return response;
    }
    // Never thinner than a dot, so the first percent shows as a round cap.
    let fill_width = (rect.width() * shown).max(rect.height());
    let fill = Rect::from_min_size(rect.min, egui::vec2(fill_width, rect.height()));
    painter.rect_filled(fill, radius, accent);

    if animated && progress < 1.0 {
        // The sheen stays clear of the rounded ends, where the rectangle
        // clipping it would show beyond the fill.
        let inner = fill.shrink2(egui::vec2(radius, 0.0));
        if inner.width() > 1.0 {
            let band = (fill.width() * 0.4).clamp(PROGRESS_BAR_HEIGHT * 3.0, 160.0);
            let phase = (time / SHEEN_PERIOD).fract() as f32;
            let left = egui::lerp((fill.left() - band)..=fill.right(), phase);
            let highlight = if visuals.dark_mode {
                Color32::from_white_alpha(70)
            } else {
                Color32::from_white_alpha(110)
            };
            painter
                .with_clip_rect(inner.intersect(painter.clip_rect()))
                .add(sheen(fill.y_range(), left, band, highlight));
        }
    }
    response
}

/// Asks for the animation's next frame [`ANIMATION_FRAME`] after this one.
/// egui starts a delayed repaint one predicted frame time early, so that it is
/// shown on time; that time is added back, or the bar would repaint faster.
fn request_animation_frame(ui: &Ui) {
    let frame_time =
        ui.input(|input| Duration::try_from_secs_f32(input.predicted_dt).unwrap_or_default());
    ui.ctx().request_repaint_after(ANIMATION_FRAME + frame_time);
}

/// The fill's easing from `from` at `start` up to `to`, linear over
/// [`CATCH_UP_SECONDS`]. Kept in the context's memory rather than egui's
/// animations, which repaint every frame while they run.
#[derive(Clone, Copy)]
struct FillEase {
    from: f32,
    to: f32,
    start: f64,
}

impl FillEase {
    fn at(self, time: f64) -> f32 {
        let t = ((time - self.start) / f64::from(CATCH_UP_SECONDS)).clamp(0.0, 1.0) as f32;
        egui::lerp(self.from..=self.to, t)
    }

    /// The fill shown for `progress` at `time`: it eases up to a larger value
    /// and drops at once to a smaller one, as when a new task starts. Without
    /// animation, and on the bar's first frame, it shows `progress` at once.
    fn shown(ctx: &egui::Context, id: Id, progress: f32, time: f64, animated: bool) -> f32 {
        let previous = ctx.data(|data| data.get_temp::<Self>(id));
        let ease = match previous {
            Some(ease) if animated && ease.at(time) <= progress => {
                if ease.to == progress {
                    ease
                } else {
                    Self {
                        from: ease.at(time),
                        to: progress,
                        start: time,
                    }
                }
            }
            _ => Self {
                from: progress,
                to: progress,
                start: time,
            },
        };
        ctx.data_mut(|data| data.insert_temp(id, ease));
        ease.at(time)
    }
}

/// A recessed track, a little off the surface towards the text colour, so
/// the accent fill stands out even where the accent is a neutral grey.
fn track_color(visuals: &egui::Visuals) -> Color32 {
    visuals.window_fill.lerp_to_gamma(
        visuals.text_color(),
        if visuals.dark_mode { 0.12 } else { 0.14 },
    )
}

/// Smooth start and end of a sweep across `0..=1`.
fn ease_in_out(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// A band from `left`, `width` wide, rising from clear to `highlight` at its
/// middle and fading out again.
fn sheen(y: egui::Rangef, left: f32, width: f32, highlight: Color32) -> egui::Mesh {
    let mut mesh = egui::Mesh::default();
    for (x, color) in [
        (left, Color32::TRANSPARENT),
        (left + width * 0.5, highlight),
        (left + width, Color32::TRANSPARENT),
    ] {
        mesh.colored_vertex(Pos2::new(x, y.min), color);
        mesh.colored_vertex(Pos2::new(x, y.max), color);
    }
    for column in 0..2 {
        let top = column * 2;
        mesh.add_triangle(top, top + 1, top + 2);
        mesh.add_triangle(top + 1, top + 3, top + 2);
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    fn accessibility_node(
        progress: Option<f32>,
    ) -> (egui::accesskit::Role, Option<String>, Option<f64>) {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            progress_bar(ui, progress, "Exporting");
        });
        output.textures_delta.clear();
        let update = output
            .platform_output
            .accesskit_update
            .expect("AccessKit output is enabled");
        update
            .nodes
            .iter()
            .map(|(_, node)| node)
            .find(|node| node.role() == egui::accesskit::Role::ProgressIndicator)
            .map(|node| {
                (
                    node.role(),
                    node.label().map(str::to_owned),
                    node.numeric_value(),
                )
            })
            .expect("the bar is a progress indicator")
    }

    fn repaint_delay(progress: Option<f32>) -> std::time::Duration {
        let ctx = egui::Context::default();
        let mut delay = std::time::Duration::MAX;
        // egui repaints its first two frames itself; the last eases the fill
        // towards a larger value.
        let earlier = progress.map(|_| 0.1);
        for (frame, progress) in [earlier, earlier, progress].into_iter().enumerate() {
            let input = egui::RawInput {
                time: Some(frame as f64 * 0.1),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                progress_bar(ui, progress, "Exporting");
            });
            output.textures_delta.clear();
            delay = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        }
        delay
    }

    #[test]
    fn a_running_bar_repaints_at_its_animation_rate() {
        assert_eq!(repaint_delay(Some(0.5)), ANIMATION_FRAME);
        assert_eq!(repaint_delay(None), ANIMATION_FRAME);
        assert_eq!(
            repaint_delay(Some(1.0)),
            ANIMATION_FRAME,
            "the fill still eases up to a finished task"
        );
    }

    #[test]
    fn the_bar_reports_its_task_and_whole_percent_to_accessibility() {
        let (_, label, value) = accessibility_node(Some(0.506));
        assert_eq!(label.as_deref(), Some("Exporting"));
        assert_eq!(value, Some(50.0));

        let (_, label, value) = accessibility_node(None);
        assert_eq!(label.as_deref(), Some("Exporting"));
        assert_eq!(value, None, "an unmeasured task has no value");
    }
}
