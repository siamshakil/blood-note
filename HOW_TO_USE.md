# How to use Blood Note

User manual for version 1.6.3.

Everything Blood Note can do, and how to do it. For a short overview, see the [README](README.md). The exact rules are in the [product document](PRD.md).

- [First steps](#first-steps)
- [Files and tabs](#files-and-tabs)
- [Scratchpad](#scratchpad)
- [Sheets](#sheets)
- [Writing](#writing)
- [Outline](#outline)
- [Word count and goal](#word-count-and-goal)
- [Timer, Log time and Pomodoro](#timer-log-time-and-pomodoro)
- [Two notes at once](#two-notes-at-once)
- [Pin on top](#pin-on-top)
- [Find and replace](#find-and-replace)
- [Search all notes](#search-all-notes)
- [Calc](#calc)
- [Links and the file tree](#links-and-the-file-tree)
- [Images](#images)
- [Versions](#versions)
- [Zip it](#zip-it)
- [Print and PDF](#print-and-pdf)
- [More windows](#more-windows)
- [Zen mode and full screen](#zen-mode-and-full-screen)
- [Themes, fonts and other settings](#themes-fonts-and-other-settings)
- [Example: an IELTS or GRE essay](#example-an-ielts-or-gre-essay)
- [Your own shortcuts](#your-own-shortcuts)
- [All shortcuts](#all-shortcuts)
- [Commands without a window](#commands-without-a-window)
- [Questions](#questions)

## First steps

1. Start `BloodNote.exe` and write. A new note is called `doc 01.md`.
2. Press Ctrl+S to save it, preferably in the folder where you keep your notes. Links, images, versions and Zip it only work in saved notes.
3. Everything else is in the menu, at the left end of the status bar at the bottom. Rest the mouse on a button to see what it does.

The buttons at the bottom right, above the status bar, are from left to right: calculate, open a sheet, file tree, outline, pinned notes, versions, split view, swap the two notes (only in split view), theme and pin on top. A narrow window shows fewer of them. The menu has them all, and also undo, redo, clear results and new window. For themes, choose **Appearance** under Settings.

## Files and tabs

| To do this | Do that |
|---|---|
| New note | Ctrl+N |
| Open one or more files | Ctrl+O, or "Open with" in Windows |
| Save / save as | Ctrl+S / Ctrl+Shift+S |
| Rename the note and its file | Click its tab twice within about a second, or **Rename** in the menu. Enter confirms, Esc cancels |
| Next / previous tab | Ctrl+Tab / Ctrl+Shift+Tab |
| Close the tab | Ctrl+W |

- `.txt` and `.md` files can be opened. In `.md` files, [headings and lines](#writing) are shown as such. Other Markdown is shown as plain text.
- A dot on the tab means there are unsaved changes. You are asked before they are lost.
- About a second after another program finishes writing, the note takes the changes. Your cursor stays with the text. Ctrl+Z undoes the change in one step. A notice tells you what happened, also when you come back to the window. Calc results follow by themselves.
- Blood Note joins the changes with your unsaved text. Changes to different words of one paragraph are joined too. If you both changed the same words, your text stays as it is. A notice tells you to press Ctrl+S to choose Save as, Overwrite, Load file or Cancel.
- **Autosave** is in the menu under Settings, and off at first. It saves notes that have a file when you pause, leave the window or close them. It saves joined changes too. If the changes can't be joined or the file is gone, it pauses for that note and tells you. Press Ctrl+S to decide. Calculated results are saved too, also those from opening a note.
- Several windows can have the same note and its versions open. They save one after the other, and none goes over what another one just wrote.
- After a crash or power cut, unsaved text is back at the next start. Save it then, as it isn't in the file yet.

## Scratchpad

A note for quick thoughts that is there whenever you start the program.

1. Open the note you want for it, or save a new one.
2. Choose **Use note as scratchpad** in the menu under Settings.

From then on, it opens at every start, and it always saves itself, also with autosave off. If you open a certain file from Windows, you get that file instead. **Open scratchpad** in the menu brings it back at any time, and **Stop using as scratchpad** under Settings, while that note is open, ends it. The note itself stays.

## Sheets

**Open a sheet**, in the lower bar and in the menu, starts your spreadsheet program, for example [Blood Sheet](https://github.com/siamshakil/blood-sheet). The first time, it asks for the program's `.exe` file.

To use another program, choose **Sheet app…** in the menu under Settings.

A note and a sheet can use each other's values and open each other:

| In a note | What it does |
|---|---|
| `[[gears.bsheet]]` | Ctrl+click opens the sheet. After `[[`, sheets are suggested too |
| `{[[gears.bsheet]].thk}` | The value of the cell named `thk` in the sheet |
| `{set half = [[gears.bsheet]].thk / 2}` | The same in a formula |
| `[[gears.bsheet]].` | A box shows the named cells. Choose one, and it becomes `{[[gears.bsheet]].thk}` |

| In a Blood Sheet cell | What it does |
|---|---|
| `[[motor-plate]]` | Ctrl+click opens the note |
| `=NOTE("motor-plate","thk")` | The value of `{set thk = 12.5}` in the note. The note and the name are suggested while you type |
| `[[motor-plate]].` | A box shows what the note sets. Choose one, and the cell becomes the formula above |

Cells with *no number* beside their name in the box are empty or hold a text, so a note can't calculate with them. Name a cell in Blood Sheet with Ctrl+F3. Values are read from the saved file, so save the sheet or note first. A note takes new values with F9, while you type, when the other note changes in Blood Note, and when you come back to the window.

**Windows that stick:** drag a Blood Note or Blood Sheet window near another one, and it is drawn to its edge. Windows that touch then move together. Hold Ctrl to move one alone, and press Esc while dragging to put them back.

## Writing

- **Undo and redo:** Ctrl+Z and Ctrl+Y.
- **Bangla:** Backspace takes one sign at a time, so শি becomes শ first. Phonetic keyboards such as Avro can replace words as you type, and show their suggestions at the cursor.
- **Text size:** Ctrl+scroll.
- **Line wrapping:** Alt+Z turns it on or off.
- **Line numbers:** Ctrl+L.
- **Headings:** in `.md` files, `# `, `## ` and `### ` at the start of a line make it bold and larger. The first kind also gets a line below it.
- **Separating line:** `---` alone on a line. You see the dashes while the cursor is on it.
- **Code blocks:** in `.md` files, what is between two lines of ` ``` ` has a box and a font of one width, also `table` blocks. `# comment` in them is no heading.
- **Quotes:** in `.md` files, lines whose first character is `>` have a box. Lines next to each other share one.
- **Metadata:** in `.md` files, what is between two `---` lines at the very top is shown as a card, with names at the left and values at the right. Put the cursor in it to edit it as plain text. The file isn't changed.
- **Right mouse button:** cut, copy, paste and select all, and more for what you click: a link, a value or selected text.
- **Select a line:** Shift+Space. Again takes the next line too.
- **Move lines:** Alt+Up and Alt+Down, for the line of the cursor or all selected lines.
- **Indent lines:** Alt+Right adds four spaces, Alt+Left takes them away.
- **Brackets and quotes:** `(`, `[`, `{`, `"` and a backtick also write the closing one. Type the closing one yourself and the cursor only goes past it. Backspace between the two removes both. Before a word, only the one you type is written.
- **Enclose:** select text and type one of these signs to put it around the text. It stays selected, so `[` twice gives `[[text]]`.
- **Today's date:** Ctrl+; writes it at the cursor, such as `2026-12-29`.

## Outline

Ctrl+Shift+O, or the list button at the bottom right, shows the headings of the note on the left. Click one to go there. It lists `#`, `##` and `###` in `.md` files, and takes the place of the file tree.

## Pinned notes

Ctrl+Shift+P, or the button at the bottom right, shows your pinned notes on the left, in the place of the file tree. They can be from any folder, and the list is remembered.

- **Filter:** type a part of a name. The arrow keys choose a note, and Enter opens it.
- **The pin button** pins the note you are in, or unpins it.
- **Add…** chooses files to pin, without opening them.
- **Remove** unpins the note you clicked last. The file stays.

## Tags

Write `#work` or `#site/hull-2` anywhere in an `.md` file. Tags are coloured.

- **Suggestions** come up from the first letter on, from all notes of your vault or folder. Tab or Enter takes one, Esc closes the list.
- **Ctrl+click** on a tag opens the search across all notes for it. It finds `#work` in `#workshop` too.
- A `#` with a space after it is a heading. Numbers such as `#12`, and anything in code, are no tags.

## Snippets

Type `:` at the start of a word, and a list of snippets opens. Type on to filter it, and press Tab or Enter to write one. Esc closes it. Times such as `10:30` and addresses don't open it.

**Edit snippets** in the menu under Settings opens the file they are in. A line with `:` and a name starts each one:

```text
:sign
Kind regards,
{cursor}

:log
{date} {time}: {cursor}
```

`{date}` and `{time}` are filled in, and `{cursor}` is where the cursor goes. Changes count at once; save the file to keep them. The list shows up to eight, so filter if you have more.

## Word count and goal

The word count is at the bottom left. Select text to see how many words are in it. Logged times and `table` blocks don't count.

Click the word count to set a goal, such as 250. It then shows `180 / 250 words` with a progress line. While the timer runs, you also see your words per minute.

## Timer, Log time and Pomodoro

**Timer**

1. Choose **Count up** or **Count down** at the bottom.
2. For a countdown, take a preset or type a length: `5m`, `1m 30s` or `1:30`. A number alone is in minutes. Counting up can also have an end.
3. Press F5 or **Start**. F5 again pauses, and Shift+F5 resets.

When the time is up, you see "Time's up!", hear a sound, and the taskbar button flashes. The sound can be turned off where you set the length.

**Log time**

Ctrl+P writes the timer's time on a new line at the end of the note. From the second time on, it also writes the time since the last one:

```text
[00:18:42]
[00:20:12] +1m 30s
```

If the timer isn't in use, it writes the time of day instead.

**Pomodoro**

Click the tomato for 25 minutes of writing. When they are over, a 🍅 is added below your text. Stopping early adds nothing.

## Two notes at once

- Alt+V puts two notes side by side, Alt+H one below the other. The same key closes the split view.
- Ctrl+click on a note in the file tree, the pinned notes or the search results opens it at the right of the note you are in. The next one takes its place. An open versions list or image closes for it.
- Click a pane to write in it. Word count, search, saving and Log time follow that pane.
- Click a tab to show that note in the active pane.
- The button with two arrows, at the bottom right, swaps the two notes.
- Drag the line between the panes to resize them, or double-click it to make them equal.

## Pin on top

Alt+P, or the pin button, makes the window small and keeps it above all other windows. Use it to take notes while you read or watch something. You can move and resize it. Alt+P again gives you your usual window back.

## Find and replace

Ctrl+F opens the search and closes it again. If text is selected, it searches for that. Enter or F3 goes to the next match, Shift+F3 to the previous one.

| Mode | Finds | Example |
|---|---|---|
| **Plain** | Exactly what you type | `however` |
| **Wildcard** | `?` is any one character, `*` any number of them | `gr?y` finds gray and grey |
| **Regex** | Regular expressions. Use groups in the replacement with `$1`, `$2` | See below |

- **Match case** makes a difference between `The` and `the`.
- **Replace** changes the current match and goes to the next. **Replace all** can be undone in one step.
- **Copy matches** copies all matches, one per line.

Regex example, which flips the dialogue tags in a story:

| | |
|---|---|
| Find | `"([^"]+)," said (\w+)\.` |
| Replace with | `$2 said, "$1."` |
| Before | "The river remembers," said Tomas. |
| After | Tomas said, "The river remembers." |

## Search all notes

Ctrl+Shift+F opens a list on the left, in the place of the file tree. Type at least two letters. Upper and lower case make no difference. It finds both notes by their names and places in their text.

- It searches the `.md` and `.txt` files of your Obsidian vault if the note is in one, or else the note's folder and the folders in it. Hidden folders, such as `.versions`, and files over 20 MB are left out.
- **Names** are at the top, with their folder on the right. All words you type have to be in the name, in any order: `plan harb` finds `Harbour plan.md`. Click one, or press Enter, to open it.
- **Places in the text** are below, grouped by note, with its folder on the right. There, exactly what you type is searched for. Open notes come first, with what you see in them, saved or not.
- Click a place to open the note there. Or press the down arrow in the box, and then Enter. Esc closes the list.
- It lists up to 20 lines of each note, and up to 500 places in all, and up to 50 names. If a note has more, **More in this note…** goes to the first place that is not listed.
- Files that are not UTF-8 text are left out, as Blood Note can't open them.

It needs `rg.exe` beside `BloodNote.exe`. Keep them together if you move the program.

## Calc

Calc keeps values in your text correct. Define each value once, and use it wherever you need it.

**1. Write a table.** Each line is `name = value` or `name = formula`. A line starting with `#` is a comment.

````markdown
```table
# plate
width = 120
length = width * 2
area = width * length
```

The plate is {width} x {length} mm, so {area} mm2.
````

**2. Press F9.** Formulas get their result after `==>`, shown at the right edge, and the names in the text get their values:

````markdown
```table
# plate
width = 120
length = width * 2  ==> 240
area = width * length  ==> 28800
```

The plate is {width = 120} x {length = 240} mm, so {area = 28800} mm2.
````

**3. Change a value and press F9 again.** Everything is updated.

| You can use | Examples |
|---|---|
| Operators | `+ - * / ^` and brackets |
| Percent | `5%` is 0.05, so 10 plus 5% is `10 * (1 + 5%)` |
| Functions | `sqrt abs round floor ceil sin cos tan rad`. Angles are in radians: `sin(rad(30))` |
| Several values | `sum(a, b, c)`, also `multi avg min max diff div` |
| Constant | `pi` |

- **Without a table:** `{set thk = 8}` defines a value in the middle of your text. Formulas work too: `{set area = thk * 20}`.
- **Only a result:** `{set 8+9+1}` becomes `{set 8+9+1==>18}`.
- **From a word:** select it and press Alt+S. `width` becomes `{set width = }`, with the cursor where the value goes.
- **Text instead of a number:** `{set FN_1 = "any text"}`, also over several lines. Write `{place FN_1}` where you want it, and F9 writes the text after it: `{place FN_1} : any text`. Change the text and press F9, and it is replaced everywhere in the note. If you change what was written by hand, or change the `{set}` without pressing F9 before you close the note, Blood Note can't tell where the old text ends. It then leaves it alone and tells you; delete the old text and press F9. After `{`, your texts are in the list of suggestions, and choosing one writes `{place FN_1}`.
- **Values in a text:** write a name in brackets, such as `{set note_1 = "Cut {b} pieces"}`. With `b` at 300, `{place note_1}` gives `Cut 300 pieces`, and F9 updates it when `b` changes. `{[[motor-plate]].thickness}` works too. A name that isn't defined stays as `{b}`. Don't change such a number by hand where the text is placed, as F9 replaces it.
- **From another note:** `[[motor-plate]].thickness` in a formula, or `{[[motor-plate]].thickness}` in the text. In the text, you can also type a dot after a link, `[[motor-plate]].`, and choose a value with the arrow keys or Tab, or by typing a part of its name. The `{ }` are added for you. If you choose nothing, Enter starts a new line as usual.
- **Units** aren't calculated. Put them in the name, such as `thk_mm`.
- **Names that aren't defined** count as 0, and a message tells you which ones they are.
- **Errors** are listed with their line numbers, and nothing is changed until they are fixed.
- **Clear results**, in the menu, removes all results and keeps the formulas.
- **Decimal places**, in the menu under Settings: *Auto* shows up to 3 and leaves out zeros at the end. With a number from 0 to 10, every result has exactly that many. Only what is shown is rounded, and Calc goes on with the full value. Press F9 to see the change.

Notes are also calculated when you open them, and about half a second after you stop typing. **Calc while typing**, in the menu under Settings, turns the second one off. It also shows how long the last time took. While you type, nothing is said about errors; press F9 to see them. Other open notes that use a value from this one follow too.

## Links and the file tree

- Type `[[` and choose a note from the box: up and down to choose, Tab or Enter to accept, Esc to close.
- Ctrl+click on a link opens the note. If there is no such note, it is made beside this one.
- **Web links:** addresses such as `https://example.com`, `www.example.com` or `mailto:me@example.com`, and `[text](https://example.com)`, have the colour of links. Ctrl+click opens them in your browser or mail program.
- **Markdown links** to files work too: `[text](folder/note.md)`, also to `.txt` files and images. The path starts at the note's own folder.
- `[[note|other text]]` and `[[note#heading]]` work too. The heading is ignored.
- Ctrl+E shows the folders and notes on the left. Click a note to open it.

**Where links look.** You don't need Obsidian. Blood Note only looks whether there is a folder called `.obsidian` beside the note, or in a folder above it:

| | With `.obsidian` | Without |
|---|---|---|
| `[[name]]` finds | Files anywhere below the folder that has it | Files in the note's own folder |
| A file in a folder below | The name is enough, unless two files have the same one | Write the folder too: `[[folder/name]]` |

**Notes in several folders, but no Obsidian?** Make an empty folder called `.obsidian` in the top one. Links then work across all folders in it:

```powershell
New-Item -ItemType Directory "D:\my notes\.obsidian"
```

Put your own folder in place of `D:\my notes`. Blood Sheet uses the same folder.

## Images

**Paste a screenshot:** press Ctrl+V, give it a name and confirm. The image is saved as a JPG in the folder `<note name>-assets` next to the note, and the link is written for you.

**Use an existing image:** type `![[` and choose one, or write `![label](path/photo.png)`.

**Look at it:** rest the mouse on the link for a preview. Links to notes and sheets have one too, which scrolls: move the mouse onto it and turn the wheel. Click it to open the note or sheet. Sheets need Blood Sheet, and show their first 200 rows, with the column letters and row numbers always in view. *Preview links*, in the menu under Settings, turns these off and shows how long the last one took.

For an image: Click the preview, or Ctrl+click the link, to open the image next to your text. There you can:

- zoom with the mouse wheel and move the image by dragging it
- double-click to fit it again
- open it in the image viewer of Windows
- close it with Esc

## Versions

Versions let you try a direction without losing the text you had. Something like Git, but in its simplest form. The note always has the text of one version, and **saving writes to that version**. Its name is in the bar at the bottom.

1. Press F6, then **New version**, and give it a name, such as `A`. The first time, the note as it is now also becomes the version `Base`.
2. Write. Ctrl+S saves to `A`, and `Base` stays as it was. If you close the note, `A` is open the next time.
3. Double-click another version to go on in that one. What you wrote is saved in the version you leave.
4. A new version always follows from the one that is open. Open `Base` and make another one, and the tree gets a branch.
5. Click a version once to compare it with the note: new words are green in the note, and words that are gone are red in the version.

As saving writes to the open version, make a new version to keep a text exactly as it is.

- **Merge:** hold Ctrl and click two or more versions, then **Merge**. Their changes come together in a new version, and the old ones stay. Where two versions changed the same words, or one of them rewrote most of a paragraph, both texts are kept between `<<<<<<<` and `>>>>>>>` for you to choose.
- **Detach** (the arrow button) saves a version as a note of its own beside this one, with a link back to it.
- **Compare with…** compares two versions with each other.
- The open version can only be deleted if it is the last one.

Versions are plain text files in the folder `.versions` next to the note. If you rename a note in another program, its versions come along when you open it, and if you move it within a vault, when you open its versions. The text has to be mostly the same. In notes from Blood Note 1.1.1, a text that was in no version becomes the version `Working copy`.

## Zip it

**Zip it…** in the menu puts a note into one zip file, to hand it over or keep it. You can go on writing meanwhile, and a notice says when it is done. Choose what goes in: images, linked notes and versions. Versions are off at first, so that you don't give old drafts away by accident. The zip is saved next to the note, and the links still work after unzipping.

## Print and PDF

**Print…** and **Save as PDF…** are in the menu. Metadata, headings, quotes, tables, lists, bold text and images are shown as such on paper. Both use Microsoft Edge, which is part of Windows, or else Google Chrome. To leave out the date and address at the edges of a print, turn off "Headers and footers" under *More settings* in the print window.

## More windows

- **Ctrl+Shift+N**, or the button in the lower bar, opens another window.
- Right-click a tab and choose **Move to a new window**. Text that isn't saved goes with it.

## Zen mode and full screen

- **Zen mode (F12):** nothing on screen but your text. Move the mouse to the top or bottom edge to see the bars. F12 or Esc leaves it.
- **Full screen (F11):** the window without its title bar. You can use both together.

## Themes, fonts and other settings

- **Theme:** the theme button goes to the next one. There are six: Sky, Sunset, Jade, Sanguine, Dark and White.
- **Appearance**, in the menu under Settings: theme, font, text size, line length, wrapping and line numbers.
- **Motion**, in the same place: how the text scrolls and the cursor glides. Set the cursor's glide time to 0 to turn it off.

- **Autosave**, **Decimal places** and **Shortcuts** are there too.

Your settings are remembered. They are in `%APPDATA%\Blood Note`.

## Example: an IELTS or GRE essay

1. Set the word goal to 250 and a countdown of 40 minutes.
2. Press Alt+V, write your outline in one pane and the essay in the other.
3. Press F5 to start.
4. Press Ctrl+P after the plan, the draft and the review, to see how long each of them took.
5. Before you correct the essay, press F6 and make a **New version**, such as `corrected`. The first draft stays as `Base`, and a click on it shows what you changed.

## Your own shortcuts

1. Choose **Shortcuts…** in the menu under Settings.
2. Click a line and press the new keys. Backspace leaves it without keys, and Esc cancels.
3. If the keys are in use, you see by what. **Use it here** takes them from there.

You can use F1 to F12 (not F11), and Ctrl or Alt with a letter, digit or sign. Ctrl+A, C, X, V, Y and Z stay as they are, for editing text. **Reset all** brings back the usual shortcuts. The menu and the tooltips show your own.

## All shortcuts

These are the usual ones. New version, Clear results, Swap panes, Open scratchpad, Open a sheet, Print, Save as PDF and Move the note to a new window have none, but you can give them one.

| Shortcut | Action |
|---|---|
| Ctrl+N or Ctrl+T | New note |
| Ctrl+Shift+N | New window |
| Ctrl+O | Open |
| Ctrl+S / Ctrl+Shift+S | Save / save as |
| Ctrl+W | Close the tab |
| Ctrl+Tab / Ctrl+Shift+Tab | Next / previous tab. In split view, the other pane |
| F5 / Shift+F5 | Start or pause / reset the timer |
| Ctrl+P | Log time |
| Ctrl+; | Today's date |
| Alt+S | Selected word to `{set word = }` |
| Ctrl+F or Ctrl+H | Find and replace |
| Ctrl+Shift+F | Search all notes |
| F3 / Shift+F3 | Next / previous match |
| F9 or Ctrl+Shift+C | Calculate the note |
| Ctrl+click | Open a linked note, image or web page. In a list of notes, open at the right. In the versions list, pick several |
| Ctrl+E | File tree |
| Ctrl+Shift+O | Outline |
| Ctrl+Shift+P | Pinned notes |
| Shift+Space | Select the line |
| Alt+Up / Alt+Down | Move lines up / down |
| Alt+Right / Alt+Left | Indent lines / take the indent away |
| F6 | Versions |
| F8 / Shift+F8 | Next / previous change |
| Alt+V / Alt+H | Split view side by side / stacked |
| Alt+P | Pin on top |
| Alt+Z | Line wrapping |
| Ctrl+L | Line numbers |
| Ctrl+scroll | Text size |
| F12 or Ctrl+Shift+Z | Zen mode |
| F11 | Full screen |
| Esc | Close what is open, or leave zen mode |

## Commands without a window

For scripts and for programs such as Claude Code:

| Command | What it does |
|---|---|
| `BloodNote.exe names plate.md` | Lists the variables with value and formula |
| `BloodNote.exe get plate.md thk` | Shows a value |
| `BloodNote.exe set plate.md thk "25/2"` | Changes a variable, calculates and saves |
| `BloodNote.exe calc plate.md` | Calculates and saves |
| `BloodNote.exe check plate.md` | Lists what is wrong, and saves nothing |

If anything is wrong, nothing is saved and the exit code is 1. In PowerShell, add `| Out-String` to see the answer. `--help` lists the commands too.

## Questions

**Windows warns me about the program.** It isn't digitally signed. Choose **More info**, then **Run anyway**.

**A link, pasted image or version doesn't work.** Save the note first.

**A result is 0.** A name in the formula isn't defined. Check its spelling, also upper and lower case.

**A file doesn't open.** Only UTF-8 text files can be opened, so that others can't be damaged.

**Does my text go online?** No. It stays on your computer.
