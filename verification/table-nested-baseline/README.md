# Nested table first-row baseline

Table layout returns an explicit optional absolute first-row baseline with its
height. A parent cell uses that metadata rather than a nested glyph's ink.
Caption/text paint and intrinsic-width dry runs cannot leak into the capture.
Unavailable first-row baseline blocks later sibling lines from being mistaken
for the first baseline. Empty/flex/replaced/positioned/hidden/float cases stay
counted fallback. No synthesized baseline for those cases.

456unit46table11flex pass,3unit ignored.19focused browser pass.
Inspected host.png: inline small text aligns with nested first row, not second;
cell and nested table decoration remain fixed. HN host pixels/census unchanged
30background4border30minwidth4topalign,30bitmaps4pages,skips{},no truncation.
Local z ARM6123980B,+736fromf073878f. No profile/device/performance claim.

Follow-up at1830bcf6: all153shared integrations pass1039tests,15ignored.
Fullbrowser318pass9ignored in split exact runs. Live actual-app HN Page route
passed with90sdiagnosticcallback; inspected app-hn.png/app-hn-second.png for
arrows/readable rows/1of4to2of4 navigation. Not device/defaultlatencyproof.
