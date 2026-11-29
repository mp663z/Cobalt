# Table cell vertical alignment

Page supports top, middle, bottom on inline-content table cells. It shifts glyph,
clip and background-image commands in the cell content only. Row-sized cell
backgrounds and borders do not shift. Natural cell height includes reserved
padding and border edges. Baseline and block-content cells keep a counted
`table-cell-top-align` fallback (once per table). Inline vertical-align is not
modelled and is counted. Exact consumers refuse noninitial vertical-align.
The property is noninherited; initial and explicit inherit are tested.

Inspected host.png: top/middle/bottom positions and equal-height fills.
Inspected hn.png: real captured HN source retains vote arrows and layout.
HN census unchanged: background-image-placed30, border-side4,
table-cell-min-width30, table-cell-top-align4, skips{}, four pages,30bitmaps.
This is not full table/CSS conformance and is not hardware qualification.

Tests:456 shared unit passed,3 ignored;39 table-grid and3 table-role passed.
Browser: broad run completed296 tests (including9 ignored) before command timeout;
all31 remaining exact tests then passed individually. No failed assertions.
A full shared integration invocation hit disk capacity while linking. Only
regenerable test executables were removed; focused suites were rerun successfully.
