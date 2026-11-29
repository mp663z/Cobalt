# Inline-content table-cell baseline

Text paint now returns its real first-line baseline from the measured per-line
strut. Table inline-content cells add the reserved top edge, align to the row's
maximum participating baseline, and extend row height when that shift needs
extra descent space. No inference from ink bounding boxes. Other callers keep
the height-only wrapper. Block/empty cells still use counted top fallback.

Inspected host.png: big/small text share a baseline inside fixed row decoration.
Synthetic font test independently checks baseline coordinates using glyph ink
whose bottom is known to be the baseline. Explicit block baseline fallback
is still asserted. Inspected HN pixels unchanged; census remains30/4/30/4,
30bitmaps4pages,skips{},no truncation. Does not claim full CSS table conformance.

456unit+42table+11flex+15background pass,3unit ignored.19focused browser pass.
Local opt-level=z ARM6122108B, +1112from5d28bcf1 local6120996B.
Global profile unchanged. No physical-device/performance claim.

Follow-up at8f3d2a79: all153shared integration suites pass1035tests,15ignored.
Full browser suite split into exact invocations:318pass9ignored.
Actual-app live HN route passes with90s diagnostic callback allowance; inspected
app-hn.png and app-hn-second.png show arrows/rows and1/4to2/4 navigation.
This is visual verification, not default10s latency/device performance proof.
