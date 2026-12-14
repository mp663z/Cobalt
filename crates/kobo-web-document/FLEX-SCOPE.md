# Flex scope

Flex is a subsystem, not a fix. This page records what is needed, in what order,
and what each step unlocks, so the next person can see the size of it before
starting. Everything below is measured on the app path: `page_view` ->
`basic_page::paint_basic_page_families`, which sizes boxes with
`box_tree::WidthPass` and breaks lines with `basic_text::place`. The shaped
renderer (`css_text_page`) is not on that path.

## The target that started this

Wikipedia at 489 CSS px, Chrome 160, device scale 2:

| box | x | y | w | h |
| --- | --- | --- | --- | --- |
| header | 0 | 0 | 489 | 66 |
| `.vector-main-menu` | 27 | 71 | 109.7 | 427.4 |
| `#p-personal` (and its ul) | 340 | 71 | 121 | 96 |
| Donate | 340 | 71 | 121 | 32 |
| Create account | 340 | 103 | 121 | 32 |
| Log in | 340 | 135 | 121 | 32 |

`#p-views` measures 0x0 at this width in Chrome, so a correct implementation
collapses it. It is not a target.

Today none of those widths exist in our layout: every flex container on the path
refuses, so the boxes below the header nav have no content width and the three
links paint as ~25px columns side by side.

## What the existing slice does

`box_tree::flex_row_items` is a single-line row, flex-start, LTR, with
`justify-content` distribution. It admits only: an unpositioned LTR container
whose children are static `display:block` boxes with non-negative px margins,
content-box sizing, auto-or-px width, auto-or-px height and auto-or-px
flex-basis. Anything else refuses and leaves the children unsized.

## The four things needed for the five rects, in build order

1. **Positioned containers.** `position:relative` in flow refuses today. It is
   the first refusal on Wikipedia's header, nav and personal-tools containers.
   Unlocks: any container with `position:relative`, which is most real headers.
2. **Border-box items and percentage widths.** Resolve `width:100%` and
   `box-sizing:border-box` against the container's content width. Unlocks: the
   header and its items, and the `a` boxes that carry `height:100%`.
3. **Flex-container items.** A flex item may itself be a flex container
   (header's children, nav's children, each `a`). Unlocks: nesting, which
   Wikipedia's header uses at every level.
4. **Item text sizing.** Once an item is a flex container, its own inline
   content must size it (max-content for a shrink-to-fit item). Unlocks: the
   121px width of `#p-personal`, which is the max-content width of
   "Create account".

The five rects need all four. Steps 1-3 move nothing visible on their own; only
step 4 produces a width. That is expected and should not be reported as progress
on its own.

### Step 4 was a pass-contract change, not a slice extension

An auto-width flex item needs its max-content size, and max-content is a text
measurement. `WidthPass` had no font access, and `flex_min_content` refuses any
subtree containing text, so nothing in the width pass could produce it.

The choice was between a font measurer inside the width pass and a second
sizing pass after the height pass. The measurer won: a post-height pass makes
height depend on width depend on height, which is a cycle, and a second width
pass whose output invalidates the height that produced it shows up as text that
reflows differently on a second layout or a page whose height differs between
two runs of the same input. Intrinsic sizing genuinely needs font metrics, so
the "width-only pass" comment described a limit, not a principle.

The measurer is injected, not owned: `WidthPass::from_boxes_with_measurer` takes
an optional closure `FnMut(char, size, bold, Option<GenericFamily>)`, and
`from_boxes` still passes `None`. `None` means every auto-sized flex item is
refused and counted in `box_tree::flex_intrinsic_refusals()`, never given a
plausible width. The family argument exists because the page's own links are
sans, so a serif-only measurer could not size the very items the five rects
need.

## What the other four pages need (counts measured, property mix not yet)

Flex containers at 800px in Chrome: Wikipedia 136, BBC 94, Python docs 7, Rust
book 6, Hacker News 0. Those counts say flex matters for Wikipedia and BBC and
barely matters for the other three.

The property mix inside those containers has not been measured. Do that before
committing to any work past the five rects: walk the five pages, and for every
flex container record direction, wrap, justify-content, align-items, gaps, item
flex-basis/grow/shrink, min/max width, and how many items are themselves
containers. That list, not the container count, is the real size of the job.

## Can wait

`flex-wrap`, `flex-direction: column` (Wikipedia's personal tools stack because
its items are blocks, not because the container is a column), `order`,
`align-self`, baseline alignment, `flex-basis` percentages, `min-`/`max-width`
as flex constraints, and animation. None of them is needed for the five rects,
and each should be admitted only with a page that needs it.

## Honest size

To the five rects: four steps, each one or two commits with a census and corpus
run, so days at the pace of this lane, not weeks. Past that, the shape of the
work depends entirely on the property mix measurement above; the container
counts suggest BBC is a second, larger job than Wikipedia. I would not promise
a date for "flex done" before that measurement exists, and the failure mode to
watch is a page that needs a fifth and sixth capability nobody has counted yet.
