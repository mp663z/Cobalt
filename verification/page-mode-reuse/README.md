# Re-select current Page without repainting

Navigate > Page on an already painted page now dismisses Navigate and keeps
that layout, rather than parsing/layout/painting again. Metric and resource
changes still belong to their existing rebuild paths. Regression removes the
source after painting to prove reselect does not require parsing it again;
it fails before and passes after, with the same scroll place.

Live Python controlflow diagnostic route: initial styled paint16.49s on host,
then Page2of33, Navigate > Page twice. Both returns pixel-identical to2of33;
no further paint passes logged. Reused.png inspected, readable prose/code.
The initial paint still exceeds the normal10s callback, so this route uses
an explicit60s diagnostic allowance and is NOT normal-budget qualification.
No hardware speed claim. Source:
https://docs.python.org/3/tutorial/controlflow.html

LocalARMz6131692B,+16,profile unchanged. Shared UI/document unchanged since
9445223b, priorUI302pass2ignored;document458unitpass3ignored155integration
1050pass15ignored. No JS/POST/native-Page alignment or device claims.

Fullbrowser336tests327pass9ignored.
