# HN generic SVG background proof

https://news.ycombinator.com/ actual app Page route now visibly renders the grey
vote arrows. Resource-backed host PageMode renders the same generic path SVG
through fetched triangle.svg and current CSS. Both full images inspected.
Host census: 30background bitmaps, 4pages, skips{}, intake/output not truncated.
Approximations remain: background-image-placed30, border-side4,
table-cell-min-width30, table-cell-top-align4. This is NOT full CSS conformance.

The CSS parser accepts one URL plus provably transparent gradient/none layers,
not arbitrary multi-layer backgrounds. Per-layer lists only if entries are equal.
Decoder stays generic, bounded and fail-closed; no HN triangle special case.

Browser314pass9ignored3longtests split; background integration15/15.
Pinned opt-level=z ARM6,120,156B, +4,264 over6,115,892 before transparent-layer
handling; +7,336 over local500fefec6,112,820B. The independent qualification build
has a different baseline, do not mix byte deltas. No global profile change.
Device execution/performance remains unverified.
