# Blood Writer

A Windows writing desk for timed drafts, linked notes and revision. The default Blood theme uses warm ivory text on deep wine paper with crimson controls. Choose another palette with the theme button.

![Blood Writer with a draft open](preview.png)

## Run

Extract the entire release ZIP, keep BloodWriter.exe and blood_session.dll together, then open BloodWriter.exe. You can also pass one or more .md or .txt paths on the command line. Settings and recovery files use the Blood Writer application directory. Save a copy before trying calculations or renaming an existing file. Both editors can change the same files if you open them in both.

## A writing session

1. Open your outline and draft in separate tabs. Press Alt+V for a vertical split or Alt+H for stacked panes.
2. Click the word count to set a goal. Start the timer or choose a 25-minute Pomodoro. The word details show words left and an estimated finish time once a positive writing speed is available.
3. Press Ctrl+P to log a checkpoint. The next log includes the interval since the last one.
4. Use Ctrl+F for plain, wildcard or regex search and replacement. Press F6 to save a version and F8 to walk through changes.
5. Ctrl+E opens nearby files. Ctrl+click a wiki link to follow it. F9 evaluates formulas. Use Zip it to collect a note and its linked resources.

Other features include image pasting and preview, Zen mode, custom fonts, line numbers, word wrap and recovery of unsaved work.

## Build on Windows x64

Requires Rust (MSVC, edition 2024), Blood 0.0.25 on PATH, LLVM/Clang, MSVC Build Tools and Windows SDK. The first Cargo build may need network access for dependencies.

~~~powershell
Set-Location engine
blood test
blood check
blood lint
Set-Location ..
cargo test --release --locked
cargo build --release --locked
.\target\release\BloodWriter.exe
~~~

Cargo runs build.rs to compile engine/main.blood as a Windows DLL and link its import library. The Blood module calculates goal progress, session speed and remaining minutes. The Rust/egui application handles the editor, documents, timekeeping and Windows integration. The executable and DLL go together in target/release. Close the app before rebuilding those binaries. The icon sources are included. Pillow is only needed to regenerate them.

## Origin

Adapted from [TempoWriter](https://github.com/siamshakil/tempo-writer) 0.9.12, commit ee96b45ac842e48221d3839918d1af7cbf70441109c64ec7ff21c8fe10ca1a64, by Siam Shakil. Distributed under the included MIT license.

