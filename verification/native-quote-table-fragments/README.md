# Native quote/table fragment fit and Rust journey

The coloured-heading width issue also affected quote/table fragments. A
boundary at byte2 in the test sentence reproduces a false TextOverflow with
real fonts. Reserve max(prefix-width delta, standalone measured width) in
those fragments too. No diagnostic bypass or line-break change. Regression
checks every UTF-8 boundary in text containing punctuation, kerning pairs
and accented text, both quote and table. Rendered both and inspected PNGs.

Full browser334tests325pass9ignored, sharedUI304tests302pass2ignored. Local
ARMz6131676B unchanged. Document engine unchanged since fde0c499, prior458
unitpass3ignored155integration1050pass15ignored. Profile unchanged; device
UNVERIFIED.

Actual-app normal-budget Rust journey: Page2of7, Reader, Sections, Anatomy,
native4of7 then5of7, Page fresh1of7. Readable prose/code inspected in anatomy
and following PNGs. Latest rebuilt app+simulator captures pixel-identical to
the first inspected route. Source:
https://doc.rust-lang.org/book/ch01-02-hello-world.html

Native heading lands on its containing page, not necessarily its top. Page
return after explicit section selection starts fresh, not native-aligned.
