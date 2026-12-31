# Blood Note 1.2 task list

Work through the tasks from top to bottom. Read `AGENTS.md` first. One commit per task.
Tick a task only when everything under **Done when** is true. If something here is wrong or
impossible, write that under the task and stop; do not guess.

| # | Task | Depends on | State |
|---|---|---|---|
| 1 | Versioning core | – | [x] |
| 3 | Merge versions | 1 | [x] |
| 2 | Versioning UI | 1 | [x] |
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
Waiting for the user: a preview of search results, and a smaller text size in the versions pane.

The user has tried Ctrl+click on versions with a real mouse, and it works. Nothing is open.

**Known limits**, only to be changed if the user asks: merging works by whole lines, so two
changes in one long paragraph are a conflict. The outline has levels 1 to 3, like the editor.
The version name in the bottom bar is hidden in a narrow window.

After each new build that passes the tests, copy `native/out/BloodNote.exe` to the user's Apps
folder as `BloodNote_<version>.exe`. Ask where that is if you don't know.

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
- [ ] Late frames: not proven. Measure with the screen unlocked. The toolkit draws on the
      low-power graphics chip, also if the screens are on the other one.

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

## 19. Changes by other programs come in by themselves

**Files:** new `app/reload.blood`, `core/document.blood`

- [x] About a second after another program has written an open file, the note shows it. One step of
  undo, and the cursor stays. A notice says so, also after coming back to the window.
- [x] Unsaved text is joined with it. If both changed the same lines, the note stays as it is and
  saving asks: *Save as*, *Overwrite*, *Load file* or *Cancel*.

## 20. A button for sheets

**Files:** new `app/sheet_app.blood`

- [x] *Open a sheet*, in the lower bar and the menu, starts the program chosen under Settings,
  *Sheet app…*. None is built in: the first time, it asks for the `.exe`.
- [x] A program that is gone gives a message with its path.
