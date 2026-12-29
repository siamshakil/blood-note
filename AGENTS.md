# Blood Note: how to work here

A Markdown editor for Windows, written in Blood. The source is in `native/`. The task list is
`TASKLIST.md`. `writer/` and `engine/` are the old version: do not change them.

| Folder | What it is |
|---|---|
| `native/core` | Search, diff, documents, timer. No window |
| `native/vault` | Links, calculation, headings, version files. No window |
| `native/editor` | The text editor: layout, cursor, typing |
| `native/win` | Windows itself. `win/memory.blood` is the fake one for tests |
| `native/app` | State, commands, settings. `app/view` says what is drawn |

How it fits together: a key or click becomes a `Msg`, then a `Command`, which `App.run` in
`app/commands.blood` carries out. `app/view` turns the state into a list of `Item`s, which
`app/view/draw.blood` draws. Tests press buttons by their label and read the `Item`s.

## Blood

- Stay on Blood 0.0.25. You probably don't know this language: run `blood guide` and
  `blood guide std` before writing code, and copy the style of the file you are in.
- Functions name what they use (`needs { std.sys.Fs }`) and how they fail (`fails { … }`). A
  function that calls another needs the same names.
- A value is moved out and put back to change it: `std.mem.take(mut s.versions)`. Every way out
  of the function has to put it back.

## Test

Run in `native`, in PowerShell. In the inner loop, only the tests of what you change:

```powershell
blood test -k versions
```

Before each commit, all of these:

```powershell
blood test
```

```powershell
blood check
```

```powershell
blood lint
```

```powershell
blood build app.main -o out/BloodNote.exe
```

The whole test run takes about 70 seconds. The last line must say `failed=0`. Do not trust an
exit code alone. If the build cannot write the exe, a Blood Note is still open.

To try it by hand without touching the real settings or notes:

```powershell
$env:BLOOD_NOTE_DATA = "$env:TEMP\blood-note-try"
```

```powershell
.\out\BloodNote.exe
```

## Commit

One commit per task, with a message that says what the user notices. Tick the task in
`TASKLIST.md` in the same commit. Do not push, tag or release.
