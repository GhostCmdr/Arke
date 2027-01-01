// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Settings › Context menu › Customize menu appearance: a page of its own, over the Context
//! menu page, that sets the right-click menus' sizes — row height, padding, minimum width, row
//! icons — over a live preview of the menu they make. Laid out like the menu order's page
//! (`menu_editor.rs`): the settings page's title with Reset at its right, under it one card: a
//! bar with which kind of menu is previewed, then the preview beside the controls.
//! Every change is saved at once, as every setting is; Esc goes back to the Context menu page.

use std::borrow::Cow;

use gpui::{
    AnyElement, App, ClickEvent, Context, FocusHandle, WeakEntity, div, px, prelude::*, svg,
};

use super::settings_panel::{SettingsPanel, Ui, choice_with};
use crate::assets::Icon;
use crate::components::{Button, ButtonVariant};
use crate::explorer::MenuKind;
use crate::settings::{Settings, SettingsStore};
use crate::theme::{self, UiFont as _};

const PAGE_CONTEXT: &str = "MenuStyle";

pub(in crate::workspace) struct StyleEditor {
    /// The page's own focus, for Esc and the Tab order.
    pub(in crate::workspace) page: FocusHandle,
    kind: MenuKind,
}

impl StyleEditor {
    pub(in crate::workspace) fn new(cx: &mut App) -> Self {
        Self {
            page: cx.focus_handle(),
            kind: MenuKind::File,
        }
    }
}

/// The page: the title row with the way back and Reset, under it the card with the kind bar,
/// the live menu preview and the controls.
pub(super) fn draw(
    editor: &StyleEditor,
    s: &Settings,
    ui: &Ui,
    cx: &mut Context<SettingsPanel>,
) -> Vec<AnyElement> {
    let weak = cx.entity().downgrade();
    let title = title_row(s, &weak, cx);
    let bar = div()
        .px(theme::s_12())
        .py(theme::s_8())
        .flex()
        .items_center()
        .gap(theme::s_8())
        .child(kind_choice(editor, ui, &weak));
    let stage = div()
        .p(theme::s_24())
        .flex()
        .items_start()
        .justify_center()
        .gap(theme::s_32())
        .child(preview(editor.kind, s))
        .child(controls(s, ui));
    let card = div()
        .flex()
        .flex_col()
        .rounded(theme::r_8())
        .bg(theme::card())
        .border_1()
        .border_color(theme::line())
        .child(bar)
        .child(stage);
    let page = div()
        .id("menu-style")
        .debug_selector(|| "menu-style".to_owned())
        .key_context(PAGE_CONTEXT)
        .track_focus(&editor.page)
        .child(card)
        .into_any_element();
    vec![title, page]
}

/// Which kind of menu the preview shows.
fn kind_choice(editor: &StyleEditor, ui: &Ui, weak: &WeakEntity<SettingsPanel>) -> AnyElement {
    let options: Vec<(MenuKind, Cow<'static, str>)> = MenuKind::ALL
        .iter()
        .map(|kind| (*kind, kind.sentence()))
        .collect();
    let weak = weak.clone();
    let pick = move |kind: MenuKind, cx: &mut App| {
        let _ = weak.update(cx, |panel, cx| {
            if let Some(editor) = panel.menu_style.as_mut() {
                editor.kind = kind;
            }
            cx.notify();
        });
    };
    choice_with("menu-style-kind", &options, editor.kind, pick, None, ui)
}

/// The menu of `kind` drawn as the right-click menu draws it, at the sizes the settings give.
fn preview(kind: MenuKind, s: &Settings) -> AnyElement {
    let shown = crate::explorer::menu_sample(kind, s);
    let row_h = if s.menu_row_h > 0 {
        theme::scaled_px(f32::from(s.menu_row_h))
    } else {
        theme::h_ctl_sm() + theme::s_4()
    };
    let pad_y = theme::scaled_px(f32::from(s.menu_pad_y));
    let pad_x = theme::scaled_px(f32::from(s.menu_pad_x));
    let min_w = if s.menu_min_w > 0 {
        theme::scaled_px(f32::from(s.menu_min_w))
    } else {
        theme::menu_min_w()
    };
    let icons_on = s.menu_icons;
    let mut rows: Vec<AnyElement> = Vec::new();
    for item in &shown {
        match item {
            crate::explorer::Shown::Icons(buttons) => {
                rows.push(
                    div()
                        .h(row_h)
                        .mx(theme::s_4())
                        .px(pad_x)
                        .flex()
                        .items_center()
                        .gap(theme::s_16())
                        .text_size(theme::fs_11())
                        .text_color(theme::text_muted())
                        .children(buttons.iter().map(|b| {
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(theme::s_2())
                                .when_some(b.glyph, |d, glyph| {
                                    d.child(
                                        svg()
                                            .path(glyph.path())
                                            .size(theme::icon())
                                            .text_color(theme::text()),
                                    )
                                })
                                .child(b.label.clone())
                        }))
                        .into_any_element(),
                );
            }
            crate::explorer::Shown::Line(_) => {
                rows.push(
                    div()
                        .h(px(1.))
                        .my(theme::s_4())
                        .mx(theme::s_8())
                        .bg(theme::line())
                        .into_any_element(),
                );
            }
            crate::explorer::Shown::Row(r) => {
                let mut row = div()
                    .h(row_h)
                    .mx(theme::s_4())
                    .px(pad_x)
                    .flex()
                    .items_center()
                    .gap(theme::s_8())
                    .rounded(theme::r_8())
                    .text_size(theme::fs_14())
                    .when(!r.enabled, |d| d.text_color(theme::text_disabled()))
                    .when(r.enabled, |d| d.text_color(theme::text()));
                if icons_on {
                    row = row.child(match r.glyph {
                        Some(glyph) => svg()
                            .path(glyph.path())
                            .size(theme::icon())
                            .flex_none()
                            .into_any_element(),
                        None => div().w(theme::icon()).flex_none().into_any_element(),
                    });
                }
                row = row.child(div().flex_1().min_w_0().truncate().child(r.label.clone()));
                if let Some(short) = r.shortcut {
                    row = row.child(
                        div()
                            .flex_none()
                            .text_size(theme::fs_12())
                            .text_color(theme::text_muted())
                            .child(short),
                    );
                }
                if r.submenu {
                    row = row.child(
                        svg()
                            .path(Icon::ChevronRight.path())
                            .size(theme::icon())
                            .flex_none()
                            .text_color(theme::text_subtle()),
                    );
                }
                rows.push(row.into_any_element());
            }
        }
    }
    div()
        .min_w(min_w)
        .py(pad_y)
        .flex()
        .flex_col()
        .rounded(theme::r_12())
        .bg(theme::overlay())
        .shadow(theme::elev_menu())
        .ui_font()
        .children(rows)
        .into_any_element()
}

/// Stores `v` into the setting `apply` picks, clamping nothing: the choices are the presets.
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
        .w(px(300.))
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
fn title_row(
    s: &Settings,
    weak: &WeakEntity<SettingsPanel>,
    cx: &mut Context<SettingsPanel>,
) -> AnyElement {
    let changed =
        s.menu_row_h != 0 || s.menu_pad_y != 4 || s.menu_pad_x != 8 || s.menu_min_w != 0 || !s.menu_icons;
    let reset = {
        let weak = weak.clone();
        Button::new("menu-style-reset", t!("menupref.reset").into_owned())
            .variant(ButtonVariant::Quiet)
            .icon(Icon::Restore)
            .key_stop()
            .disabled(!changed)
            .on_click(move |_: &ClickEvent, _, cx: &mut App| {
                let _ = &weak;
                store(cx, |st| {
                    st.menu_row_h = 0;
                    st.menu_pad_y = 4;
                    st.menu_pad_x = 8;
                    st.menu_min_w = 0;
                    st.menu_icons = true;
                });
            })
    };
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
