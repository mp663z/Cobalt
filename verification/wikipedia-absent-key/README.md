# Wikipedia Page refusal: impossible selector work

Live source audit on November 29, 2026 used https://en.wikipedia.org/wiki/E-reader, https://news.ycombinator.com/, https://docs.python.org/3/tutorial/introduction.html and https://text.npr.org/. Actual screenshots inspected, not claims of complete HTML/CSS.

Wikipedia initially fell back to native Reader. With both live CSS sheets supplied, `.client-js ...:has(...)::before` exhausted per-selector fuel inside a large collapsible subtree before discovering that no `.client-js` existed anywhere in this client-nojs document. Style intake was truncated with 3619 retained nodes. The correct fail-closed Page admission then refused.

Page parse now collects mandatory positive keys from top-level selector compounds, scans retained DOM once, and drops rules whose required id/class/attribute-name/tag key is globally absent. Wrapper arguments never contribute required keys. This is a sound negative test, not an assertion that any remaining selector matches. No caps increased, no failure or admission gate removed. Only Page-table intake enables it; exact painter entries keep their prior work accounting. Key memory bounded by active rule keys.

Regression failed before and passes after; positive client-js control still refuses on its genuine relational fuel bound. Wikipedia now retains its full styled tree (5051 retained of 5057 DOM nodes, nonstyle nodes excluded), no intake truncation, and actual PageMode paints external Kindle image. Before/after screenshot inspected. Still visibly approximate: nav labels break across narrow flex shares, logo SVG fallback, partial layout and skipped pseudo content. Not Chrome parity.

Own verification: webdoc 1452 passed, 18 ignored, 153 lib/integration groups plus zero doctests; browser 300 tests, 293 passed, 7 ignored (includes opt-in local audit), no failures. All 13 frozen corpus censuses match and all full PNG pixel arrays identical to prechange. Full webdoc executed sequentially by target and reproducible executables removed after each completed target to avoid disk exhaustion; initial monolithic run failed linking due disk, not counted as pass.

Drive diagnostic support: KOBO_DRIVE_CALLBACK_TIMEOUT_SECS opt-in 10..180 seconds, ordinary default still10s. This allowed live Wikipedia/BBC callbacks to complete. BBC route passes but remains native fallback, image descriptions and heavy underlining visible. AP with90s callback wait reaches arrival but browser-more unreachable; not a passing route and not evidence that site is inaccessible. HN table rows stack with large gaps, assigned to second lane. Python docs code colours/mono paint well, top nav empty bullet and SVG alt remain. NPR readable, headphone symbol missing glyph.

Pending separate gates: missing glyph coverage, full HTML/CSS, actual hardware, broad Miri/Kani, POST, and qualification of this new Page-only key filter. Possible qemu image-session RSS growth is being A/B investigated; no memory change made here.
