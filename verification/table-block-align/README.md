# Block-content table-cell alignment

Cell content is measured without its declared height or own decoration. The
row pass paints the row-sized cell fill, background image and border separately,
then shifts the child subtree for top/middle/bottom. Child fills, glyphs, clips
and background-image commands shift together. Cell decoration stays fixed.
Baseline still uses counted top-alignment fallback, not a hidden baseline guess.

Inspected host.png: each cell contains two blocks, child blue fill moves with
text; equal gray row backgrounds and borders stay fixed. Inspected hn.png:
arrows/layout preserved, census still30background4border30minwidth4topalign,
30bitmaps4pages, skips{}, no truncation. blocks_painted drops334to268 because
block-content cells are no longer double-counted in both content and row pass.

456unit+41table+11nestedflex+15background tests pass (3unit ignored).
19focused browser tests pass including tables/background/scroll/anchor/journey.
Local opt-level=z ARM6120996B, +72vsbfae65eb6120924B. No profile change.
Physical device/performance and broad browser suite at this step not qualified.
