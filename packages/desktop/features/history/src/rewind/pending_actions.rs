//! Pending-steer hover actions: Move to queue, Copy, and Delete.

use opencode_i18n::t;
use rune::{El, Tx, icon, row};
use rune_theme_opencode::icons as ic;
use session_view::palette::Pal;

use super::{RewindHost, can_rewind_session, menu_key, pending_body, run_message_item};

/// A pending steer's hover actions: Move to queue, Copy, and Delete, disabled while the session's
/// rewind is busy.
pub fn pending_actions<H: RewindHost + 'static>(host: &H, p: &Pal, session: &str, id: &str) -> Option<El> {
    if session.is_empty() || !can_rewind_session(host, session) {
        return None;
    }
    let body = pending_body(host, session, id)?;
    let busy = host.rewind().busy_on(host.rewind_server(), session);
    let button = |key: &str, label: &'static str, glyph: &'static rune::Icon, item: &'static str| {
        let (sid, mid) = (session.to_owned(), id.to_owned());
        let b = session_view::timeline::user_action_button(p, format!("{key}-{id}"), label)
            .child(icon(glyph, 14.0).color(p.icon_muted));
        if busy || (item == "copy" && body.trim().is_empty()) {
            b.inert().opacity(0.5)
        } else {
            b.on_press(move |s: &mut H, tx: &mut Tx| run_message_item(s, &sid, &mid, item, tx))
        }
    };
    Some(
        row()
            .key(menu_key(id))
            .gap(4.0)
            .center_y()
            .child(button("queue", t!("ui.message.moveToQueue"), &ic::BULLET_LIST, "queue"))
            .child(button("copy", t!("ui.message.copyMessage"), &ic::OUTLINE_COPY, "copy"))
            .child(button("delete", t!("ui.message.deletePending"), &ic::OUTLINE_TRASH, "delete")),
    )
}

/// What [`pending_actions`] shows for steer `id`, for its row's memo key.
pub fn pending_actions_version(host: &dyn RewindHost, session: &str, id: &str) -> u64 {
    if session.is_empty() || !can_rewind_session(host, session) {
        return 0;
    }
    let body = pending_body(host, session, id);
    let busy = host.rewind().busy_on(host.rewind_server(), session);
    1 | (u64::from(body.is_some()) << 1)
        | (u64::from(body.as_deref().is_some_and(|b| !b.trim().is_empty())) << 2)
        | (u64::from(busy) << 3)
}
