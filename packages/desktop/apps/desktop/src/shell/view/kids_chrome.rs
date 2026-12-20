//! Kids chrome pieces (`crate::shell::kids` gated): the Owly brand mark and the
//! collapsible Big Tools drawer. Presentation only — drawer rows call the existing
//! command/settings launch paths, so no capability is duplicated or removed.

use super::*;
use opencode_i18n::t;

/// Owly: a small inline vector owl (body, ear tufts, eyes, beak, belly) drawn in
/// `currentColor`, so it takes the palette's ink/accent at each call site.
pub static OWLY: Icon = Icon {
    name: "owly",
    view: 24.0,
    body: r#"<path d="M12 2.5C7.5 2.5 4.5 6.5 4.5 11c0 4.5 3 8.5 7.5 8.5s7.5-4 7.5-8.5c0-4.5-3-8.5-7.5-8.5Z" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round"/><path d="M6.5 5L5 2.5M17.5 5L19 2.5" stroke="currentColor" stroke-linecap="round"/><circle cx="9" cy="10" r="1.6" fill="currentColor"/><circle cx="15" cy="10" r="1.6" fill="currentColor"/><path d="M11 12.5l1 1.2 1-1.2M8.5 16c1 1.2 2.2 1.8 3.5 1.8s2.5-.6 3.5-1.8" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// Whether the Big Tools drawer is open (in-memory, per window; no `App` field).
pub(crate) static BIG_TOOLS: opencode_kernel::Slot<bool> = opencode_kernel::Slot::new();

/// Row key of the reply Kids read-aloud is speaking, or `None` (in-memory, per window; no
/// `App` field). The `Audio` state machine owns the running process; this only mirrors which
/// row to label "Stop reading", and `read_aloud_speaking` also checks the audio itself so the
/// label falls back when speech finishes naturally.
pub(crate) static READ_ALOUD: opencode_kernel::Slot<Option<String>> = opencode_kernel::Slot::new();

/// Owly mark + "OpenCode Kids" brand, for the titlebar (top tabs) and the sidebar
/// header row (side tabs). Kids mode only; callers gate on `kids::enabled()`.
pub(crate) fn brand(p: &Pal) -> El {
    row()
        .key("kids-brand")
        .gap(6.0)
        .center_y()
        .no_window_drag()
        .child(icon(&OWLY, 24.0).color(p.accent))
        .child(text(t!("rune.kids.brand")).font(UI_MED).color(p.text))
}

/// The Big Tools drawer at the sidebar's foot: a toggle row revealing the four
/// grown-up panels under plain-English names. Each row runs the same launch path
/// as its keyboard/palette command (Files `file.browse`, Web `browser.open`,
/// Command `terminal.toggle`) or the native Settings opener — nothing is reimplemented.
pub(crate) fn big_tools(s: &App, p: &Pal) -> El {
    drawer(s, p, "kids-big-tools", "kids-big-tools-toggle", "kids-tool-", 10.0)
}

/// The same Big Tools drawer on the Home view (the projects column's foot, Home's
/// foot, or above a narrow Home's scroller), sharing the `BIG_TOOLS` slot and row
/// builders with [`big_tools`] — only its node keys differ, so both mounts never
/// collide. Callers gate on `kids::enabled()`.
pub(crate) fn big_tools_home(s: &App, p: &Pal) -> El {
    drawer(s, p, "kids-home-big-tools", "kids-home-big-tools-toggle", "kids-home-tool-", 0.0)
}

fn drawer(s: &App, p: &Pal, key: &'static str, toggle_key: &'static str, tool_prefix: &str, mt: f32) -> El {
    let open = *s.kernel.slots.get(&BIG_TOOLS);
    let mut drawer = col().key(key).w_full().mt(mt).gap(3.0).child(toggle_row(p, toggle_key, open));
    if open {
        for row in tool_rows(p, tool_prefix) {
            drawer = drawer.child(row);
        }
    }
    drawer
}

fn toggle_row(p: &Pal, key: &'static str, open: bool) -> El {
    row()
        .key(key)
        .role("button")
        .label(t!("rune.kids.bigTools"))
        .expanded(open)
        .h(28.0)
        .w_full()
        .px(8.0)
        .gap(8.0)
        .center_y()
        .radius(6.0)
        .focus_inset(p)
        .hover_group_focus()
        .hover(p.hover)
        .press(p.pressed)
        .hover_motion(INSTANT, INSTANT)
        .child(icon(&ic::CUBE, 16.0).color(p.faint).group_color(p.text))
        .child(text(t!("rune.kids.bigTools")).font(UI).color(p.faint).group_color(p.text).grow(1.0).min_w(0.0))
        .child(
            icon(&ic::CHEVRON_DOWN, 12.0)
                .a11y_hidden()
                .color(p.icon_faint)
                .icon_rotation(if open { 0.0 } else { -std::f32::consts::FRAC_PI_2 }),
        )
        .on_press(|s: &mut App, _tx: &mut Tx| {
            let next = !*s.kernel.slots.get(&BIG_TOOLS);
            *s.kernel.slots.get_mut(&BIG_TOOLS) = next;
        })
}

/// The four drawer rows, under `prefix` keys, on their existing launch paths.
fn tool_rows(p: &Pal, prefix: &str) -> [El; 4] {
    [
        tool_row(p, &format!("{prefix}files"), &ic::FOLDER, t!("rune.kids.bigTools.files"), |s: &mut App, tx: &mut Tx| {
            s.run_command("file.browse", tx)
        }),
        tool_row(p, &format!("{prefix}web"), &ic::GLOBE, t!("rune.kids.bigTools.web"), |s: &mut App, tx: &mut Tx| {
            s.run_command("browser.open", tx)
        }),
        tool_row(p, &format!("{prefix}command"), &ic::TERMINAL, t!("rune.kids.bigTools.command"), |s: &mut App, tx: &mut Tx| {
            s.run_command("terminal.toggle", tx)
        }),
        tool_row(p, &format!("{prefix}settings"), &ic::BRAIN, t!("rune.kids.bigTools.settings"), |s: &mut App, _tx: &mut Tx| {
            s.open_settings()
        }),
    ]
}

/// One drawer row: 28 pt, indented under the toggle, same tone as the nav actions.
fn tool_row(p: &Pal, key: &str, glyph: &'static Icon, label: &'static str, on_press: impl Fn(&mut App, &mut Tx) + 'static) -> El {
    row()
        .key(key.to_owned())
        .role("button")
        .label(label)
        .h(28.0)
        .w_full()
        .pl(24.0)
        .pr(8.0)
        .gap(8.0)
        .center_y()
        .radius(6.0)
        .focus_inset(p)
        .hover_group_focus()
        .hover(p.hover)
        .press(p.pressed)
        .hover_motion(INSTANT, INSTANT)
        .child(icon(glyph, 16.0).color(p.faint).group_color(p.text))
        .child(text(label).font(UI).color(p.faint).group_color(p.text).grow(1.0).min_w(0.0))
        .on_press(on_press)
}
