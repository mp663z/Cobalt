# Minimal base, 2026-12-14 06:08 IST

The original local commits are lost (never pushed; fork `agent/browser-basic` is
still `60a3367f`). Two artifacts exist:

1. `/downloads/cobalt-replay-reconstruction.patch` (sha256
   `2cffe941759298308260cea6933015a0d884584cf97a47573235d311ba486ae9`), a full
   transcript replay. The library compiles, but the test targets do not: the
   replay applied some edits twice, so `computed_style.rs` lost the
   `font_size_centipx` / `font_size_rounded` struct fields that its tests still
   use, and several test functions are defined twice. Do not trust its tests.
2. This tree: `60a3367f` plus `crates/kobo-web-document/src/style_tree.rs` from
   the replay, plus `tools/cobalt-text-preview/examples/nav_probe.rs`. The
   library builds; the `nav_probe` example does not, because it calls
   `WidthPass::from_boxes_with_measurer`, `VerticalPass` and
   `flex_intrinsic_refusals`, which only exist in the lost commits.

## Correction on the 26-versus-28 question

There was never a duplicate commit. The two commits titled "text: round the
normal line height instead of ceiling it" touch different files
(`page_font_session.rs` and `basic_text.rs`). 26 commits to the 1/64 baseline plus
2 docs commits is the correct count. Do not chase this again.

## Not carried over (by commit subject, from the transcript)

basic page: normal line-height from face metrics; text: round the normal line
height instead of ceiling it (both); table: honour a presentational cellspacing
attribute; basic page: carry inline horizontal margin and padding; harness: assert
the unfocused-capture guarantee; browser: assert the unfocused capture on the
app's paint path; text: hold a word wider than its line; corpus: freeze the
overwide word, the skip link and the narrow cell; corpus: a pagination canary;
corpus: census for the eight app corpus pages; flex: admit positioned containers,
border-box and percentage items; flex: size an auto-width item from measured text;
flex: out-of-flow boxes and inline-blocks in intrinsic widths; text: unrounded
1/64 advances; text: carry glyph advances in 1/64 px; flex: count an inline box's
own padding; corpus: exercise the 1/64 advance path; text: the 1/64 ruler is
within 0.06px of the face.

## State of the measurement instrument

`nav_probe` needs a directory holding `page.html` and `sheet-N.css`. A live
Wikipedia snapshot was rebuilt at `/tmp/wiki` on 2026-12-14 by fetching
`https://en.wikipedia.org/wiki/Rust_(programming_language)` and the two
`load.php` stylesheets in document order. Note the CSS is 221 KB unminified here
versus the 36 KB sheet the earlier lane used, and the parse reports
`unsupported=true truncated=true`, so measurements from it are not comparable to
the recorded 104 at 489.

## Pinned measurement snapshot (2026-12-14)

/downloads/pinned-wiki/ holds the exact bytes the probe reads:
- page.html  https://en.wikipedia.org/wiki/Rust_(programming_language), fetched 2026-12-14
- sheet-0.css  the document's first stylesheet link (the load.php module bundle)
- sheet-1.css  the document's second stylesheet link (site.styles)
SHA256SUMS is in that directory. Run: `KOBO_DUMP_MATCH=1 ./target/debug/examples/match_dump /downloads/pinned-wiki 489`.
This snapshot is NOT the one the earlier lane used: their sheet-0.css was 36 KB, this one is
221 KB unminified, and this parse reports unsupported=true truncated=true. Widths from it are not
comparable to the recorded 104 at 489. The cascade result below does not depend on width.

## Header question, answered on the pinned page (2026-12-14)

`nav_probe` still does not build here: it needs `WidthPass::from_boxes_with_measurer`, which is one
of the not-carried-over commits. What does build is a new example, `match_dump`, plus a debug hook
in `style_tree.rs` that prints every matched declaration for a `span.vector-icon` element and the
computed display afterwards.

Result at 489 on the pinned page, for all six icon spans in the header:

    prop=MinWidth  spec=(0,1,0) order=2972 value=MinWidth(Px(10))
    prop=MinHeight spec=(0,1,0) order=2973 value=MinHeight(Px(10))
    prop=Display   spec=(0,1,0) order=2976 value=Display(InlineBlock)   <- the .vector-icon rule
    prop=VerticalAlign spec=(0,2,0) order=3205 value=VerticalAlign(Middle)
    prop=Display   spec=(0,0,0) order=0    value=Display(Inline)        <- UA default for span
    -> computed display=InlineBlock width=Auto

So NOTHING beats `display:inline-block`. It wins on specificity (0,1,0) against the UA `span`
default at (0,0,0), and the computed display is InlineBlock. The earlier report that these spans
"stay display=Inline" does not reproduce on the live page as fetched today and is withdrawn as a
description of this page.

What is still wrong is the size, not the display: `width` computes to Auto because the rule's
`width:calc(var(--font-size-medium,1rem) + 4px)` is not folded. The calc work in this tree folds
`calc(1rem + 4px)` but not a `var()` fallback inside `calc()`.

## 2026-12-14: var()-in-calc already folds; the real blocker is var_refused

Tested the var()-in-calc fold on this base through parse_basic_style_tree with three fixtures, all
at 489, all computing `Width(Px(20))`:
- `.vector-icon{width:calc(var(--font-size-medium,1rem) + 4px)}` with the variable undefined
- the same with `:root{--font-size-medium:1rem}` defined
- `.vector-icon{width:calc(1rem + 4px)}` as the control
So a var() with a fallback inside calc() ALREADY folds here. No fix was needed for that, and none
was made.

On the pinned page the icon span's width declaration never reaches the cascade at all: the dump
shows only MinWidth, MinHeight, Display, VerticalAlign and the UA Display, and the instrument
prints `var_refused on this element` immediately before each span's dump. When var substitution
refuses for an element, every var()-dependent declaration for that element is dropped, which is why
`width` computes to Auto. That is the next fix, and it is in the custom-property substitution path,
not in calc folding.

Caveat: this page parses with unsupported=true truncated=true, so a dropped rule could in principle
affect the cascade. The per-element dump is direct evidence about what matched; a width number from
this snapshot is not yet trustworthy and none is quoted.

## Suite numbers on the minimal base, 2026-12-14 06:20 (my own runs)

- `cargo test -p kobo-web-document --lib`: **459 passed, 0 failed, 3 ignored**.
  This is not the 552 the earlier lane reported. The difference is carried-over tests: the
  style_tree.rs taken from the replay carried test functions from lost commits, including
  `fn basic(html: &str)` and `basic_entry_rounds_a_fractional_font_size_instead_of_refusing_it`
  (duplicated twice, and both asserting on `font_size_rounded`, a field that does not exist at
  60a3367f). They made the test target fail to compile. I removed both copies so the suite could
  run. They are not in this base's feature set and their removal is why the count is 459.
- `cargo test --test basic_corpus`: 5 tests. `cli_checks_missing_arguments_and_stylesheet_gaps`
  passed. `frozen_pages_keep_their_reviewed_census_and_height` **FAILED**. The remaining three
  were still running when the window ended, so they are unreported, not passed.
  A single run of the census test exceeds a 110 s command window on this box; capture the failure
  detail by running it with a longer allowance or across two windows.
  Expected: the corpus expectations in this tree were frozen by the lost commits, so the frozen
  pages do not match this base. The failure is real and it is not yet diagnosed.

## The two carried-over test functions I deleted (verbatim, for restoration)

They came from the lost commits (subject: "basic page: normal line-height from face metrics, not
font-size + 4" and the font-size rounding work that added `Computed::font_size_rounded`). Each was
present twice, duplicated verbatim, and each asserts on `font_size_rounded`, a field that does not
exist at 60a3367f. They are reproduced here so nobody has to rebuild them from a transcript. When
`font_size_rounded` exists again, restore them and delete this section.

Assertions each made:
- `fn basic` built a `StyleTree` through `parse_basic_style_tree` with no sheets, the default
  limits and `SupplyBudget::CANONICAL`, so the tests below ran through the app entry point.
- `basic_entry_rounds_a_fractional_font_size_instead_of_refusing_it` pinned that the Basic entry
  rounds a fractional font size to the nearest pixel and counts it as rounded: 10pt -> 13,
  13.333px -> 13, 7pt -> 9, 9.333px -> 9, 0.9em -> 14, 1.15em -> 18, 90% -> 14, 0.9rem -> 14, and
  that an exact `font-size:14px` stays 14 with `font_size_rounded == false`.

```rust
    fn basic(html: &str) -> StyleTree {
        crate::parse_basic_style_tree(
            html.as_bytes(),
            &[],
            &Limits::DEFAULT,
            None,
            SupplyBudget::CANONICAL,
            None,
        )
    }
```

```rust
    fn basic_entry_rounds_a_fractional_font_size_instead_of_refusing_it() {
        // Chrome resolves 10pt to 13.333px and 7pt to 9.333px; the face rasterizes integer
        // sizes, so the Basic page entry rounds to the nearest pixel and counts it. The exact
        // entries keep refusing the same pages (font_size 0) - that contract is unchanged.
        for (css, expected) in [
            ("font-size:10pt", 13_u32),
            ("font-size:13.333px", 13),
            ("font-size:7pt", 9),
            ("font-size:9.333px", 9),
            ("font-size:0.9em", 14),
            ("font-size:1.15em", 18),
            ("font-size:90%", 14),
            ("font-size:0.9rem", 14),
        ] {
            let html = format!("<!doctype html><p style='{css}'>a</p>");
            let tree = basic(&html);
            assert_eq!(size(&tree, "p"), expected, "{css}");
            assert!(!tree.unsupported, "{css}");
            let p = tree.nodes.iter().find(|n| n.tag == "p").unwrap();
            assert!(p.style.font_size_rounded, "{css}");
            // the default entry keeps its refusal for every fractional form
            let exact = default(&html);
            assert_ne!(size(&exact, "p"), expected, "default entry must not round: {css}");
        }
        // keywords resolve to exact pixels, so nothing is counted as rounded
        for (css, expected) in [
            ("font-size:xx-small", 9_u32),
            ("font-size:small", 13),
            ("font-size:medium", 16),
            ("font-size:large", 18),
            ("font-size:x-large", 24),
            ("font-size:larger", 19),
            ("font-size:smaller", 13),
        ] {
            let html = format!("<!doctype html><p style='{css}'>a</p>");
            let tree = basic(&html);
            assert_eq!(size(&tree, "p"), expected, "{css}");
            assert!(!tree.unsupported, "{css}");
        }
        // an exact size is untouched and not counted as rounded
        let exact = basic("<!doctype html><p style='font-size:14px'>a</p>");
        assert_eq!(size(&exact, "p"), 14);
        let p = exact.nodes.iter().find(|n| n.tag == "p").unwrap();
        assert!(!p.style.font_size_rounded);
    }
```

## Census failure diagnosed, 2026-12-14 06:31

Page: `corpus/rust-guessing`, the first page alphabetically, so the test stops there.
Numbers, actual versus expected:
- height 21190 vs 21190, identical
- blocks 253 vs 253, text_blocks 184 vs 184, glyph_runs 1398 vs 1398, fills 24 vs 24, identical
- the ONLY difference is one extra approximation key in the actual census:
  `"inline-vertical-align-unmodelled": 6` present in the render, absent from expected.census
So this is neither a page count change nor a height change. It is a census-string change: the
renderer reports an approximation category the frozen baseline predates.

Not ours: the same page fails identically on plain `60a3367f` with the carried-over style_tree.rs
removed (checked by restoring the file from HEAD, rebuilding, and re-running; the diff was the same
extra key, height 21190 both ways). So the expectation was already stale at the fork head and this
is not a regression we introduced. The fork head's own census test is red.

Consequence: 459/0/3 for the lib suite stands, and the census suite is red for a pre-existing
reason that needs a baseline refresh, not a code fix.

Note on the old figure: the "552 passed, 24-page census 5 passed" belonged to the lost tree with
its added tests and its 24-page corpus. It does not describe this tree and should not be quoted
again as if it did.

## var_refused on the header spans: root cause found, fix built, and a contract decision is needed

Named failing condition: a custom-property dependency CYCLE. Every one of the 32 compute_map
failures on the pinned page is the same self-reference, printed as `MAP_CYCLE --font-size-medium
-> --font-size-medium`, and the page's own CSS is the source:

    html.vector-feature-custom-font-size-clientpref-1, .vector-icon {
      --font-size-medium: var(--font-size-medium, 1rem);
      --line-height-medium: 1.6;
      --line-height-content: 1.625;
    }

compute_map returns Err(Fail::Refuse) on any cycle, which sets var_refused for the element. That
drops EVERY var()-dependent declaration on that element and marks the page unsupported. On the html
element it also empties the inherited map, so descendants using var(--x) without a fallback fail too
(11 substitute() failures, e.g. font-size:var(--font-size-medium) and
width:calc(var(--image-size-user) * var(--mw-file-upright,1))).

The fix, per CSS Custom Properties Level 1: a cycle makes only the properties IN the cycle invalid
at computed-value time; the rest of the map still computes. Implemented in compute_map: the DFS
collects cycle members and they are removed from the local map instead of refusing the whole map.

Measured effect on the pinned page at 489, same run, same snapshot:
- before: icon span display=InlineBlock width=Auto
- after:  icon span display=InlineBlock width=Px(18)
The width resolves now. 18 rather than the 20 that calc(1rem + 4px) suggests means the fallback
resolved through a 14px root, not 16; that needs a Chrome cross-check before it is called correct.
No personal-tools width is quoted: nav_probe still does not build here.

Pinned by style_tree::tests::a_self_referential_custom_property_is_invalid_and_falls_back_instead_of_refusing_the_map
(passes): a cyclic property falls back, a non-cyclic sibling in the same block still computes
(height Px(32)), and the cycle alone does not mark the page unsupported.

TWO REVIEWED TESTS NOW FAIL, ON PURPOSE, AND THAT IS A DECISION ABOVE ME:
- custom_props::tests::cycles_and_unresolvable_custom_values_refuse
- style_tree::custom_property_tests::unimplemented_or_invalid_forms_refuse
Both pin the engine's deliberate fail-closed contract: any cycle refuses the page. The fix replaces
that with the spec's partial invalidation. Suite after the change: 458 passed, 2 failed, 3 ignored,
1 new test passing. The conservative state is one command away: `git checkout HEAD --
crates/kobo-web-document/src/custom_props.rs` plus deleting the new test, which restores 459/0/3 and
leaves the header width at Auto.

## Chrome cross-check, same pinned page, 2026-12-14 06:40 IST

Chrome (cloud browser, config-b, live page, viewport set to 489x900, clientWidth 474):
- html computed font-size: 16px
- --font-size-medium on html: empty string, i.e. guaranteed-invalid. The cycle reading is confirmed
  by the browser itself.
- --font-size-medium on the icon span: empty string too.
- icon span: display=block, width=20px, height=20px, vertical-align=middle
- #p-personal ul width: 120.953px

Our engine, same page, same 489:
- icon span: display=InlineBlock, width=Px(18), height=Px(18)
- page still reports unsupported=true
- substitute() failures dropped from 11 to 1 after the cycle fix, but the cumulative var-map byte
  budget now trips instead: 1497 VARREF MAP_BYTES events (MAX_VAR_MAP_BYTES_TOTAL)

So Chrome does NOT agree, and no width is reported as correct. Two defects stand between here and
the gate:
1. Icon width 18 against Chrome's 20. 18 = 14 + 4, so our `1rem` resolved through a 14px root while
   Chrome's root is 16px. Not yet pinned whether that is root font-size resolution or fallback
   selection.
2. The page does not clear unsupported: the cycle refusal is gone, but the per-page custom-property
   byte budget refuses instead.
Also uncompared: display (ours InlineBlock, Chrome block at 489) and the personal-tools width
(Chrome 120.953px at 489; we cannot measure it because nav_probe still does not build here).

Note for the record: the 104 personal-tools width from the earlier lane was measured on a different
snapshot (the E-reader page with a 36 KB sheet-0.css). On today's live page at 489 Chrome gives
120.953px.

## 2026-12-14 06:44: root font size, the last substitute failure, the byte budget, the display gap

ROOT FONT SIZE: not the defect, and the hypothesis that our 1rem was 14 is withdrawn.
Instrumented dump on the pinned page at 489: html computed font_size=16, root_font_px=16, matching
Chrome's 16px. The 18 came from inheritance, not from the root: the icon span's own
`--font-size-medium: var(--font-size-medium,1rem)` is cyclic, and our compute_map DROPPED the cyclic
name from the local map, so the parent's value survived. The parent here is
`<header class="vector-header mw-header no-font-mode-scale">`, which sets
`--font-size-medium: var(--font-size-small,0.875rem)` = 14px. 14 + 4 = 18.
Chrome reports the property as guaranteed-invalid on the span (empty string), which is the spec
reading: a self-reference is a cycle regardless of what the parent has, so it does not inherit.
FIX: compute_map now removes cyclic names from the assembled map as well, so a cyclic property
blocks inheritance instead of falling back to the parent. Measured after the fix: icon span
`width=Px(20)`, `var_medium=None`, matching Chrome's 20px and empty string. Suite still
461 passed, 0 failed, 3 ignored.

THE LAST substitute() FAILURE, NAMED: handle 2098, `decl=font-size value=var(--font-size-medium)`,
i.e. a var() with NO fallback referencing the (now invalid) cycle member. That is exactly the KNOWN
GAP pinned in `cycles_do_not_refuse_the_page`: the undefined-var path still refuses the page rather
than invalidating just that declaration. It is one element, and it is not what keeps the page
unsupported.

BYTE BUDGET, CHARACTERISED (not yet changed):
- constant: `MAX_VAR_MAP_BYTES_TOTAL = 16 * 1024 * 1024` in style_tree.rs:83
- shape: CUMULATIVE across the document walk. `var_map_bytes` adds `custom_props::map_bytes(map)`
  for every element, and `map_bytes` = sum over entries of (key.len + value.len + 48). Per-element
  size is separately bounded by `MAX_PROPS = 256`.
- measured need: the page trips the cap at element 1497 of 19443, so it needs well over 16 MiB
  summed across all elements. A document-cumulative byte total that surfaces as page-unsupported is
  the same class of error as the cycle refusal: an aggregate memory guard reported as a rendering
  verdict.
- that refusal, not the substitute() one, is what still sets `unsupported=true`.

THE DISPLAY GAP IS NOT MEDIA QUERIES. Chrome at 489: the icon span's parent is a
`<label class="vector-dropdown-label cdx-button ... cdx-button--icon-only">` with
`display:inline-flex`, and the span computes `display:block` because a flex item is blockified. The
same span cloned out of the flex parent computes `display:inline-block`, width 20px. Our engine
reports the specified display, InlineBlock, and does not blockify flex items (its box tree lists
these as `kind Inline` children of a flex container). So the cascade we measure is the right
cascade, and this is a rendering-model difference to be handled in flex layout, not in matching.

CURRENT STATE AGAINST CHROME AT 489 (clientWidth 474), same page:
- html font-size 16px / 16px: agree
- --font-size-medium on the icon span: invalid / empty string: agree
- icon width 20px / 20px: agree
- icon display InlineBlock / block: differs, explained by blockification
- page unsupported: ours true, Chrome has no such notion: blocked by the cumulative byte budget
- #p-personal ul width: Chrome 120.953px; we still cannot measure it (nav_probe needs the lost
  measurer API)

Census baseline stays untouched and red: refreshing it before agreement would freeze the current
render as reviewed truth.

## 2026-12-14 06:47: byte budget scaled per node, and the real last blocker named

MEASURED (cumulative custom-property accounting, full render at 489):
- pinned Rust article: 40,560,958 bytes over 19,443 nodes = 2,086 B/node; peak RSS 28.3 MB
- heavier article (India): 58,376,206 bytes over 20,073 nodes = 2,908 B/node; peak RSS 34.5 MB
The counter over-counts against RSS by roughly 1.4x to 1.6x, so it is a conservative proxy.

CHANGE (option (b), as decided): the fixed 16 MiB document total is replaced by
`VAR_MAP_BYTES_BASE = 8 MiB` plus `VAR_MAP_BYTES_PER_NODE = 4096` times the DOM node count, so the
allowance scales with the thing that consumes it: 88,088,576 bytes for the Rust article and
128,950,272 for the India one. A runaway past `VAR_MAP_BYTES_HARD_MULTIPLE = 4` times that still
refuses, so the device is still protected.

REPORTING SPLIT (the part that matters): exceeding the resource bound no longer sets
`unsupported`. It sets a new `StyleDiagnostics::resource_limited` flag and the page stays
measurable. A resource guard is not a correctness verdict.

Verified after the change: neither page trips the bound (resource_limited=false on both).

THE REAL LAST BLOCKER IS NOT A BOUND: with the budget fixed and the cycle fixed, the pinned page
still reports unsupported with `first_reason=Some(DroppedAttributes)`. That comes from
presentational-hint attributes this build refuses by design (style_tree.rs:1475-1491): `align`
anywhere, and `bgcolor`/`background`/`text`/`link`/`vlink`/`alink`/margins on body. The page uses
at least one of them. Clearing unsupported therefore needs presentational hints modelled, which is
a feature, not a bound fix. That is a scope decision.

THE UNDEFINED-VAR PATH, TRIED AND REVERTED: making an unresolvable var() invalidate only its own
declaration (the spec behaviour, and what would remove the single remaining VARREF SUBSTITUTE at
handle 2098) turns five reviewed tests red:
background_image_none_tests::explicit_no_image_does_not_reset_background_color,
custom_property_tests::cycles_do_not_refuse_the_page,
custom_property_tests::invalid_winning_var_never_falls_back_to_a_lower_declaration,
custom_property_tests::names_are_case_sensitive,
custom_property_tests::unimplemented_or_invalid_forms_refuse.
That is a contract change of the same size as the cycle one and it is not mine to make quietly, so
it is reverted and the tree is green at 461 passed, 0 failed, 3 ignored.

## 2026-12-14 06:50: undefined-var path made per-declaration, and the last blocker found

CHANGE: an unresolvable var() now makes its declaration invalid at computed-value time by pushing
`<property>:unset` with the declaration's own specificity and order, so it still WINS the cascade and
a lower-priority declaration does not get to apply. It is not deleted. If the property itself is not
modelled, that stays a refusal.

THE FIVE RED TESTS, ONE AT A TIME (no bulk rewrite):
1. names_are_case_sensitive: rewritten. It used to assert a page refusal for
   `html{--Foo:red}p{color:var(--foo)}`; it now asserts the colour is NOT #ff0000, which is the case
   sensitivity it was actually about.
2. invalid_winning_var_never_falls_back_to_a_lower_declaration: rewritten, intent kept. Case A
   (`p{color:#f00}p{color:var(--nope)}`) now asserts the colour is not red, i.e. the invalid winner
   still wins and resolves to unset. Case B (`p{color:var(--nope)}p{color:#00f}`) now asserts #0000ff,
   because there the invalid declaration LOSES the cascade and the later winner applies.
3. unimplemented_or_invalid_forms_refuse: two entries removed with comments, both being the same
   per-declaration condition rather than unimplemented forms: `p{color:var(--nope)}` and
   `html{--k:inherit}p{color:var(--k)}` (inherit at the root resolves to nothing).
4. cycles_do_not_refuse_the_page: the KNOWN GAP assertion flipped. A cycle member referenced without
   a fallback is now invalid per declaration, the page renders, and the fallback does not apply.
5. explicit_no_image_does_not_reset_background_color: passes unchanged.
Suite: 461 passed, 0 failed, 3 ignored.

THE LAST BLOCKER, FOUND: with the byte budget, the cycle and the undefined-var path all fixed, the
page still reports `unsupported=true, first_reason=DroppedAttributes`. It is not the
presentational-hint path in style_tree.rs (that never fires on this page; instrumented and checked).
It is the DOM attribute cap in dom.rs: `MAX_ATTRIBUTES = 32`, and this page has an `<img>` with 38
attributes, so six are dropped and the parser records DroppedAttributes.

That one is NOT the same class as the byte budget, and I did not change it. Dropping an attribute
changes the render (a dropped class or style is a different cascade), so reporting it as unsupported
is honest about an incomplete render rather than a memory guard wearing a verdict. The real fix is a
cap that scales with the document the way the var-map budget now does, and then the question of
whether a dropped attribute should be `resource_limited` or a refusal depends on which attributes are
dropped. Recommendation: raise the cap per node (32 is very low; Chrome has none) and keep the
refusal for attributes that were actually needed for styling, i.e. class/id/style.

## 2026-12-14 06:52: attribute cap attempted and REVERTED (tree green at 461/0/3)

What I tried: per-element cap 32 -> 128 (measured max 38 on the pinned page, 95 on a heavier one,
p99 14 and 19), a document allowance of 4096 + 16 per node evaluated after parse, and recording
every dropped attribute name instead of only data-*.

Why it is reverted: `tree_tests::wpt_html_tree_construction` compares expected failures with actual
ones and reports BOTH "unexpected failures" and "listed failures now pass", so raising the cap moves
real WPT cases across the line in both directions. That needs the specific cases walked one at a
time, the same way the custom-property tests were, and there was not enough window left to do it
honestly. A half-checked cap change is worse than none.

WHAT THE ATTEMPT ESTABLISHED, and this is the useful part:
- The page's refusal is 4 dropped attributes, all named `data-mw`.
- It is NOT the 32-attribute count cap: the page's maximum is 38 attributes on one element, p99 is
  14, and the maximum attribute VALUE length is 958 bytes against MAX_ATTRIBUTE_LEN = 2048, with
  nothing over 2048. So neither of the two caps I read in keep_attrs explains a `data-mw` drop, and
  the drop comes from a path I have not identified yet. That is the next thing to find, and
  `measure::LOG` in dom.rs already records (tag, attribute name, value length, over-count) for
  every drop.
- The existing inert rule is evidence-based but SUBSTRING-based: it asks whether any supplied sheet
  contains the dropped name anywhere. sheet-0.css mentions `data-mw` only inside
  `content:attr(data-mw-footnote-number)`, a different attribute, so the rule reports "mentioned"
  for an attribute no selector references. A selector-level check (walk the parsed AttrSel names in
  css::Selector::steps) would clear this page where the substring test does not.

So the last blocker is: identify why `data-mw` is dropped at all, then make the mention test
selector-level rather than substring-level. Both are small and neither is a cap value.

## 2026-12-14 06:54: the data-mw drop solved, and the gate's real shape

THE DROP, SETTLED BY THE INSTRUMENT. measure::LOG printed the four drops outright:
("span","data-mw",8620,false), ("sup","data-mw",2205,false), ("span","data-mw",2074,false),
("div","data-mw",3136,false). All four are LENGTH-cap drops, none is a count-cap drop (the
`false` is the over-count flag). So it was hypothesis 3 from the list, not duplicate attributes
and not a name filter. My earlier "max attribute value 958 bytes" measurement was wrong: it came
from a regex that cannot see values containing escaped quotes. Parsed properly, the pinned page's
longest value is 8,611 bytes and a heavier article carries one at 41,126 bytes, both `data-mw` JSON.

CHANGES, all measured:
- MAX_ATTRIBUTE_LEN 2048 -> 64 KiB (above the 41,126-byte value seen; still a cap).
- Document-level attribute BYTES allowance, 1 MiB base + 512 bytes per node, evaluated after parse
  because the node count is only final then. Measured need: 641,227 bytes over 9,839 tags
  (65.2 B/tag) and 1,681,128 over 20,438 (82.3 B/tag), so 512 B/node is 6x to 8x headroom.
- Every dropped attribute name is recorded now, not only data-*.
- Two tests resized, intent unchanged: dropped_data_href_keeps_host_supply_path and
  dropped_href_with_supplied_sheet_is_admitted_under_canonical both built their fixture at 2,052
  bytes to exceed the old 2048 cap. They now use 88,000 bytes, above the new cap, and still pin
  exactly the same host-supply branch.
Suite: 461 passed, 0 failed, 3 ignored. Attribute drops on the pinned page: 0.

THE GATE'S REAL SHAPE. With attributes fixed, the page still reports unsupported, and the reason
counts are:
  CssAtRule 1, CssCondition 94, CssSelector 302, CssSelectorGroup 4, CssDeclaration 1544,
  ExpandedRules 1, ComputedValue 5197
That is about 7,100 refused constructs on one real Wikipedia page. This engine refuses everything
it does not model, by design, and each of those categories is a body of CSS work, not a bug: 5,197
computed-value refusals alone means thousands of declarations outside the modelled subset.

So "the page clears unsupported" is not one fix away. It is either a multi-week modelling effort
across at least five categories, or the gate has to be restated in terms this engine can meet:
unsupported reported honestly, and every number we quote matching Chrome on the parts that ARE
modelled. I am not going to start chewing through 7,000 refusals without that decision.

## 2026-12-14 06:57: three-part gate, measured

PART 1, PER-PROPERTY TABLE. New example `header_props` emits computed values for every element in
the header subtree in document order; the same columns came from Chrome at 489. Aligned on tag
sequence (difflib): 130 element pairs. Our header subtree has 130 elements, Chrome's has 202, so 72
elements are missing from our tree - a structural gap to investigate separately.

Agreement, comparing only values that are directly comparable (Chrome reports USED px for lengths,
so specified Percent/Auto/Em are excluded rather than counted as mismatches):

  property        compared  agree  first mismatch
  display         130       76     idx=4 input ours='inline' chrome='block'
  width           15        15
  height          18        18
  font-size       130       124    idx=4 input ours='16px' chrome='13.3333px'
  color           130       126    idx=4 input ours='rgb(32,33,34)' chrome='rgb(0,0,0)'
  margin-left     128       126    idx=3 div ours='0px' chrome='-12px'
  margin-right    128       126    idx=3 div ours='0px' chrome='-12px'
  margin-top      130       130
  margin-bottom   118       117    idx=95 div ours='0px' chrome='6px'
  min-width       13        9      idx=5 label ours='32px' chrome='44px'
  min-height      15        11     idx=5 label ours='32px' chrome='44px'
  vertical-align  130       126    idx=75 span ours='baseline' chrome='text-bottom'
  flex-grow       130       130
  flex-shrink     130       130
  column-gap      7         7
  total mismatches 81

Named causes: display 54 of the 81, from flex-item blockification (our engine reports the specified
display) plus UA defaults for form controls; font-size 6 and color 4, both the UA default for
`input` (13.3333px, black) which we do not model; min-width/min-height 8, the label computing 32px
where Chrome gives 44px; vertical-align 4, the documented `text-bottom` refusal; margins 4.

PART 2, PIXELS AT 489. Chrome screenshot 489x900 of a 474 CSS px viewport, cropped to the top 80
rows: /downloads/chrome-header-crop.png. Our render via basic-page at 489, RGBA cropped the same
way: /downloads/ours-header-crop.png. They do not resemble each other. Chrome shows the hamburger,
the Wikipedia wordmark with its 25 badge, the tagline, and three icons. Ours shows the "Jump to
content" link at the top, four solid black squares where the masked icons are, the wordmark text
wrapped over three lines, and "Donate"/"Create account" spilling to the right edge. Our page height
is 43,598 against Chrome's 29,335.

PART 3, REFUSAL COUNTS (recorded, not a pass/fail): CssAtRule 1, CssCondition 94, CssSelector 302,
CssSelectorGroup 4, CssDeclaration 1544, ExpandedRules 1, ComputedValue 5197.

The pixel comparison is the honest headline: the header does not render like Chrome's, and no
property table over the modelled subset can substitute for that.

## Run 7 (2026-12-14, ~6:57-7:05)

### Baseline labelling (ordered by parent 6:59)
- The JS-ON capture at viewport 1600 (header 130 elements, tag-identical to our style tree) is a STRUCTURAL CROSS-CHECK ONLY. It is not a render target. It exists to prove our parser reproduces the served DOM; no pixel, height or property comparison may be taken from it.
- The render target is Chrome at 489 wide, clientWidth 474. The intended baseline is Chrome with JavaScript disabled; see the capability note below.

### The missing 72 (closed)
Our style tree's first header has 130 elements; the pinned HTML's first header subtree has exactly 130 with the same tag sequence (zero diff against an independent python parse). Live Chrome at 489 has 202. The extra 72 are one contiguous block under `#vector-appearance`: `div.vector-pinnable-header` with pin/unpin buttons, three `mw-portlet-skin-client-prefs` menus (custom-font-size, limited-width, skin-theme) each with `cdx-radio` inputs/labels/spans, and three `p.skin-client-pref-exclusion-notice`. Every injected `li` carries `mw-list-item-js`. They are built by MediaWiki JavaScript at narrow widths and are absent from the served HTML. Same page, same browser session, viewport 1600 gives 130 and viewport 489 gives 202. Not a parser defect; a known limitation of a non-scripting engine.

### JavaScript-off baseline: not reachable with the current browser surface
`chrome://` and `about:` pages are refused by the cloud browser, and there is no CDP or script-toggle action, so Chrome cannot be put into a JS-off state through it. Consequence recorded, not worked around silently: no JS-off Chrome artifact exists yet.

### Used values from our layout (new instrument)
`tools/cobalt-text-preview/examples/used_props.rs` prints, per header element in document order: computed display, used content width, used margins, content x/y, used height, and box index. It routes around the lost `WidthPass::from_boxes_with_measurer` by using `WidthPass::from_boxes` + `VerticalPass::from_boxes` + `UsedHeightPass::from_boxes`.

Result at 489x900: boxes=14380, widths_unsupported=true, heights_unsupported=true, and of 130 header elements only 9 have a used width and 5 a used height. Those 9: header 441 (Chrome 474), div 441 (Chrome 160), span 1 (1), a 441 (120), div 441 (250), span 1 (1), nav 441 (92), div 441 (52), span 1 (1). Every container reports 441, the header's own content width, so nested blocks are being given the parent's width rather than a flex-resolved width. The header's content_x is 24 against Chrome's 0.

Consequence: the earlier 81-mismatch table is not merely artefact-laden, it is unanswerable at the render width. 121 of 130 header elements have no used width in our layout, so there is nothing to compare. The honest metric is coverage (9/130 resolved), not agreement.

### Pre-declared falsification for the flex work (written before the change, 7:03)
Ordered by parent 7:01. Hypothesis: the width pass stops inside the header because flex containers are not recognised and their children are not blockified, so no flex item ever gets a flex-resolved width.

Test, run immediately after blockification lands, same inputs: `used_props /tmp/wiki 489 900`.
- If used-width coverage of the 130 header elements rises from 9 toward 130, flex was the cause; continue in that direction.
- If it stays at 9, blockification was necessary and not sufficient, and the width pass itself is the target.
Recorded here so the result cannot be reinterpreted after the fact. Baseline for both runs: our layout at 489x900 on the pinned snapshot; Chrome side is "Chrome JS-on at 489, element intersection" whenever a comparison is quoted.

## Run 7c: flex work (7:03-7:08)

### Pre-declared falsification result
`used_props` coverage of the header after blockification alone: 9/130 -> 6/130. By the test written before the change, blockification was necessary and not sufficient and the width pass is the target. Instrumenting the pipeline (real fonts, `KOBO_DUMP_USED=1`) gives 10/126 on the normalised tree, so the conclusion holds on both instruments.

### Changes (all in the box tree / width pass)
1. `Display::InlineFlex` added and parsed. Before this, `display:inline-flex` was an unknown keyword and refused, so the icon buttons' parent was never a flex container at all.
2. Blockification (CSS Display 2.7): a child of a flex container has its inline/inline-block display blockified to block. Verified by test `flex_items_are_blockified_and_inline_flex_is_a_container`.
3. `flex_row_items` ported from the replay tree (`/home/sandbox/cobalt`): relative-positioned containers admitted, nested flex items admitted, percent width/height/basis admitted.
4. Flex items that are relatively positioned are admitted: offsets move the item at paint time and do not change how the container sizes it.
5. Anonymous text runs admitted as flex items (CSS Flexbox wraps them in an anonymous block item).
6. `WidthPass::from_boxes_with_measurer` reconstructed from the replay tree and wired into `paint_basic_page_families` / `paint_basic_page` with the real font faces, so an auto-sized item gets its intrinsic width instead of being refused.
7. `needs_intrinsic` in `flex_targets_units` was `(basis auto && width auto) || min_width auto`; the trailing clause asked for a text measurement for every item with `min-width:auto`, including items whose width is a definite percentage, and that refused the whole header. It is now `basis auto && width auto`. This is a semantic change beyond a port and is the one to review first.

### What still refuses, in order (KOBO_FLEX_LOG)
- container 9 (header): item 10 is a flex container with `width:100%`; after (7) the base size is definite, and the refusal moved to `flex_min_content` for that item.
- `flex_min_content` requires every child to be a Block, statically positioned, content-box, ltr, non-negative px margins, and a px or auto width; a percent width refuses. Wikipedia's header nests percent widths at every level.
- containers 10 and 11 fail inside `intrinsic_width` for auto-width items whose descendants include a percent width.

So the width pass needs a min-content implementation that admits percent widths and nested flex containers. That is the target now.

### Display agreement (Chrome JS-on at 489, element intersection, matched by tag sequence)
121 pairs matched out of 126 ours / 202 Chrome. 48 differing rows, of which 6 are `-` vs `none` and therefore agreement in substance: 42 real differences. 15 are ours `block` against Chrome `list-item` (the documented `list-style:none` approximation), 13 are ours no-box against Chrome `block`, 6 no-box against `flex`, 3 block against `none`, 2 flex against `inline-flex` (outer inline-level not modelled), 2 inline against block, 1 no-box against `inline-flex`.

## Run 7d: mask-image (7:08-7:11) -- NOT fixed

The black rectangles in our crop are still there after the mask work, and got wider: near-black pixels in the top 80 rows went 1200 -> 4560, because blockified icon spans now paint their `background-color` across a wider box.

What was built: `Property::MaskImage`, `Value::MaskImage(bool)`, `Computed::mask_image`, parsing of both `mask-image` and `-webkit-mask-image`, and `Computed::used_background_color` returning None for a masked element (an unloadable mask makes the masked area transparent, CSS Masking 1 s6).

Why it does nothing: the declaration never reaches the property match. Verified twice on the pinned page and in a unit test: for `<span class=icon>` with `.icon{-webkit-mask-image:url(x.svg);background-color:#202122}`, the background applies (0x202122) and `mask_image` stays false. Same with the unprefixed spelling and with an inline `style` attribute. So a gate between the declaration text and `property_from_declaration` drops it while admitting `background-color` from the same rule. That gate is the next thing to find; the plumbing is correct but inert and is annotated as such in the source.

Consequence to keep in view: suppressing the background is the right fallback, but if the icon spans' black fill comes from somewhere other than `background-color` (a border, or a background painted by a different path), suppression alone will not remove the squares even once the flag fires. That has to be checked against a firing flag, not assumed.

Display of the crop after the flex work (attached as /downloads/header-compare-mask.png, ours above Chrome): "Jump to content" first, then the wordmark and tagline text, two wide black rectangles, and the three right-hand links spilling as "Do nat e / Create accou nt / Lo g in". Chrome: hamburger, wordmark with the 25 badge, tagline, three icons. Layout is still far off; the width pass refusing inside flex is why.

## Run 7e: mask gate narrowed (7:11)

With `KOBO_DECL_LOG=1` printing every declaration whose name contains "mask", the pinned page produces 27 of them, including both `-webkit-mask-image` and `mask-image` for `skins.vector.icons` and `ext.readinglists.bookmark.icons`. So the declaration text reaches the property match; the drop is AFTER parsing, in whatever turns the parsed `(Property, Value)` pair into the computed style, or in a whitelist that filters properties between the two. The next probe belongs there, not in the CSS scanner.

Also landed this run, measured, no effect: `flex_min_content` now treats a percent child width as auto (an unresolvable percentage in an intrinsic size is auto per CSS Sizing). Newly admitted containers: zero. Coverage stayed 10/126 and the same three header containers refuse at the same places, so the percent chain was not the binding constraint for them.

Fixture to reinstate the mask test from (it failed, which is how the gate was located):
`.icon{-webkit-mask-image:url(x.svg);background-color:#202122}` on `<span class=icon>`: background applies as 0x202122, `mask_image` stays false. Same with `mask-image` and with an inline `style` attribute.

## Run 7f: guard set made single-source, position relaxed (7:13-7:14)

`MinContentGuard` and `min_content_guard()` now live in `box_tree` as the one guard set for a child of a flex item's min-content contribution, each variant carrying a stable reason name (`child-kind-not-block`, `child-position-not-in-flow`, `child-box-sizing-border-box`, `child-direction-rtl`, `child-margin-negative-or-auto`, `child-width-unresolvable`). `flex_min_content` calls it, and `flex_probe.rs` now calls the same function, so the probe cannot drift from the engine. `KOBO_FLEX_LOG` prints the refusal with parent and child.

Position relaxation (Static | Relative admitted for children), metric: newly admitted containers ZERO. Coverage stayed 10/126. The refusal moved from position to kind.

What blocks now, from the probe: `child-kind-not-block` on nested flex containers (item 11 and 104 under the header, item 112 under container 104, item 113 under the nav) and on anonymous text runs (`#text` under the icon anchors). Kind is the binding precondition, not position and not box-sizing.

Box-sizing was NOT relaxed. It was staged with its arithmetic (border-box contribution subtracts padding+border so the outer sum does not double-count) but not enabled, because the guard order the parent set is position then box-sizing and the measurement says neither is reached until kind is dealt with. Enable it with the subtraction and a test when kind is admitted.

## Run 7g: min-content chain walked to the end (7:15-7:18)

Each relaxation was made with its arithmetic, not as a permission change:

- kind: a nested flex container contributes the SUM of its items (row direction, `flex_row_min_content`); a text run contributes its widest unbreakable segment measured with the real faces (`text_min_content`); an inline box contributes the widest piece inside it, which is the existing max-over-children walk. Tables and replaced content still refuse.
- position: an out-of-flow child is SKIPPED and contributes zero (CSS 2.1 10.3.7, Flexbox 9.2.3). It is not admitted as if in flow.
- margin: auto contributes zero, px contributes its signed value, only a percentage margin refuses.
- box-sizing: border-box subtracts padding+border from the specified width so the outer sum adds them back exactly once.

Tests pin the two arithmetic cases where a wrong answer would look plausible: `border_box_child_contributes_its_specified_width_not_width_plus_padding` (100 vs the wrong 120) and `text_run_contributes_its_widest_unbreakable_segment` (14 for "ab cd" at 7 units per glyph, and None without a measurer).

Result: `KOBO_FLEX_LOG` now shows ZERO min-content refusals on the pinned page. The walk completes. Used-width coverage is still 10/126, because the binding refusal has moved one level up: `flex_targets_units` refuses at `intrinsic-width` for auto-width items in header containers 11, 94, 100, 164, 425, 426 and 438. `intrinsic_width` has its own silent guard set (it refuses a Block whose width is not auto, and kinds it does not model) and reports nothing. Making that guard set self-describing and single-source, the way `min_content_guard` now is, is the next step.

## Run 7h: WIDTHS MOVED (7:19-7:22)

Coverage 10/126 -> 81/126. The change that did it was in `intrinsic_width`: a percent width is treated as auto (unresolvable percentages behave as auto in intrinsic sizing, the same rule already applied in `flex_min_content`), instead of refusing the whole chain. Before that, every auto-width item whose descendants contained `width:100%` refused.

Agreement, and it is poor: Chrome JS-on at 489, element intersection, tag-sequence matched, 121 pairs. 81 elements have a used width on both sides; 4 of 81 agree within 1px. The failures are systematic, not scattered: a whole subtree reports 6px where Chrome reports 109.703px, the header reports 441 against 474, and its first child 441 against 160. So widths are now produced, and mostly wrong. Admitted is not correct, exactly as warned.

Crop (/downloads/header-compare-final.png, ours above Chrome): the two wide black bars are now two small squares, "Donate" and "Create account" are visible instead of spilling letter by letter, and the wordmark has collapsed into a narrow stacked column ("Wikipedia / The / Free / Encyclopedia") because its container is being given a width far too small. Near-black pixels in the top 80 rows: 4560 -> 1154 (baseline before blockification was 1200).

Page height 43,600 (not a tracked metric; recorded only because the render changed).

Next: the 6-vs-109.703 pattern. Six pixels is what an empty flex item contributes, so the likeliest cause is that the intrinsic max-content of those items measures nothing - a text run whose advance lookup returns None, or a subtree that yields 0. That is the next thing to instrument, and the shape of the bug (too small, not refused) is the one to be most suspicious of.

Follow-up datum for the 6px pattern (no fix attempted): 48 of the 126 header elements report a used width of 6 or less, and they form a contiguous run from index 7 downward through the menu's divs, uls, lis and anchors. A constant 6 across that many different boxes looks like padding/border edges on a zero content width rather than 48 independent measurements, so the first question next run is which item's max-content is zero and why: whether the text run's advance lookup returns None (refused, so the item should refuse, not be 6), returns 0, or the run is not present in the box tree at all.

## Run 8a: the 6px is not a flex bug -- it is the unloaded images (8:36-8:40)

Chain of measurement:
- `KOBO_DUMP_USED` on the pinned page: element 7 (a div) has 18 text runs and 160 characters in its subtree, and a used width of 6 at x=39. So it is not empty; its width was resolved far too small.
- `KOBO_FLEX_LOG` now prints each container's content width, available width and item targets: container 9 (header) 489 -> [441]; container 11 441 -> [38, 180]; container 14 36 -> [10, 32, 32]; then a run of containers each with content_width 6. The collapse propagates down the chain.
- `FLEXBASE` for container 11: item 12 base=38 min=22 intrinsic=(22,38); item 84 base=180 min=93 intrinsic=(93,180). Chrome gives the wordmark side 160 and the personal-tools side ~121.

Why the bases are small: the header's wordmark, tagline and logo icon are `<img>` elements (`mw-logo-wordmark` with `style="width: 8.75em"` = 140px, `mw-logo-tagline` width=140, `mw-logo-icon` 50x50). The box tree contains NO img boxes for them, because `image_intrinsic` requires a data-URI source and these are http(s). The fallback is the alt text, which is why our render shows the literal words "Wikipedia / The Free / Encyclopedia" where Chrome shows the logo.

So the 6px family is the un-fetched image, not a zero-width text measurement and not the flex resolver. The durable "absence as a value" change is still right in principle, but it would not have moved this: the absence here is an image we never load, and the missing arithmetic is space reservation.

Proposed fix, not yet written: when an `<img>` has no data URI but its box is knowable (attribute width/height, or a CSS width on the element), build an Image box with those dimensions and the sentinel fill, exactly as the offline harness already does for data-URI images. The wordmark and tagline both carry explicit dimensions, so both would reserve their space.

Design note for whoever picks this up: the alt-text fallback is a deliberate contract, not an oversight. `ImageFacts::src_external` keeps the authored src and `external_dims` is documented as "the only way an external source becomes an image box"; `image_intrinsic` returns None for an external image until the host has fetched and sized the bytes. So reserving space from attribute or CSS dimensions alone would change a documented contract, and an image that fails to load is supposed to show its alt text rather than an empty box. The decision to change it belongs to the parent, which is why it is recorded here and not implemented. On this device the difference matters more than on a desktop: with no network at all, every image is in that fallback state, so the header's 160px wordmark is a text run of eight characters.

## Run 8b: image reservation approved, NOT implemented (8:39-8:45)

Approved with conditions (knowable dimensions only; HTML default 300x150 when neither; sentinel must read as a placeholder; a count of images reserved without loading must travel with the render; tests for attribute dims, CSS dims including the 8.75em wordmark, the default, and alt text not laid out inside the box; full suite plus corpus; census baseline stays unrefreshed).

What blocks it from being a small change, found before starting: the existing Image box geometry does not use the element's CSS width at all. In `BoxTree::from_style` an Image box becomes a block with `padding_top` = intrinsic height scaled to a hard-coded 800px content width (capped at 4096), a sentinel background and the alt text as the pre-blit paint. That is the marker-div shape the offline harness expects, and it is why a data-URI image today renders as a full-width block of the right aspect ratio. Reusing it for a 140px wordmark would reserve the wrong space, and changing it changes every page that has a data-URI image, which is why it needs its own window and the corpus run.

Plan for that window, in order:
1. `reserved_dims(facts, style)`: attribute width+height, else CSS width+height as used lengths (the wordmark's `width:8.75em` must resolve through the element's own font-size), else the replaced-element default 300x150.
2. Image boxes carry the reserved size explicitly instead of the 800px scaling, and the painter uses it; data-URI images keep their intrinsic size, so the corpus should be unchanged except where an external image previously fell back to alt text.
3. `stats.approx("image-space-reserved-unloaded")` so the render reports the count; the sentinel stays `image_sentinel(idx)` so a placeholder cannot read as content.
4. Tests as listed above, then the full suite and the corpus.

## Run 8c: image reservation landed (8:40-8:43)

Contradiction settled before coding, as asked: data-URI images keep the marker-div shape exactly as today (padding_top scaled to the hard-coded 800px content width), and ONLY an external image with no host-fetched dims gets reserved dimensions. So the corpus is unchanged by construction for data-URI images, which is the claim that can be defended. The harness contract is unchanged for those; a reserved image is a new shape it has not seen.

Implemented: `reserved_dims` (attribute width+height, else CSS width+height as used px, else the replaced default 300x150), `image_is_reserved`, an Image box for an unfetched external image instead of the alt-text fallback, `BoxTree::reserved_images` counting them, and `intrinsic_width` returning an Image box's own size so the reservation reaches layout.

Measured on the pinned page: the em chain resolves correctly, `mw-logo-wordmark` style width/height come out Px(140)/Px(22) and the tagline Px(140)/Px(11) from `8.75em`/`1.375em`/`0.6875em` at 16px. Coverage 81/126 -> 83/126. Container 11's second item base went 180 -> 160 with min 140, i.e. the image widths now reach the flex bases. The first item is still 38, so the wordmark side has not moved yet and is the next thing to look at.

Near-black in the top 120 rows is 12,308, but that number is no longer comparable: it is now dominated by the reserved placeholders themselves (140x22 and 140x11 sentinel rectangles). The near-black count must be read beside the reserved-image count from here on, which is exactly why the count has to travel with the render.

Not done yet: the four tests the parent listed, and the reserved-image count is exposed on the box tree but not yet printed in the render's census output.

## Run 8d: reservation corrected, tests, new metric (8:44-8:47)

Three defects from the parent's review, all fixed:
1. Alt text is no longer laid out for a reserved box. The alt child is only added when the box carries real bytes, so a placeholder and the fallback it replaced cannot both occupy the layout.
2. Height provenance: the reserved height is the only height. The reserved box gets `style.width = Px(w)` and `padding_top = Px(h)`; it no longer sets `style.height` as well, which was reserving twice.
3. Sentinel: a reserved placeholder is light grey (0xd0d0d0) with a 1px solid 0x808080 border, not the near-black sentinel. The sentinel colour stays for data-URI images, whose bytes the offline harness blits, so the harness contract is untouched.

Height provenance stated plainly, as asked: for the wordmark the height comes from the element's own `height: 1.375em`, resolved through its font-size to 22px. Where an image has a width but no height and no ratio, the height is the 300x150 replaced-element default, and that is a default, not a measurement: it is recorded here so nobody reads it as one. Reading image header bytes for real dimensions would be the honest answer and is a host-fetch question, which is with the parent as part of the image-loading decision.

Metric: the near-black pixel count is retired. `pdiff.py` (in /downloads) compares our header crop against Chrome's, excludes the placeholder rectangles (exact reserved fill, dilated 2px) and reports mean absolute difference, the fraction of pixels over 32, and how many pixels were excluded. First reading, top 80 rows: compared 32,020, excluded 7,100, mean_abs_diff 18.08, fraction_over_32 0.104. It is always quoted beside the render's `reserved_images` count (20 for the whole page on the pinned snapshot).

Tests added (engine suite 467/0/3): `external_images_reserve_space_from_knowable_dimensions_only` covers attribute dimensions, the em case through `parse_basic_style_tree` (em widths are an extended-CSS length, so the default entry refuses them and the test would have been testing the wrong entry), and the 300x150 default; `reserved_image_does_not_lay_out_its_alt_text` pins the alt-text rule. Preview crate tests: 32 passed.

## Run 8e: reserved rects verified against Chrome, hidden-element family opened (8:47)

Chrome at 489, header imgs, getBoundingClientRect plus computed style: `mw-logo-wordmark` 140x22 at font-size 16px, `mw-logo-tagline` 140x11, `mw-logo-icon` rect 0x0 with computed width/height 50px. Our reservations match the first two exactly, so the em resolves through the element's own computed font-size and there is no 27 percent error; the 110px the parent measured off the crop is the ink inside a 140px box (the SVG has padding around the glyphs).

Real mismatch found: Chrome gives the icon a 0x0 rect (not laid out) while we reserve 50x50. Together with "Jump to content", which we paint and Chrome does not, that is a family: elements that should occupy or paint no space which do.

Next window, ordered by the parent: enumerate every header element where Chrome reports a 0x0 rect or paints nothing while we reserve or paint, classify by mechanism (display:none, visibility:hidden, clip/overflow hiding, off-screen absolute), fix by mechanism, and keep the classification table here so the next page does not rediscover it. Establish what box 12 is in the same pass: its 38 has a different cause and its subtree contains no image (both image boxes hang off 11 > 84 > 87).

## Run 9a: hidden-element mechanisms (10:36-10:38)

Chrome census of the header subtree at 489: 18 elements `display:none`, 132 `visibility:hidden`, 22 with a 0x0 rect (all inside a display:none parent).

Correction to my own earlier claim: `mw-logo-icon` is `display:none` in Chrome and we do NOT reserve it. The header has three img elements and we build two Image boxes (wordmark, tagline); the icon is dropped by the display:none check before the image branch. So that row was never a mismatch and I said it was.

The real defect in the family is the skip link. `.mw-jump-link:not(:focus)` is the rule that hides it (`clip:rect(1px,1px,1px,1px); width:1px; height:1px; overflow:hidden`). The engine supports `:not(:focus)` but only when the caller asserts a focus guarantee; the preview passed `focus: None`, so the focus family failed closed at enrollment, the rule never applied, and the link painted at full size. Fixed by asserting `FocusState::UnfocusedInitial` in the static capture, which its documented contract allows here: no fragment, fresh profile, no input, no script, and the page carries no `autofocus` (checked: zero occurrences).

Mechanism table, reusable for the next page:
- display:none from CSS: honoured when the rule enrolls; the icon is dropped correctly. No defect.
- focus-family selector enrollment: `:not(:focus)` failed closed without a focus guarantee, so the element it hides painted. Fixed here.
- visibility:hidden: 132 elements in the header, and the painter records only 4 `visibility-hidden` skips. Unverified whether the other 128 are inside display:none subtrees or are genuinely painting. Next thing to check in this family.
- clip / overflow-only hiding: unmodelled. The skip link was caught by its 1px width instead; an element hidden ONLY by `clip` would still paint.

Result: "Jump to content" is gone from the render. pdiff over the top 80 rows: compared 29,180, excluded 9,940 placeholder pixels, mean_abs_diff 18.08 -> 13.16, fraction_over_32 0.104 -> 0.081. reserved_images 20. Suites: engine 467/0/3, preview 32.

## Run 9b: mask-image fixed, and the reason it was inert (10:39-10:41)

Root cause: `Computed::cascade` does not iterate the declarations. It iterates a FIXED property list (Display ... BackgroundColor, MaskImage, Padding*, then `Property::DECOR`) and picks the winning declaration per property. `Property::MaskImage` was not in that list, so the declaration was parsed, reached the property match, produced `Value::MaskImage(true)`, and was then silently ignored. Adding it to the list needed a matching fallback arm (`Value::MaskImage(false)`) in both wide-keyword maps, without which the float-kernel tests panicked on `unreachable!("resolved property value has a wrong type")`.

That is the general lesson for this file: a property can be parsed and still be dropped by the cascade list, and the only symptom is a value that never arrives.

Effect: the four black squares are gone from the header. Icons that are mask-only now paint nothing, which is the honest state - Chrome shows glyphs from an SVG we cannot fetch or rasterise, and an empty box is a better answer than a black slab. pdiff over the top 80 rows: compared 29,180, excluded 9,940, mean_abs_diff 13.16 -> 7.64, fraction_over_32 0.081 -> 0.058. reserved_images 20.

Tests: `mask_image_declaration_reaches_the_computed_style` pins the cascade path (it failed before the fix, which is how the fixed-list behaviour was found). Engine suite 468/0/3.

## Run 9c: cascade property sweep (10:41)

Enumerated all 70 `Property` variants and diffed them against the cascade's explicit list plus `Property::DECOR`:
- 18 variants are not in the explicit list: the 12 border longhands and the 6 background ones. All 18 are exactly `Property::DECOR`, which the cascade chains in, so they arrive.
- `Property::MaskImage` was the only variant that was neither in the explicit list nor in DECOR. It is now in the list.

So the answer to the sweep is: mask-image was the only silently dropped property, and the class is closed for now. The durable guard (a `CASCADED` const the cascade iterates, plus a test pinning `CASCADED.len() + DECOR.len()` against the variant count so a new variant cannot be added unwired) is not written yet; it is the first thing next window.

## Run 9d: visibility gap closed, CASCADED guard landed (10:42)

CASCADED: the cascade's inline property array is now `Computed::CASCADED: [Property; 52]`, iterated with `.chain(Property::DECOR)` (18), and `every_property_is_cascaded_or_decor` pins 52 + 18 = 70 against the variant count and checks for duplicates. A new Property variant added without wiring now fails a test instead of being silently dropped.

Visibility gap: Chrome has 141 elements in the header subtree computing `visibility:hidden`, and ZERO of them have a `display:none` ancestor. The three hidden subtree roots are all `div.vector-dropdown-content` (indices 8, 92, 186); the rest are their descendants. Our painter records a `visibility-hidden` skip per hidden SUBTREE ROOT, not per element ("layout runs and flow space is kept, but the subtree emits no paint commands"), and it records 4. So 141 against 4 is the expected shape of a per-root counter, not a defect: 3 roots plus one hidden element outside them.

That closes the hidden-element family with two real fixes (focus-family enrollment, mask-image) and two things explained rather than fixed (display:none ordering was already right; visibility counting is per root).

## Run 10a: pdiff classified by region (10:43)

Heatmap (`pdiff_regions.py`, which also prints mean diff per 10-row band) and Chrome rects at 489.

Chrome's header row at 489: menu button 12,11 44x44; wordmark 64,14 140x22; tagline 64,41 140x11; search 200,11 158x44; `#p-personal` 310,71 121x96; and `#pt-sitesupport-2 a`, `#pt-createaccount-2 a`, `#pt-login-2 a` all 0x0, i.e. not laid out.

Every differing region, classified:
- MASK GLYPHS: the hamburger, the search magnifier, the bookmark and the avatar. Chrome paints glyphs from SVGs we neither fetch nor rasterise, so we paint nothing. Four regions.
- IMAGES: the wordmark and tagline placeholders (140x22 and 140x11), excluded from the pdiff by construction.
- NEITHER, and therefore the real remaining layout work, two regions:
  1. Our logo placeholder sits at x=43; Chrome's wordmark sits at x=64. A 21px horizontal offset in the header-start cluster.
  2. We paint "Donate", "Create account" and "Log in" in the header row, where Chrome lays all three out at 0x0 because they sit inside a hidden dropdown (`.vector-dropdown .vector-dropdown-content{...visibility:hidden}`). So this is either our cascade not applying that rule to this element or our painter not skipping the subtree; it is the largest red region in the heatmap and it is not an image or a glyph.

Band means, placeholders excluded: rows 0-10 0.51, 10-20 4.31, 20-30 17.84, 30-40 22.35, 40-50 13.72, 50-60 4.57, 60-70 0.13, 70-80 0.13. By column third: 4.03, 6.33, 10.06.

## Run 10b: the "neither" region identified -- overflow clipping, not layout (10:43)

Chrome's `#pt-sitesupport-2 a`, `#pt-createaccount-2 a` and `#pt-login-2 a` are 0x0 not because of visibility but because their container `.vector-dropdown-content` is `height:0; overflow:hidden auto`. The links are laid out inside a zero-height clipped box, so Chrome paints nothing and reports a 0x0 rect. Our engine does not clip, so those three anchors paint in the header row. That is the "clip or overflow-only hiding" mechanism flagged as unmodelled two reports ago, now with a concrete instance on this page.

Our style tree is not missing the visibility: 69 header elements carry `positioned.hidden` (15 a, 16 div, 15 li, 20 span, 3 ul), so the visibility mechanism works. The defect is the separate one.

Proposed fix, not written: in the painter, a box with `overflow:hidden` and zero used height (or width) paints no descendants, counted as `overflow-clipped-empty`. That is a bounded rule and it is the same shape as the visibility skip, one line of state and one counter.

So the classification is now: 4 mask glyphs, 2 image placeholders, and ONE remaining layout difference, which is overflow clipping rather than geometry. The 21px x offset of the logo cluster is a consequence of the same header-start layout and should be re-measured after the clipping fix rather than chased separately.

## Run 10c: the dropdown links -- root cause is a media query, not clipping (10:46)

Chrome's own matching-rule dump for `#pt-sitesupport-2` gives one rule that sets its display:

  @screen and (max-width: calc(639px)) .vector-user-links-main .after-portlet-user-page,
                                       .vector-user-links-main .vector-menu-item--collapsible { display:none }

So the three links are `display:none` at 489 because of a media query whose condition uses `calc(639px)`. Not clipping: the ancestors have height 0 but `overflow:visible`, and the li itself is display:none. The earlier height:0 + overflow:hidden reading was the dropdown contents, a different container that we already hide correctly (three ZEROBOX elements with height Px(0), overflow hidden, hidden true).

Landed: `media_query` now unwraps `calc(...)` around a plain length, so `max-width: calc(639px)` parses. An inner expression with an operator still refuses, which is the safe direction for a media query.

Not yet effective: pdiff is unchanged at 7.64 and the three links still paint. So either the block is still being dropped for another reason (the selector group, or the `screen and` prefix) or the rule applies and the links come from a different node. Next measurement: the media-block refusal counts and whether a selector group with two descendant selectors enrolls.

## The render status contract (policy, 11:31)

A page's render is one of three states. This replaces the single `unsupported` boolean, which could not
express the difference we kept needing and which was re-litigated four times in one morning.

- **COMPLETE**: no refusals recorded.
- **APPROXIMATE**: we saw the whole document, and our modelling fell short somewhere. The page renders and
  the painter draws it, and every category is counted, so the degree of approximation is visible and
  attributable. Membership: unmodelled properties and values, unsupported selectors and selector groups,
  dropped attributes (including budget drops), exhausted match-work budget, and the resource caps
  (attribute bytes, custom-property map bytes, sheet aggregate).
- **INCOMPLETE**: we never saw the whole input. The painter refuses, exactly as it does today on
  `truncated`. Membership: input bytes over `Limits::max_input_bytes`, DOM node cap, and a decode that
  could not be verified.

The line between the last two is about the input, not about us. INCOMPLETE says we do not have the
document. APPROXIMATE says we have it and our rendering of it is imperfect. A dropped class changes the
cascade exactly as an unsupported selector does, and if that is a refusal then every real page is a
refusal, which is the 7,100-refusal problem again.

Migration, in this order, one step per commit:

1. `RenderStatus` enum with the three states, and `StyleTree::status()` derived from the recorded reasons
   plus the input-truncation fact. `unsupported` becomes a derived read: `status() == INCOMPLETE` where the
   painter refuses, so the painter's refusal contract does not change in this step.
2. Move each reason to its state explicitly, in one table, so a new reason cannot be added without
   choosing a state: the same shape as `Computed::CASCADED`.
3. Rewrite the tests that pin a refusal for an APPROXIMATE reason as an APPROXIMATE assertion with its
   count. The four match-work tests and the attribute-loss family are the first of these.
4. Only then: the decoded data-URI sheet limit with its own reason code, the derived flag, and the
   Display axis split.

## Migration status (11:53)

The three-state contract is in (28ce90d, 87ae720) and the test migration is in progress. Baseline before the contract
change was 46 integration failures; removing `truncated` from the sixteen modelling sites exposed 40 more that were
pinning the old claim (80). Since then: 64 after the `*_external.rs` family, 61 after the attribute-loss family, 56
after the inert-count split, 53 after the compound assertions in the external family. All counts from complete runs
of `cargo test -p kobo-web-document`.

Remaining: 43 migrations of the same shape and 10 real questions (flex_basis_proto, flex_nested_basic, flex_row_proto,
flex_shrink_proto led by the inline-flex sizing that needs the Display axis split; overflow_axes and
overflow_hidden_bfc on the two-value overflow shorthand; prefilter_ext, css_paint_bridge, css_text_page,
list_style_none, pseudo_after, source_facts unopened).

## A safety mechanism behind a flag that is off (12:47)

`dom::measure::EXEMPT_CAP`, `SHEET_HREF_CAP` and the resource-attribute budget all default to zero, so in
production the exempt-retention path never ran and `retained_inline_sheet_href_bytes` was always zero. Fifteen
tests asserted that machinery with the globals switched on in the test, which is why it looked alive. The only
reason we found it is that those tests kept failing once the attribute cap moved.

Two consequences now fixed: a `link[href^=data:text/css]` is exempt from the attribute-length cap unconditionally,
so a data-URI stylesheet is judged by `data_stylesheet::MAX_DATA_SHEET_BYTES` (64 KiB decoded) rather than dying at
the attribute cap first; and both `EncodedBudget` and `DecodedBudget` report `RefusalReason::DataSheetBytes`,
because they are the same limit checked on the two sides of base64 expansion.

The general rule: a limit that cannot be reached reads as protection and is decoration, and a mechanism whose only
exercisers are tests that switch it on is indistinguishable from no mechanism.

## 2026-12-14 14:45: a reason code is part of the contract (the audit that lied)

The ext-selectors UA-replacement audit asks a question about ELEMENT DEFAULTS: for a fixed list of
tags whose UA defaults this engine does not model, it refuses the page. It was writing that answer
into `RefusalReason::CssDeclaration`, a field named after declarations, so every page containing an
`img`, `pre`, `table`, `sup`, `tr`... reported a CSS declaration problem while no declaration was
involved and no author CSS could have satisfied it. A one-element page (`<q>`) with no stylesheet
refused with `CssDeclaration = 1`.

Measured on the pinned wiki page, basic entry: `CssDeclaration` 1399 -> 773, with the other 626 now
`UnmodelledElementDefault`, tallied by element: sup 324, tr 70, td 59, th 52, img 29, pre 29,
button 17, table 13, tbody 13, input 12, q 5, video 2, caption 1. The plain entry (ext_selectors
false) is unchanged at 348 and 0, because the audit only runs on the ext path.

The general lesson: a reason code is part of the contract, and a wrong one is worse than a missing
one because it reads as an answer. If a check is answering a question about one thing, its reason has
to be named after that thing, and it should carry the detail that makes the number actionable - here
the element name, so the coverage workstream gets a sorted priority list instead of a total.
