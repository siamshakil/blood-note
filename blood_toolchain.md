# Blood toolchain on this PC

What was installed on 2026-12-29 to build Blood Note, where it is, and how to remove it.

## Installed

| What | Version | Where | Size | How |
|---|---|---|---|---|
| LLVM (clang, lld) | 21.1.8 | `C:\Program Files\LLVM` | about 2.4 GB | winget, `LLVM.LLVM` |
| Blood | 0.0.25 | `%LOCALAPPDATA%\Programs\Blood` | about 216 MB | its own `install.ps1`, for this user only |

Blood's installer checked the SHA-256 of its download, and winget checked LLVM's.

**Changed settings:** Blood added `%LOCALAPPDATA%\Programs\Blood\bin` to the user PATH. LLVM is not on the PATH; Blood finds it in `C:\Program Files\LLVM` by itself.

## Was here already

These are not part of this install. Other programs may need them, so don't remove them because of Blood Note.

- Visual Studio Build Tools 2022, with MSVC 14.44.35207
- Windows SDK 10.0.26100.0
- ripgrep 15.2.0 (winget). A copy of its `rg.exe` with the licences is in `native/tools/ripgrep`, so Blood Note does not need the installed one.

## Build and test

Open a new terminal first, so that it has the new PATH. Then, in the `native` folder:

```powershell
blood pkg fetch
```

```powershell
blood test
```

```powershell
blood build app.main -o out/BloodNote.exe
```

```powershell
Copy-Item tools/ripgrep/* out/
```

The last one puts `rg.exe` beside the program. Without it, searching all notes says that it is missing; everything else works.

`blood pkg fetch` is only needed once in a fresh clone. Without it, the tests stop with "missing or invalid package provenance receipt".

## Remove

Blood. Its folder has an uninstaller:

```powershell
powershell -ExecutionPolicy Bypass -File "$env:LOCALAPPDATA\Programs\Blood\uninstall.ps1"
```

LLVM. Check first that nothing else on this PC uses clang by now:

```powershell
winget uninstall --id LLVM.LLVM --exact
```

Then check that no `Blood\bin` entry is left in the user PATH (Windows Settings, "Edit environment variables for your account"). The build folders `native/.blood` and `native/out` can be deleted at any time; they are not in Git.

The uninstall commands have not been tried.

## Warnings

- **Keep Blood at 0.0.25.** The language changes often, and `package.lock` belongs to this version. A newer one may not build this code.
- **Keep LLVM at 21.1.8** unless there is a reason to change. `winget upgrade --all` would replace it. To prevent that: `winget pin add --id LLVM.LLVM`.
- **The built programs are not signed**, so Windows may warn when they are started on another PC.
- **Try new builds on copies of notes.** To keep the settings of the installed Blood Note apart, set `BLOOD_NOTE_DATA` to an empty folder before starting a build.
