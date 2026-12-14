# Resume here

HEAD `0d2ee63`, tree clean, library package 1519 passed / 11 failed (`cargo test --locked -p kobo-web-document --no-fail-fast`).
Gate: per-property agreement with Chrome at 489px, measured, never asserted. Numbers are test counts unless the line says render.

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
2. **The flex ten and the Display axis split** (outer/inner; shrink-to-fit =
   `min(max(min-content, available), max-content)`). The 11 remaining failures are exactly this group.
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

## Environment

- Working tree `/home/sandbox/base`; replay reference `/home/sandbox/cobalt`; pinned page `/downloads/pinned-wiki/`.
- `cargo` needs `PATH=/home/sandbox/.cargo/bin:$PATH CARGO_HOME=/home/sandbox/.cargo RUSTUP_HOME=/home/sandbox/.rustup`.
- Patch for the parent: `git diff $(git rev-list --max-parents=0 HEAD) HEAD > /downloads/cobalt-minimal-base.patch`, refresh and quote the sha256 each commit.
- Dumps that named root causes outright: `KOBO_DUMP_USED`, `KOBO_DUMP_MATCH`, `KOBO_DUMP_MEDIA`, `KOBO_DUMP_VAR`.
