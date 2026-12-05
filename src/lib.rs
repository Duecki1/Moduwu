//! Reusable egui design-system primitives shared across applications.
//!
//! The crate intentionally owns only presentation concerns: palette-driven
//! theme application, layout metrics, frames/cards, Phosphor icons, common
//! buttons and form
//! controls, switches, segmented controls and chips, icon tiles and the
//! pickers that hold them, tree rows, menus (popups
//! on desktop, bottom sheets on touch layouts), long presses, dialogs (modal ones, and one that pairs an image preview with its
//! controls), progress bars, short animated clips, and responsive layout utilities, including
//! scrolling a
//! newly revealed widget into view and keeping dialogs above an on-screen
//! keyboard.
//! Applications are expected to keep their own theme selection, persistence,
//! domain widgets, and business logic outside this crate.

mod angle_dial;
mod animated_image;
mod buttons;
mod choices;
mod dialogs;
mod double_tap;
mod forms;
mod frames;
mod icons;
mod keyboard;
mod menu_sheet;
mod menus;
mod metrics;
mod modal_dialog;
mod number_field;
mod presets;
mod preview_dialog;
mod progress;
mod rail;
mod responsive;
mod scroll_fade;
mod scroll_into_view;
mod section;
mod slider;
mod switch;
#[cfg(test)]
mod test_support;
mod theme;
mod tiles;
mod touch_hold;
mod tree;
mod value_entry;

pub use angle_dial::{AngleDial, SNAP_DEGREES};
pub use animated_image::{AnimatedImage, AnimatedImageError};
pub use buttons::{
    action_row, close_button, dashed_button_with_height, destructive_button, full_width_button,
    ghost_icon_button, ghost_icon_toggle_button, icon_button, icon_toggle_button,
    interaction_visuals, labelled_icon_button, labelled_icon_button_height,
    labelled_icon_button_width, large_icon_button, large_labelled_icon_button, navigation_link,
    navigation_row, primary_action_button, primary_button, secondary_button,
    secondary_button_enabled, segmented_button, toggle_button, ButtonKind, InteractionVisualState,
    InteractionVisuals, PrimaryButton, BUTTON_ICON_SIZE,
};
pub use choices::{chip, segmented_control};
pub use dialogs::{
    dialog_confirmation_actions, dialog_confirmation_buttons, dialog_keyboard_action,
    dialog_text_field, dialog_window, request_initial_focus, DialogAction, DialogKeyboard,
    DialogWindow, DIALOG_MARGIN, DIALOG_TEXT_FIELD_WIDTH, DIALOG_WIDTH_DEFAULT, DIALOG_WIDTH_FORM,
    DIALOG_WIDTH_LARGE, DIALOG_WIDTH_NARROW, DIALOG_WIDTH_PREVIEW, DIALOG_WIDTH_WIDE,
};
pub use double_tap::{double_tapped, DOUBLE_TAP_DELAY};
pub use forms::{
    combo_box, combo_value, dropdown_button, form_combo, form_combo_with_help, form_row,
    form_row_with_help, property_row, singleline_text_edit, strong_with_help, toggle_with_help,
    ComboBox,
};
pub use frames::{
    card_frame, content_card, panel_frame, prepare_toolbar, section_heading, section_separator,
    surface_frame, titled_section, toolbar_frame, toolbar_frame_height, toolbar_icon_size,
    toolbar_row, toolbar_title, window_frame,
};
pub use icons::{paint_icon, Glyph, Icon};
pub use keyboard::{numeric_keyboard_requested, set_keyboard_inset, unobscured_content_rect};
pub use menu_sheet::{dismiss_menu_sheet, menu_sheet_open};
pub use menus::{
    context_menu, dropdown_menu, menu_checkbox_item, menu_checkbox_item_with_icon, menu_title,
    menu_title_with_close, submenu, MenuItem,
};
pub use metrics::{
    Density, Metrics, ANDROID_CONTROL_HEIGHT, CARD_RADIUS, CONTROL_HEIGHT, DESKTOP_CONTROL_HEIGHT,
    METRICS, PANEL_TITLE_TEXT_SIZE, SPACE_LG, SPACE_MD, SPACE_SM, SPACE_XS, SPACE_XXS,
    TOOLBAR_HEIGHT, TOOLBAR_ICON_EDGE, WINDOW_MARGIN,
};
pub use modal_dialog::{Dialog, DialogResponse, DialogSize};
pub use number_field::NumberField;
pub use presets::Design;
pub use preview_dialog::DialogPreview;
pub use progress::{progress_bar, PROGRESS_BAR_HEIGHT};
pub use rail::{
    neutral_icon_toggle_button, rail_chip, rail_chip_width, rail_item, rail_item_height,
    tool_rail_width, RAIL_CHIP_ROW_HEIGHT,
};
pub use responsive::{
    card_gap, content_margin, is_compact_portrait, persisted_panel_width, ResponsiveWidth,
    ScreenLayout,
};
pub use scroll_fade::{edge_shade, ScrollFade, SCROLL_FADE_REACH};
pub use scroll_into_view::{request_scroll_into_view, scroll_into_view_on_draw};
pub use section::{
    disclosure, divider_color, flat_section, paint_disclosure_triangle, reset_button,
    reset_button_edge, section_disclosure_icon, section_divider, section_header_height,
    section_header_row, section_heading_height, section_menu_button, section_reset_button,
    section_title, section_title_size, DisclosureResponse, SectionHeaderRow, SECTION_BOTTOM_SPACE,
    SECTION_DISCLOSURE_WIDTH, SECTION_TITLE_TEXT_SIZE,
};
pub use slider::{
    lock_slider_scroll, slider_scroll_locked, Slider, SliderLayout, SliderMetrics, SliderResponse,
    SliderScale,
};
pub use switch::{toggle, toggle_row, toggle_switch};
pub use theme::{
    overlay_scroll_style, selected_card_stroke, selection_outline, solid_scroll_style, Palette,
    TextPalette, Theme, ThemeMode,
};
pub use tiles::{picker_heading, tile_width, IconTile, Picker, PickerPlacement, TileSize};
pub use touch_hold::{set_long_press_duration, touch_hold, TouchHold, DEFAULT_LONG_PRESS};
pub use tree::{tree, TreeRow, TreeRowResponse};
