// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Settings › Context menu › Customize menu appearance: a page of its own, over the Context
//! menu page, that sets the right-click menus' sizes — row height, padding, minimum width, row
//! icons — over a live preview. The preview is the menu order page's own stage
//! (`menu_editor::preview_stage`): the real menu of the chosen kind, with its icon row and every
//! row's icon, so what is tuned is what a right click shows. Every change is saved at once; Esc
//! goes back to the Context menu page.

use std::borrow::Cow;

use gpui::{AnyElement, App, ClickEvent, Context, Window, div, px, prelude::*, svg};

use super::settings_panel::{SettingsPanel, Ui, choice_with};
use crate::assets::Icon;
use crate::components::{Button, ButtonVariant};
use crate::settings::{Settings, SettingsStore};
use crate::theme::{self, UiFont as _};

/// The page: the title row with the way back and Reset, under it the menu order page's stage
/// (kind bar, menu, hidden entries) beside the appearance controls.
pub(super) fn draw(
    editor: &super::menu_editor::Editor,
    s: &Settings,
    ui: &Ui,
    window: &Window,
    cx: &mut Context<SettingsPanel>,
) -> Vec<AnyElement> {
    let title = title_row(s, cx);
    let stage = super::menu_editor::preview_stage(editor, s, ui, window, cx);
    let controls_box = div()
        .p(theme::s_16())
        .flex()
        .flex_col()
        .rounded(theme::r_8())
        .bg(theme::card())
        .border_1()
        .border_color(theme::line())
        .child(controls(s, ui));
    let body = div()
        .flex()
        .items_start()
        .gap(theme::s_16())
        .child(div().flex_1().min_w_0().child(stage))
        .child(controls_box);
    let page = div()
        .id("menu-style")
        .debug_selector(|| "menu-style".to_owned())
        .track_focus(&editor.page)
        .child(body)
        .into_any_element();
    vec![title, page]
}

/// Stores `v` into the setting the closure picks.
fn store(cx: &mut App, apply: impl FnOnce(&mut Settings) + 'static) {
    SettingsStore::global(cx).update(cx, |store, cx| {
        store.update(apply, cx);
    });
}

fn label_row(title: Cow<'static, str>, control: AnyElement) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(theme::s_4())
        .child(
            div()
                .text_size(theme::fs_12())
                .text_color(theme::text_muted())
                .child(title),
        )
        .child(control)
        .into_any_element()
}

fn px_options(values: &[u16]) -> Vec<(u16, Cow<'static, str>)> {
    values
        .iter()
        .map(|v| (*v, Cow::from(format!("{v} px"))))
        .collect()
}

/// The appearance controls: row height, padding above/below and at the sides, minimum width,
/// and the row icons.
fn controls(s: &Settings, ui: &Ui) -> AnyElement {
    let row_h_now = if s.menu_row_h == 0 { 30 } else { s.menu_row_h };
    let row_h = choice_with(
        "menu-style-row-h",
        &px_options(&[21, 22, 25, 28, 30, 32]),
        row_h_now,
        |v: u16, cx: &mut App| {
            store(cx, move |st| st.menu_row_h = if v == 30 { 0 } else { v });
        },
        None,
        ui,
    );
    let pad_y = choice_with(
        "menu-style-pad-y",
        &px_options(&[0, 2, 4, 6, 8]),
        s.menu_pad_y,
        |v: u16, cx: &mut App| {
            store(cx, move |st| st.menu_pad_y = v);
        },
        None,
        ui,
    );
    let pad_x = choice_with(
        "menu-style-pad-x",
        &px_options(&[4, 6, 8, 10, 12]),
        s.menu_pad_x,
        |v: u16, cx: &mut App| {
            store(cx, move |st| st.menu_pad_x = v);
        },
        None,
        ui,
    );
    let min_w_now = if s.menu_min_w == 0 { 240 } else { s.menu_min_w };
    let min_w = choice_with(
        "menu-style-min-w",
        &px_options(&[120, 150, 180, 240, 300, 360]),
        min_w_now,
        |v: u16, cx: &mut App| {
            store(cx, move |st| st.menu_min_w = if v == 240 { 0 } else { v });
        },
        None,
        ui,
    );
    let icons = choice_with(
        "menu-style-icons",
        &[
            (true, Cow::from(t!("menustyle.on").into_owned())),
            (false, Cow::from(t!("menustyle.off").into_owned())),
        ],
        s.menu_icons,
        |v: bool, cx: &mut App| {
            store(cx, move |st| st.menu_icons = v);
        },
        None,
        ui,
    );
    div()
        .w(px(260.))
        .flex()
        .flex_col()
        .gap(theme::s_16())
        .child(label_row(t!("settings.menu_row_h"), row_h))
        .child(label_row(t!("settings.menu_pad_y"), pad_y))
        .child(label_row(t!("settings.menu_pad_x"), pad_x))
        .child(label_row(t!("settings.menu_min_w"), min_w))
        .child(label_row(t!("settings.menu_icons"), icons))
        .into_any_element()
}

/// The title row: back to Context menu, the page's name, Reset at the right.
fn title_row(s: &Settings, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let changed = s.menu_row_h != 0
        || s.menu_pad_y != 4
        || s.menu_pad_x != 8
        || s.menu_min_w != 0
        || !s.menu_icons;
    let reset = Button::new("menu-style-reset", t!("menupref.reset").into_owned())
        .variant(ButtonVariant::Quiet)
        .icon(Icon::Restore)
        .key_stop()
        .disabled(!changed)
        .on_click(move |_: &ClickEvent, _, cx: &mut App| {
            store(cx, |st| {
                st.menu_row_h = 0;
                st.menu_pad_y = 4;
                st.menu_pad_x = 8;
                st.menu_min_w = 0;
                st.menu_icons = true;
            });
        });
    let back = div()
        .id("menu-style-back")
        .debug_selector(|| "menu-style-back".to_owned())
        .cursor_pointer()
        .text_color(theme::text_muted())
        .hover(|style| style.text_color(theme::text()))
        .child(t!("settings.context_menu").into_owned())
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
            this.close_menu_style(window, cx);
        }));
    let path = div()
        .min_w_0()
        .flex()
        .items_center()
        .gap(theme::s_8())
        .map(theme::type_page_title)
        .child(back)
        .child(
            svg()
                .path(Icon::ChevronRight.path())
                .flex_none()
                .size(theme::icon())
                .text_color(theme::text_subtle()),
        )
        .child(
            div()
                .id("settings-page-title")
                .min_w_0()
                .truncate()
                .child(t!("menustyle.title").into_owned()),
        );
    div()
        .pb(theme::s_4())
        .flex()
        .items_center()
        .justify_between()
        .gap(theme::s_16())
        .child(path)
        .child(reset)
        .into_any_element()
}
