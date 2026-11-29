# Block border-box geometry

BoxTree folds border widths into padding. Page previously added those widths
again when supplying child widths, expanded backgrounds a second time, then
painted borders outward. Backgrounds now use the supplied border-box width,
borders paint inside the reserved edge, and border-box height removes folded
edges once. The fallback width helper converts pixel border-box declarations
to content widths before calling its restricted resolver.

Visual inspection initially caught borders hidden below background fills.
Fixed paint order and pinned it with an assertion, then re-rendered/inspected
host.png and hn.png. Both have skips{}, no truncation. HN still has30bitmaps,
4pages and the same four approximation categories. border-side stays counted,
not removed to make a zero census. Dashed/dotted remain solid approximations.

456shared unit,40table,11nested-flex tests pass. Browser318pass9ignored in
split exact runs after the border paint/geometry correction; the final tiny
fallback sizing helper was then covered by shared tests and host dumps.
Two actual-app attempts failed before Page switching (NotFound for local HTTP;
HN route did not reach requested control), so actual-app pixels at this step
are not qualified. Host PageMode pixels are the evidence, not physical device.

Local opt-level=z ARM6120924B, +880 versus local61f8ca83 build6120044B.
Not independent qualification. Global release profile unchanged.

Follow-up: actual app live HN route succeeded with a90s diagnostic callback
allowance. Inspected app-hn.png and app-hn-second.png: full browser chrome,
visible arrows, readable story rows,1/4 then2/4 navigation. This resolves
actual-app visual verification, not default callback latency or device speed.
