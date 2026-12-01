use egui::{self, Align, InnerResponse, Layout, Margin, Response, RichText, Ui};

use crate::menus::MenuItem;

use crate::metrics::{control_height, Metrics, CONTROL_HEIGHT, SPACE_SM, SPACE_XS};
use crate::responsive::ResponsiveWidth;

pub fn heading_with_help(ui: &mut Ui, title: impl Into<RichText>, help: &str) {
    ui.heading(title).on_hover_text(help);
}

pub fn strong_with_help(ui: &mut Ui, title: impl Into<RichText>, help: &str) {
    ui.label(title.into().strong()).on_hover_text(help);
}

pub fn checkbox_with_help(
    ui: &mut Ui,
    checked: &mut bool,
    label: impl Into<egui::WidgetText>,
    help: &str,
) -> Response {
    let width = ui.available_width().max(1.0);
    ui.allocate_ui_with_layout(
        egui::vec2(width, control_height(ui)),
        Layout::left_to_right(Align::Center),
        |ui| ui.checkbox(checked, label).on_hover_text(help),
    )
    .inner
}

/// A [`crate::toggle_row`] with `help` as its tooltip.
pub fn toggle_with_help(
    ui: &mut Ui,
    checked: &mut bool,
    label: impl Into<egui::WidgetText>,
    help: &str,
) -> Response {
    crate::switch::toggle_row(ui, checked, label).on_hover_text(help)
}

pub fn property_row<R>(
    ui: &mut Ui,
    label: impl Into<egui::WidgetText>,
    add_control: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    let width = ui.available_width().max(1.0);
    ui.allocate_ui_with_layout(
        egui::vec2(width, control_height(ui)),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.label(label);
            ui.with_layout(Layout::right_to_left(Align::Center), add_control)
                .inner
        },
    )
}

pub fn form_row<R>(
    ui: &mut Ui,
    label: impl Into<egui::WidgetText>,
    preferred_control_width: f32,
    add_control: impl FnOnce(&mut Ui, f32) -> R,
) -> InnerResponse<R> {
    if ResponsiveWidth::from_width(ui.available_width()).is_compact() {
        ui.vertical(|ui| {
            ui.label(label);
            let width = ui.available_width().max(1.0);
            add_control(ui, width)
        })
    } else {
        property_row(ui, label, |ui| {
            let width = preferred_control_width.min(ui.available_width().max(1.0));
            add_control(ui, width)
        })
    }
}

pub fn form_row_with_help<R>(
    ui: &mut Ui,
    label: &str,
    preferred_control_width: f32,
    help: &str,
    add_control: impl FnOnce(&mut Ui, f32) -> R,
) -> InnerResponse<R> {
    if ResponsiveWidth::from_width(ui.available_width()).is_compact() {
        ui.vertical(|ui| {
            let width = ui.available_width().max(1.0);
            ui.allocate_ui_with_layout(
                egui::vec2(width, Metrics::of(ui.ctx()).help_button_edge),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.label(label).on_hover_text(help);
                },
            );
            let width = ui.available_width().max(1.0);
            add_control(ui, width)
        })
    } else {
        let width = ui.available_width().max(1.0);
        ui.allocate_ui_with_layout(
            egui::vec2(width, control_height(ui)),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.label(label).on_hover_text(help);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let width = preferred_control_width.min(ui.available_width().max(1.0));
                    add_control(ui, width)
                })
                .inner
            },
        )
    }
}

pub fn singleline_text_edit<'a>(text: &'a mut dyn egui::TextBuffer) -> egui::TextEdit<'a> {
    egui::TextEdit::singleline(text)
        .vertical_align(Align::Center)
        .margin(Margin::symmetric(SPACE_SM as i8, SPACE_XS as i8))
        .min_size(egui::vec2(0.0, CONTROL_HEIGHT))
}

/// A dropdown `width` wide whose field reads `selected_text`; see
/// [`ComboBox`].
pub fn combo_box(
    id_salt: impl egui::AsIdSalt,
    selected_text: impl Into<egui::WidgetText>,
    width: f32,
) -> ComboBox {
    ComboBox {
        id_salt: egui::Id::new(id_salt),
        selected_text: selected_text.into(),
        width,
        height: None,
        title: None,
    }
}

/// A dropdown: a field reading the current choice that lists the choices
/// when clicked. On pointer layouts they open in a popup below the field; on
/// touch layouts in a menu sheet rising from the bottom of the viewport, with
/// the [`ComboBox::title`] in its header and each choice a full-width row of
/// touch height. A click on a choice closes either.
#[must_use = "show it with `show_ui`"]
pub struct ComboBox {
    id_salt: egui::Id,
    selected_text: egui::WidgetText,
    width: f32,
    height: Option<f32>,
    title: Option<String>,
}

impl ComboBox {
    /// The popup's maximum height; a sheet's follows the viewport.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// What the choices set, which a sheet names in its header.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Shows the field and, while open, the choices `add_contents` adds,
    /// such as `selectable_value` rows. Returns the field's response and
    /// what `add_contents` returned while the choices showed.
    pub fn show_ui<R>(
        self,
        ui: &mut Ui,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<Option<R>> {
        let text = self.selected_text.text().to_owned();
        let response = ui
            .push_id(self.id_salt, |ui| {
                dropdown_button(ui, self.selected_text, self.width)
            })
            .inner;
        let enabled = ui.is_enabled();
        response.widget_info(|| {
            let mut info = egui::WidgetInfo::new(egui::WidgetType::ComboBox);
            info.enabled = enabled;
            info.label = self.title.clone();
            info.current_text_value = Some(text.clone());
            info
        });
        let ctx = ui.ctx().clone();
        if !Metrics::of(&ctx).touch_layout {
            let height = self.height.unwrap_or(ui.spacing().combo_height);
            let inner = egui::Popup::menu(&response)
                .width(response.rect.width())
                .close_behavior(egui::PopupCloseBehavior::CloseOnClick)
                .style(crate::menus::menu_popup_style())
                .show(|ui| {
                    ui.set_min_width(ui.available_width());
                    egui::ScrollArea::vertical()
                        .max_height(height)
                        .show(ui, |ui| {
                            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                            add_contents(ui)
                        })
                        .inner
                })
                .map(|popup| popup.inner);
            return InnerResponse::new(inner, response);
        }
        if response.clicked() {
            crate::menu_sheet::open(&ctx, response.id);
        }
        let title = self.title;
        let inner = crate::menu_sheet::show(&ctx, response.id, |ui| {
            if let Some(title) = &title {
                crate::menu_sheet::title(ui, title);
            }
            sheet_choices(ui, add_contents)
        });
        InnerResponse::new(inner, response)
    }
}

/// A labelled trigger for a custom dropdown menu, with the same chevron
/// and rounded frame as a combo box.
pub fn dropdown_button(ui: &mut Ui, label: impl Into<egui::WidgetText>, width: f32) -> Response {
    let metrics = Metrics::of(ui.ctx());
    let height = if metrics.touch_layout {
        48.0
    } else {
        metrics.control_height
    };
    let size = egui::vec2(width, height);
    ui.allocate_ui_with_layout(size, *ui.layout(), |ui| {
        let caret = ui.id().with("caret");
        let background = ui.painter().add(egui::Shape::Noop);
        let button = egui::Button::new(())
            .left_text(label.into())
            .right_text(egui::Atom::custom(caret, egui::Vec2::splat(14.0)))
            .frame(true)
            .fill(egui::Color32::TRANSPARENT)
            .stroke(egui::Stroke::NONE)
            .truncate()
            .min_size(size);
        let output = button.atom_ui(ui);
        crate::buttons::paint_action(
            ui,
            background,
            &output.response,
            crate::ButtonKind::Secondary,
        );
        for (_, rect) in output.custom_rects() {
            let color = ui.style().interact(&output.response).text_color();
            paint_combo_caret(ui, rect, color);
        }
        output.response
    })
    .inner
}

fn paint_combo_caret(ui: &Ui, rect: egui::Rect, color: egui::Color32) {
    crate::paint_icon(ui.painter(), rect, crate::Icon::CaretDown, color);
}

/// One checked dropdown choice. Selecting it closes either popup or sheet,
/// including when the row is activated with the keyboard.
pub fn combo_value<T: PartialEq>(
    ui: &mut Ui,
    value: &mut T,
    option: T,
    label: impl Into<egui::WidgetText>,
) -> Response {
    let selected = *value == option;
    let mut response = ui.add(MenuItem::new(label).selected(selected));
    if response.clicked() {
        if !selected {
            *value = option;
            response.mark_changed();
        }
        ui.close();
    }
    response
}

/// A dropdown's choices in a sheet: `add_contents`'s rows stretched across
/// the sheet at touch height. A tap on a row closes the sheet, as a click in
/// a dropdown's popup closes it.
fn sheet_choices<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    ui.with_layout(Layout::top_down_justified(Align::Min), |ui| {
        let row_height = Metrics::of(ui.ctx()).control_height;
        ui.spacing_mut().interact_size.y = row_height;
        let inner = add_contents(ui);
        let rows = ui.min_rect();
        // The tap that opened the sheet may lie where its rows appear.
        let tapped = crate::menu_sheet::pressed_since_open(ui.ctx())
            && ui.input(|input| {
                input.pointer.any_click()
                    && input
                        .pointer
                        .interact_pos()
                        .is_some_and(|position| rows.contains(position))
            });
        if tapped {
            ui.close();
        }
        inner
    })
    .inner
}

pub fn form_combo(
    ui: &mut Ui,
    label: impl Into<egui::WidgetText>,
    id_salt: impl egui::AsIdSalt,
    selected_text: impl Into<egui::WidgetText>,
    preferred_width: f32,
    add_contents: impl FnOnce(&mut Ui),
) {
    let label = label.into();
    let title = label.text().to_owned();
    form_row(ui, label, preferred_width, |ui, width| {
        combo_box(id_salt, selected_text, width)
            .title(title)
            .show_ui(ui, add_contents);
    });
}

pub fn responsive_combo_box<R>(
    ui: &mut Ui,
    id_salt: impl egui::AsIdSalt,
    selected_text: impl Into<egui::WidgetText>,
    width: f32,
    item_count: usize,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<Option<R>> {
    let popup_style = ui.ctx().global_style();
    let spacing = &popup_style.spacing;
    let item_count_f32 = item_count as f32;
    let item_spacing_count = item_count.saturating_sub(1) as f32;
    let popup_height = item_count_f32 * spacing.interact_size.y
        + item_spacing_count * spacing.item_spacing.y
        + spacing.menu_margin.sum().y
        + 2.0 * ui.visuals().window_stroke.width
        + 4.0;
    let content_height = ui.ctx().content_rect().height();
    let popup_fits_viewport = content_height >= popup_height;

    let context = ui.ctx().clone();
    let theme = context.theme();
    let original_style = context.style_of(theme);
    if original_style.spacing.default_area_size.y < popup_height {
        context.style_mut_of(theme, |style| {
            style.spacing.default_area_size.y = popup_height;
        });
    }

    let response = combo_box((id_salt, popup_fits_viewport), selected_text, width)
        .height(content_height)
        .show_ui(ui, add_contents);

    context.set_style_of(theme, original_style);
    response
}

pub fn form_combo_with_help(
    ui: &mut Ui,
    label: &str,
    id_salt: impl egui::AsIdSalt,
    selected_text: impl Into<egui::WidgetText>,
    preferred_width: f32,
    help: &str,
    add_contents: impl FnOnce(&mut Ui),
) {
    form_row_with_help(ui, label, preferred_width, help, |ui, width| {
        combo_box(id_salt, selected_text, width)
            .title(label)
            .show_ui(ui, add_contents)
            .response
            .on_hover_text(help);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn property_rows_share_control_height_and_vertical_alignment() {
        egui::__run_test_ui(|ui| {
            ui.set_width(360.0);
            let row = property_row(ui, "Mode", |ui| {
                ui.add_sized([96.0, CONTROL_HEIGHT], egui::Button::new("Value"))
            });
            assert_eq!(row.response.rect.height(), CONTROL_HEIGHT);
            assert!((row.inner.rect.center().y - row.response.rect.center().y).abs() < 0.001);
        });
    }

    #[test]
    fn form_rows_expand_in_compact_mode_and_cap_controls_after_breakpoint() {
        fn offered_control_width(width: f32) -> f32 {
            let ctx = egui::Context::default();
            let mut offered = 0.0;
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width, 200.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    ui.set_width(width);
                    form_row(ui, "Quality", 220.0, |ui, control_width| {
                        offered = control_width;
                        ui.add_sized([control_width, CONTROL_HEIGHT], egui::Button::new("Value"));
                    });
                },
            )
            .drop_without_applying_deltas();
            offered
        }

        assert!(offered_control_width(400.0) > 300.0);
        assert!((offered_control_width(600.0) - 220.0).abs() < 0.001);
        assert!((offered_control_width(900.0) - 220.0).abs() < 0.001);
    }

    /// The sheet rises over the bottom of the screen, where a field low on
    /// a phone sits: the tap that opens it lands where its rows appear and
    /// must not close it again. A later tap on a choice picks it and closes
    /// the sheet.
    #[test]
    fn a_tap_opens_a_touch_combo_wherever_its_field_is() {
        use crate::test_support::touch;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(412.0, 915.0));
        for field_top in [80.0, 420.0, 640.0, 820.0] {
            let ctx = egui::Context::default();
            crate::Metrics::ANDROID.install(&ctx);
            let choice = std::cell::Cell::new(0);
            // Runs a frame and returns where the field and, while the sheet
            // shows, the third choice are.
            let frame = |events: Vec<egui::Event>| {
                let mut field = egui::Rect::NOTHING;
                let mut third = egui::Rect::NOTHING;
                ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        ui.add_space(field_top);
                        field = combo_box("white-balance", "As shot", 200.0)
                            .title("White balance")
                            .show_ui(ui, |ui| {
                                for option in 0..4 {
                                    let mut value = choice.get();
                                    let row = combo_value(
                                        ui,
                                        &mut value,
                                        option,
                                        format!("Preset {option}"),
                                    );
                                    choice.set(value);
                                    if option == 2 {
                                        third = row.rect;
                                    }
                                }
                            })
                            .response
                            .rect;
                    },
                )
                .textures_delta
                .clear();
                (field, third)
            };
            let tap = frame(Vec::new()).0.center();
            frame(touch(egui::TouchPhase::Start, tap));
            frame(touch(egui::TouchPhase::End, tap));
            frame(vec![egui::Event::PointerGone]);
            let (_, third) = frame(Vec::new());
            assert!(
                crate::menu_sheet_open(&ctx),
                "the sheet closed after the tap that opened it, field at {field_top}"
            );
            assert_eq!(choice.get(), 0);

            let pick = third.center();
            frame(touch(egui::TouchPhase::Start, pick));
            frame(touch(egui::TouchPhase::End, pick));
            frame(vec![egui::Event::PointerGone]);
            frame(Vec::new());
            assert_eq!(
                choice.get(),
                2,
                "a tap on a choice picks it, field at {field_top}"
            );
            assert!(!crate::menu_sheet_open(&ctx));
        }
    }
}
