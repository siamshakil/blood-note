# Blood Note

![Written in Blood](https://img.shields.io/badge/written_in-Blood-b4122a) ![UI: pkg/ui](https://img.shields.io/badge/UI-pkg%2Fui-62d2e4)

Simple text editor with a live word count, a writing timer, linked notes, simple image attachments with preview, and a calculation utility. Written in [Blood](https://github.com/anomalyco/blood), a young programming language, and drawn on the graphics card with Blood's own UI toolkit.

It does what [TempoWriter](https://github.com/siamshakil/tempo-writer) does, which is built with Rust and egui.

![A draft on the left and its outline with calculated values in gold on the right](docs/split-view-gold.png)

## What problem it solves

Something between Obsidian and a humble notepad, with only the essential features. It has the potential to replace most existing note apps.

It will help if you are preparing for competency exams like IELTS or GRE. It also helps greatly if you are preparing specification-heavy prompts or `.md` files for AI agents.

## What it does

- **Timer:** count up or down, log the current time into the text with Ctrl+P and today's date with Ctrl+;, or write for one Pomodoro.
- **Word count:** live, with a goal and words per minute.
- **Split view:** two notes side by side (Alt+V) or stacked (Alt+H).
- **Pin on top (Alt+P):** a small window that stays above all others, for taking notes while you read or watch something.
- **Find and replace:** plain, wildcard or regex, with live highlights.
- **Search notes (Ctrl+Shift+F):** find notes by name, and words in all notes, in your vault or folder.
- **Headings:** `#`, `##` and `###` are bold and larger in `.md` files, `---` is a line across the page, code blocks and `>` quotes have a box, and metadata at the top is a card.
- **Autosave:** if you turn it on. It never overwrites what another program changed.
- **Outline (Ctrl+Shift+O):** the headings of the note, to click on.
- **Pinned notes (Ctrl+Shift+P):** the notes you use most, from any folder.
- **Tags and snippets:** find notes by `#tag`, and type `:` to write a text you use often.
- **Changes by other programs:** an open note takes them in within about a second, together with your unsaved text.
- **Scratchpad:** a note of your choice that opens at every start and saves itself.
- **Sheets:** a button starts the spreadsheet program you choose. Notes can use values from [Blood Sheet](https://github.com/siamshakil/blood-sheet) files and open them, and the windows of both stick together.
- **Calc:** define a value once in a `table` block and use it anywhere, also from other notes. Results follow while you type, or with F9. You can also set variables in the note's text.
- **Links:** `[[note]]`, `[text](note.md)` and web addresses open with Ctrl+click. A box suggests notes, images and variables while you type. A dot after a link shows the values in that note or sheet.
- **Images:** a preview when the mouse rests on a link. Click to view it in a pane with zoom.
- **Link previews:** rest the mouse on a link to a note or a Blood Sheet file to read and scroll it there.
- **Versions (F6):** try different directions of a note in branches, go from one to the other, compare them word by word while you write, and merge them. Something like Git, but in its simplest form.
- **Your own shortcuts:** nearly every shortcut can be changed.
- **Zip it:** a note with its images, linked notes and versions in one zip file.
- **Print and PDF:** through Microsoft Edge.
- **More windows (Ctrl+Shift+N):** and a tab can move to its own.
- **Commands** to read and change variables without a window, for scripts and Claude Code.
- **Zen mode (F12):** nothing on screen but your text.
- **Six themes:** Sky, Sunset, Jade, Sanguine, Dark and White, with the fonts installed on your computer.
- **Crash recovery:** unsaved text is back at the next start.
- **No internet, no account, no installer.**

**[How to use](HOW_TO_USE.md)** explains every feature step by step.

It opens and saves `.txt` and `.md` files. Apart from headings, `---`, quotes, metadata and code blocks, Markdown is shown as plain text. The [product document](PRD.md) describes the functions and rules in detail.

## Install

1. Download the zip file from the [latest release](https://github.com/siamshakil/blood-note/releases/latest).
2. Unzip it anywhere and run `BloodNote.exe`. Keep `rg.exe` beside it, for searching notes.

The program is not digitally signed, so Windows may show a warning the first time. To start it anyway, choose **More info**, then **Run anyway**.

It needs 64-bit Windows 10 or 11, and a processor with AVX2 (most since 2015). It has been tested on Windows 11.

## Known limits

- Blood is young and changes often. Keep copies of important notes.
- Arabic and Hebrew are shown with the letters in the wrong order.
- Emoji are shown in one colour.
- Some installed fonts can't be loaded. The app then says so and uses the usual one.

## Build and test

Needs Blood 0.0.25, LLVM, the Microsoft C++ Build Tools and the Windows SDK. Run in the `native` folder:

```powershell
blood test
```

```powershell
blood build app.main -o out/BloodNote.exe
```

Searching notes needs ripgrep beside the program:

```powershell
Copy-Item tools/ripgrep/* out/
```

| Folder | Holds |
|---|---|
| `native/core` | search, comparing texts, documents, timer, recovery |
| `native/vault` | Calc, links, suggestions, versions, zipping |
| `native/editor` | the text widget |
| `native/win` | Windows functions: dialogs, clipboard, fonts, title bar |
| `native/app` | the window and everything on it |
| `native/tools/ripgrep` | ripgrep 15.2.0 for searching notes, with its licences |
| `writer` | an earlier attempt with Windows' own edit control, no longer developed |

All code here is Blood. Its UI toolkit brings a layer in C for Windows.

## Shortcuts

| Shortcut | Action |
|---|---|
| Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+W | New, open, save, close tab |
| Ctrl+Shift+N | New window |
| Ctrl+Tab | Next tab, or the other pane in split view |
| F5 / Shift+F5 | Start or pause / reset the timer |
| Ctrl+P | Log time |
| Ctrl+; | Today's date |
| Ctrl+F, F3 / Shift+F3 | Open or close find and replace, next / previous match |
| Ctrl+Shift+F | Search all notes |
| F9 | Calculate the note |
| Ctrl+E / Ctrl+Shift+O | File tree / outline |
| F6, F8 / Shift+F8 | Versions, next / previous change |
| Alt+V / Alt+H | Split view side by side / stacked |
| Alt+P | Pin on top, in a small window |
| Alt+Z / Ctrl+L | Line wrapping / line numbers |
| F12 / F11 | Zen mode / full screen |
| Ctrl+scroll | Text size |

These can be changed in the menu under Settings.

## Licence

MIT, see [LICENSE](LICENSE). Blood and its packages are also under the MIT licence, © 2026 Anomaly. [ripgrep](https://github.com/BurntSushi/ripgrep) by Andrew Gallant is included under the MIT licence or the Unlicense, see `native/tools/ripgrep`.
