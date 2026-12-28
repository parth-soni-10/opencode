//! Pending-steer hover actions split wrappers for the timeline.

use rune::{El, Tx};

use super::{App, Pal};
use crate::fork::split;

#[cfg(all(target_arch = "wasm32", rune_wasm_split))]
use super::{icon, is_root_session, pending_body, row, unloaded_run_message_item};
#[cfg(all(target_arch = "wasm32", rune_wasm_split))]
use rune_theme_opencode::icons as ic;

pub fn pending_actions(s: &App, p: &Pal, session: &str, id: &str) -> Option<El> {
    if let Some(m) = split::ready_module(s) { return (m.rewind_pending_actions)(s, p, session, id); }
    #[cfg(all(target_arch = "wasm32", rune_wasm_split))] { unloaded_pending_actions(s, p, session, id) }
    #[cfg(not(all(target_arch = "wasm32", rune_wasm_split)))] { None }
}

pub fn pending_actions_version(s: &App, session: &str, id: &str) -> u64 {
    if let Some(m) = split::ready_module(s) { return (m.rewind_pending_actions_version)(s, session, id); }
    #[cfg(all(target_arch = "wasm32", rune_wasm_split))] { unloaded_pending_actions_version(s, session, id) }
    #[cfg(not(all(target_arch = "wasm32", rune_wasm_split)))] { 0 }
}

#[cfg(all(target_arch = "wasm32", rune_wasm_split))]
fn unloaded_pending_actions(s: &App, p: &Pal, session: &str, id: &str) -> Option<El> {
    if session.is_empty() || !is_root_session(s, session) { return None; }
    let body = pending_body(s, session, id)?;
    let button = |key: &str, label: &'static str, glyph: &'static rune::Icon, item: &'static str, enabled: bool| {
        let (sid, mid) = (session.to_owned(), id.to_owned());
        let base = session_view::timeline::user_action_button(p, format!("{key}-{id}"), label)
            .child(icon(glyph, 14.0).color(p.icon_muted));
        if enabled {
            base.on_press(move |app: &mut App, tx: &mut Tx| unloaded_run_message_item(app, &sid, &mid, item, tx))
        } else {
            base.inert().opacity(0.5)
        }
    };
    Some(row().key(format!("user-menu-{id}")).gap(4.0).center_y()
        .child(button("queue", opencode_i18n::t!("ui.message.moveToQueue"), &ic::BULLET_LIST, "queue", true))
        .child(button("copy", opencode_i18n::t!("ui.message.copyMessage"), &ic::OUTLINE_COPY, "copy", !body.trim().is_empty()))
        .child(button("delete", opencode_i18n::t!("ui.message.deletePending"), &ic::OUTLINE_TRASH, "delete", true)))
}

#[cfg(all(target_arch = "wasm32", rune_wasm_split))]
fn unloaded_pending_actions_version(s: &App, session: &str, id: &str) -> u64 {
    if session.is_empty() || !is_root_session(s, session) { return 0; }
    let body = pending_body(s, session, id);
    1 | (u64::from(body.is_some()) << 1) | (u64::from(body.as_deref().is_some_and(|b| !b.trim().is_empty())) << 2)
}
