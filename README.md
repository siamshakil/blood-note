# Blood Note

Simple text editor with a live word count, a writing timer, linked notes and calculated values. Written in [Blood](https://github.com/anomalyco/blood), a young programming language, and drawn on the graphics card with Blood's own UI toolkit.

It does what [TempoWriter](https://github.com/siamshakil/tempo-writer) does, which is built with Rust and egui, and uses the same files. A note, its versions and its images can be opened in both.

![A draft on the left and its outline with calculated values on the right, in the Sanguine theme](docs/split-view.png)

## What it does

- **Timer:** count up or down, log the time into the text with Ctrl+P, or write for one Pomodoro.
- **Word count:** live, with a goal and words per minute.
- **Split view:** two notes side by side (Alt+V) or stacked (Alt+H).
- **Find and replace:** plain, wildcard or regex, with live highlights.
- **Calc:** define a value once in a `table` block and use it anywhere, also from other notes. F9 calculates.
- **Links:** `[[note]]` opens with Ctrl+click. A box suggests notes, images and variables while you type.
- **Images:** a preview when the mouse rests on a link, and a pane with zoom. Ctrl+V pastes a screenshot.
- **Versions (F6):** keep named versions of a note, and compare them word by word while you write.
- **Zip it:** a note with its images and linked notes in one zip file.
- **Zen mode (F12):** nothing on screen but your text.
- **Six themes:** Sky, Sunset, Jade, Sanguine, Dark and White, with the fonts installed on your computer.
- **Crash recovery:** unsaved text is back at the next start.
- **No internet, no account, no installer.**

It opens and saves `.txt` and `.md` files. Markdown is shown as plain text. TempoWriter's [product document](https://github.com/siamshakil/tempo-writer/blob/main/PRD.md) describes the functions and rules in detail.

### Sanguine

Red blood from clotted to arterial, with a blue accent. The blue is the blood of the horseshoe crab, which carries copper instead of iron.

## Install

1. Download the zip file from the [latest release](https://github.com/siamshakil/blood-note/releases/latest).
2. Unzip it anywhere and run `BloodNote.exe`.

The program is not digitally signed, so Windows may show a warning the first time. To start it anyway, choose **More info**, then **Run anyway**.

It needs 64-bit Windows 10 or 11, and a processor with AVX2 (most since 2015). It has been tested on Windows 11.

## Shortcuts

| Shortcut | Action |
|---|---|
| Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+W | New, open, save, close tab |
| Ctrl+Tab | Next tab, or the other pane in split view |
| F5 / Shift+F5 | Start or pause / reset the timer |
| Ctrl+P | Log time |
| Ctrl+; | Today's date |
| Ctrl+F, F3 / Shift+F3 | Find and replace, next / previous match |
| F9 | Calculate the note |
| Ctrl+E | File tree |
| F6, F8 / Shift+F8 | Versions, next / previous change |
| Alt+V / Alt+H | Split view side by side / stacked |
| Alt+Z / Ctrl+L | Line wrapping / line numbers |
| F12 / F11 | Zen mode / full screen |
| Ctrl+scroll | Text size |

## Known limits

- Blood is at version 0.0.25 and changes often. Keep copies of important notes.
- Arabic and Hebrew are shown with the letters in the wrong order.
- Emoji are shown in one colour.
- Some installed fonts can't be loaded. The app then says so and uses the usual one.
- A tab has to be double-clicked quickly to rename it.

## Build and test

Needs Blood 0.0.25, LLVM, the Microsoft C++ Build Tools and the Windows SDK. Run in the `native` folder:

```powershell
blood test
```

```powershell
blood build app.main -o out/BloodNote.exe
```

| Folder | Holds |
|---|---|
| `native/core` | search, comparing texts, documents, timer, recovery |
| `native/vault` | Calc, links, suggestions, versions, zipping |
| `native/editor` | the text widget |
| `native/win` | Windows functions: dialogs, clipboard, fonts, title bar |
| `native/app` | the window and everything on it |
| `writer` | an earlier attempt with Windows' own edit control, no longer developed |

All code here is Blood. Its UI toolkit brings a layer in C for Windows.

## Licence

MIT, see [LICENSE](LICENSE). Blood and its packages are also under the MIT licence, © 2026 Anomaly.
