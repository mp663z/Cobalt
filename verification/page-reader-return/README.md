# Page / Reader / Page return place

Keep one bounded return position on the loaded document when leaving painted
Page for Reader. Reenter at the same zoom restores pixel scroll; changed zoom
uses source anchor. Repeated Reader entry does not erase it. Navigation creates
a new Loaded so the place cannot leak to another document. Reader still clears
the history painted-offset map, preserving the existing stale-history guard.

9focused tests pass, including existing history/scroll/zoom/delayed-sheet cases.
New test covers page-button and continuous scroll, repeated entry and new URL.
Live Python normal callback route returned to2of17, pixel-identical to its
pre-Reader second page. Inspected restored-page.png. Source:
https://docs.python.org/3/tutorial/introduction.html
No semantic alignment of the native Reader itself is claimed. This preserves
Page return, not equivalent place across two different layout engines.

Full browser followup at5d672bf4:329tests320pass9ignored. Shared engine unchanged,
prior153shared1042pass15ignored458unitpass3ignored. Localz6126772B,+792.
