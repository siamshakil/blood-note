# Blood Note task list

Work through the tasks from top to bottom. Read `AGENTS.md` first. One commit per task.
Tick a task only when everything under **Done when** is true. If something here is wrong or
impossible, write that under the task and stop; do not guess.

| # | Task | Depends on | State |
|---|---|---|---|
| 1 | Versioning core | – | [x] |
| 2 | Versioning UI | 1 | [x] |
| 3 | Merge versions | 1 | [x] |
| 4 | Detach a version | 1, 2 | [x] |
| 5 | Lower bar buttons | – | [x] |
| 6 | Decimal places | – | [x] |
| 7 | Scratchpad | – | [x] |
| 8 | Outline | – | [x] |
| 9 | Code block look | – | [x] |
| 10 | Custom shortcuts | 5, 8 | [x] |
| 11 | Release 1.2.0 | all | [x] |
| 12 | Quicker pasting and cursor glide | – | [x] |
| 13 | Pinned notes | – | [x] |
| 14 | Shift+Space selects the line | – | [x] |
| 15 | Alt+arrows move and indent lines | – | [x] |
| 16 | Tags | – | [x] |
| 17 | Snippets | – | [x] |
| 18 | Text variables | – | [x] |
| 19 | Texts in the suggestions after `{` | 18 | [x] |
| 20 | Brackets and quotes in pairs, also around a selection | – | [x] |
| 21 | Alt+S: word to `{set word = }` | – | [x] |
| 22 | Ctrl+click in a list opens a note at the right | – | [x] |
| 23 | View and Settings open by resting on them | – | [x] |
| 24 | Values in text variables | 18 | [x] |
| 25 | Windows that move together with Blood Sheet's | – | [x] |
| 26 | Sheets in links and in Calc | 25 | [x] |
| 27 | Results while writing, and `{set 8+9}` | – | [x] |
| 28 | Ctrl+click makes a missing note | – | [x] |
| 29 | Quotes and metadata | – | [x] |
| 30 | Menu of the right button | – | [x] |
| 31 | More windows | 30 | [x] |
| 32 | Printing and PDF | – | [x] |
| 33 | Commands without a window | – | [x] |
| 34 | Previews of notes and sheets | 26 | [x] |
| 35 | Ten improvements from the feature list | – | [x] |
| 36 | Fixes from the audit | – | [x] |
| 37 | The rest of the audit, and an independent one | – | [x] |
| 38 | Saving when something goes wrong, and large zip files | – | [x] |
| 39 | Values after a dot behind a link | 26 | [x] |

## Where this stands

Tasks 1 to 10 are written, and every automated test passes. The boxes inside each task are not
ticked one by one. Checked in the real window on 2026-12-30, with simulated clicks and keys:
opening, branching, merging (with and without a conflict) and detaching versions, swapping
panes, the scratchpad at the start, 2 decimals, code blocks in all six themes, the outline,
choosing shortcuts, a window 500 px wide, and scrolling a code block of 5000 lines (25 ms at worst).

1.2.0 was released on 2026-12-30, and the user guide, README and PRD are up to date with it.

1.3.0 (tasks 12 to 23, changes by other programs, and the sheet app) was released on 2026-12-31. All 370 tests pass. Seen in the real window:
texts suggested after `{`, pairs, View opening by resting on it, and Ctrl+click on a pinned note.
Alt+S, enclosing a selection, and Ctrl+click in the file tree and the search are only tested automatically.
1.3.1 (task 24) is built on this computer and not released. All 374 tests pass.
1.4.0 (tasks 25 to 33) is built on this computer and not released. All 393 tests pass. Seen in the real
window with real mouse and keys: all of them except Ctrl+click on a missing note, which is only tested automatically.
1.5.0 and 1.5.1 (task 34) are built on this computer and not released. All 397 tests pass. Seen in the real window with a real mouse.
1.6.0 (task 35) is built on this computer and not released. All 406 tests pass. Seen in the real window.
1.6.1 (tasks 36 to 38) is built on this computer and not released. All 424 tests pass. Saving was also tried with
real programs that were stopped in the middle of it, and zipping with a 6 GB picture in the real window.
1.6.2 (task 39) was released on 2027-01-01, with everything since 1.3.0. All 425 tests pass. Seen in the real window.

1.6.3 (tasks 40 and 41) was released on 2027-01-01. All 429 tests pass.
Waiting for the user: a preview of search results, and a smaller text size in the versions pane.

The user has tried Ctrl+click on versions with a real mouse, and it works. Nothing is open.

**Known limits**, only to be changed if the user asks: the outline has levels 1 to 3, like the editor.
The version name in the bottom bar is hidden in a narrow window.

After each new build that passes the tests, copy `native/out/BloodNote.exe` to the user's Apps
folder as `BloodNote.exe`, so that links to it keep working. Only the latest one is kept there. Ask where that is if you don't know.

## Rules for every task

- Follow the test steps in `AGENTS.md`. All tests must pass before the commit.
- Never weaken or delete a test to make it pass. Change one only if the task says the
  behaviour changes, and name it in the commit message.
- A new setting must work with an old `settings` file that does not have it (see `Stored` in
  `native/app/settings.blood`), and be put back in range by `repair`.
- A new command goes in `Command` (`app/state.blood`), `App.run` (`app/commands.blood`), and
  if it has a key in `shortcuts()`.
- Try builds only on copies of notes, with `BLOOD_NOTE_DATA` set to an empty folder.
- Do not push, tag or release unless the user asks.

---

## 1. Versioning core

**Files:** `vault/versions.blood`, `app/versions.blood`, `app/files.blood`, `app/autosave.blood`

**The model.** `doc.md` always holds the text of the *active* version. A version is a branch
that can be edited, not a frozen snapshot.

- [ ] Save and autosave write `doc.md`, and the same text to the active version's file.
- [ ] No versions yet: saving only writes `doc.md`. No `.versions` folder is made.
- [ ] *Create new version*: saves the note first. If there are no versions, the text becomes
      `Base`. The new version starts as a copy, follows from the active one, and becomes active.
- [ ] Switching: saves the active version, then loads the other one into the note and
      `doc.md`. Undo must not bring back the text of the version that was left.
- [ ] If `doc.md` changed on disk, ask as a normal save does, and do not switch.
- [ ] If a file cannot be written while switching, the old version stays active.
- [ ] The active version cannot be deleted, unless it is the only one.
- [ ] Every version with a parent keeps the text it started from in `fork <n>.md`. Merge needs it.
- [ ] Lists from 1.1.1 (no `live` in `versions.json`): before the first write, a note text that
      differs from the current version is kept as a new version `Working copy`. No old version
      is overwritten.

**Automated tests:** each line above, in `vault/versions_tests.blood` and `app/versions_tests.blood`.

**Manual check:** on a copy of a note, make A, make B from A, go to Base, make C. Close and
open the app: C is active. Every version has its own text.

**Done when:** all tests pass, and the check works on a note with versions from 1.1.1.

## 2. Versioning UI

**Files:** `app/view/side.blood`, `app/view/bars.blood`, `app/versions.blood`, `app/tabs.blood`, `app/layout.blood`

- [ ] The versions pane is always on the right, side by side, also when a split is open or
      stacked, and whichever pane is active.
- [ ] Double-click on a version in the tree switches to it. One click still only selects.
- [ ] The button in the pane says *New version*. *Continue from here* says *Open version*.
- [ ] A versions button in the lower bar (tooltip `Versions (F6)`), lit when the pane is open.
- [ ] The bottom status shows the active version's name for the active note, also when the
      pane is closed. Nothing for a note without versions. Long names are cut. Clicking it
      opens the pane.
- [ ] The name follows switching, creating, renaming and changing tabs. Do not read
      `versions.json` on every frame: keep it per tab, and refresh on those events.

**Automated tests:** pane position in four cases (no split, split, stacked, second pane
active); double-click; slow second click; name shown after each event.

**Manual check:** window at 500 px and 1400 px wide; nothing overlaps.

## 3. Merge versions

**Files:** new `core/merge.blood`, `vault/versions.blood`, `app/versions.blood`, `app/view/side.blood`

- [ ] `core.merge.three_way(base, a, b, name_a, name_b)`: merges by line, returns text and
      number of conflicts. The same change on both sides counts once.
- [ ] A conflict keeps both texts, between `<<<<<<< name`, `=======` and `>>>>>>> name`.
- [ ] The base is the older `fork` text of the two branches below their common ancestor.
- [ ] Ctrl+click picks versions. *Merge* shows when two or more are picked.
- [ ] The result is a new version `Merge A + B`, below the newest picked one, and is active.
      The picked versions stay unchanged.
- [ ] A message says how many conflicts there are.
- [ ] Versions without a common ancestor are refused with a message.

**Automated tests:** separate changes; same change twice; conflict; insert at start and end;
empty texts; no final new line; three versions; parent with child; base edited after branching.

**Manual check:** change line 1 in A and line 9 in C, merge, both changes are there. Change
the same line in both, merge, both texts are there with marks.

**Done when:** tests pass and no picked version's file changed.

## 4. Detach a version

**Files:** `app/versions.blood`, `app/view/side.blood`, `app/state.blood`, `app/commands.blood`

- [ ] A *Detach* button acts on the selected version. The version stays in the tree.
- [ ] Writes `<note>-<version>.md` beside the note. Characters Windows refuses become `_`.
      An existing file is never overwritten: use `<note>-<version> 2.md`, and so on.
- [ ] The first line is exactly `up::[[<note without .md>]] - <version name>`, then an empty
      line, then the text.
- [ ] If the text starts with YAML frontmatter (`---` on line 1, closed by `---`), the line
      goes directly below the closing `---`. Otherwise Obsidian loses the metadata.
- [ ] If the active version is detached, unsaved changes are saved first.
- [ ] The new file opens in a tab, and the file tree shows it.

**Automated tests:** plain text; frontmatter; unclosed frontmatter (line goes on top); name
with `:` and `/`; file already exists.

## 5. Lower bar buttons

**Files:** `app/view/bars.blood` (`tools`, `TOOLS_W`), `app/tabs.blood`, `app/state.blood`, `app/commands.blood`

- [ ] *Clear results* beside *Calculate*. The command `ClearResults` exists.
- [ ] *File tree*. The command `ToggleTree` exists. Lit when the tree is open.
- [ ] *Swap panes*, new command `SwapPanes`: the two notes change places; the note being
      written in stays active. Only shown with a split of two notes. The divider stays in place.
- [ ] `TOOLS_W` follows from the number of buttons. Under 760 px, only show Calculate,
      Versions, Split and Pin; the others stay in the menu.
- [ ] Add *Swap panes* to the View menu.

**Automated tests:** swap twice gives the start; swap with side by side and stacked; cursor
and scroll of both notes stay; which buttons show at 500 and 1000 px.

## 6. Decimal places

**Files:** `vault/calc_run.blood`, `app/actions.blood`, `app/settings.blood`, `app/view/sheets.blood`

- [ ] Setting *Decimal places*: `Auto` (as now, the default) or 0 to 10, in the Settings menu.
- [ ] Only rounds the written result. First find out whether a formula reads another result
      from its text or calculates it again. If it reads text, stop and write that here.
- [ ] Fixed number of places: `2` gives `3.10`. Never writes `-0.00`.
- [ ] Changing it takes effect at the next Calculate, not at once.

**Automated tests:** Auto equals today's output; 0, 2 and 10 places; negative; very large;
a chain `a = 1/3`, `b = a * 3` gives `1.00` and not `0.99`.

## 7. Scratchpad

**Files:** `app/main.blood`, `app/settings.blood`, `app/autosave.blood`, `app/files.blood`, `app/view/sheets.blood`

- [ ] Settings menu: *Use note as scratchpad* for the active note, and a way to turn it off.
      Off by default.
- [ ] On a normal start the scratchpad is opened and active; it is created if missing.
- [ ] Started with a file (double-click in Explorer): that file is active, the scratchpad is
      not opened.
- [ ] Notes recovered after a crash still open. The scratchpad never replaces them.
- [ ] The scratchpad always autosaves, also when Autosave is off.
- [ ] If the file cannot be read or made (such as a removed drive): a message, and an empty tab.

**Automated tests:** each line above.

## 8. Outline

**Files:** new `app/outline.blood`, new `app/view/outline.blood`, `app/layout.blood`; headings come from `vault.headings.find`

- [ ] A panel at the left, in the place of the file tree (only one of the two is open).
- [ ] Shows the headings of the active note, moved in by level. Click goes to the heading and
      gives the text the keyboard.
- [ ] The heading the cursor is under is lit. The list scrolls with the wheel.
- [ ] Follows typing without slowing it: work it out again only when the document's revision changes.
- [ ] A note without headings shows `No headings`.
- [ ] `Ctrl+Shift+O`, a row in the View menu, and a button in the lower bar (hidden under 760 px).

**Automated tests:** levels; click moves the cursor; `#` in a code block is left out; changing
tabs; opening the tree closes the outline.

## 9. Code block look

**Files:** `vault/headings.blood` (has the fence rules), `editor/para.blood`, `editor/layout.blood`, `app/look.blood`, `app/view/draw.blood`

Aim: as in Obsidian's edit mode. One rounded, slightly lighter box behind the whole block,
from the opening fence to the closing one, as wide as the text column. The ` ``` ` stay visible.

- [ ] Step 1: the box, with every theme, light and dark, with and without a word after the ticks.
- [ ] Step 2: text in the block in a fixed-width font. Cursor, selection and wrapping must be
      measured with that font too. Commit step 1 before starting this one.
- [ ] An unclosed block goes to the end of the note.
- [ ] `table` blocks look the same. Do not draw a grid.
- [ ] Only the rows in sight are drawn. Selection and search marks show on top of the box.

**Automated tests:** block ranges for ticks, tildes, longer fences, unclosed; layout after
edits equals a fresh layout (such a test exists in `editor_tests.blood`; add fences to it).

**Manual check:** screenshots in all themes; a block cut by the top and bottom of the window;
a 5000 line block scrolls smoothly.

## 10. Custom shortcuts

**Files:** `app/commands.blood`, `app/settings.blood`, `app/view/sheets.blood`, `app/view/bars.blood`

- [ ] Give each command in `shortcuts()` a fixed text id, such as `save`. The present keys are the defaults.
- [ ] Settings store only what differs from the defaults. Unknown ids and keys are ignored.
- [ ] Settings > *Shortcuts*: a list that scrolls, with name and key. Click a row, press keys, done.
      Esc cancels, Backspace removes the shortcut.
- [ ] A key that is in use: name the other command, and ask to replace it or cancel.
- [ ] Refuse keys that write text without Ctrl or Alt, and the editor's own: Ctrl+A, C, X, V, Z, Y.
      Esc and F11 are fixed.
- [ ] *Reset all* goes back to the defaults.
- [ ] Menus and tooltips show the real key. Remove the keys typed into the texts, such as `"Calculate (F9)"`.

**Automated tests:** change, conflict, remove, reset; saved and read again; damaged settings;
the menu shows the new key and the old key does nothing.

## 11. Release 1.2.0

- [ ] Update `HOW_TO_USE.md`, `PRD.md`, and the version number where 1.1.1 is found.
- [ ] Do the manual check of every task again on the final build.
- [ ] Stop and ask the user before pushing, tagging or publishing.

## 12. Quicker pasting and cursor glide

**Files:** `app/main.blood`, `core/motion.blood`

- [x] A paste is handled before the layout and the wait of the same turn. Before, a gliding cursor
      or a long paste stopped until the next key or blink (0.44 s measured).
- [x] The cursor glide ends in about the time that is set.
- [x] Late frames: measured in task 35.

**Automated tests:** how long the glide takes. The order in the main loop was measured in a timed copy.

## 13. Pinned notes

**Files:** new `app/pinned.blood`

A panel at the left, in the place of the file tree: a filter, then pin or unpin this note, *Add…*
(files from anywhere, not opened) and *Remove* (the selected one; the file stays), then the list.
`Ctrl+Shift+P`, a row in the View menu and a button in the lower bar.

## 14. Shift+Space selects the line

**Files:** `editor/input.blood`. Pressed again, it takes the next line too.

## 15. Alt+arrows

**Files:** new `editor/lines.blood`. Up and down move the selected lines, right and left indent them
by four spaces or take that away. Each press is one step of undo.

## 16. Tags

`#tag` is coloured, Ctrl+click searches all notes for it, and `#` suggests the tags of the open notes
and the vault. Not in code blocks, and not a heading.

## 17. Snippets

`:` at the start of a word opens a list of snippets. They are kept in a file the user can edit.

## 18. Text variables

`{set name = "text"}`, also over several lines, and `{place name}`, after which calculating writes
the text into the note.

## Changes by other programs come in by themselves

**Files:** new `app/reload.blood`, `core/document.blood`

- [x] About a second after another program has written an open file, the note shows it. One step of
  undo, and the cursor stays. A notice says so, also after coming back to the window.
- [x] Unsaved text is joined with it. If both changed the same lines, the note stays as it is and
  saving asks: *Save as*, *Overwrite*, *Load file* or *Cancel*.

## A button for sheets

**Files:** new `app/sheet_app.blood`

- [x] *Open a sheet*, in the lower bar and the menu, starts the program chosen under Settings,
  *Sheet app…*. None is built in: the first time, it asks for the `.exe`.
- [x] A program that is gone gives a message with its path.

## 24. Values in text variables

**Files:** `vault/texts.blood`, `vault/calc_run.blood`, `app/actions.blood`

- [x] `{set t = "here {b} times"}` and `{place t}` give `here 300 times`, also with a value from a
  table or another note. The `{set}` keeps `{b}`, and a name that is not defined stays.
- [x] When `b` changes, F9 replaces the old text, also if the note was closed in between.

## 25. Windows that move together

**Files:** new `win/magnet.blood`, `win/api.blood`, `app/main.blood`

- [x] A Blood Note or Blood Sheet window is drawn in, without a jump, to the edges of the others and
  of the screen. Windows that touch move together. Ctrl moves one alone, and Esc puts all back.
  Same distances as `src/magnet.rs` of Blood Sheet: change both or neither.

## 26. Sheets in links and in Calc

**Files:** new `vault/sheets.blood`, `vault/links.blood`, `app/sheet_app.blood`

- [x] After `[[`, `.bsheet` files are suggested too. Ctrl+click opens one in the sheet app.
- [x] `{[[gears.bsheet]].thk}` is the value of the cell with that name. It is read from the file, so
  the sheet has to be saved.

## 27. Results while writing

**Files:** `app/actions.blood`, `app/settings.blood`, `vault/calc.blood`

- [x] 0.4 seconds after the last key, results follow, as a part of the same undo step. Nothing is
  said about a formula that is not finished. Off with Settings, *Calc while typing*, which shows how long the last
  time took. A slow note waits 20 times as long as it takes.
- [x] `{set 8+9+1}` becomes `{set 8+9+1==>18}`. Words, such as `{set up the table}`, stay text.

## 28. Ctrl+click makes a missing note

**Files:** `app/actions.blood`

- [x] Ctrl+click on `[[plan]]` makes `plan.md` beside the note and opens it. Not for images, sheets
  or a link with a folder, and an unsaved note has to be saved first.

## 29. Quotes and metadata

**Files:** `vault/headings.blood`, `app/look.blood`, `editor/para.blood`, `editor/layout.blood`, `editor/view.blood`

- [x] In `.md` files, lines that start with `>` have a box, one for lines next to each other.
- [x] Metadata at the top is a card with the values lined up, and plain text while the cursor is in it.

## 30. Menu of the right button

**Files:** `editor/input.blood`, `app/windows.blood`, `app/view/sheets.blood`

- [x] Cut, copy, paste, select all, and what fits a link, a value, a selection or a tab.

## 31. More windows

**Files:** new `app/windows.blood`, `app/main.blood`, `win/shell.blood`

- [x] Ctrl+Shift+N and a button. A tab moves to a window of its own with its unsaved text.

## 32. Printing and PDF

**Files:** new `vault/page.blood`, `app/paper.blood`

- [x] Edge or Chrome prints a page made from the note, or makes a PDF of it. Nothing in the note can run there.

## 33. Commands without a window

**Files:** new `app/cli.blood`

- [x] `names`, `get`, `set`, `calc` and `check`. With any error, nothing is saved.
- `VERSION` there has to be changed together with `app/package.blood`.

## 34. Previews of notes and sheets

**Files:** new `app/peek.blood`, `vault/sheets.blood` (`as_table`), `app/images.blood`, `app/look.blood`

- [x] Resting on a link shows the note, or the values of the sheet. The wheel scrolls it, a click opens it.
- [x] Settings, *Preview links* turns it off.
- [x] The letters and row numbers of a sheet stay in place (1.5.1).

## 35. Ten improvements from the feature list

**Files:** `app/actions.blood`, `app/reload.blood`, `app/hunt.blood`, `core/merge.blood`, `vault/versions.blood`, `app/files.blood`

- [x] Other open notes follow a changed value, and results follow a change by another program.
- [x] Search: folders beside places, "More in this note…", and no files that are not UTF-8.
- [x] Merging word by word, also for changes by other programs.
- [x] Versions are found again after a rename or move in another program.
- [x] A second click on a tab renames it, also a slower one.
- [x] Cursor glide measured: 60 frames a second on a 60 and a 75 Hz screen and on both graphics
      chips, with under 4 ms of our own work each. The toolkit sets that pace; not changed.
- [x] Opening measured: a 55 KB note is ready in about 10 ms and drawn by about 20 ms. The late
      frames come from drawing on the chip without a screen: 4 of 10 switches were seen 0.2 to 0.5 s
      late there, and all within 40 ms on the other one. Drawing again does not help. See PRD, known limits.

## 36. Fixes from the audit

**Files:** `core/document.blood`, `app/actions.blood`, `app/handle.blood`, `app/view/sheets.blood`

- [x] Results that are filled in on opening don't mark a note as unsaved. Ctrl+S, a new version
      and a zip still write them.
- [x] Enter presses the main button of a dialog, but not the one that deletes a version for good.

## 37. The rest of the audit, and an independent one

**Files:** `app/theme.blood`, `app/view/bars.blood`, `app/view/sheets.blood`, `app/view/draw.blood`, `app/hunt.blood`, `app/run.blood`, `editor/view.blood`

- [x] Text and links are readable at the bottom of Sunset and Jade too. The screen mixes colours
      in linear light, which the test did not, so the paper there was lighter than it said.
- [x] Fewer buttons beside the tabs, in groups, with theme and pin last as in Blood Sheet. Undo and
      Redo are in the menu.
- [x] The found words are marked in the search across notes, and the panel is wider.
- [x] The opened note stays in front of text that comes back after a crash. If there is no
      protection against the next crash, the same message says so.
- [x] The hint of zen mode does not cover the first line. The metadata's card ends below its last
      value. Previews have room above the first line.
- [x] *Calc while typing* and *Preview links* say On, also with their time.
- [x] In a low window the questions when zipping and closing keep their buttons in sight.

## 38. Saving when something goes wrong

**Files:** `core/document.blood`, `app/files.blood`, `app/versions.blood`, `vault/versions.blood`, `app/zip.blood`

- [x] Where a file can't be swapped, a full disk leaves the old text in it: the space is taken
      first, nothing is cut off before the end, and a failure puts the old text back.
- [x] Windows swaps files in several steps, and a crash in between left no note under its name.
      What is being saved is written down first, and the next save or start finishes it.
- [x] Windows take turns at saving and at changing versions, with a lock in the data folder. Each
      looks at the file and the list of versions again in its turn.
- [x] A crash while another version is opened mixes nothing up: the list says where the note was
      going, and the text of the note says whether it got there.
- [x] A note that can't be read is not taken for unchanged when saving.
- [x] Zip looks at the note and its links again before it writes.
- [x] A zip file is written file by file while you go on writing, with little memory however large
      the attachments are. Until it is complete, its name ends in `.part`. Closing the window
      stops it, after a question.

## 39. Values after a dot behind a link

**Files:** `vault/calc_run.blood`, `vault/suggest.blood`, `vault/sheets.blood`, `app/suggest.blood`

- [x] `[[note]].` or `[[gears.bsheet]].` in the text shows the values there. Choosing one writes
      `{[[gears.bsheet]].thk}`. Blood Sheet does the same with `=NOTE("note","thk")`.
- [x] The dot may end a sentence: nothing is chosen at first, and Enter is a new line until an
      arrow key or a letter of a name is pressed.
- [x] Named cells that are empty or hold a text are listed with "no number".

## 40. Phonetic Bangla keyboards

**Files:** `editor/nav.blood`, `editor/input.blood`, `app/fields.blood`, `app/layout.blood`, `app/main.blood`, `win/window.blood`

- [x] Backspace takes one Bangla sign, as elsewhere in Windows, also in the boxes. It took the
      letter with all its signs, so a keyboard that replaced "শি" also deleted the space before it.
- [x] Windows is told where the cursor is, so the suggestions appear there and not in a corner.

## 41. Joined Bangla letters

**Files:** `editor/measure.blood`, `editor/view.blood`, `app/view/draw.blood`, `app/main.blood`, `vault/page.blood`

- [x] ল্টু, ন্টু and স্টু are drawn joined. The font Windows chooses for Bangla, Nirmala UI, takes
      them apart before a vowel sign. Nirmala Text does not, so notes, names, boxes and PDF use it.
