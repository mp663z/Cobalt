# Final current-mode reselect qualification

At a6b3f09f, actual app normal10s callback route on live Python introduction
and Rust functions: Page1→2, Navigate > Page twice. Both returns on both sites
are pixel-identical to page2. Inspected python.png2of17 and rust.png2of11,
readable prose/code. Instrumentation logs show only initial paint passes,
not repeats for current-mode selection.
https://docs.python.org/3/tutorial/introduction.html
https://doc.rust-lang.org/book/ch03-03-how-functions-work.html

Final local ARM builds: default7182756B; opt-level=z6131692B. Build profile is
unchanged; z is a measurement override, not an adopted release setting.
No physical-device qualification. Runtime/tests unchanged from a6b3f09f:
fullbrowser336tests327pass9ignored; sharedUI302pass2ignored; document prior
458unitpass3ignored155integration1050pass15ignored.

Still open: long Wikipedia falls back safely; Python controlflow initial
styled paint exceeds normal10s callback (about16.5s in prior debug-host
measurement; diagnostic60s route completed). No JS execution; Sphinx search
results unsupported. POST not sent. Painted forms show labelled original
previews, native edits are separate. No native/Page semantic alignment;
explicit section choices return fresh Page rather than stale old place.
CJK missing glyphs remain without a covering font. URLjoin work withheld
elsewhere is not integrated. Hardware and release performance UNVERIFIED.
