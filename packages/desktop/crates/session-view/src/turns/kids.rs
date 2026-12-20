//! Kids "How Owly made this" making card (DESIGN.md §4.5, §5): a tool group in Kids mode
//! draws as plain-English steps instead of the grown-up group. "Peek under the hood"
//! reveals the same tool data (name + grown-up title) in a dark mono panel. Presentation
//! only — no tool, engine, or session behaviour changes; non-Kids hosts never call this.
//!
//! Hood state reuses the timeline's existing `expanded` disclosure set under a
//! `kids-hood:{group}` key, so no host field is added. Steps are progressive: a step
//! appears as it lands in the group, and while the turn runs the header dot pulses.
//! A failed step never shows a raw error; the card ends with one warm retry line.

use opencode_i18n::t;
use opencode_kit::model::{ToolStatus, split_tool_namespace};
use rune::{El, TextStyle, Tx, col, el, row, text};

use crate::TimelineHost;
use crate::focus::FocusExt;
use crate::palette::Pal;
use super::{Step, ToolRef};

const TITLE: TextStyle = TextStyle::new(14.0, 530.0).lh(20.0);
const STEP: TextStyle = TextStyle::new(14.0, 440.0).lh(20.0);
const ACTION: TextStyle = TextStyle::new(13.0, 530.0).lh(18.0);
const HOOD: TextStyle = TextStyle::new(12.5, 440.0).mono().lh(18.0);

/// Whether `steps` carry at least one tool call worth a making card.
pub fn is_kids_group(steps: &[Step]) -> bool {
    steps.iter().any(|st| st.tool_ref().is_some())
}

pub fn card<S: TimelineHost>(s: &S, p: &Pal, _session: &str, key: &str, steps: &[Step], live: bool) -> El {
    let hood_key = format!("kids-hood:{key}");
    let hood_open = s.expanded().contains(&hood_key);
    let failed = steps.iter().any(|st| st.tool_ref().is_some_and(|r| *r.status == ToolStatus::Error));

    let pulse = if live && !s.reduced_motion() {
        (0.45 + 0.55 * (0.5 + 0.5 * (2.0 * std::f64::consts::PI * s.clock() / 1.2).sin())) as f32
    } else {
        1.0
    };
    let dot = el().key("dot").w(10.0).h(10.0).radius(5.0).fill(p.success).opacity(pulse);
    let peek_label = if hood_open { t!("rune.kids.hideUnderHood") } else { t!("rune.kids.peekUnderHood") };
    let peek_key = hood_key.clone();
    let peek = text(peek_label)
        .key("peek")
        .font(ACTION)
        .color(p.accent)
        .role("button")
        .label(if hood_open { t!("rune.kids.hideUnderHood") } else { t!("rune.kids.peekUnderHood") })
        .expanded(hood_open)
        .shrink()
        .focus_default(p)
        .on_press(move |s: &mut S, tx: &mut Tx| {
            tx.instant();
            let sid = s.active_session_id().map(str::to_owned);
            if s.expanded().contains(&peek_key) {
                s.expanded_mut().remove_for(sid.as_deref(), &peek_key);
            } else {
                s.expanded_mut().insert_for(sid.as_deref(), peek_key.clone());
            }
        });

    let mut body = col()
        .key("kids-making")
        .w_full()
        .min_w(0.0)
        .gap(6.0)
        .child(
            row()
                .key("header")
                .w_full()
                .min_w(0.0)
                .gap(8.0)
                .center_y()
                .child(dot)
                .child(text(t!("rune.kids.howOwlyMadeThis")).key("title").font(TITLE).color(p.text).shrink().min_w(0.0).truncate())
                .child(el().key("spacer").w_full().shrink())
                .child(peek),
        );

    let mut rows = Vec::new();
    for (i, step) in steps.iter().enumerate() {
        let Some(sentence) = sentence(step) else { continue };
        let done = step.tool_ref().is_none_or(|r| *r.status == ToolStatus::Completed);
        let mark = if done { "✓" } else { "•" };
        rows.push(
            row()
                .key(format!("step-{i}"))
                .gap(8.0)
                .center_y()
                .child(text(mark).key("mark").font(STEP).color(if done { p.success } else { p.muted }))
                .child(text(sentence).key("words").font(STEP).color(p.text).shrink().min_w(0.0)),
        );
    }
    if !rows.is_empty() {
        body = body.child(col().key("steps").w_full().min_w(0.0).gap(4.0).children(rows));
    }
    if failed {
        body = body.child(
            text(t!("rune.kids.making.failed"))
                .key("failed")
                .font(STEP)
                .color(p.warning)
                .w_full()
                .min_w(0.0),
        );
    }
    if hood_open {
        body = body.child(hood_panel(p, steps));
    }
    body
}

/// "Read aloud" / "Stop reading" pill above a settled Owly reply (DESIGN.md §4.4, §5).
/// The host owns the speech: this only reads `read_aloud_speaking` and forwards the reply's
/// plain text on press. Callers gate on `kids_mode()` and a settled (non-streaming) row.
pub fn read_aloud_pill<S: TimelineHost>(s: &S, p: &Pal, key: &str, body: &str) -> El {
    let speaking = s.read_aloud_speaking(key);
    let label = if speaking { t!("rune.kids.stopReading") } else { t!("rune.kids.readAloud") };
    let speak = speakable_text(body);
    let pill_key = key.to_owned();
    row()
        .key(format!("kids-read-aloud-{key}"))
        .role("button")
        .label(label)
        .h(28.0)
        .px(10.0)
        .gap(6.0)
        .center_y()
        .shrink()
        .radius(14.0)
        .border(1.0, p.border)
        .hover(p.hover)
        .press(p.pressed)
        .focus_default(p)
        .child(text(label).key("words").font(ACTION).color(p.accent).shrink().min_w(0.0))
        .on_press(move |s: &mut S, tx: &mut Tx| {
            s.read_aloud_toggle(&pill_key, speak.clone(), tx);
        })
}

/// The reply's speakable plain text: fenced code blocks dropped, heading/list markers,
/// emphasis and link syntax removed, whitespace collapsed. Only what a child should hear.
pub fn speakable_text(body: &str) -> String {
    let mut in_fence = false;
    let mut words: Vec<&str> = Vec::new();
    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let line = trimmed
            .trim_start_matches(['#', '>', '-', '*', '+'])
            .trim_start_matches(|c: char| c.is_ascii_digit() || c == '.')
            .trim();
        for word in line.split_whitespace() {
            let word = strip_markdown(word);
            if !word.is_empty() {
                words.push(word);
            }
        }
    }
    words.join(" ")
}

/// One whitespace-delimited markdown token without emphasis, code, or link syntax.
fn strip_markdown(word: &str) -> &str {
    let word = word.trim_matches(|c| matches!(c, '*' | '_' | '~' | '`'));
    if let Some(rest) = word.strip_prefix('[')
        && let Some(close) = rest.find(']')
        && rest[close + 1..].starts_with('(')
    {
        return &rest[..close];
    }
    word
}

fn hood_panel(p: &Pal, steps: &[Step]) -> El {
    let lines: Vec<El> = steps
        .iter()
        .filter_map(|st| st.tool_ref())
        .map(|r| {
            let title = r.summary().title(r.name);
            let line = if title.is_empty() { r.name.to_owned() } else { format!("{} {}", r.name, title) };
            text(line).font(HOOD).color(p.syntax.variable).w_full().min_w(0.0).truncate()
        })
        .collect();
    col()
        .key("hood")
        .w_full()
        .min_w(0.0)
        .gap(2.0)
        .fill(p.code_bg)
        .radius(8.0)
        .pl(10.0)
        .pr(10.0)
        .pt(8.0)
        .pb(8.0)
        .children(lines)
}

/// One plain-English sentence for a step, or `None` for steps the card does not narrate
/// (assistant prose and notices render on their own rows).
fn sentence(step: &Step) -> Option<String> {
    match step {
        Step::Thought { .. } => Some(t!("rune.kids.making.thought").into()),
        Step::Change { file, .. } => Some(t!("rune.kids.making.changed", name = basename(&file.file)).into()),
        Step::Tool { .. } | Step::Synthetic(_) => step.tool_ref().map(|r| tool_sentence(&r)),
        _ => None,
    }
}

fn tool_sentence(r: &ToolRef<'_>) -> String {
    let base = split_tool_namespace(r.name).map_or(r.name, |(_, b)| b);
    let input = &r.summary().input;
    let name = || input.path().and_then(basename_opt).map(str::to_owned);
    match base {
        "write" => name().map_or_else(|| t!("rune.kids.making.wroteGeneric").into(), |n| t!("rune.kids.making.wrote", name = n).into()),
        "edit" | "multiedit" | "patch" | "apply_patch" => {
            name().map_or_else(|| t!("rune.kids.making.changedGeneric").into(), |n| t!("rune.kids.making.changed", name = n).into())
        }
        "read" => name().map_or_else(|| t!("rune.kids.making.readGeneric").into(), |n| t!("rune.kids.making.read", name = n).into()),
        "glob" | "grep" | "search" => input
            .pattern()
            .or_else(|| input.query())
            .map_or_else(|| t!("rune.kids.making.searchedGeneric").into(), |q| t!("rune.kids.making.searched", query = q).into()),
        "websearch" => input
            .query()
            .map_or_else(|| t!("rune.kids.making.webSearch").into(), |q| t!("rune.kids.making.webSearchQuery", query = q).into()),
        "webfetch" => t!("rune.kids.making.webFetch").into(),
        "generate_image" => t!("rune.kids.making.painted").into(),
        "generate_video" => t!("rune.kids.making.madeVideo").into(),
        "generate_speech" | "generate_audio" => t!("rune.kids.making.madeVoice").into(),
        "shell" | "bash" => t!("rune.kids.making.ran").into(),
        "task" | "subagent" => t!("rune.kids.making.helper").into(),
        "skill" => input
            .input_name()
            .or_else(|| input.input_id())
            .map_or_else(|| t!("rune.kids.making.trickGeneric").into(), |n| t!("rune.kids.making.trick", name = n).into()),
        "question" => t!("rune.kids.making.asked").into(),
        "execute" | "codemode" => t!("rune.kids.making.tried").into(),
        "list" => t!("rune.kids.making.folder").into(),
        _ => t!("rune.kids.making.working").into(),
    }
}

fn basename_opt(path: &str) -> Option<&str> {
    path.rsplit(['/', '\\']).next().filter(|s| !s.is_empty())
}

fn basename(path: &str) -> &str {
    basename_opt(path).unwrap_or(path)
}
