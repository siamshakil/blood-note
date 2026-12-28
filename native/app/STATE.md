# Blood Note app

## Done
- Stage 1, the review fixes (A1-A6, A8) and stage 2: file tree, suggestions, versions, Zip it,
  image preview, pane and pasting. All upstream tests ported.
- Release build checked in the real program (dark and light, wide and narrow). Found and fixed there:
  dialog fields did not get the focus, large images could not be panned (the toolkit has no negative
  padding, see `picture` in view/draw.blood), narrow versions pane overlapped.
- Compatibility with TempoWriter's own code (versions, asset links, JPG) checked both ways.
- Review round: a recovery copy that can't be written is reported once and not retried; quiet
  catches compared with TempoWriter; tooltips hide under dialogs; version and note both start at
  the top. Checked live: countdown (also zen), rename to a taken name, Save as over a file,
  settings and window place after a normal close, no pale strip on screen (PrintWindow only).

## Next
- Nothing open from review.

## Known differences
- Timer and goal boxes start empty with the value shown dim: the toolkit drops a selection on click.
- Tab rename needs a quick double click (about 100 ms apart worked, about 400 ms did not).
- When recovered text and a failed recovery write coincide, only "recovered" shows, as TempoWriter.

## Not tried in the real program
- Pomodoro end (tests only), IME input, open in viewer, the font fallback notice, a failing
  recovery write, the goal box.
- The default settings folder under %APPDATA% (every run used BLOOD_NOTE_DATA).
