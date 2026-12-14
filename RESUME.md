# Resume here

HEAD `0d2ee63`, tree clean, library package 1519 passed / 11 failed (`cargo test --locked -p kobo-web-document --no-fail-fast`).
Gate: per-property agreement with Chrome at 489px, measured, never asserted. Numbers are test counts unless the line says render.

## Panel cost and legibility (2026-12-15 04:30, pinned page at 489, whole 11,870px article)

- Release build, one render, three runs: **0.33-0.35 s wall**, **58.7 MB peak RSS**. Dev build for
  comparison: 9.65 s, 61.8 MB, which is the profile gap, not the page.
- Greyscale: 237 distinct levels; overall dark 0.5%, mid 3.1%, light 96.5%. The header band (top 60
  rows) is **0.0% dark** and 2.9% mid: every glyph there is antialiased mid-grey, nothing is solid
  black. On a 1-bit panel that text either dithers or washes out, so a threshold/dither decision for
  the glyph raster is a real product question, not a cosmetic one.
- These are x86 numbers. The device is armv7 at roughly a tenth of this box per core, so expect the
  same page in the low seconds there; measure it on the cross build before quoting it.

## Next, in the parent's order

1. ~~**Unmodelled-element-default reason, tagged by element.**~~ DONE at this commit: reason
   `UnmodelledElementDefault`, `UNMODELLED_DEFAULT_TAGS` (35 tags) in `style_diagnostics`, tally
   `unmodelled_element_default_counts()` most-frequent-first, tests in
   `tests/unmodelled_element_default.rs`, RECOVERY.md note appended. Pinned page: CssDeclaration
   1399 -> 773, 626 unmodelled (sup 324, tr 70, td 59, th 52, img 29, pre 29, ...).
   Original brief kept below for the record. The ext-selectors UA-replacement audit
   (`style_tree.rs`, the `required` table ~line 1392) maps a 35-tag list to `required = None`, and
   `missing` maps `None => true`, so every `img`/`pre`/`table`/`sup`/... element records
   `CssDeclaration` and refuses the page. No author CSS can satisfy it. Parent's decision: keep the
   refusal (those UA defaults really are unmodelled), stop calling it a declaration, and make the
   count carry the tag so it reads "324 sup, 70 tr, 59 td, 29 img" instead of 1399.
   - New reason, APPROXIMATE in the STATES table, recorded where `CssDeclaration` is recorded now.
   - Bounded tally keyed by the audit's own tag list, no element content, surfaced through
     `approximation_counts()` and the preview `Page.approximations`.
   - `CssDeclaration` keeps the h1/h4/blockquote/code family, where the audit genuinely asks whether an
     author declaration replaced a UA default.
   - Migrate the tests that pin `CssDeclaration` for the listed tags, each with its sentence.
   - RECOVERY.md note: the audit answered a question about element defaults and wrote the answer into a
     field named after declarations; a reason code is part of the contract, so a wrong one is worse than
     a missing one because it reads as an answer.
2. **The Display axis split** (outer/inner; shrink-to-fit =
   `min(max(min-content, available), max-content)`).
   LANDED: `computed_style::Outer`, `Display::outer()` (exhaustive on purpose, so the next display
   value declares its axis at one place), `Display::is_flex_container()`, `CssBox.outer` set from the
   parsed display, and `tests/display_axes.rs`. Inert so far: the suite was 5 failures before and
   after, which is the proof the plumbing changed no behaviour.
   CLAMP LANDED: `WidthPass` in box_tree.rs clamps an inline-level flex container with an auto width
   to `min(max(min-content, available), max-content)` using `intrinsic_width`, which sums a row's
   children. Without advances on an entry, a px-width child still measures exactly and anything
   needing a glyph advance refuses rather than being guessed. r13 now paints Chrome's 100x20 at (0,0)
   with its 100x20 item (measured with the harness) and the test was migrated to that with its
   sentence.
   STILL NOT MODELLED, and disclosed in that test's comment: the parent's LINE ADVANCE past an
   inline-level box. A following sibling would start at the containing block's edge, not after the
   container. That is the next piece of the split if a case needs it.
   ONE failure left (2026-12-14 20:41): `unshrinkable_nested_overflow_still_stacks`. Chrome puts both
   items on one line with overflow (356 then a 0-wide item at x=356); the engine stacks the row
   because an unshrinkable nested row wider than its container is refused on purpose ("painting it
   would spill past the border box"). Allowing the spill is a policy change that can move the wiki
   render, so measure the render BEFORE and AFTER that change.
   The rest of this list is done:
   - `flex_row_proto::r13_inline_flex_refused`: `display:inline-flex` paints a 600px block instead of
     shrink-to-fit to its 100px child. The outer axis is the bug.
   - `flex_nested_basic::growing_inline_child_takes_share` and `pure_inline_child_measured_by_content`
     are still refused (fills None) where a row should measure the pure-inline child.
   - `flex_nested_basic::nested_rows_share_one_line` is DONE, pinned from Chrome (see below).
   - `flex_nested_basic::unshrinkable_nested_overflow_still_stacks` is a REAL gap, and Chrome says the
     engine is wrong: the fixture is a 120px row, an unshrinkable nested flex holding 80 `l`s, then a
     50px item. Chrome puts both items on ONE line with overflow - the unshrinkable item keeps its
     356px and the 50px item shrinks to 0 at x=356. The engine refuses the nested flex and stacks.
     Fix it in the split; do not pin the stack.
   - `pseudo_after::flex_and_absolute_percent_are_currently_refused_by_the_default_background_painter`.
   The five stale "refused" pins that only needed spec-derived fills (x8, r7, t2, t3, t4) are done.
3. **Render measurement** once the flex ten are green: crop, pdiff with the scrollbar excluded, header
   classification.

## Standing rules in this lane

- No spending. No fixture standing in for a live page. Every claim backed by a screenshot or a real
  render. Never call something green you cannot see. If a measurement contradicts an earlier claim,
  including my own, say so and withdraw it.
- Every migration group must move the failure count by exactly the group's size, measured at the start
  of the window with a full package run.
- Prove a bound unreachable before deleting it; an edge-case-only bound is the kind to keep and pin.
  Inert code that reads as protection is decoration.
- Do not bulk-rewrite tests without a per-group sentence. Do not pin a test to a half-implemented value.

## Render measurement harness (rebuilt 2026-12-14 22:46)

The old harness lived in /tmp and went with the box. The replacement is in the repo:

```
cargo run -q -p kobo-browser --example render_page_rgba -- /downloads/pinned-wiki/page.html 489 /tmp/ours.rgba /downloads/pinned-wiki/sheet-0.css /downloads/pinned-wiki/sheet-1.css
node tools/chrome-probe.mjs /downloads/pinned-wiki/page.html 489 --screenshot /tmp/chrome.png
python3 /downloads/pdiff.py /tmp/ours.png /tmp/chrome.png 80
```
The example prints the render size, the status and the approximation list on stderr, which is where
`UnmodelledElementDefault: 212` shows up. Modes: `--raw` (no prefilter), `--fold` (prefilter the
linked sheet at the real width and hand the folded SHEET to the parser - note that
`prefilter_linked_sheet_for_basic` returns the sheet, not the page).

**Baseline withdrawn as a comparison (2026-12-15 02:57).** I claimed last window that the picture had
got ~2.5 mean levels worse (5.65 -> 8.14). That claim does not hold and is withdrawn: the saved old
crops prove the two measurements are not of the same images on either side. Old Chrome crop vs today's
Chrome capture: mean 15.9 with 10% of pixels over 32. Old ours (the 2x half of
/downloads/header-compare-final.png, downscaled) vs today's ours: mean 20.4 with 23% over 32. When the
reference image itself differs by 15.9, a 2.5-point difference between two pdiff runs measures the
capture, not the page.
Bisect that did hold: disabling the inline-flex clamp changes the 120-row diff from 8.14 to 8.01 (26
fewer placeholder pixels), so the clamp is NOT a significant cause either way.
What stands: today's tree, today's harness, pinned page at 489, top 120 rows = mean_abs_diff 8.14,
fraction_over_32 0.052, excluded_placeholder 9,940, excluded_scrollbar 1,800. That is the baseline
going forward; the 5.65 is retired.
**Earlier note, superseded:** Measured 2026-12-14 22:45: pdiff over the top 80 rows
gives mean_abs_diff 10.11 with the scrollbar columns and 10.44 without, fraction_over_32 0.063/0.066,
excluded_placeholder 7100, excluded_scrollbar 1200. The old measurement was 5.65/5.11 with 9,940
placeholders. But `blocks_painted` here is 224-263 across the three modes against 1,251 in the old run,
so this is a DIFFERENT pipeline and the numbers must not be read as the picture getting worse.
Reconcile the pipeline (which entry, which width, both sheets supplied) before any before/after claim.

## Chrome cross-check harness

`/tmp/cf/cf.mjs` prints background fills (x, y, w, h, colour int, tag, text, font) for every element
with a non-transparent background; `/tmp/cf/rects.mjs` prints rects for every element with an `id`.
Both take `file.html width`, drive headless Chrome over CDP with node's built-in WebSocket, and set
body margin 0 in the fixture. Chrome 156 on the nested-row fixture: label 40x40 at 0, logo 28 wide at
40, form 100 wide at 68, so the engine's 72 is its 8px-per-char text model, not a row bug.

## Environment

- Working tree `/home/sandbox/base`; replay reference `/home/sandbox/cobalt`; pinned page `/downloads/pinned-wiki/`.
- `cargo` needs `PATH=/home/sandbox/.cargo/bin:$PATH CARGO_HOME=/home/sandbox/.cargo RUSTUP_HOME=/home/sandbox/.rustup`.
- Patch for the parent: `git diff $(git rev-list --max-parents=0 HEAD) HEAD > /downloads/cobalt-minimal-base.patch`, refresh and quote the sha256 each commit.
- Dumps that named root causes outright: `KOBO_DUMP_USED`, `KOBO_DUMP_MATCH`, `KOBO_DUMP_MEDIA`, `KOBO_DUMP_VAR`.
