// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Settings › Context menu: the menus' "More options" and "Copy path", the way to the page that
//! arranges the menus (`menu_editor.rs`), and the extra "Open with" programs (`menuprefs.rs`
//! draws them). The page's own state is the box a program's path is typed into.

use std::borrow::Cow;

use gpui::{AnyElement, Context, Entity, Window, div, prelude::*};

use super::rows::{card, choice, switch};
use super::{Page, SettingsPanel};
use crate::assets::Icon;
use crate::settings::{CopyPathStyle, Settings, SettingsStore};
use crate::text_input::{InputEvent, TextInput};
use crate::theme;

/// "Show More options in the menu itself": the switch that puts the Windows and other programs'
/// items in the main menu.
pub(super) fn expand_more(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Menu,
        t!("settings.expand_more_options"),
        Some(t!("settings.expand_more_options_desc")),
        switch("expand-more-options", p.s.expand_more_options, |st| {
            st.expand_more_options = !st.expand_more_options;
        }),
    )
}

/// How "Copy path" writes a path (#408 #391).
pub(super) fn copy_path_options() -> [(CopyPathStyle, Cow<'static, str>); 3] {
    [
        (CopyPathStyle::Quoted, t!("settings.copy_path_quoted")),
        (CopyPathStyle::Plain, t!("settings.copy_path_plain")),
        (CopyPathStyle::Slash, t!("settings.copy_path_slash")),
    ]
}

/// "Copy path" as text: in quotes, as it is, or with forward slashes.
pub(super) fn copy_path_style(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::CopyPath,
        t!("settings.copy_path_style"),
        Some(t!("settings.copy_path_style_desc")),
        choice(
            "copy-path-style",
            &copy_path_options(),
            p.s.copy_path_style,
            |st, v| st.copy_path_style = v,
            p.ui,
        ),
    )
}

/// "Customize menu order": its page, where the menus are arranged by dragging (#1431).
pub(super) fn customize(_: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::ViewList,
        t!("menuorder.title"),
        None,
        super::rows::text_button(
            "menu-order-edit",
            t!("menuorder.edit"),
            cx.listener(|this, _: &gpui::ClickEvent, window, cx| {
                this.open_menu_editor(window, cx);
            }),
        ),
    )
}

/// The right-click menu's row heights, in px; 0 = the built-in 30.
pub(super) fn menu_row_h_options() -> [(u16, Cow<'static, str>); 6] {
    [21, 22, 25, 28, 30, 32].map(|v| {
        (
            v,
            Cow::from(format!("{v} px")),
        )
    })
}

fn shown_menu_row_h(s: &Settings) -> u16 {
    if s.menu_row_h == 0 { 30 } else { s.menu_row_h }
}

fn shown_menu_pad_y(s: &Settings) -> u16 {
    if s.menu_pad_y == 0 { 4 } else { s.menu_pad_y }
}

fn shown_menu_min_w(s: &Settings) -> u16 {
    if s.menu_min_w == 0 { 240 } else { s.menu_min_w }
}

/// Right-click menu row height.
pub(super) fn menu_row_h(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Menu,
        t!("settings.menu_row_h"),
        Some(t!("settings.menu_row_h_desc")),
        choice(
            "menu-row-h",
            &menu_row_h_options(),
            shown_menu_row_h(p.s),
            |st, v| st.menu_row_h = if v == 30 { 0 } else { v },
            p.ui,
        ),
    )
}

/// Right-click menu panel padding presets.
pub(super) fn menu_pad_y_options() -> [(u16, Cow<'static, str>); 5] {
    [0, 2, 4, 6, 8].map(|v| (v, Cow::from(format!("{v} px"))))
}

/// Right-click menu panel padding.
pub(super) fn menu_pad_y(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Menu,
        t!("settings.menu_pad_y"),
        Some(t!("settings.menu_pad_y_desc")),
        choice(
            "menu-pad-y",
            &menu_pad_y_options(),
            shown_menu_pad_y(p.s),
            |st, v| st.menu_pad_y = if v == 4 { 0 } else { v },
            p.ui,
        ),
    )
}

/// Right-click menu minimum width presets.
pub(super) fn menu_min_w_options() -> [(u16, Cow<'static, str>); 6] {
    [120, 150, 180, 240, 300, 360].map(|v| {
        (
            v,
            Cow::from(format!("{v} px")),
        )
    })
}

/// Right-click menu minimum width.
pub(super) fn menu_min_w(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Menu,
        t!("settings.menu_min_w"),
        Some(t!("settings.menu_min_w_desc")),
        choice(
            "menu-min-w",
            &menu_min_w_options(),
            shown_menu_min_w(p.s),
            |st, v| st.menu_min_w = if v == 240 { 0 } else { v },
            p.ui,
        ),
    )
}

/// Right-click menu row icons.
pub(super) fn menu_icons(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Menu,
        t!("settings.menu_icons"),
        Some(t!("settings.menu_icons_desc")),
        switch("menu-icons", p.s.menu_icons, |st| {
            st.menu_icons = !st.menu_icons;
        }),
    )
}

/// The "Open with" programs, one under the other as a page's groups are.
pub(super) fn draw(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let sections = super::super::menuprefs::menu_section(
        p.s,
        &p.panel.app_input,
        (&p.panel.menu_rows, &p.panel.focus),
        p.window,
        cx,
    );
    div()
        .flex()
        .flex_col()
        .gap(theme::s_8())
        .children(sections)
        .into_any_element()
}

impl SettingsPanel {
    /// New app path field. Enter adds it (quotes from Explorer's "Copy as path" are stripped), Esc cancels.
    pub(super) fn on_app_input(
        &mut self,
        input: &Entity<TextInput>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if *event == InputEvent::Changed {
            return;
        }
        if *event == InputEvent::Confirm {
            let text = input.read(cx).committed_text();
            let text = text.trim().trim_matches('"').trim().to_string();
            if !text.is_empty() {
                let exe = std::path::PathBuf::from(text);
                input.update(cx, |input, cx| input.set_text("", cx));
                SettingsStore::global(cx).update(cx, |store, cx| {
                    store.update(
                        |st| {
                            if !st.open_with_extra.contains(&exe) {
                                st.open_with_extra.push(exe);
                            }
                        },
                        cx,
                    );
                });
            }
        }
        window.focus(&self.focus, cx);
    }
}
