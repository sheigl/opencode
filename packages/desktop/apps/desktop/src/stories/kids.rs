//! The storybook's Kids chat story (Kids › Chat): the whole reskin on one stage — the 188 px
//! rail with the Owly brand and the Big Tools drawer, the real welcome with its starter cards,
//! the real timeline showing a completed tool group as the "How Owly made this" making card and
//! a settled reply with its Read aloud pill, and the real composer with the Talk chip and Kids
//! placeholder. T toggles Sunlit / Starlight, D the Big Tools drawer, H Peek under the hood,
//! R resets. The variants pair each theme with a wide or narrow stage.
//!
//! Kids gating is a process-global launch flag (`crate::kids::enabled()`, cached once), so this
//! story must be launched with `OPENCODE_KIDS=1` (or `--kids`), exactly like the K1–K6 fixture
//! runs; the harness has no per-story override. The setup still registers the Kids themes and
//! sets the theme explicitly, so T works even when the launch default did not run, and the
//! welcome and drawer are called directly (their functions are ungated — only their callers
//! gate). Read aloud never speaks here: on a storybook stage the host flips the `READ_ALOUD`
//! slot only (see `shell/view/session/host.rs`), so the pill still flips to "Stop reading" and
//! back with no OS TTS spawned. Starter cards keep their real handler — seed the composer and
//! send — but the send lands in the fresh fixture world only, which Esc discards.

use opencode_i18n::t;
use opencode_kit::model::{Assistant, Message, Part, ToolPayload, ToolStatus};
use rune::{El, Play, col, row, text};
use serde_json::json;

use crate::App;
use crate::palette::Pal;
use crate::stories::{Story, Trigger, frame, replay, sid, stage};
use crate::turns::{self, Block};
use crate::view::{kids_chrome, kids_welcome};

const USER_ID: &str = "msg_kids_chat_user";
const TOOLS_ID: &str = "msg_kids_chat_tools";
const REPLY_ID: &str = "msg_kids_chat_reply";

pub const VARIANTS: &[(&str, usize)] = &[
    ("Sunlit · Wide", 0),
    ("Starlight · Wide", 1),
    ("Sunlit · Narrow", 2),
    ("Starlight · Narrow", 3),
];

pub const KEYS: &[Trigger] = &[
    replay(open),
    Trigger::key('t', "Sunlit / Starlight", toggle_theme),
    Trigger::key('d', "Big Tools drawer", toggle_drawer),
    Trigger::key('h', "Peek under the hood", toggle_hood),
];

fn open(s: &mut App, _: &mut Play<App>) {
    setup(s);
}

fn setup(s: &mut App) {
    crate::stories::scenes::open_scene(s);
    s.finish_stream();
    s.running.clear();
    // Registering is idempotent; the launch default may not have run in this world.
    crate::kids::register();
    s.settings.theme = if *s.fixture_run.variant % 2 == 1 { crate::kids::STARLIGHT } else { crate::kids::SUNLIT }.into();
    *s.kernel.slots.get_mut(&kids_chrome::BIG_TOOLS) = false;
    *s.kernel.slots.get_mut(&kids_chrome::READ_ALOUD) = None;
    let session = sid(s);
    let Some(t) = s.transcripts.get_mut(&session) else { return };
    // Replay-safe: drop this story's turns from a previous open, then re-seed them.
    t.messages.retain(|m| !matches!(m.id(), id if id == USER_ID || id == TOOLS_ID || id == REPLY_ID));
    t.messages.push(Message::User { id: USER_ID.into(), text: "Make me a story about Pip and his glowing lantern.".into() });
    t.messages.push(Message::Assistant(Assistant {
        id: TOOLS_ID.into(),
        completed: Some(1).into(),
        parts: vec![
            Part::Reasoning { text: "Pip needs a lantern, a few pages, and a picture to go with them.".into(), started: 0, completed: Some(1).into() },
            tool("call_kids_write", "write", json!({ "filePath": "storybook/pip-lantern.md" })),
            tool("call_kids_read", "read", json!({ "filePath": "storybook/notes.md" })),
            tool("call_kids_image", "generate_image", json!({ "prompt": "Pip holding his glowing lantern" })),
            tool("call_kids_search", "websearch", json!({ "query": "how do volcanoes actually work" })),
            tool("call_kids_shell", "shell", json!({ "command": "ls storybook" })),
        ]
        .into(),
        ..Default::default()
    }));
    t.messages.push(Message::Assistant(Assistant {
        id: REPLY_ID.into(),
        completed: Some(2).into(),
        parts: vec![Part::Text { text: "Here is Pip and his glowing lantern. The dark looks a little friendlier now, doesn't it?".into() }].into(),
        ..Default::default()
    }));
}

fn tool(id: &str, name: &str, input: serde_json::Value) -> Part {
    Part::tool(id, name, ToolStatus::Completed, vec![], ToolPayload::new(name, input, serde_json::Value::Null))
}

fn toggle_theme(s: &mut App, tx: &mut Play<App>) {
    crate::kids::register();
    let next = if s.settings.theme == crate::kids::SUNLIT { crate::kids::STARLIGHT } else { crate::kids::SUNLIT };
    s.set_theme(next, tx);
}

fn toggle_drawer(s: &mut App, _: &mut Play<App>) {
    let next = !*s.kernel.slots.get(&kids_chrome::BIG_TOOLS);
    *s.kernel.slots.get_mut(&kids_chrome::BIG_TOOLS) = next;
}

/// The making card's hood key (`kids-hood:{group}`), from the trailing turn's folded group —
/// the same key the card's own Peek button toggles.
fn hood_key(s: &App) -> Option<String> {
    let t = s.transcripts.get(&sid(s))?;
    let mut steps = Vec::new();
    for m in &t.messages {
        match m {
            Message::Assistant(a) => steps.push(a),
            _ => steps.clear(),
        }
    }
    turns::fold(&steps, false).into_iter().rev().find_map(|b| match b {
        Block::Group { key, .. } => Some(format!("kids-hood:{key}")),
        _ => None,
    })
}

fn toggle_hood(s: &mut App, tx: &mut Play<App>) {
    let Some(key) = hood_key(s) else { return };
    tx.instant();
    let session = sid(s);
    if s.timeline_fx.expanded.contains(&key) {
        s.timeline_fx.expanded.remove_for(Some(&session), &key);
    } else {
        s.timeline_fx.expanded.insert_for(Some(&session), key);
    }
}

fn view(s: &App, p: &Pal) -> El {
    let narrow = *s.fixture_run.variant >= 2;
    // The snap window is 814 pt wide: a wider stage clips the rail off the left edge.
    let w = if narrow { 560.0 } else { 800.0 };
    frame(p, "kids-chat")
        .w(w)
        .max_w(w)
        .h_full()
        .max_h(800.0)
        .child(
            row()
                .key("kids-chat-body")
                .w_full()
                .h_full()
                .min_h(0.0)
                .child(
                    col()
                        .key("kids-rail")
                        .w(188.0)
                        .shrink()
                        .h_full()
                        .min_h(0.0)
                        .px(12.0)
                        .pt(12.0)
                        .pb(12.0)
                        .gap(10.0)
                        .fill(p.bg_deep)
                        .child(kids_chrome::brand(p))
                        .child(text(t!("rune.kids.myChatsHeader")).font(crate::view::UI_SMALL).color(p.faint))
                        .child(kids_chrome::big_tools(s, p)),
                )
                .child(
                    col()
                        .key("kids-main")
                        .grow(1.0)
                        .shrink()
                        .min_w(0.0)
                        .min_h(0.0)
                        .w_full()
                        .child(kids_welcome::welcome(p))
                        // `story_session` already ends in the real composer dock, so it is
                        // not added again here.
                        .child(col().key("kids-timeline").grow(1.0).min_h(0.0).w_full().child(crate::view::story_session(s, p))),
                ),
        )
}

rune_register::register!(crate::stories::STORY_LIST: Story = [
    Story {
        path: "Kids/Chat",
        scene: |s| {
            setup(s);
            stage(s, view);
        },
        knobs: &[],
        keys: KEYS,
        variants: VARIANTS,
    },
]);
