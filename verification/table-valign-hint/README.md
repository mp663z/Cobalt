# Legacy cell valign

Page-only td/th valign top/middle/bottom/baseline now feeds the implemented
alignment property as a low-priority hint. It survives unrelated inline padding,
while any authored vertical-align wins. Invalid values keep the initial value.
No promotion to inline style. Base/exact stylesheet entry unchanged.

456unit+43table tests pass,3unit ignored. Inspected host.png: block content
responds to valign attributes while row fill/borders stay fixed. Inspected HN
host pixels unchanged,census30background4border30minwidth4topalign,
30bitmaps4pages,skips{},no truncation. Local z ARM6122572B,+464from8f3d2a79.
No device/fullCSS claim. Broader regressions were at preceding3c1050c7.
