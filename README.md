# Blood Writer 0.2.0

A native Windows x64 editor for timed writing and linked notes. The application code on this branch is entirely Blood. It uses Windows controls, GDI+, the Blood standard library and the first-party Blood regex and zip packages. The older Rust/egui version remains on main.

![A draft and outline in Blood Writer](preview.png)

## Start writing

Open BloodWriter.exe, or pass UTF-8 .md or .txt paths on its command line. Click the Blood Writer label at top left for the menu. The first button after the menu creates a new tab. A star marks unsaved text.

| Action | Key |
|---|---|
| New, open, save, save as | Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+Shift+S |
| Rename a file, close tab, next tab | F2, Ctrl+W, Ctrl+Tab |
| Side-by-side or stacked split | Alt+V, Alt+H |
| Zen mode | F11, Esc |
| Find and replace, next match | Ctrl+F, F3 |
| Start or pause, log time, insert date | F5, Ctrl+P, Ctrl+semicolon |
| Increase or decrease text size | Ctrl+plus, Ctrl+minus |
| Save version, next changed line in split | F6, F8 |
| Nearby notes, follow a link | Ctrl+E, Ctrl+L |
| Paste an image, hide preview | F7, Esc |
| Calculate tables | F9 |

Choose View to switch Georgia, Segoe UI and Consolas, turn wrapping or display-line numbers on and off or cycle split proportions. Changing wrapping recreates the text controls and clears their undo history. Split by opening two tabs, then pressing Alt+V or Alt+H. Repeat the shortcut to return to one pane.

The timer counts up by default. The timer menu offers 5, 15, 30 and 60 minutes and a 25-minute Pomodoro. The word goal can be disabled or set to 150, 250, 500 or 1000. Speed counts net words added since starting. Embedded time logs and table blocks are excluded from the word count.

Choose plain, wildcard or regex in the search menu. The left field is the query and the right field is the replacement. Next selects a match, Replace changes one and All changes all. Regex replacements accept $1 and $2. Copy all matches places them on the clipboard.

## Notes

Use [[outline]] for outline.md or ![[diagram.png]] for a local image. Ctrl+L lists links. Image pasting requires a saved note and a new .png filename in its folder. Zip it exports the active buffer and readable direct same-folder links from disk. Save linked edits before exporting. Subfolders, recursive links and version history are outside this export.

F6 places a snapshot in a .versions folder beside the saved note. Open version creates a separate unsaved draft in a split. F8 compares matching line numbers. Use Save As to keep a separate branch.

Press F9 on this example. Expressions support decimal arithmetic, parentheses and previously assigned names. Clear results removes generated values.

~~~~markdown
```table
pages = 12
minutes = pages * 5
```

Time needed in minutes: {minutes}
~~~~

## Files and recovery

Ordinary save checks for external changes and uses an atomic write. The first running instance keeps periodic draft copies under %LOCALAPPDATA%\Blood Writer Native\Recovery, with a roughly five-second interval. Recovered text opens as unsaved tabs. Save it to a file. Additional simultaneous instances have no recovery. Preferences for typeface, size, word goal, wrap, line numbering and split ratio are in preferences.txt under the same application directory.

This experimental release uses the Windows multiline edit control. Its undo and scrolling behavior follow Windows. Compared with TempoWriter, this version lacks animated scrolling and cursor motion, a draggable divider, live all-match highlighting, complete Calc syntax and cross-note formulas, branch history with word-level diffs, inline link suggestions and image pan/zoom. Test on copies before relying on it for important drafts.

## Build on Windows x64

Blood 0.0.25, LLVM, MSVC Build Tools and Windows SDK are required. The lockfile pins the two Blood packages. The first fetch needs network access.

~~~powershell
Set-Location writer
blood pkg fetch
blood test
blood check
blood lint
blood build --release -o BloodWriter.exe
.\BloodWriter.exe
~~~

The executable uses Windows system libraries and the Microsoft Visual C++ runtime. Rust, Cargo and blood_session.dll are unnecessary. The build was tested on the development PC. No clean-machine or code-signing test was performed.

Inspired by [TempoWriter](https://github.com/siamshakil/tempo-writer). MIT license.
