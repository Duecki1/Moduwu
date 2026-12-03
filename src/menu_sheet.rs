//! Menus on touch layouts: a sheet that rises from the bottom of the
//! viewport, with tall rows, where a submenu opens as a page with a back row.
//! [`crate::context_menu`] and the other menu functions show menus this way
//! on touch layouts and as popups elsewhere.
//!
//! One sheet is open at a time. As with a popup, the code that opened it adds
//! the menu's contents every frame, and a sheet whose menu is not drawn for a
//! frame closes. While a submenu's page shows, the rest of the menu runs
//! unseen, so that the submenu, which it contains, can add its page.

use egui::{
    self, Align, Align2, Color32, Context, FontId, Id, InnerResponse, Key, Layout, Modifiers,
    Response, RichText, Sense, Stroke, StrokeKind, TextWrapMode, Ui, UiBuilder, UiStackInfo,
    WidgetText,
};

use crate::buttons::close_button;
use crate::icons::{paint_icon, Glyph, Icon};
use crate::keyboard::unobscured_content_rect;
use crate::metrics::{control_height, Metrics, SPACE_SM};
use crate::modal_dialog::{backdrop_color, sheet_frame, SHEET_MAX_HEIGHT_FRACTION};
use crate::scroll_fade::ScrollFade;
use crate::switch::{paint_switch, track_size};

/// A row's height: a comfortable touch target.
const ROW_HEIGHT: f32 = 48.0;
/// From a row's edges to its icon and to its trailing chevron or switch. A
/// sheet insets its contents by as much, and rows reach out over the inset,
/// so headings, chips and other controls line up with the rows' icons.
const ROW_PADDING: f32 = 10.0;
/// The column at the start of a row that holds its icon.
const ICON_COLUMN: f32 = 36.0;
const ICON_SIZE: f32 = 20.0;
/// Size of a row's label, in points.
const ROW_TEXT_SIZE: f32 = 15.0;
/// Size of a sheet's title, in points.
const SHEET_TITLE_SIZE: f32 = 16.0;
/// Size of the chevron on a submenu row.
const CHEVRON_EDGE: f32 = 14.0;
/// The edge of the check mark on a selected choice.
const CHECK_EDGE: f32 = 16.0;
/// Sheets are no wider than this, so they stay compact on tablets.
const MAX_WIDTH: f32 = 640.0;

const TAG: &str = "moduwu-menu-sheet";

fn sheet_id() -> Id {
    Id::new("moduwu-menu-sheet")
}

fn area_id() -> Id {
    sheet_id().with("area")
}

/// The frame a submenu's page was last shown in.
fn page_shown_id() -> Id {
    sheet_id().with("page-shown")
}

/// The title `page`'s contents gave with [`title`] as they were last added,
/// which its fixed header shows.
fn header_id(page: Id) -> Id {
    sheet_id().with(("header", page))
}

/// The open sheet.
#[derive(Clone, Debug)]
struct Sheet {
    /// The menu it shows: the id of the widget that opened it.
    menu: Id,
    /// The submenus opened in it, outermost first. The last one's page shows.
    pages: Vec<Id>,
    /// The frame the sheet was last shown in.
    shown_frame: u64,
    /// When it opened, in input time. The press that opened it began
    /// earlier; only a later one acts on its rows.
    opened_at: f64,
}

/// Marks the `Ui`s a sheet's contents are added to, so that rows lay
/// themselves out for touch and submenus open pages.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tag {
    menu: Id,
    /// The menu or submenu the contents belong to. Submenu ids derive from
    /// it, so they match whether the contents show or run unseen.
    page: Id,
    /// The sheet's fill in place of the window fill, kept on submenu pages.
    fill: Option<Color32>,
}

/// The sheet `ui`'s contents are added to, if any.
pub(crate) fn tag(ui: &Ui) -> Option<Tag> {
    ui.stack()
        .iter()
        .find_map(|frame| frame.tags().get_downcast::<Tag>(TAG).copied())
}

fn tagged(tag: Tag) -> UiBuilder {
    UiBuilder::new().ui_stack_info(UiStackInfo::default().with_tag_value(TAG, tag))
}

/// The open sheet, unless its menu was not drawn in the previous frame.
fn current(ctx: &Context) -> Option<Sheet> {
    let sheet = ctx.data(|data| data.get_temp::<Sheet>(sheet_id()))?;
    if sheet.shown_frame + 1 < ctx.cumulative_frame_nr() {
        ctx.data_mut(|data| data.remove::<Sheet>(sheet_id()));
        return None;
    }
    Some(sheet)
}

fn store(ctx: &Context, sheet: Sheet) {
    ctx.data_mut(|data| data.insert_temp(sheet_id(), sheet));
    ctx.request_repaint();
}

fn close(ctx: &Context) {
    ctx.data_mut(|data| data.remove::<Sheet>(sheet_id()));
    ctx.request_repaint();
}

/// Opens `menu`'s sheet in place of any other.
pub(crate) fn open(ctx: &Context, menu: Id) {
    store(
        ctx,
        Sheet {
            menu,
            pages: Vec::new(),
            shown_frame: ctx.cumulative_frame_nr(),
            opened_at: ctx.input(|input| input.time),
        },
    );
}

/// Whether the pointer's press began after the open sheet opened. The tap
/// that opens a sheet is still in the input on the frame it appears, and its
/// position may fall on the sheet's rows; that press must not count as a
/// tap on them.
pub(crate) fn pressed_since_open(ctx: &Context) -> bool {
    current(ctx).is_some_and(|sheet| {
        ctx.input(|input| {
            input
                .pointer
                .press_start_time()
                .is_some_and(|start| start > sheet.opened_at)
        })
    })
}

/// Whether a menu is open as a sheet, which only touch layouts show. The
/// platform layer asks it to learn whether the system back button has
/// something to close.
pub fn menu_sheet_open(ctx: &Context) -> bool {
    current(ctx).is_some()
}

/// Goes back from the open sheet's submenu page, or closes the sheet when it
/// shows its menu, as the system back button does. Returns whether a sheet
/// was open.
pub fn dismiss_menu_sheet(ctx: &Context) -> bool {
    let Some(mut sheet) = current(ctx) else {
        return false;
    };
    if sheet.pages.pop().is_some() {
        store(ctx, sheet);
    } else {
        close(ctx);
    }
    true
}

/// Shows `menu`'s sheet while it is open, with `add_contents` as the menu.
pub(crate) fn show<R>(
    ctx: &Context,
    menu: Id,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    show_filled(ctx, menu, None, add_contents)
}

/// [`show`], with the sheet and its submenu pages filled with `fill` in
/// place of the window fill when it is set.
pub(crate) fn show_filled<R>(
    ctx: &Context,
    menu: Id,
    fill: Option<Color32>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let mut sheet = current(ctx).filter(|sheet| sheet.menu == menu)?;
    sheet.shown_frame = ctx.cumulative_frame_nr();
    let showing_page = !sheet.pages.is_empty();
    ctx.data_mut(|data| data.insert_temp(sheet_id(), sheet));
    let tag = Tag {
        menu,
        page: menu,
        fill,
    };
    if showing_page {
        let mut unseen = Ui::new(
            ctx.clone(),
            area_id().with("unseen"),
            tagged(tag).invisible(),
        );
        let inner = add_contents(&mut unseen);
        let frame = ctx.cumulative_frame_nr();
        if ctx.data(|data| data.get_temp::<u64>(page_shown_id())) != Some(frame) {
            // The open page's submenu is gone, or its label changed: show
            // the menu again.
            if let Some(mut sheet) = current(ctx) {
                sheet.pages.clear();
                store(ctx, sheet);
            }
        }
        return Some(inner);
    }
    let (inner, outcome) = show_page(ctx, tag, None, add_contents);
    outcome.apply(ctx);
    Some(inner)
}

/// A submenu in a sheet: a row with a chevron, and the submenu's page once
/// the row is tapped.
pub(crate) fn submenu<R>(
    ui: &mut Ui,
    tag: Tag,
    row: Row<'_, '_>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<Option<R>> {
    let title = row.label.text().to_owned();
    let id = tag.page.with(&title);
    let response = row.show(ui);
    let enabled = ui.is_enabled();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, &title));
    let Some(mut sheet) = current(ui.ctx()).filter(|sheet| sheet.menu == tag.menu) else {
        return InnerResponse::new(None, response);
    };
    let depth = sheet.pages.iter().position(|page| *page == id);
    let page = Tag {
        menu: tag.menu,
        page: id,
        fill: tag.fill,
    };
    let inner = match depth {
        // Only rows on the page that shows can be tapped.
        None => {
            if response.clicked() {
                sheet.pages.push(id);
                store(ui.ctx(), sheet);
            }
            None
        }
        // A page above this one shows; this submenu contains it.
        Some(depth) if depth + 1 < sheet.pages.len() => {
            Some(ui.scope_builder(tagged(page), add_contents).inner)
        }
        Some(_) => {
            let frame = ui.ctx().cumulative_frame_nr();
            ui.ctx()
                .data_mut(|data| data.insert_temp(page_shown_id(), frame));
            let (inner, outcome) = show_page(ui.ctx(), page, Some(&title), add_contents);
            outcome.apply(ui.ctx());
            Some(inner)
        }
    };
    InnerResponse::new(inner, response)
}

/// What the sheet does after a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Stay,
    /// The back row or Escape: back to the previous page, or closed.
    Back,
    /// A row called `ui.close()`, or the backdrop was tapped.
    Close,
}

impl Outcome {
    fn apply(self, ctx: &Context) {
        match self {
            Self::Stay => {}
            Self::Back => {
                dismiss_menu_sheet(ctx);
            }
            Self::Close => close(ctx),
        }
    }
}

/// The sheet showing a menu, or a submenu's page under a back row with its
/// `title`.
fn show_page<R>(
    ctx: &Context,
    tag: Tag,
    title: Option<&str>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> (R, Outcome) {
    let viewport = unobscured_content_rect(ctx);
    let style = ctx.global_style();
    let mut frame = sheet_frame(&style, Metrics::of(ctx));
    if let Some(fill) = tag.fill {
        frame = frame.fill(fill);
    }
    let chrome = frame.total_margin().sum();
    let inner_width = (viewport.width().min(MAX_WIDTH) - chrome.x).max(1.0);
    let max_height = viewport.height() * SHEET_MAX_HEIGHT_FRACTION - chrome.y;
    // The contents name their page while they are added, below the header
    // that shows the name: the header shows the name given the frame before.
    let header_key = header_id(tag.page);
    let header = ctx.data_mut(|data| data.remove_temp::<String>(header_key));
    let modal = egui::Modal::new(area_id())
        .area(
            egui::Modal::default_area(area_id())
                .anchor(Align2::CENTER_BOTTOM, egui::Vec2::ZERO)
                .constrain_to(viewport),
        )
        .frame(frame)
        .backdrop_color(backdrop_color(&style))
        .show(ctx, |ui| {
            ui.set_width(inner_width);
            ui.scope_builder(tagged(tag), |ui| {
                let inset =
                    egui::Frame::NONE.inner_margin(egui::Margin::symmetric(ROW_PADDING as i8, 0));
                let top = ui.cursor().top();
                let back = title
                    .is_some_and(|title| inset.show(ui, |ui| back_row(ui, title)).inner.clicked());
                // A submenu's page has its back row in place of the header.
                let close = title.is_none()
                    && header.as_deref().is_some_and(|header| {
                        inset.show(ui, |ui| header_row(ui, header)).inner.clicked()
                    });
                let rows_height = (max_height - (ui.cursor().top() - top)).max(ROW_HEIGHT);
                // The minimum lets the rows grow past the sheet's height in
                // the previous frame, which caps the space egui offers: the
                // sheet fits its rows, up to `rows_height`, on every page.
                let inner = egui::ScrollArea::vertical()
                    .id_salt(tag.page)
                    .max_height(rows_height)
                    .min_scrolled_height(rows_height)
                    .auto_shrink([false, true])
                    .show_faded(ui, |ui| {
                        // Rows are a plain list: a divider between groups
                        // is only a little space.
                        ui.visuals_mut().widgets.noninteractive.bg_stroke = egui::Stroke::NONE;
                        inset.show(ui, add_contents).inner
                    })
                    .inner;
                (inner, back, close)
            })
            .inner
        });
    if ctx.data(|data| data.get_temp::<String>(header_key)) != header {
        ctx.request_repaint();
    }
    let (inner, back, close) = modal.inner;
    let escape = || ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    let outcome = if close || modal.backdrop_response.clicked() || modal.response.should_close() {
        Outcome::Close
    } else if back || (modal.is_top_modal && !modal.any_popup_open && escape()) {
        Outcome::Back
    } else {
        Outcome::Stay
    };
    (inner, outcome)
}

/// A page's first row: a chevron pointing back, then the submenu's title.
fn back_row(ui: &mut Ui, title: &str) -> Response {
    let response = Row {
        label: RichText::new(title).strong().into(),
        icon: Some(Icon::CaretLeft.into()),
        icon_column: true,
        value: None,
        destructive: false,
        trailing: Trailing::Nothing,
    }
    .show(ui);
    let enabled = ui.is_enabled();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, "Back"));
    ui.separator();
    response
}

/// Names the sheet page whose contents `ui` adds: its fixed header shows
/// `title` and a close button above the rows, which scroll below it.
pub(crate) fn title(ui: &Ui, title: &str) {
    if let Some(tag) = tag(ui) {
        ui.ctx()
            .data_mut(|data| data.insert_temp(header_id(tag.page), title.to_owned()));
    }
}

/// A sheet's fixed header: `title`, styled as a dialog's, and a close
/// button at its end. Returns the close button's response.
fn header_row(ui: &mut Ui, title: &str) -> Response {
    let metrics = Metrics::of(ui.ctx());
    let height = metrics.control_height;
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width().max(1.0), height),
        Layout::right_to_left(Align::Center),
        |ui| {
            let close = close_button(ui, height);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let title = RichText::new(title).strong().size(SHEET_TITLE_SIZE);
                ui.add(egui::Label::new(title).truncate());
            });
            close
        },
    )
    .inner
}

/// What a row shows at its end.
pub(crate) enum Trailing<'v> {
    Nothing,
    /// The row opens a submenu.
    Chevron,
    /// One of several choices, with a check mark while selected.
    Check(bool),
    /// An on/off option that a tap flips.
    Switch(&'v mut bool),
}

/// A tall row of a sheet. The caller reports its accessibility information.
pub(crate) struct Row<'a, 'v> {
    pub(crate) label: WidgetText,
    pub(crate) icon: Option<Glyph<'a>>,
    /// Keeps the icon column without an icon, so that the label lines up
    /// with the rows around it that have one.
    pub(crate) icon_column: bool,
    /// Dimmed text before the trailing mark, such as a submenu's current
    /// choice.
    pub(crate) value: Option<String>,
    pub(crate) destructive: bool,
    pub(crate) trailing: Trailing<'v>,
}

impl Row<'_, '_> {
    pub(crate) fn show(self, ui: &mut Ui) -> Response {
        let Self {
            label,
            icon,
            icon_column,
            value,
            destructive,
            trailing,
        } = self;
        let width = ui.available_width().max(1.0) + 2.0 * ROW_PADDING;
        let track = track_size(control_height(ui));
        let label_left = ROW_PADDING + if icon_column { ICON_COLUMN } else { 0.0 };
        let trailing_width = match trailing {
            Trailing::Nothing => 0.0,
            Trailing::Chevron => CHEVRON_EDGE + SPACE_SM,
            Trailing::Check(_) => CHECK_EDGE + SPACE_SM,
            Trailing::Switch(_) => track.x + SPACE_SM,
        };
        let text_room = (width - label_left - ROW_PADDING - trailing_width).max(1.0);
        // The value gives way to the label: it may take at most half the room.
        let value = value.map(|value| {
            WidgetText::from(value).into_galley(
                ui,
                Some(TextWrapMode::Truncate),
                text_room * 0.5,
                egui::TextStyle::Button,
            )
        });
        let value_width = value
            .as_ref()
            .map_or(0.0, |value| value.size().x + SPACE_SM);
        let galley = label.into_galley(
            ui,
            Some(TextWrapMode::Truncate),
            (text_room - value_width).max(1.0),
            FontId::proportional(ROW_TEXT_SIZE),
        );
        // Rows reach over the sheet's inset and into the spacing around them,
        // so that neighbouring rows meet like a list's while other contents
        // keep their spacing.
        let gap = ui.spacing().item_spacing.y;
        let (allocated, base) = ui.allocate_exact_size(
            egui::vec2(ui.available_width().max(1.0), (ROW_HEIGHT - gap).max(1.0)),
            Sense::hover(),
        );
        let rect = allocated.expand2(egui::vec2(ROW_PADDING, gap * 0.5));
        let mut response = ui.interact(rect, base.id.with("row"), Sense::click());
        let mark = match trailing {
            Trailing::Nothing => Mark::Nothing,
            Trailing::Chevron => Mark::Chevron,
            Trailing::Check(selected) => Mark::Check(selected),
            Trailing::Switch(value) => {
                if response.clicked() {
                    *value = !*value;
                    response.mark_changed();
                }
                Mark::Switch(*value)
            }
        };
        if !ui.is_rect_visible(rect) {
            return response;
        }

        let visuals = ui.style().interact(&response);
        let painter = ui.painter();
        if response.hovered() || response.is_pointer_button_down_on() || response.has_focus() {
            painter.rect_filled(rect, visuals.corner_radius, visuals.weak_bg_fill);
        }
        if response.has_focus() {
            painter.rect_stroke(
                rect,
                visuals.corner_radius,
                Stroke::new(1.5, ui.visuals().widgets.active.bg_stroke.color),
                StrokeKind::Inside,
            );
        }
        let color = if destructive {
            ui.visuals().error_fg_color
        } else {
            visuals.text_color()
        };
        if let Some(icon) = icon {
            icon.paint(
                painter,
                egui::pos2(rect.left() + ROW_PADDING + ICON_SIZE * 0.5, rect.center().y),
                ICON_SIZE,
                color,
            );
        }
        let text_position = egui::pos2(
            rect.left() + label_left,
            rect.center().y - galley.size().y * 0.5,
        );
        painter.galley(text_position, galley, color);
        let trailing_right = rect.right() - ROW_PADDING;
        if let Some(value) = value {
            let position = egui::pos2(
                trailing_right - trailing_width - value.size().x,
                rect.center().y - value.size().y * 0.5,
            );
            painter.galley(position, value, ui.visuals().weak_text_color());
        }
        let center_y = rect.center().y;
        match mark {
            Mark::Nothing | Mark::Check(false) => {}
            Mark::Chevron => {
                let center = egui::pos2(trailing_right - CHEVRON_EDGE * 0.5, center_y);
                Glyph::from(Icon::CaretRight).paint(
                    painter,
                    center,
                    CHEVRON_EDGE,
                    ui.visuals().weak_text_color(),
                );
            }
            Mark::Check(true) => {
                let check = egui::Rect::from_center_size(
                    egui::pos2(trailing_right - CHECK_EDGE * 0.5, center_y),
                    egui::Vec2::splat(CHECK_EDGE),
                );
                paint_check(ui, check, ui.visuals().selection.stroke.color);
            }
            Mark::Switch(checked) => {
                let track_rect = egui::Rect::from_min_size(
                    egui::pos2(trailing_right - track.x, center_y - track.y * 0.5),
                    track,
                );
                paint_switch(ui, &response, track_rect, checked);
            }
        }
        response
    }
}

/// What a row paints at its end, decided once a switch has taken its click.
enum Mark {
    Nothing,
    Chevron,
    Check(bool),
    Switch(bool),
}

/// A check mark filling `rect`.
pub(crate) fn paint_check(ui: &Ui, rect: egui::Rect, color: Color32) {
    paint_icon(ui.painter(), rect, Icon::Check, color);
}
