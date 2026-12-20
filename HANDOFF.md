# HANDOFF — OpenCode Kids (desktop reskin)

## Current position
- Stage: **complete** — all stories (K1–K6) quality-approved; `scripts/guardrails.sh` 14/14 PASS (orchestrator re-run 2026-12-20). Committed and pushed: `bc49fa91ab` on branch `kids-reskin` (origin: sheigl/opencode). PR is the user's next step. Live audible speech unverified on this host (state-machine verified).
- Active plan: `.opencode/plan/kids-reskin.md` (see `## Orchestrator checkpoint` there for dispatch state).
- Branch: `dev` in `/home/sheigl/code/opencode`. K1–K6 code changed (see Completed).

## Approved intent (confirmed by user)
- Reskin of the existing Rune desktop app (`packages/desktop`) — engine/server/session model/tools unchanged.
- One adaptive general chat with Owly guide; voice (dictation) + typing; read-aloud via existing speech.
- Nothing blocked; Files/Browser/Terminal/Settings tucked into a Big Tools drawer.
- Sunlit (light) / Starlight (dark) themes; "My Chats" / "My Stuff"; "How Owly made this" plain-English tool steps with "Peek under the hood".
- Packaging default: Kids mode/skin (`--kids` / `OPENCODE_KIDS=1`), not a separate binary yet.
- Implementer: `implement_session`; reviewer: `quality_session`.

## Completed
- Design interview + interactive mockup approved by user ("That's perfect").
- Plan drafted and explicitly approved ("Yes").
- K1 (Kids themes + launch flag) — **quality-approved PASS** (independent fixture re-verification). New `apps/desktop/src/shell/kids.rs`; registration in `init_features()`; default via `kids::default_id` in warm/apply/`effective_theme_id`/terminal palette. See plan K1 section for files/limits.

## Completed (continued)
- K2 (chrome: My Chats / My Stuff / Big Tools drawer) — **quality-approved PASS** (re-review `ses_d6e524d2affe0nPxeVf8zXUXLv`). New `shell/view/kids_chrome.rs` (Owly brand + shared Big Tools drawer over existing `file.browse`/`browser.open`/`terminal.toggle`/`open_settings` paths); relabels in sidebar, navigation list, section header, titlebar, and home views. My Stuff = existing Home view via `toggle_home`. Residual for K3: secondary search-panel strings (`home.sessions.search.sessions`, `noResults`, History placeholder) still grown-up in Kids.

## Completed (continued)
- K3 (chat surface) — **quality-approved PASS** (`ses_d6e2fa3f0ffefbMDWSB6uyQhYj`). Kids welcome (Owly hero + 4 starter cards seeding/sending via `App::send`) on `Route::Draft`; Talk chip via new dictation `toolbar_labeled` (same `toggle`/phases); Kids placeholder; K2 search-panel residuals fixed. Read aloud **outstanding K3-R1**: no native TTS entry point exists (plugin `Audio::speak` needs a JS `Completer`; `workspace/system/speech` is screen-reader announcements only) — control hidden in Kids, not faked. Follow-up K6 adds a Completer-free native entry point + control. See plan K3/K6 sections.

## Completed (continued)
- K4 (making card: "How Owly made this") — **quality-approved PASS** (`ses_d6e04cbb3ffe7xoqr55Bsk3Mtu`). Owner: `session-view` `turns::view::group`/`planned_group` behind new `TimelineHost::kids_mode()` (default false; App → `kids::enabled()`); new `turns/kids.rs` with `rune.kids.making.*` mapping; hood via existing `expanded` set (`kids-hood:{key}`). Tree-verified; Peek-open and most mappings code-traced only. See plan K4 section.

## Completed (continued)
- K6 (Read aloud native entry point + control) — **quality-approved PASS** (`ses_d6dcd1eddffeIC5e0ow4lzTBoa`). Completer-free `Audio::speak_native` / `stop_native_speaking` / `is_native_speaking` under reserved owner `NATIVE_OWNER` reusing `run_os_tts` + `SpeechState`; `ProcCancel::fire_and_forget`. Kids-only pill `turns::kids::read_aloud_pill` (settled rows, `speakable_text`), `TimelineHost` hooks, `READ_ALOUD` slot, `rune.kids.stopReading`. Scripted-fixture verified: pill in Kids, absent in non-Kids, tap → "Stop reading", second tap → "Read aloud". K6-F1 wasm32 fix re-reviewed PASS. Limit: audible speech not verified — this host's `spd-say` hangs without a speech-dispatcher synth. See plan K6 section.

## Completed (continued)
- K5 (Kids storybook story + integration check) — **quality-approved PASS** (`ses_d6d895f1cffe9k2KBSB8nuUOcd`). New `apps/desktop/src/stories/kids.rs`, registered `Kids/Chat`; `cargo check --features stories` + build PASS; all four theme/size variants captured and vision-checked (header/Peek clipping is a window-vs-stage width artifact, tree-verified; narrow truncations are real-component behaviour). Requires `OPENCODE_KIDS=1` at launch. K5-1/K5-2 trim fix: all five files over the 800-line ceiling trimmed to 795–799 lines, behavior unchanged, files staged (not committed).

## Next steps
1. Commit the staged work and open a PR (user's step; load the `pull-request` skill first). A dedicated Kids binary/icon is a follow-up only if the skin is approved in use.

## Blockers / open decisions
- None. Known non-blocking limits: live audible speech unverified on this host (`spd-say` hangs without a speech-dispatcher synth; state machine verified); story requires `OPENCODE_KIDS=1`; `speakable_text` leading-digit trim eats bare numbers at line start.

## Verification
- Per story: `cargo check -p opencode-desktop` (from `packages/desktop`) PASS; fixture/storybook snapshots per story (PNGs in `/tmp/opencode/k{1..6}/`). Final: `scripts/guardrails.sh` **14/14 PASS** (orchestrator re-run 2026-12-20). Desktop has no automated tests; verification is build + fixture/storybook runs.
