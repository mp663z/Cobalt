# Recovery note: this tree is a transcript replay, NOT the original history

The Cobalt browser lane's local commits were lost when the worker that made them
expired on 2026-12-14 05:20. Nothing was pushed: the fork's `agent/browser-basic`
head is still `60a3367f`, and commits `1af3297`, `5911ac6`, `0da23ed`, `e760d0f`
do not exist on any remote. The four patch files the worker left in /downloads
(g25-baseline, g26, g27-notes, g28-handoff) went with that box and were never
attached to any message.

This tree was rebuilt by replaying the worker's own bash commands from its
transcript (641 workspace commands, in order) on top of `60a3367f`.

## Status: content present, tree hashes do not match, does not compile

Replay produced 28 commits. Recorded trees versus replay trees:

| checkpoint | recorded tree | replay tree |
| --- | --- | --- |
| `1af3297` (1/64 ruler) | `08d099e7` | `027380d4` |
| `5911ac6` (calc/rem) | `c9464a93` | `77c683c3` (committed last, wrong position) |
| `0da23ed` (docs) | `2e04862` | `4b0ebe93` |
| `e760d0f` (handoff docs) | `e02af3ce` | `7dd64a3d` |

`cargo build --example nav_probe` fails with 9 errors, all from edits that the
replay applied more than once:

- `box_tree.rs`: `table_cell_spacing` field declared twice (and initialised twice
  in three struct literals).
- `basic_page.rs`: `fn natural_strut` defined twice; `pending_lead` referenced
  but not declared.
- `computed_style.rs`: stray `font_size_centipx: None,` / `font_size_rounded:
  false,` pairs inserted inside `assert_eq!` calls and after a `for` loop.

Cause: a replay chunk was killed at its time limit and the in-flight command was
re-run, so insertion-style edits landed twice. A second, filtered replay of only
the 43 obviously file-mutating commands was tried and was too narrow: it produced
3 commits and missed the code work entirely.

## What is on disk

- `/downloads/cobalt-replay-reconstruction.patch`: full diff from `60a3367f` to
  this tree, including the calc/rem change and `nav_probe.rs`. This file, not the
  git history, is the artifact.
- `tools/cobalt-text-preview/examples/nav_probe.rs` is present (9,276 bytes).

## Recommended next step

Do not chase byte-identity further. Either (a) remove the duplicated blocks in the
three files above until it compiles, then treat the result as a labelled
reconstruction and verify it by behaviour (both suites, census, and nav_probe
giving 104 at 489 on the personal-tools header), or (b) start again from
`60a3367f` and redo the fixes from the transcript's commit messages, which name
each change precisely.
