# OpenCode Kids — Design

> Status: **Approved** by the user (interactive mockup, "That's perfect"; plan approved "Yes").
> This document records the approved reskin design so implementers and reviewers build
> the same thing. It is a presentation-layer design only: the OpenCode engine, server,
> session model, tools, and permissions are unchanged. See `.opencode/plan/kids-reskin.md`
> for stories and `.opencode/plan/kids-reskin.md`'s checkpoint for delivery state.

## 1. Concept

OpenCode Kids is a **reskin of the existing Rune desktop app** (`packages/desktop`), not a
separate app and not a new engine. A child opens one friendly general chat with a guide,
**Owly**, talks or types, and sees things being made in plain words. Grown-up capability is
never removed — it is tucked away, relabelled, and explained.

- Audience: mixed family ages. One adaptive chat, no profiles, no age modes. Owly adapts its
  wording to how the child talks; full explanations stay available by asking follow-ups.
- Core surfaces: **Chat** (voice + typing, read-aloud) and **My Stuff** (saved work).
  Stories, pictures, games, real coding, and learning all happen inside the chat.
- Safety posture: **friendly but open**. Nothing is blocked. Files, web, terminal, and
  settings live in a collapsible **Big Tools** drawer in plain words.
- Personality: calm, warm, modern desktop app. Owly is a small guide presence (titlebar,
  welcome, reply header) — never a cartoon takeover, no toddler-yellow, no chunky toy cards.

## 2. Visual world

### 2.1 Themes (registered in `opencode-ui` themes)

Two themes, registered via `opencode_ui::themes::register` with `[light, dark]` token maps
built by cloning the default theme's resolved maps and overriding only surface/accent/text/
border tokens. Switching is instant (no crossfade), as with all desktop themes.

**Sunlit (light)** — warm storybook paper.

| Token role | Value |
|---|---|
| Canvas | `#FCFBF8` |
| Rail (sidebar / titlebar) | `#F3EFE6` |
| Surface | `#FFFFFF` |
| Surface 2 | `#F7F3EA` |
| User bubble | `#E9F2FD` (border `#CFE0F7`) |
| Ink 1 / 2 / 3 | `#231F1B` / `#665D52` / `#998E80` |
| Line / line-soft | `#E6DFD1` / `#EFEAE0` |
| Accent (primary actions, Send, New Chat) | `#D86A28` (hover `#BF581B`) |
| Accent soft | `#FCEEE4` |
| Sage (success / done steps) | `#2E855E` (soft `#E5F5ED`) |
| Sky (voice / info) | `#346FB8` (soft `#EAF2FC`) |
| Plum (secondary) | `#7C4D9E` (soft `#F3ECFA`) |
| Amber (warnings / highlights) | `#C98212` (soft `#FEF4DE`) |
| Code / hood panel | `#23201C` bg, `#F6EFE2` fg |

**Starlight (dark)** — cozy indigo night.

| Token role | Value |
|---|---|
| Canvas | `#1D202C` |
| Rail | `#171923` |
| Surface | `#252938` |
| Surface 2 | `#2C3143` |
| User bubble | `#253652` (border `#334B72`) |
| Ink 1 / 2 / 3 | `#F4EFE6` / `#AAB1C4` / `#757E96` |
| Line / line-soft | `#31374B` / `#2A2F40` |
| Accent | `#F08A42` (hover `#F79C5B`) |
| Accent soft | `rgba(240,138,66,0.16)` |
| Sage / Sky / Plum / Amber | `#57C492` / `#73AEF5` / `#BC8EE0` / `#F5BC51` (softs at 15% alpha) |
| Code / hood panel | `#12141C` bg, `#EAE4D7` fg |

Contrast and high-readability themes must still fall back correctly; Kids themes are
additive and never replace the default theme.

### 2.2 Shape, type, motion

- Geometry: 10–16 px radii on cards, 8–11 px on buttons/chips, 1 px hairline borders,
  soft shadows (`0 2px 8px rgba(35,31,27,0.05)` cards; composer `0 6px 22px …`).
  No hard 3 px outlines or offset toy shadows.
- Type: rounded humanist stack (ui-rounded / SF Pro Rounded / Quicksand / Nunito /
  system-ui). Body 14–15 px, headings 16–20 px, meta 11–12 px. Generous line-height (1.45).
  Larger than the grown-up app by ~1 px so younger readers can follow.
- Motion: subtle only — 120–220 ms ease on hovers, drawer, and theme switch; a gentle
  3.6 s float on the welcome Owly; a pulsing green dot while Owly is making something.
  Respect the app's reduced-motion setting. No bouncing, no confetti, no sound effects.
- Elevation: rail is flat; chat canvas flat; cards/composer float. Never use persistent
  backdrop blur (desktop performance guardrail).

### 2.3 Owly

- Illustrated vector owl: warm brown body, cream belly, amber beak/feet, amber scarf on the
  welcome hero only. Used small (20–32 px) in chrome and reply headers.
- Owly speaks in short, warm, plain sentences. Never technical jargon ("session", "tool",
  "diff", "model", "server" stay out of the child-facing voice).
- Owly adapts: short/simple wording when the child writes short; fuller explanations when
  asked. No per-age profiles.

## 3. Layout

Desktop 2-pane workspace, mirroring the existing Rune shell:

```
┌──────────────────────────────────────────────────────────────┐
│ Titlebar: traffic lights · OpenCode Kids · tabs · Sunlit/🌙  │
├───┬──────────────────────────────────────────────────────────┤
│ R │  Chat scroll (user bubbles right, Owly left)             │
│ A │  ── making card ── artifact card ──                      │
│ I │  Composer dock (Talk · Attach · Send)                    │
│ L │                                                          │
│   │  My Stuff shelf (grid of saved creations)                │
└───┴──────────────────────────────────────────────────────────┘
```

- Rail width ~188 px; narrow windows collapse the rail (existing narrow behaviour).
- Main stage is a single column: scrollable chat, then a sticky composer dock.
- My Stuff is a view (tab), not a separate window: grid of cards with thumb, title, kind,
  and date. Tapping a card opens the real artifact/preview.

## 4. Components

### 4.1 Titlebar

Traffic lights · Owly mark + "OpenCode" + **Kids** pill (accent-soft) · view tabs
(Chat & Making / New Chat / My Stuff) · theme toggle (**Sunlit** ☀️ / **Starlight** 🌙).

### 4.2 Rail — "My Chats"

- Primary action: **＋ New Chat** (accent, full width).
- Section label "My Chats" (uppercase, small, muted).
- Rows: icon chip (kind-coloured: plum/sky/amber/sage) + session title (ellipsis).
  Active row: surface fill + hairline border. These rows are the existing sessions,
  relabelled — not a new list.
- Footer: **🧰 Big Tools** toggle (▸/▾) revealing a drawer:
  - **Files & Folders** — Explorer (existing files panel)
  - **Web Preview** — Browser (existing browser pane)
  - **Command Box** — Terminal (existing terminal pane)
  - **AI Brain & Settings** — Grown-ups (existing settings)
  Drawer rows are plain-English names; the underlying panels are unchanged.

### 4.3 Welcome / New Chat

Centered Owly hero, heading "Hi! I'm Owly. What shall we explore?", one supporting line,
then four starter cards (2×1 grid):

1. 📖 **Tell or write a story** — "A dragon scared of the dark…"
2. 🎮 **Build a playable game** — "Catch falling stars in space"
3. 🔍 **Explain something cool** — "How do volcanoes actually work?"
4. 🎨 **Draw or design something** — "Make a poster for my cat"

Each card seeds the composer / sends the starter prompt. Composer dock below.

### 4.4 Chat messages

- Child: right-aligned bubble, user-blue fill, hairline border; a small "🎤 Spoken" tag
  when the prompt came from dictation.
- Owly: left, Owly avatar + name, "🔊 Read aloud" pill (toggles to "⏹ Stop reading"),
  then plain-English reply text.

### 4.5 "How Owly made this" (making card)

Replaces the raw tool-call group in Kids mode:

- Header: pulsing sage dot + "How Owly made this" · right: **🔍 Peek under the hood**.
- Steps: sage check circles + plain-English sentences (e.g. "Wrote 4 short storybook
  pages for Pip", "Painted Pip holding his glowing lantern", "Saved to My Stuff…").
- Mapping is by tool kind; unknown kinds show "Owly is working on that…" and the raw
  step stays available under Peek.
- **Peek under the hood** expands a dark mono panel with the existing raw tool lines
  (`write_file …`, `generate_image …`) — same data as the grown-up timeline.

### 4.6 Artifact card

Finished creations render as a card, not a code dump: illustration thumb (112 px) +
title + kind/date + actions (**Open Storybook** primary, **Change ending** secondary).
The card opens the existing preview/panel for the real artifact.

### 4.7 Composer dock

Rounded surface, hairline border, soft shadow; focus ring in accent. Contents:

- Multiline input, plain placeholder ("Ask Owly anything, or tell me what to change…").
- Left: **🎤 Talk** chip (existing dictation; turns into a recording state
  "Listening…"), **＋ Picture or File** attach chip.
- Right: **Send ↗** accent button.
- Voice and typing are both always available; neither is hidden by age.

### 4.8 My Stuff

Heading "My Stuff" + "Everything you & Owly have made". Grid of cards: gradient thumb,
title, kind (Storybook / Playable Game / Picture / Learning Chat), date. Tapping opens
the artifact or its chat.

### 4.9 Bottom note (mockup only)

The mockup's footer ("Same OpenCode Desktop underneath…") is an explanation aid for the
concept page, **not** a UI element to ship.

## 5. States & interactions

- **Making:** pulse dot + progressive plain-English steps as tool calls complete; final
  artifact card appears when the run finishes. Failure shows a warm, plain retry line
  ("Hmm, that didn't work — want to try again?"), never a raw error dump.
- **Dictation:** Talk chip → listening state (accent fill) → words land in the composer
  (existing dictation behaviour). Esc cancels, as today.
- **Read aloud:** speaks the Owly reply via the existing speech subsystem; second press
  stops. If no speech engine is available on a platform, the control is hidden, not faked.
- **Theme:** Sunlit ↔ Starlight toggle switches the registered Kids theme for light/dark;
  instant, no crossfade.
- **Empty states:** first launch shows the Welcome view. My Stuff with nothing saved
  shows an empty-state line ("Nothing here yet — ask Owly to make something!").
- **Focus/accessibility:** all controls reachable by Tab (existing `tab_visits_controls`),
  visible focus rings, ≥ 4.5:1 text contrast in both themes, and a11y labels use the
  plain-English names (e.g. sidebar aria-label "My Chats").

## 6. Copy (English, `rune.kids.*` keys)

User-facing Kids strings go through `crates/opencode-i18n` (`en.json` only; other locales
fall back). Never hardcode Kids copy in view code.

| Key | Text |
|---|---|
| `rune.kids.brand` | OpenCode Kids |
| `rune.kids.myChats` | My Chats |
| `rune.kids.myStuff` | My Stuff |
| `rune.kids.newChat` | New Chat |
| `rune.kids.bigTools` | Big Tools |
| `rune.kids.bigTools.files` | Files & Folders |
| `rune.kids.bigTools.web` | Web Preview |
| `rune.kids.bigTools.command` | Command Box |
| `rune.kids.bigTools.settings` | AI Brain & Settings |
| `rune.kids.howOwlyMadeThis` | How Owly made this |
| `rune.kids.peekUnderHood` | Peek under the hood |
| `rune.kids.talk` | Talk |
| `rune.kids.readAloud` | Read aloud |
| `rune.kids.welcomeTitle` | Hi! I'm Owly. What shall we explore? |
| `rune.kids.composerPlaceholder` | Ask Owly anything, or tell me what to change… |

## 7. Explicit non-goals

No profiles/age modes, no activity hub, no sandboxing or content blocking, no engine/
server/protocol/tool changes, no new TTS or dictation engine, no separate binary or
installer, no TUI/web changes, no translations beyond English in this delivery.

## 8. Verification

Desktop has no automated tests. Verify by building and running: `cargo check -p
opencode-desktop` (from `packages/desktop`), `OPENCODE_KIDS=1 --fixture` / storybook in
both themes at narrow and wide sizes, and `scripts/guardrails.sh` before a PR. A
`Kids/Chat` storybook story rendering the real welcome, composer, and making card in
both themes is the visual regression fixture.
