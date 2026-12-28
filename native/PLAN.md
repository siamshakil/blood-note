# Blood Note 1.0: plan

Goal: every function of TempoWriter 0.9.12 (`D:/Github_repos/tempo-writer`), written only in Blood, on Blood's GPU toolkit `pkg/ui`.
Spec, in order of authority: the Rust source, then `PRD.md` sections 3 and 4. The look may differ. The behaviour, shortcuts and files on disk may not.
`../writer` is an earlier attempt on Windows edit controls. Don't edit it. Don't copy its shortcuts, some are wrong.

## Layout

| Path | Package | Holds |
|---|---|---|
| `workspace.blood` | | members `core`, `vault`, `editor`, `win`, `app` |
| `core/` | `core` | search, diff, document, timer, recovery, motion. Pure logic, no UI, no FFI. File access only through `needs { std.sys.Fs }`, tested with `MemFs` |
| `vault/` | `vault` | calc, links, suggest, versions, bundle, tree. Same rules as `core`, may depend on it |
| `editor/` | `editor` | The text widget: paragraphs, layout, selection, undo, input, drawing. Knows nothing about files, Calc or search |
| `win/` | `win` | Windows calls through `extern service`, with safe Blood wrappers |
| `app/` | `app` | Window, editor widget, panes, dialogs, `extern service` for the Windows calls that Blood lacks |

## Core and vault modules: port from `tempo-writer/src`, with their Rust tests

| Blood file | From | Notes |
|---|---|---|
| `calc.blood` | `calc.rs`, `calc/tests.rs` | all functions, `{set}`, cross-note values, clear results, moving old result formats |
| `links.blood` | `links.rs` | vault search, notes, images, ranges for colouring |
| `search.blood` | `search.rs` | plain, wildcard, regex (`pkg/regex`), `$1` `${name}` `\n` `\t` |
| `diff.blood` | `diff.rs` | word diff, change count |
| `document.blood` | `document.rs` | load, save, UTF-8 check, line endings, BOM, word count, external change check |
| `timer.blood` | `timer.rs` | durations, up/down, pomodoro, log text. Time is a parameter, never read inside |
| `versions.blood` | `versions.rs` | same `versions.json` and folder as TempoWriter |
| `bundle.blood` | `bundle.rs` | `pkg/zip` |
| `tree.blood` | `tree.rs` | file tree contents |
| `suggest.blood` | `app/suggest.rs`, `calc.rs` | which suggestions apply at the cursor |
| `recovery.blood` | `recovery.rs` | |
| `motion.blood` | `motion.rs`, `scroll.rs`, `cursor.rs` | scroll and cursor curves as functions of time |

## Measured in the trial (`ui` at 0.0.25)

- One keystroke in a 500 KB note: 0.4 to 0.5 ms to update, 0.06 ms to draw. A full layout: 530 ms, so it must be split up.
- `ui.host_field_offsets` is fast up to about 64 KB per call and a hundred times slower above. Measure in chunks well below that.
- Text runs may only be split at grapheme boundaries. Each wrapped row is measured on its own.
- `ui.desktop` does not link on Windows. Dialogs, clipboard images and reveal are our own calls in `win`.
- `window_handle` is a token, not an HWND. Find the HWND by class `BloodUiWindowClass`, title and process id.
- F11 is taken by the toolkit and does full screen, as we want.
- The IME stays off until `set_ime_cursor(active: 1)`.
- `paint_text` and `paint_rect` only work on an open group before its first child. `paint_text` adds an ellipsis if the rect is too narrow.
- `on_input` goes after `v.end(g)`. The host handle is 0 until the first `next`.
- `dbg` is removed in release builds.
- `std.text.trim` and `split_whitespace` miss some Unicode spaces, use those in `core`. `"$$"` in a string is one `$`.

## App rules

- `ui.app.Runner`, not `ui.app.run`: needs `on_close`, `with_window`, fonts and timers.
- `draw` is pure, cheap and can run several times per event. `update` changes state and pushes jobs (open, save, dialog, clipboard, image, recovery). The main loop runs the jobs between `r.next(..)` calls. Window handles stay outside the state.
- Wrapped line layout is cached in the state and only redone for lines that changed. `draw` emits nodes for visible lines only.
- Text positions are UTF-8 byte offsets on character boundaries.
- On Windows Ctrl arrives as `mods.cmd`. Plain Space arrives as `Key`, not `Text`. `v.key` matches modifiers exactly.
- Settings and recovery: `%APPDATA%/Blood Note`, not TempoWriter's or the old attempt's folder.
- The app package has no C. `pkg/ui` brings Blood's own C host for Windows.

## Working rules

- Load the `blood` skill first. `blood show` and `blood map --sig 'ui.*'` answer most API questions.
- Inner loop `blood test`, at the end `blood check` and `blood lint`.
- No commits, no branch switches, no edits outside the files in the brief.
- Never weaken or drop a ported test to make it pass. Report what is missing.
