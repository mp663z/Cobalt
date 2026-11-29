# Wider native chapter coverage, live routes and limits

Added regression walks202 native pages with real fonts and colour-panel
metrics in8 frozen chapters: Python controlflow44,datastructures31,errors28,
modules26; Rust functions13,guessing44,installation6,variables10. Checks the
final rendered screen each turn and asserts the end was reached. Fit success
is not glyph-coverage or styled-page completeness. Runtime unchanged.
Fullbrowser335tests326pass9ignored. Shared UI prior302pass2ignored and document
458unitpass3ignored155integration1050pass15ignored unchanged.

Live Rust functions normal-budget Page1of11→2→3→2→Reader→Page2of11 passed,
return frame pixel-identical. Inspected readable prose/code in page2/page3.
https://doc.rust-lang.org/book/ch03-03-how-functions-work.html

Live Python controlflow native route passed3of44→4→5. Inspected page4 code
and prose; page5 contains missing CJK glyph replacements in the dictionary
example, not full glyph fidelity. Styled Page selection separately timed out
the10s callback, so that route is NOT green. Preserved timeout screenshot.
https://docs.python.org/3/tutorial/controlflow.html

Host simulator only. Device UNVERIFIED; no profile adoption or new capability
claim. Native/Page alignment and JS/POST limits unchanged.
