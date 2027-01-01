# Blood Note - Product Requirements Document

| | |
|---|---|
| Version | 1.6.3 |
| Date | 2027-01-01 |
| Platform | Windows 10/11, 64-bit, processor with AVX2 (tested on Windows 11) |
| Program files | `BloodNote.exe`, and `rg.exe` beside it for searching all notes. No installer |
| Internet | Not required |
| License | MIT |
| Status | All features below are built, unless listed under "Not included" |

Blood Note does what [TempoWriter](https://github.com/siamshakil/tempo-writer) 0.9.12 does, written in another language, and this document started as TempoWriter's. What Blood Note has in addition: search across notes (3.5), headings and separating lines (3.6), autosave (3.7), an outline (3.10), versions as branches that can be merged (3.12), a scratchpad (3.7) and shortcuts that can be changed (4). The user manual is [HOW_TO_USE.md](HOW_TO_USE.md).

## 1. Purpose

A simple text editor with a live word count, writing timer, split view and zen mode, with robust find and replace options.

Numbers in notes stay correct with Calc: a note defines a value once, calculates with it, and shows the result anywhere in the text or in other notes.

A note can be worked on with what belongs to it: images are shown next to the text, versions keep different directions of a draft, and Zip it packs the note with its images and linked notes.

## 2. Goals

- Keep the word count and timer in view while writing.
- Start, pause, reset and log the timer without leaving the keyboard.
- Work without an internet connection, an account or an installation.
- Start fast.
- Never lose text without asking first, even after a crash. Never overwrite what another program wrote without asking.
- Leave mistakes to the writer: no spelling, grammar or autocorrect functions.

## 3. Features

### 3.1 Timer
- Start, Pause, Resume and Reset, in the status bar.
- **Count down** from a set time. When it is over, the app shows "Time's up!", flashes the taskbar button and plays a sound. The sound can be turned off.
- **Count up** from zero, until stopped or until a set time. A set time ends the same way as a countdown.
- Set times go up to 10 hours, with presets of 20, 40 and 60 minutes. The length can be typed, such as `27s`, `5m`, `1m 30s` or `1:30`. A number on its own is in minutes.
- **Pairs:** `(`, `[`, `{`, `"` and a backtick are written with their closing sign if a space, a closing sign or nothing comes next; quotes and backticks not after a word or another one. A closing sign that was added is gone past when it is typed, and Backspace between the two removes both. Typed over a selection, they go around it, and it stays selected.
- **Date** (Ctrl+;) writes today's date at the cursor as `yyyy-mm-dd`, or over what is selected.
- **Log time** (Ctrl+P) adds the timer's current time, such as `[00:12:34]`, on a new line at the end of the text. It is one undo step, and logged times are not counted as words.
  - From the second log on, it adds the time since the last one in that document: `[00:02:00] +1m 30s`. Pauses don't count. Each start of the timer from zero begins afresh.
  - If the timer is not in use, it adds the time of day instead, such as `[9:41 PM]`. A paused or finished timer is still in use until it is reset.
- **Pomodoro**, kept to the bare minimum: the tomato button starts a 25-minute countdown. When it ends, a tomato 🍅 is added below the text it was started in, next to any tomatoes already there. The cursor stays where it is. Stopping early adds nothing. The usual timer settings come back afterwards. There are no break timers or statistics.
- Keeps correct time while the window is minimized.
- The status bar also shows the clock.

### 3.2 Word count
- Shown in the status bar and updated while typing.
- Words are separated by spaces or line breaks.
- Standalone punctuation and logged times are not counted.
- `table` blocks count as no words, and each `{name = value}` counts as one.
- With text selected, shows its word count too ("12 of 180 words").
- **Word goal:** shows "180 / 250 words" and a progress line. Click the word count to set it, or to see details.
- **Speed:** words per minute while the timer runs, after the first ten seconds. Deleted words are subtracted, and words pasted while the timer runs count too. In a narrow window, it is only in the details.

### 3.3 Split view
- Ctrl+click on a note in the file tree, the pinned notes or the search results opens it at the right. The note at the left stays, and the one at the right is replaced. The side pane closes.
- Shows two documents at once, such as an outline next to a draft, side by side or stacked. Turned on in the menu under View or with a shortcut, and off the same way.
- The other pane shows the next tab. If there is only one tab, it gets a new document.
- **Swap panes**, with a button at the bottom right or in the menu under View, exchanges the two notes. The one being written in stays active.
- Click a pane to write in it. Word count, search, Log time and saving belong to that pane, which has a dot before its name.
- Clicking a tab shows it in the active pane. If it is already in the other pane, that pane becomes the active one, so a document is never shown twice.
- Drag the line between the panes to resize them, or double-click it to make them equal.
- Side by side, the sheets fill their panes. The text keeps its line length, in the middle of the sheet.
- Each pane scrolls on its own. Zen mode shows only the active one.
- Always off at start.

### 3.4 Find and replace
- Opens as a bar at the top, filled in with the selected text. Pressing Ctrl+F again closes it, or searches for other text if that is selected.
- Matches are highlighted while typing, with the current one in a different colour, and counted ("2 of 12").
- Three modes:

  | Mode | Finds | Example |
  |---|---|---|
  | **Plain** | Exactly the typed text | `however` |
  | **Wildcard** | `?` is any one character, `*` any number of characters, within one line. At the start or end of the search, `*` stands for the rest of the word | `gr?y` finds gray and grey |
  | **Regex** | Regular expressions. The replacement can use `$1`, `${name}`, `\n` and `\t` | See below |

- Regex example: finding `"([^"]+)," said (\w+)\.` and replacing it with `$2 said, "$1."` turns `"The river remembers," said Tomas.` into `Tomas said, "The river remembers."`
- Optional Match case.
- **Replace** replaces the current match and moves to the next. **Replace all** is one undo step.
- **Copy matches** copies the text of all matches to the clipboard, one per line.
- An incomplete regex shows a short message instead of failing.
- In split view, searches the active pane.

### 3.5 Search across notes
- Ctrl+Shift+F, or "Search notes" in the menu, opens a list on the left, in the place of the file tree. It starts with the selected text. Esc or the close button closes it.
- Searches while typing, after a pause of 0.2 seconds and from two letters on. Upper and lower case make no difference, and the words are not a pattern. In the text, exactly what was typed is searched for.
- **Where:** the `.md`, `.markdown` and `.txt` files of the active note's vault, or else of its folder and the folders in it. Hidden folders, such as `.versions`, and files over 20 MB are left out. Files that `.gitignore` names are searched.
- **Open notes** come first and are searched as they are on screen, saved or not, also those without a file.
- **Names:** notes whose file name has all the typed words, in any order, are listed at the top with their folder, up to 50. Names that start with the typed text come first. Folder names don't count. A click or Enter opens the note.
- **Places in the text** are below the names and grouped by note, with its folder, each with the words around it. A click opens the note with the words selected. In the box, the up and down keys choose and Enter opens.
- Up to 20 lines of each note and 500 places in all are listed. A note with more gets the row "More in this note…", which goes to the first line that is not listed.
- Files that are not UTF-8 are left out, as they can't be opened.
- The files are read by ripgrep in the background, so typing is not interrupted. If `rg.exe` is missing, a message says so, and open notes are still searched.
- Not available in zen mode.

### 3.6 Editor
- **Headings:** in `.md` files, lines that start with `# `, `## ` or `### ` are bold and larger, in three sizes. The first kind has a line below it. The `#` stays visible, but faint.
- **Separating line:** three or more dashes alone on a line are drawn as a line across the page. The dashes show while the cursor is on it.
- **Code blocks:** in `.md` files, the lines from ` ``` ` to ` ``` `, also `table` blocks, have a box with round corners and a font of one width. The backticks stay visible.
- **Quotes:** in `.md` files, lines whose very first character is `>` have the same box, in the usual font. Lines next to each other share one.
- **Metadata:** if the first line of an `.md` file is `---` and another `---` follows, with at least one `name:` between, the lines are shown as a card titled "Metadata". Names are muted at the left, and values are lined up at the right and wrap below themselves. While the cursor or selection is in it, it is plain text. Beside a version it is always plain. A file with metadata opens with the cursor below it.
- **Right mouse button:** Cut, Copy, Paste and Select all. On a link also: open, open at the right, copy the link. With a selection: search all notes for it, make it a `{set}`. On a value: calculate, clear results. A click in the selection keeps it.
- Headings and separating lines are not looked for in code blocks. Other files than `.md` have none of these. The file itself is never changed by this, and all rows keep the same height.
- Plain text editing with undo and redo. One undo takes back about two seconds of typing, not everything.
- Text sits in a centred column. Its width is set in characters per line (40 to 140, normally 75), or it uses the full window.
- **Line wrapping** can be turned off. Long lines then run past the edge, with a scroll bar below, and the text uses the full window width.
- **Line numbers** can be turned on. They count lines, not rows, so a wrapped line has one number. The number of the current line is brighter.
- **Smooth scrolling:** each step of the mouse wheel glides three lines in 0.35 seconds, speeding up softly and slowing down softly. Touchpads follow the fingers directly.
- **Gliding cursor:** moves smoothly to its new place and stretches into a trail on the way, like in Neovide. Short steps are quicker, so it keeps up with typing.
- Page Up and Page Down move the cursor and the text by one screen, less one line. With Shift, they select.
- A file opens with the cursor at the start, or below its metadata.
- Characters missing from the chosen font, such as Bangla, are shown with a Windows font. For Bangla that is Nirmala Text.

### 3.7 Files and tabs
- Opens and saves `.txt` and `.md` files. Apart from headings, separating lines and code blocks (see 3.6), Markdown is shown as plain text.
- New documents are called `doc 01.md`, `doc 02.md` and so on until they are saved.
- **Renaming:** double-click a tab, click it a second time within 1.2 seconds, or use Rename in the menu. Enter or a click elsewhere takes the new name, Esc keeps the old one. The file on disk is renamed too, without saving other changes. The ending stays if none is typed, and another file is never replaced.
- Several files can be open at once, as tabs at the bottom. Each tab has its own undo history.
- A dot on the tab, and `*` in the title, mark unsaved changes.
- Asks before closing a tab or the app with unsaved changes: Save, Don't save, Cancel.
- **Crash recovery:** unsaved text is copied to a safe place about every five seconds. After a crash or power cut, it is back at the next start, marked as unsaved. Closing normally removes the copy.
- **Autosave:** in the menu under Settings, off at first. Saves notes that have a file:
  - 1.5 seconds after the last change, and at least every 10 seconds while typing goes on
  - when the window is left, and when the note or the app is closed, which then doesn't ask
  - It saves joined changes without asking. If the changes can't be joined or the file is gone, autosave pauses for that note. A notice says so. Ctrl+S then decides.
  - If saving fails, a notice says so once, and it is tried again every 30 seconds.
  - New notes without a file are not saved by it.
- **Scratchpad:** "Use note as scratchpad", in the menu under Settings, chooses the active note. It opens at every start without a file on the command line, and is made again if it is missing. It is always saved as with autosave, also if that is off. "Open scratchpad" in the menu opens it, and "Stop using as scratchpad" ends it.
- **Sheets:** "Open a sheet", in the lower bar and the menu, starts a program that the user chooses. No program is built in: the first use asks for an `.exe`, and "Sheet app" under Settings changes it. Only an `.exe` with its full path is started, and never one that a note names. If it is gone, a message says where it was.
- **Safe saving:** writes a new file and then swaps it in, so a crash while saving leaves the old or the new text, never half of one.
- **Changes by other programs:** Blood Note notices a change within about a second. If the other program is still writing, Blood Note waits.
  - If there is no unsaved text, the note takes the change. The cursor stays with the text. Ctrl+Z undoes the change in one step. The Calc results are updated in the same step.
  - If there is unsaved text, Blood Note joins the changes. Changes to different words of the same line are joined too. If both changed the same words, the text stays as it is. Old Calc results alone never stand in the way. Saving then offers Save as, Overwrite, Load file or Cancel.
  - A notice says what happened. If the user is in another window, the notice appears on coming back.
- **More windows:** Ctrl+Shift+N, the menu or the button in the lower bar starts another one, with an empty note. "Move to a new window", with the right mouse button on a tab, closes the tab here and opens it there, with its unsaved text. If the window can't be started, the tab stays.
- **Windows that stick:** a Blood Note or Blood Sheet window within 9 pixels of the edge of another one, or of the screen, is drawn to it. Windows that touch move together. Ctrl moves one alone, and Esc puts all back.
- **Print and PDF:** "Print…" and "Save as PDF…" in the menu. The note becomes a web page in the data folder, in which nothing of the note can run, and Edge or Chrome prints it with a profile of its own.
- **Commands:** `names`, `get`, `set`, `calc`, `check`, `--help` and `--version` as the first argument work without a window. With any error, nothing is saved and the exit code is 1.
- A file can only be open in one tab of a window.
- Keeps a file's line endings (Windows or Unix) and byte order mark.
- Refuses files that are not UTF-8 text, so they cannot be damaged by saving.
- Files can be passed on the command line, so "Open with" works.

### 3.8 Appearance
- Modern look: floating rounded bars, icons, soft shadows and the Windows interface font.
- Six themes, switched with the theme button at the bottom right, or in the Appearance window:

  | Theme | Background | Text |
  |---|---|---|
  | Sky | Light blue gradient | Near black |
  | Sunset | Night violet through rose and orange to gold | Warm white |
  | Jade | Charcoal green through emerald and jade to mint, with gold accents | Near white |
  | Sanguine | Blood red from clotted to arterial, with a blue accent, golden Calc results and an outline around the sheet | Warm white |
  | Dark | Pure black | White |
  | White | Pure white | Black |

- Font picker with search, listing every installed font. Applies to all tabs.
- Text size from 10 to 72, in the Appearance window or with Ctrl+scroll.
- **Menu:** files and tools are in the menu itself. View and Settings open when the mouse rests on them for 0.2 s, or with a click. The file tree, split view, full screen and zen mode are under View, and Appearance, Motion, Shortcuts, Autosave, Decimal places, the sheet app and the scratchpad are under Settings.
- **Motion window**, in the menu under Settings: distance, duration, soft start and soft stop of scrolling, with a curve of the speed, and the cursor's glide time (0 turns it off). The text can be scrolled while it is open, to try the settings.
- Theme, text size, line length, wrapping, line numbers and font are together in the Appearance window, in the menu under Settings.
- Full screen, which hides the title bar.
- **Pin on top** (Alt+P, or the button at the bottom right) makes the window small and keeps it above all others. Its top right corner stays where it is. While it is narrow, the clock is hidden, and Log time and the timer's options are icons. The same again puts the window back, and so does closing the app. Not possible in full screen.
- **Zen mode** hides the title bar, status bar and tabs, and the text area fills the window from edge to edge. They slide in while the mouse is at the top or bottom edge. When a countdown ends, "Time's up!" shows briefly over the text. Works in a window or together with full screen, and is always off at start.
- The title bar of Windows, in the colours of the theme. The buttons at the bottom right, above the status bar, are for Calc, clearing results, the file tree, the outline, versions, the theme, split view, swapping the notes (only in split view) and pinning. A narrow window hides some of them. The split view button opens two panes side by side, and closes split view in either direction.

### 3.9 Calc and wikilinks

**Calc** calculates variables in `table` blocks and writes the results into the note as plain text:

````markdown
```table
# plate
var = 10
var2 = var * 5  ==> 50
thk = [[motor-plate]].thickness  ==> 6
```

We need {var2 = 50} hours. The plate is {thk = 6} mm, the motor side {[[motor-plate]].thickness = 6} mm.
````

- **Tables:** each line is empty, a comment starting with `#`, or `name = expression`. A `#` after an expression starts a comment too. A note can have several tables, and the order of the lines does not matter.
- **Names** have letters of any script, digits and `_`, and don't start with a digit. Upper and lower case differ. There are no units, so put them in the name, such as `thk_mm`.
- **Expressions:**

  | Item | Detail |
  |---|---|
  | Operators | `+ - * / ^` and brackets. `2^3^2` is 512, and `-2^2` is -4 |
  | Percent | After a value: `5%` is 0.05, so `10 + 5%` is 10.05, not 10.5 |
  | Functions | `sqrt abs round floor ceil sin cos tan rad`. Angles are in radians: `sin(rad(30))` |
  | With several values | `sum multi avg min max`, such as `avg(a, b, 12)`. `diff(a, b)` is a - b, and `div(a, b)` is a / b |
  | Constant | `pi`, also as `{pi}` in the text. It can't be redefined |
  | Other notes | `[[note]].name` |

- **Results:** a formula gets its result at the end of its line, after `==>` and any comment. A plain number gets none, and one that is left there is removed. Other text after `==>` is an error, so it is never overwritten.
  - Results are shown at the right edge of the text. That is only on screen: in the file there are two spaces before `==>`. A line that is too long wraps as usual.
  - The cursor stays out of results. End goes to the end of the formula, Enter there starts a line below, and Delete there removes the result.
  - Version 0.9.1 wrote `//50` after the formula, and 0.9.3 wrote `==> 50` on the line below. These results are moved when the note is calculated.
- **Variables in the text:** `{set thk = 8}` defines a variable without a table. It works like one in a table, also for other notes. A formula gets its result before the bracket: `{set area = thk * 20 ==> 160}`. It has to be on one line, and a name can only be defined once in a note.
- **Without a name:** `{set 8+9}` becomes `{set 8+9==>17}`. Only what can be calculated and has a sign counts, so `{set up the table}` stays text.
- **Values from sheets:** `[[file.bsheet]].name` is the last saved value of the cell with that name.
- **In the text**, `{name}` becomes `{name = value}`, and `{[[note]].name}` works the same way. Later, only the value changes. Code and math (`$...$` and `$$...$$`) are left alone.
- **Values from other notes** are calculated from the formulas there, also through several notes. The old results are not used, and the other note is never changed. If it is open in a tab, its unsaved text counts.
- **When:** with F9 or Ctrl+Shift+C, the button at the bottom right, or in the menu, once when a note opens, and 0.4 seconds after the last key. The last one is part of the same undo step, says nothing about errors, waits 20 times as long as it takes in a slow note, and is off with "Calc while typing" under Settings. If values change on opening, the note is marked as unsaved. The results are only saved with the note; with autosave on, that is by itself. Notes without a `table` block or a value from another note are not touched. Other open notes that take values from a note follow its changes after the same pause, or with F9. In those notes, that is an undo step of its own.
- **Texts:** `{set name = "text"}`, also over several lines, and `{place name}`, after which Calc writes ` : text`. The first quote with a bracket after it ends the text. An old text is only replaced if it is known; one that was changed by hand is left alone, with a message.
- **Values in texts:** `{name}` and `{[[note]].name}` in a text get their value where the text is placed, with the decimal places of Calc. The `{set}` keeps the names. A name that is not defined stays as it is, and so does code. For a value from another note that can't be found, a message says so, and the rest is still calculated. An old text is known by its words, with any number where a name is, so a number changed by hand there is replaced.
- **Alt+S** makes the selected word a name: `{set word = }`. Names with spaces, quotes, brackets or `=` are refused. Texts are suggested after `{`, as `{place name}`, and after `{place `.
- One Calc is one undo step, and the cursor stays where it is.
- **Errors:** with any error, nothing is written. All errors are listed with their line numbers. On opening, there is only a short notice.
- **Not defined is 0:** this goes for a name in a formula, for `{name = 5}` and `{[[note]].name}` in the text, and for a variable without a value (`x =`). A message names those that are not defined, also when a note opens, so that a typing mistake doesn't stay hidden. A note that can't be found is still an error.
- An unknown `{name}` may be ordinary text, so it is left alone and only counted as a warning.
- **Clear results**, in the menu or with the button beside Calc, removes all results and values, and leaves the formulas and names: `{x = 6}` becomes `{x}`. It is one undo step. They come back when the note is calculated, also when it opens again.
- **Numbers** are calculated in full precision and shown with up to 3 decimals, such as 15.123, without zeros at the end. **Decimal places**, in the menu under Settings, sets a fixed number from 0 to 10 instead: with 2, a third is `0.33` and one is `1.00`. Only what is shown is rounded. A value too small to show is written as 0, but is still used in full in other formulas. A new setting shows from the next calculation on.

**Suggestions** appear in a box while typing:
- After `{` or in a formula: the variables of the note, and those of other notes that are open, with their link. In a formula, they start with the first letter.
- After `[[`: open notes first, then the rest of the vault, and up to three images. In formulas, only notes.
- After `![[`: images.
- After `[[note]].` or `[[file.bsheet]].`: the variables of that note, or the named cells of that sheet. Cells without a number are marked.
- The same in plain text, where choosing one adds the `{ }`. As the dot may end a sentence, nothing is chosen at first, and Enter is a new line until an arrow key or a letter of a name is pressed.
- The up and down keys choose, Tab, Enter or a click accepts, and Esc closes the box. Missing brackets are added. If the name is already complete, Enter is a new line.
- Up to 8 are shown. Typing more narrows them down.

**Wikilinks:** `[[note]]`, `[[note|label]]` and `[[note#heading]]` are shown in the accent colour. Ctrl+click opens the note, or goes to its tab. The heading is ignored. A missing note is made beside this one, but not for a link with a folder. `[[name.bsheet]]` opens in the sheet app, and sheets are suggested after `[[`.

**Other links**, in the same colour and also opened with Ctrl+click:
- Web and mail addresses that start with `https://`, `http://`, `mailto:` or `www.`, and `[text](address)` with one of them, open in the browser or mail program of Windows. A full stop, comma or bracket behind an address doesn't belong to it.
- `[text](path)` to an `.md`, `.txt` or image file opens it in Blood Note. The path is from the note's own folder and may start with `../`, or else the file is found like a note. `%20` is a space, and a heading after `#` is ignored.
- Any other kind of address, such as `file:` or a program, is plain text, so a link can never start a program.
- Zip it only takes along what `[[links]]` and images lead to.

**Finding notes**, for both:
- `[[name]]` is `name.md` in the note's own folder, or else anywhere in the vault. The vault is the nearest folder above with a `.obsidian` folder in it. Without one, only the note's own folder is searched.
- `[[folder/name]]` is a path from the vault folder, and `[[./folder/name]]` one from the note's own folder.
- If several notes elsewhere in the vault have the name, that is an error that lists them.
- A note has to be saved before its links work.

### 3.10 File tree and outline
- Ctrl+E shows or hides the folders and notes (`.md` and `.txt`) on the left. The top is the vault of the active note, or else its folder. Hidden folders are left out.
- It goes to the active note, which is in the accent colour. A click opens a note in a tab.
- With the keyboard: the arrow keys move, open and close folders, Enter opens, and Esc goes back to the text.
- Its edge can be dragged to resize it. It is hidden in zen mode, and always off at start.
- **Outline** (Ctrl+Shift+O, or the button at the bottom right): the headings of the active note, in the place of the file tree. It has the three sizes of 3.6, set in by their level, and the one the cursor is in is marked. A click goes to the heading.
- **Pinned notes** (Ctrl+Shift+P, or the button at the bottom right): a list of notes from any folder, in the place of the file tree. On top are a filter and buttons to pin or unpin the active note, to add files, and to remove the selected one, which leaves its file. A note renamed in Blood Note stays pinned.
- **Tags:** `#name` with letters, digits, `_`, `-` and `/`, not in code, and not a number alone. They are coloured in Markdown notes, suggested while typing from all notes of the vault or folder, and Ctrl+click searches for them across notes.
- **Snippets:** `:` at the start of a word lists them. They are in `snippets.md` beside the settings, with `{date}`, `{time}` and `{cursor}`.

### 3.11 Images
- Links to images are shown in the accent colour: `![[photo.png]]`, `[[photo.png]]` and `![label](photo.png)`. PNG, JPG, WebP, BMP and the first picture of a GIF can be shown.
- **Preview:** resting the mouse on a link for 0.3 seconds shows a small preview with the name and size. It goes away when the mouse leaves, and on typing, scrolling or Esc.
- **Preview of a note or sheet:** the same for links to notes and `.bsheet` files, with their text, and it scrolls while the mouse is on it. A click opens the file. Off with Settings, *Preview links*.
  - A note is read once, with its unsaved text if it is open, and only up to 200 KB. A note of 1.4 MB took 9 ms.
  - The values of a sheet come from `BloodSheet show`, run in the background for at most 10 seconds. The first 200 rows and 20 columns are shown. Letters and row numbers stay in place while it scrolls. No other sheet app is started for it.
- **Image pane:** a click on the preview, or Ctrl+click on the link, opens the image next to the text. A normal click on the link only places the cursor.
  - There is one image pane, so the next image takes the place of the last one. The keyboard stays in the note.
  - The image fits the pane. The wheel zooms, dragging moves it, and a double-click fits it again. A button opens it in the image viewer of Windows.
  - Esc, the close button or the split view button closes it. Alt+H and Alt+V place it below or beside the text, and the same key again closes it.
  - In split view, it covers the note that is not being written in, until it is closed. Zen mode has previews but no image pane.
- **Pasting:** Ctrl+V with an image on the clipboard asks for a name, saves the image and writes `![[name]]` at the cursor.
  - The name starts as `<note name>-`, with the cursor after it. **Confirm** or Enter uses what was typed, or the default name if nothing was added. **Default** uses the default name, and **Cancel** or Esc saves nothing.
  - The default name is `<note name>-<yyyy-mm-dd>-<hhmmss>`. If it is taken, it gets a number.
  - A name that is taken or not possible is shown in the prompt, and can be corrected.
  - It goes into the folder `<note name>-assets` next to the note, always as a JPG file. An existing file is never replaced.
  - The link has only the file's name, or its folders too if that is needed to find it.
  - Transparent parts become white. If the clipboard has text as well, the text is pasted.
  - A note has to be saved before images can be pasted into it.
  - Undo removes the link, but not the file. Renaming the note doesn't rename the folder or its images, so the links still work.
- **Finding images:** like notes (see 3.9). In `![label](path)`, the path is first taken from the note's own folder, and may start with `../`.
- Images are read in the background. Those larger than 4096 pixels are made smaller in memory. Files are never changed.

### 3.12 Versions
- **What for:** keep the note as a base, try a direction, go back to the base and try another, compare them, and merge what is good.
- **A version is a branch, not a frozen copy.** The note always has the text of the open version, and saving, also by autosave, writes to both. A note without versions is saved as usual.
- **Open the pane:** with F6, the button at the bottom right, the version's name in the status bar, or in the menu. It is always at the right of the text. Esc or F6 closes it.
- **New version:** saves the note, and starts a copy of it under a new name, which is then open. If there are no versions yet, the text first becomes `Base`. A new version follows from the open one, so versions form a tree. A filled circle and "now" mark the open one, and the status bar shows its name if there is room.
- **Open a version:** with a double-click or the button. The text of the open version is saved to it first. Undo doesn't go back into the version that was left. If another program changed the file, it asks as saving does, and the version stays open. If a file can't be written, the version stays open too.
- **Compare:** choosing a version, also with the arrow keys, shows it next to the note. New words are green in the note, and words that are gone are red in the version. A red line in the note marks where something was removed. This follows the typing. In long or very different texts, it follows after a short pause.
- **Two versions:** "Compare with…" keeps the chosen version, and the next one chosen is compared with it, both in one text.
- **Changes:** F8 and Shift+F8 go to the next and previous change. The number of changes, new words and removed words is shown. A passage that is mostly different counts as one change. A moved passage shows as removed and added.
- **Scrolling:** the note and the version stay at the same place in the text.
- **Merge:** Ctrl+click picks two or more versions. Merging makes a new version, such as `Merge A + B`, and opens it. The picked ones don't change.
  - Changes are found line by line, and word by word where both changed the same lines, from the text the versions have in common. A change in only one of them is taken.
  - Where the same words or words side by side were changed differently, or one side rewrote more than half of the passage, both texts are kept between `<<<<<<<`, `=======` and `>>>>>>>`, and a message says how many such places there are. A paragraph is one line.
- **Detach:** saves a version as the note `<note>-<version>.md` next to this one and opens it. Its first line, below any YAML properties, is `up::[[note]] - version`. The version stays in the list.
- **Rename and delete:** deleting asks first. Versions made from a deleted one then follow from the one before it. The open version can't be deleted, unless it is the only one.
- **Files:** plain text in `.versions/<note>/` next to the note, with the list in `versions.json`. `fork <number>.md` is the text a version started from, which merging needs. The file tree, search for links and Obsidian leave this folder out. Renaming the note in Blood Note takes its versions along. If another program renamed it, they are found when the note is opened, and after a move within the vault when the versions are opened. This needs the old note to be gone and the text of its current version to be the same, or two thirds of its lines to be still there, and only one such note.
- **Versions from 1.1.1** are kept as they are. If the note's text is in none of them, it becomes the version `Working copy`.

### 3.13 Zip it
- **What for:** hand over or keep a note together with the files it needs. "Zip it…" is in the menu, and first shows what will be put in, with the number of files and their size.
- **Images:** those in the note, and in the linked notes if these are put in.
- **Linked notes:** the notes it links to, but not the ones those link to, as that could be the whole vault. Notes with values for Calc are followed all the way.
- **Versions:** off at first, so that old drafts are not given away by accident.
- Files that are not found are listed. An unsaved note is saved first. Other open notes are not, and are named if they have changes.
- It is written in the background, a part at a time, so large attachments need little memory. Files that are packed already, such as JPG or PDF, and files above 64 MB go in as they are.
- **Result:** `<note>-<yyyy-mm-dd>-<hhmmss>.zip` next to the note, shown in its folder. An existing file is never replaced.
- Folders are kept, so the links still work after unzipping. For a note in a vault, there is an empty `.obsidian` folder in it, which marks where links start.

### 3.14 Remembered between runs
Theme, font, text size, line length, wrapping, line numbers, motion, word goal, sound, autosave, calc while typing, decimal places, scratchpad, sheet app, pinned notes, changed shortcuts, and window position and size. Stored in `%APPDATA%\Blood Note`.

## 4. Keyboard shortcuts

"Shortcuts…" in the menu under Settings lists what can have a shortcut. A click on one waits for its new keys, Backspace leaves it without, and Esc cancels.

- Possible are F1 to F12 except F11, alone or with Shift, Ctrl or both; Ctrl, Ctrl+Shift or Alt with a letter; Ctrl or Alt with a digit or sign; and Ctrl+Tab and Ctrl+Shift+Tab.
- Keys for editing text (Ctrl+A, C, X, V, Y and Z) are refused. Keys in use are named with what has them, and are only taken over when that is confirmed.
- "Reset all" brings back those below. The menu and the tooltips show the keys in use.
- New version, Clear results, Swap panes, Open scratchpad, Open a sheet, Print, Save as PDF and Move the note to a new window have no keys at first.

| Shortcut | Action |
|---|---|
| Ctrl+N or Ctrl+T | New tab |
| Ctrl+Shift+N | New window |
| Ctrl+O | Open |
| Ctrl+S / Ctrl+Shift+S | Save / Save as |
| Ctrl+W | Close tab |
| Ctrl+Tab | Next tab, or the other pane in split view |
| Ctrl+Shift+Tab | Previous tab |
| Ctrl+Z / Ctrl+Y | Undo / redo |
| Ctrl+F or Ctrl+H | Find and replace, on or off |
| Ctrl+Shift+F | Search all notes |
| Enter or F3 / Shift+Enter or Shift+F3 | Next / previous match |
| Esc | Close the search bar, or else leave zen mode |
| F5 / Shift+F5 | Start or pause / reset the timer |
| F11 | Full screen on or off |
| Page Up / Page Down | Move by one screen (with Shift: select) |
| F12 or Ctrl+Shift+Z | Zen mode on or off (on some laptops, F12 needs Fn) |
| Ctrl+P | Log time |
| Ctrl+V | Paste text or an image |
| Ctrl+; | Today's date at the cursor |
| Alt+S | Selected word to `{set word = }` |
| F6 | Versions of the note, on or off |
| F8 / Shift+F8 | Next / previous change compared with a version |
| F9 or Ctrl+Shift+C | Calculate the note |
| Ctrl+click | Open the note, image or web page a link leads to, a note of a list at the right, or pick several versions |
| Alt+V | Split view side by side, on or off |
| Alt+H | Split view stacked, on or off |
| Alt+P | Pin on top, on or off |
| Ctrl+E | File tree on or off |
| Ctrl+Shift+O | Outline on or off |
| Ctrl+Shift+P | Pinned notes on or off |
| Shift+Space | Select the line, and then the next one too |
| Alt+Up / Alt+Down | Move the selected lines |
| Alt+Right / Alt+Left | Indent the selected lines by four spaces, or less |
| Alt+Z | Line wrapping on or off |
| Ctrl+L | Line numbers on or off |
| Ctrl+scroll | Text size |
| Shift+scroll | Move sideways, with wrapping off |

## 5. Known limits

- Blood is a young language that changes often. Keep copies of important notes.
- A crash can lose the last five seconds or so of typing.
- Arabic and Hebrew are shown with the letters in the wrong order, and emoji in one colour.
- Some installed fonts can't be loaded. The app then says so and uses the usual one.
- On a computer with two graphics chips, Windows may draw the window on the chip that has no screen. Switching notes then sometimes shows 0.2 to 0.5 seconds late. In the settings of Windows, System > Display > Graphics, "High performance" for `BloodNote.exe` ends that.
- Movement is drawn 60 times a second, also on faster screens.
- Search across notes has not been measured in a very large vault.
- If a value changes in one note, another note that uses it and is not open keeps the old value until it is opened in Blood Note. Obsidian and other programs see the last saved result.
- Obsidian may not treat `[[links]]` in `table` blocks as links, so its backlinks and renaming may miss them.
- Markdown links are shown in full, with their address.
- Links in code blocks are coloured and can be opened too.
- Versions stay behind if a note is saved under another name, or if its text changed a lot after it was renamed outside Blood Note. Moving its folder in `.versions` too, under the note's new name, brings them back.
- A `{set}` text that is changed while its note is closed, or without calculating before closing, leaves the old placed text for the user to delete.
- Blood Note 1.1.1 does not update the open version when it saves. Use only 1.2.0 or later with notes that have versions.
- The program is not digitally signed, so Windows may show a warning on other computers.

## 6. Not included

- Spelling or grammar checking, by design.
- Anything online: accounts, sync or updates. New versions are downloaded from GitHub.
- Scoring or feedback on the writing.
- Pomodoro breaks and statistics.
- Other Markdown, such as bold, lists and tick boxes, and backlinks. Images are shown next to the text, not in it.
- Images from the web, and SVG images.
- Units and grid editing in Calc.
- Rich text.

## 7. Technical overview

Written in Blood 0.0.25 with its UI toolkit `pkg/ui`, drawn on the graphics card. The toolkit brings a layer in C for Windows; everything else is Blood.

| Folder | Purpose |
|---|---|
| `native/core` | Search and replace, comparing and merging texts, documents, timer, recovery, scrolling and cursor motion |
| `native/vault` | Calc, links, suggestions, versions, zipping, file tree, finding headings |
| `native/editor` | The text widget: layout, selection, undo, input, drawing |
| `native/win` | Windows functions: dialogs, clipboard, fonts, title bar, window |
| `native/app` | The window and everything on it. New in 1.2.0: `keys.blood` (shortcuts), `outline.blood` and `scratchpad.blood` |
| `native/tools/ripgrep` | ripgrep 15.2.0, with its licences |
| `writer` | An earlier attempt, no longer developed |

### Build and test

What to install, and how to remove it, is in [blood_toolchain.md](blood_toolchain.md). Run in the `native` folder:

```powershell
blood test
```

```powershell
blood build app.main -o out/BloodNote.exe
```

```powershell
Copy-Item tools/ripgrep/* out/
```

Version 1.2.0 had 323 tests. Version 1.3.0 has 370, 1.3.1 has 374, 1.4.0 has 393, 1.5.0 has 397, 1.6.0 has 406, 1.6.1 has 424, 1.6.2 has 425, and 1.6.3 has 429.

## 8. Future ideas

Several cursors at once (paused). A preview of what a search found, and a smaller text size in the versions pane, are being thought about.

## 9. Version history

| Version | Date | What changed |
|---|---|---|
| 1.6.3 | 2027-01-01 | **Bangla:** joined letters such as ল্টু stay joined, Backspace takes one sign, and keyboards such as phonetic ones show their suggestions at the cursor |
| 1.6.2 | 2027-01-01 | **A dot after a link** to a note or sheet in the text shows the values there, and choosing one adds the `{ }`. Named cells without a number are listed too, and marked |
| 1.6.1 | Not released | **Saving is safer:** no damaged or missing note after a crash or with a full disk, and windows take turns. **Zip it** works in the background, also with very large files. Readable Sunset and Jade, and a calmer toolbar. |
| 1.6.0 | Not released | **Calc follows:** other open notes, and changes by other programs. **Search** shows folders, says when a note has more, and leaves out files that can't be opened. **Merging** works word by word. **Versions** are found again after a rename elsewhere. Renaming a tab allows a slower second click. |
| 1.5.1 | Not released | The **column letters and row numbers** of a sheet preview stay in place. The hint of zen mode goes away on leaving it. |
| 1.5.0 | Not released | **Previews of notes and sheets** over their links, which scroll. A quick move onto a preview no longer closes it. |
| 1.4.0 | Not released | **Metadata card**, boxes for **quotes**, a **menu for the right mouse button**, **more windows**, **printing and PDF**, **commands** without a window, results **while typing**, `{set 8+9}`, **sheets** in links and in Calc, windows that **stick together**, and Ctrl+click that makes a missing note |
| 1.3.1 | Not released | **Values in texts:** `{name}` in a text variable gets its value where the text is placed |
| 1.3.0 | 2026-12-31 | **Pinned notes**, **tags**, **snippets**, **text variables**, selecting, moving and indenting lines with the keyboard, brackets and quotes in pairs, enclosing a selection, Ctrl+click to open a note at the right, submenus that open by resting on them, quicker pasting, **changes by other programs** shown at once, and a button for a **sheet app** |
| 1.2.0 | 2026-12-30 | **Versions** are branches that saving writes to, and can be merged and detached. **Outline**, **scratchpad**, **own shortcuts**, decimal places, boxes for code blocks, swapping panes, web and Markdown links, and more buttons |
| 1.1.1 | 2026-12-29 | **Search across notes** by name and text (Ctrl+Shift+F), **headings and separating lines** in Markdown notes, and **autosave**, which is off at first |
| 1.1.0 | 2026-12-29 | Pin on top, golden Calc results and an outline around the page in Sanguine. Ctrl+F also closes the search |
| 1.0.0 | 2026-12-29 | Rebuilt on Blood's UI toolkit, with the functions of TempoWriter 0.9.12 |
| 0.2.0 | 2026-12-28 | Blood Writer, with the edit control of Windows |
| 0.1.0 | 2026-12-28 | First try, called Blood Writer |
