# Explicit native jumps own their place

A pending sheet could repaint over a native fragment jump. A section choice
could leave an earlier Page/Reader return place that no longer represented
the user's chosen location. Clear the automatic paint request, style restore
slots, old reader return slot and URL scroll cache on either explicit jump.
No URL resolution code changed.

Two new regressions failed before and pass after. Full browser: 332 tests,
323 pass, 9 ignored. Shared engine unchanged since fde0c499, prior 458 unit
pass/3 ignored and 155 integration suites,1050 pass/15 ignored. Local ARM z
6131604 B (+112); no release-profile adoption or device claim.

Actual-app normal-budget Python route: Page2of17, Reader, Sections, select
Introduction, native2of27 showing chosen heading, Page fresh1of17 rather than
stale2of17. Inspected selected.png and fresh-page.png. Native/Page semantic
alignment is not implemented. Source:
https://docs.python.org/3/tutorial/introduction.html

Negative audit: choosing Numbers instead refused native text node4's rectangle
and displayed only its heading. numbers-refusal.png inspected. This is NOT a
passing section journey; separate native layout investigation remains.
