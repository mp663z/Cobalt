# Static block-cell first-line baseline

Scoped text baseline capture extends table baseline alignment through admitted
ordinary static block/inline/text descendants. It records the first measured
line's absolute baseline, including block margins and cell padding, then uses
the existing row alignment/descent calculation. Capture state is saved/restored
around the cell measurement. Nested tables/flex/images/positioned/hidden/float
subtrees remain counted fallback, never inferred from ink.

456unit44table11flex pass,3unit ignored.19focused browser tests pass.
Inspected host.png: small inline text aligns to the big first block line, not
its second line; child fill and row decoration stay coherent. Synthetic font
test asserts baseline equality and nested-table fallback remains tested.
HN host pixels/census unchanged30/4/30/4,30bitmaps4pages,skips{},no truncation.
Local z ARM6123244B,+672from997a6c94. No globalprofile/device/performance claim.

Follow-up atf073878f: all153shared integrations pass1037tests,15ignored.
Full browser318pass9ignored in split exact runs. Actual-app HN Page route passed
with90s diagnostic callback allowance; app-hn.png and app-hn-second.png inspected
for arrows/readable rows and1/4to2/4 navigation. Not default latency/device proof.
