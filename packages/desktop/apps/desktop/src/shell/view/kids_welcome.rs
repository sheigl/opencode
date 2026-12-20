//! Kids welcome (the new-session page in Kids mode, DESIGN §4.3): the Owly hero,
//! heading, and four starter cards. Each card seeds the composer with its starter
//! prompt and sends it through the existing `App::send` submit path — no new send
//! mechanism. Callers gate on `crate::shell::kids::enabled()`.

use super::*;
use opencode_i18n::t;
use opencode_ui::focus::FocusExt;
use opencode_ui::style::H1;

/// The welcome block that replaces the wordmark on the new-session page.
pub(crate) fn welcome(p: &Pal) -> El {
    col()
        .key("kids-welcome")
        .w_full()
        .items_center()
        .gap(8.0)
        .child(icon(&super::kids_chrome::OWLY, 56.0).color(p.accent))
        .child(text(t!("rune.kids.welcomeTitle")).font(H1).color(p.text).align(Align::Center))
        .child(text(t!("rune.kids.welcomeSubtitle")).font(UI_SMALL).color(p.muted).align(Align::Center))
        .child(
            col()
                .key("kids-starters")
                .w_full()
                .mt(8.0)
                .gap(10.0)
                .child(
                    row().key("kids-starters-row-1").w_full().gap(10.0).children([
                        starter_card(p, "story", "📖", t!("rune.kids.starter.story.title"), t!("rune.kids.starter.story.hint"), t!("rune.kids.starter.story.prompt")),
                        starter_card(p, "game", "🎮", t!("rune.kids.starter.game.title"), t!("rune.kids.starter.game.hint"), t!("rune.kids.starter.game.prompt")),
                    ]),
                )
                .child(
                    row().key("kids-starters-row-2").w_full().gap(10.0).children([
                        starter_card(p, "explain", "🔍", t!("rune.kids.starter.explain.title"), t!("rune.kids.starter.explain.hint"), t!("rune.kids.starter.explain.prompt")),
                        starter_card(p, "draw", "🎨", t!("rune.kids.starter.draw.title"), t!("rune.kids.starter.draw.hint"), t!("rune.kids.starter.draw.prompt")),
                    ]),
                ),
        )
}

/// One starter card: glyph, title, and hint. Pressing it puts the starter prompt
/// in the composer and sends it, exactly as the storybook's new-session send does.
fn starter_card(p: &Pal, key: &'static str, glyph: &'static str, title: &'static str, hint: &'static str, prompt: &'static str) -> El {
    let prompt = prompt.to_owned();
    col()
        .key(format!("kids-starter-{key}"))
        .role("button")
        .label(title)
        .grow(1.0)
        .min_w(0.0)
        .h(76.0)
        .px(12.0)
        .py(10.0)
        .gap(2.0)
        .radius(10.0)
        .fill(p.layer1)
        .focus_inset(p)
        .hover(p.hover)
        .press(p.pressed)
        .child(text(glyph).font(UI_MED))
        .child(text(title).font(UI_MED).color(p.text))
        .child(text(hint).font(UI_SMALL).color(p.muted).truncate())
        .on_press(move |s: &mut App, tx: &mut Tx| {
            *s.composer = rune::TextEdit::new(&prompt);
            s.composer.focused = true;
            s.send(tx);
        })
}
