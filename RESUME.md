# Resume here

Written 2026-12-13 by the task agent working the Cobalt e-ink browser lane. A
fresh agent should be able to start from this file alone.

## Tree and patch

- Clone: `/home/sandbox/cobalt` (workspace box). Fork `mp663z/Cobalt`, branch
  `agent/browser-basic`, base commit `60a3367f`.
- Head: `f1d83d4`, tree `3eff2e1ae7ce4cf84befc1695b5f38ad0cc09eb4`.
- Patch: `/downloads/cobalt-browser-g20.patch`, cumulative `60a3367f..f1d83d4`,
  sha256 `d2b736c1a5c30a6e17ea4b734bcdc3951e80704ca18cf85b8c7b81a6afca795b`.
  It applies on a clean clone at `60a3367f` and reproduces the tree above.
- **There is no push path.** GitHub is not connected (`tools github
  list-accounts` returns "GitHub is not connected"), so patches are the only
  durable artefact. Export a new cumulative patch after every commit:
  `git format-patch 60a3367f..HEAD --stdout > /downloads/cobalt-browser-gN.patch`
  and verify it on a clean clone (`git apply` then `git write-tree` must equal
  `git rev-parse HEAD^{tree}`).
- Two scratch probes are intentionally uncommitted: `examples/nav_probe.rs`
  (box-tree widths, flex refusals, intrinsic refusals) and `examples/size_probe.rs`.

## What is landed and proven (app path unless stated)

1. `e670bcb` the Page view asserts the unfocused capture only for a
   fragment-free address. Wikipedia: 8834 device px plain vs 8854 with a
   fragment or no address; the 20px is the skip link.
2. `a445ced` the legacy breaker holds a word wider than its line instead of
   chopping it. Fixture: 40px box, one line of 153px ink (Chrome 137).
   Wikipedia 9358 -> 9341.
3. `b58ca99` three authored corpus pages: overwide word, skip-link idiom,
   narrow table cell. Each Chrome-checked, each verified to go red against the
   pre-fix binary.
4. `947de82` a pagination canary that runs in every build (5.1s) plus the bisect
   proving no lane commit moved any page count. The app pagination baseline was
   stale at the base commit, not moved by this lane.
5. `930dc66` census for the eight app corpus pages (24 census pages total).
6. `cc59039`, `3c8c0b3b` `crates/kobo-web-document/FLEX-SCOPE.md` and its
   property-mix measurement at 489.
7. `2801bfb` flex steps 1-3: positioned containers, border-box and percentage
   items, flex-container items. No rect moves.
8. `acb6692` flex step 4: an injected text measurer in the width pass,
   `WidthPass::from_boxes_with_measurer`, `None` = counted refusal in
   `box_tree::flex_intrinsic_refusals()`.
9. `a134b4a` out-of-flow boxes contribute 0 to intrinsic width; inline-blocks
   contribute their own. Intrinsic refusals on the Wikipedia header path: 5 -> 3.

## Just landed: fixed-point advances (1a835e0)

`place_64` accumulates glyph advances in 1/64 px and rounds only where a glyph
position is stored; `place` is a wrapper over it, so the module's 14 tests run
the new path identically. `FontProvider::page_advance_64` defaults to
`page_advance * 64` and the app's adapter overrides it with
`PageFontSession::advance_64`. `basic_text_paint` supplies 1/64; the
shaped-cluster branch stays whole-pixel because cluster advances are.

The 24-page census did NOT move at 800px, so the ruler change is currently
invisible on those pages: the sub-pixel difference is not enough to change a
wrap there. The pages where it should matter are the narrow ones (the 489px
app render), which the census does not cover.

## Open: the icon span (next after f1d83d4)

`#p-personal`'s anchors hold an icon span (`.vector-icon.mw-ui-icon-*`). Chrome
computes it `display:block`, `position:static`, 20x20. Our tree computes it
`display:Inline`, `position:static`, `width:auto`, so it contributes no 20px.
That 20px is the rest of the gap: our list measures 104 (rounded text run 96 plus
the anchor's 8px padding, fixed in f1d83d4) and Chrome's 121 is its own text
94.9 plus 8 padding plus the 20px icon.

So our cascade is wrong about that element, not Chrome. CAUSE FOUND: the rule is

    .vector-icon{-webkit-mask-image:url(...);min-width:10px;min-height:10px;
      width:calc(var(--font-size-medium,1rem) + 4px);
      height:calc(var(--font-size-medium,1rem) + 4px);
      display:inline-block;vertical-align:text-bottom;background-color:...}

Chrome resolves `--font-size-medium` to 1rem = 16px, so the icon is 20x20 and
`display:inline-block`; the computed `display:block` comes from a later rule that
matches the anchor's child. We drop the size because `calc()` with a `var()`
fallback is not modelled, and our computed display for the span is Inline rather
than inline-block, which needs its own look.

So the next task is `calc()` support for a single `px + var(fallback)` form, which
is a cascade/length question affecting every page that sizes anything with calc,
not a flex question.

## Scope: calc() with a var() fallback

`style_tree::fold_px_calc` already folds `calc(<n>px (+|-) <n>px ...)` for the
ext-only FL44 longhands. It refuses two forms Wikipedia uses here:
- a `rem` term (`calc(1rem + 4px)`), even though `rem` is modelled elsewhere
  (FL36 rewrites `<n>rem` to px for width/height/min/max);
- a `var()` fallback inside the calc (`calc(var(--font-size-medium,1rem) + 4px)`).

Whether the custom property is substituted before folding decides the shape of
the work: if it is, the remaining gap is the `rem` term and the fix is small; if
it is not, the fold has to resolve `var(--name, fallback)` first, which is a
cascade question and belongs with the other custom-property work.

Also open on the same element: our computed `display` for that span is `Inline`
while the rule says `inline-block`, so something drops or overrides the display
declaration independently of the calc. Separate the two before fixing either.

This is a cascade/length capability, not flex. It affects every page that sizes
anything with calc, so it wants its own commit with the 24-page census and a
fixture page using both forms.

## The exact next step

Integer glyph advances are the ruler error. `PositionedGlyph` carries
`x: u32` and `advance: u32` (`crates/kobo-web-document/src/inline_lines.rs`
lines 16-23) and `basic_text::place` accumulates `x = x.checked_add(g.advance)`
(three sites in `crates/kobo-web-document/src/basic_text.rs`). Each glyph's
advance is already an integer before line layout, so a 13-glyph label loses
~5px: Atkinson measures "Create account" at 14px as 93.44, our intrinsic walk
reports 88.

The agreed fix: carry advances in fixed-point 1/64 through line layout, round
only at raster time. Acceptance conditions from the parent:
- the census WILL move; every moved page needs before/after, and at least three
  must be shown more accurate against Chrome's advance for the same string at
  the same size; a page moving the wrong way is a stop;
- the pagination canary and the release pagination sweep run before and after;
  any page-count change needs count, direction and reason;
- raster rounding must not move ink where the accumulated fraction was already
  near an integer; a glyph-run change without a width change is listed as a
  rounding-boundary effect.

`PageFontSession::advance` ROUNDS each glyph (`page_font_session.rs:289`), so the
loss is in the font layer, not the breaker.

Done already (`advance_64` + its test, committed): `PageFontSession::advance_64`
returns the advance in 1/64 px unrounded, and
`fractional_advances_keep_the_run_width_the_face_measures` proves it lands within
half a pixel of the face's own run width.

**Correction to the earlier claim:** per-glyph rounding is not reliably narrow.
For "Create account" at 14px the rounded sum is 96 while the face's run width is
93.6, so rounding errs WIDE for that string. The 88 the intrinsic walk reported
therefore has a different cause, still unfound, and the truncation fix must not
be described as moving the header toward 121.

Next step, concretely, in `crates/kobo-web-document/src/basic_text.rs`:
- rename the body of `place` (line 19-167) to `place_64`, changing the advance
  closure to return 1/64 units, `x` to `u64` accumulated in 1/64, the wrap
  comparisons to `u64::from(width) * 64`, and each glyph push to store
  `x = round(x64)`, `advance = round(x64 + adv) - round(x64)`;
- keep `place` as a thin wrapper that calls `place_64` with `advance * 64`, so
  every existing caller and all 14 tests in that module exercise the new code
  path unchanged;
- then `basic_text_paint` supplies the provider's 1/64 advance. Add
  `fn advance_64(&self, ch, size, bold) -> Option<u32>` to the `FontProvider`
  trait with a default of `advance() * 64`, and override it in the app's page
  font adapter with `PageFontSession::advance_64`.

Watch out: a hand-written second copy of the wrap loop is how a regression gets
in. Transform the existing function; do not duplicate it.

## The header target (Chrome, 489 CSS px, dsf 2, same frozen bytes)

Structure is the target; widths come from our own fonts.

| box | value |
| --- | --- |
| header | 489x66, display flex, column-gap 16px |
| header child 1 (logo) | x=24, w=160, grow 0 |
| header child 2 (menu column) | x=200, w=265, grow 1 |
| `#p-personal` | w=120.95, right edge 461, pinned inside child 2 |
| each anchor | 121x32, stretched block-level flex container |
| anchor children | icon span 20x20 static block above label span static block |
| `#p-views` | 0x0 at this width, so a correct implementation collapses it |

Met today: none of the five rects. The personal-tools ul now has a width (96
with our faces) where it had none, and the header's rightmost ink moved from
x=371 to x=356.

Note `#p-personal`'s max-content is 133 and each anchor's max-content is 76, so
121 is not a content width: the parent gives it. Do not treat a width gap to
Chrome as a defect while the structure is wrong.

## Commands

- Census (24 pages, default path, ~52s): `cd tools/cobalt-text-preview && cargo
  test --test basic_corpus`. Count assertion is in that file; bump it when
  adding a page. Current recorded heights: wikipedia-e-reader 15586,
  python-tutorial-intro 11854, windows-1252 11854, rust-std-option 8602,
  cut-short 6506, rust-blog-post 5468, wikipedia-search 4396,
  rust-book-installation 2836, plus the three authored pages.
- App suite: `cargo test -q -p kobo-browser --bins -- <module>`; the full run
  does not fit in 115s, so go module by module (page_view 42, css_stage 24,
  arrival 27, corpus 3+canary, image_supply 18, tests::paint 9, ...).
- Release pagination sweep: `cargo test --release -p kobo-browser --bins -- corpus`.
- kobo-web-document: `cargo test -q -p kobo-web-document --lib` (461 green).
- Render a page: `cargo build --manifest-path tools/cobalt-text-preview/Cargo.toml
  --bin basic-page`, then `basic-page --page X --stylesheet-dir D --width 489
  --output /tmp/out` and `blit_images.py` to composite.
- Chrome reference: Playwright Chromium 160, scripts and network off, same
  bytes; `/home/sandbox/render_compare.py`, `/home/sandbox/font_probe.py`.
  Live page copies live under `/tmp/live/<name>/` (page.html, sheet-N.css,
  meta.json). These are regenerated by `live_fetch.py` if missing.

## Known unmodelled, with reasons

- The Page view paints through `basic_page::paint_basic_page_families` and the
  legacy breaker. The shaped renderer (`css_text_page`, `PageTextLayout`) is
  reached only from tests, so its green numbers are not evidence about what the
  user reads. Label every result by path.
- The shaped renderer refuses the whole page when one word is wider than its
  line; that is deliberate (height, vertical and paint consume one layout and
  mixing metric systems is worse), and it does not affect the app path.
- `tree.unsupported` is set by the page's own features (white-space:pre,
  refused pseudo elements, `revert`, refused custom properties, hidden boxes
  that would paint). It gates nothing on the app path; it gates the shaped
  renderer.
- HN's residual ~121px gap vs Chrome is the 19px-vs-16px `tr.athing` row: a
  10x10 sized empty block inside an anchor inside a centre inside a cell.
  Block-in-inline with a sized child is not modelled.
- BBC `intake_truncated` is not mass content loss (1993 style nodes vs Chrome's
  1602 elements); the flag means something narrower, unmeasured.
- The flex property mix at 489 (measured): Wikipedia 135 containers, BBC 141,
  Python docs 7, HN 0. Cross-axis centring is near-universal (125 of 135,
  119 of 141); wrapping is rare (3 each); two BBC containers are column.
  Cross-axis alignment is therefore the next real flex capability, not wrap.

## 2026-12-13: rem inside calc (committed)

`fold_px_calc(value, root_font_px)` now accepts `Nrem` terms as well as `Npx`, and
`properties_with` takes `root_font_px`, threaded from the cascade (`root_font_px` was already in
scope at the declaration call site); the other three call sites pass 16.

Fixture proof (`/tmp/calc`, `nav_probe`): `calc(10px + 10px)` = 20, `calc(1rem + 4px)` = 20,
`calc(var(--s,1rem) + 4px)` = 20. Before the change the last two fell back to full width 800.

Pinned by `style_tree::tests::calc_folds_px_and_rem_terms_against_the_root_font_size`, run through
`parse_basic_style_tree` (the app entry point) because `from_dom` leaves the calc fold off. Full
`cargo test -p kobo-web-document` green. Known gap, asserted in the same test: a `rem` inside
`calc()` resolves against the initial 16px, not a styled root, because the fold runs before the
root element is cascaded; Chrome gives 44 for `html{font-size:20px} div{width:calc(2rem + 4px)}`,
we give 36. Wikipedia's own root rule is `html{font-size:100%}` = 16, so the header is unaffected.
Measured: this change does NOT move the header (personal-tools list 104 before and after, icon
spans still `display=Inline width=auto`).

Why the Wikipedia icon span is still `display=Inline width=auto` after this: the first
`.vector-icon{...}` rule in sheet-0.css (offset 102860) sets only custom properties, one of them
self-referentially (`--font-size-medium:var(--font-size-medium,1rem)`); the rule that carries
`min-width:10px; width:calc(var(--font-size-medium,1rem) + 4px); display:inline-block` is a later
occurrence sitting at brace depth 1 (inside a block opened earlier, 20 `@media` in the file). Next
probes, in order: does the width rule sit inside an `@media` we skip; does our var substitution
resolve the self-referential `--font-size-medium` or refuse it.

## 2026-12-13: why the icon span still misses `.vector-icon` (narrowed, not solved)

Measured on `/tmp/live/wiki` at 489 through `nav_probe` (app path): the icon spans stay
`display=Inline width=auto`, and the personal-tools list stays at 104.

Ruled out, each by fixture through the app path:
- `@media screen`, `@media (min-width:...)` and the combined form all apply their declarations.
- An unsupported property in a block (`mask-image`, `-webkit-mask-image`, `vertical-align`) marks the
  page `unsupported=true` but does NOT drop the block's other declarations: the full real
  `.vector-icon` block applied `display:inline-block` in isolation.
- The rule verbatim inside its real 36 KB `@media screen` block applies.
- Every valid top-level prefix of sheet-0.css prepended to that block still applies it (491 top-level
  boundaries tested at 0/18.8k/59.8k/90k/103k and the whole prefix up to the block). Bisect flips
  seen earlier came from cutting the sheet mid-block (unterminated `@media`), i.e. my own artifact.
- Rule-count caps: 3200 empty rules before it do not stop it.

So the miss is in the real page's own cascade or markup, not in the sheet text, the media block, or a
cap. Next, in order: (1) find the competing declaration that wins on the real page (dump the span's
matched declarations, or bisect sheet-1.css out); (2) check whether the real subtree under
`div.vector-dropdown-content` is being retained as the page presents it; (3) only then the header
structure work (logo 160 / 16 gap / menu 265 growing, personal tools pinned right, anchors as
stretched blocks).

Declarations in that block that do refuse today, for the record: `vertical-align:text-bottom`,
`mask-image:url(...)`, `-webkit-mask-image:url(...)`.

## Handoff 2026-12-14 04:21 (successor start here)

State: branch `agent/browser-basic`, HEAD `0da23ed`, tree `2e0486270c1c509acb0d1183296b6f6c30f3d807`, working tree clean.
All commits are LOCAL to this clone; nothing is pushed (GitHub is not connected in this run's tool
surface, so the patches in /downloads are the deliverable). Verified baseline is `1af3297`
(tree `08d099e7`), restored by /downloads/cobalt-browser-g25-baseline.patch.

Next three steps, in order, with the evidence each one needs:

1. Find the competing declaration that wins on the real page. Evidence needed: the span's matched
   declarations on `/tmp/live/wiki` at 489, printed from the cascade (add a temporary dump of
   `declarations` for the element whose class contains `vector-icon`), showing which rule sets
   `display` and `width` last. A fixture that reproduces the winner is acceptable evidence only if
   the same fixture also fails the same way on the real page; a fixture alone has already been
   ruled out as sufficient here.
2. Decide the smallest correct change from that dump, then prove it on the real page: the icon spans
   must show `display=InlineBlock` and `width` 20 at 489, and the personal-tools list must move off
   104. Evidence needed: before/after `nav_probe` lines at the same width, plus
   `cargo test -p kobo-web-document` and `cargo test --manifest-path tools/cobalt-text-preview/Cargo.toml
   --test basic_corpus` both green, with the census count/direction for any page that moves.
3. Only then the header structure: logo 160, 16 gap, menu 265 growing, personal tools pinned right,
   three anchors as stretched blocks, `#p-views` collapsed. Evidence needed: the same-width before/after
   box dump plus Chrome's numbers at 489 for the same nodes, structure compared first, widths from our
   fonts second.

Do not re-run the ruled-out list above; it cost a full run to establish.
