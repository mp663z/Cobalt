# HN shorthand boundary before transparent-layer handling

Single-layer shorthand parser imported in649f3a6a/71c48a6d. Real HN HTML/CSS
and triangle.svg fetched from https://news.ycombinator.com/ and inspected through
actual app Page path and resource-backed host PageMode path. Both still lack vote
arrows; host reports background_bitmaps=0. HN uses two layers: a URL plus a fully
transparent gradient. Single-layer parser correctly refuses that unsupported
value. This is negative evidence, not HN success. CSS lane owns next parsing step.

Pinned explicit opt-level=z ARM6,115,892 bytes, +3,072 over the matching500fefec
local6,112,820 baseline. Parent's independent build baseline differs, do not mix.
10 background integration tests pass; browser314 pass/9ignored/3long split tests
unchanged since prior passing checkpoint. New ignored dump probe is reproducible
with KOBO_DUMP_DIR containing page.html/sheet-0.css/triangle.svg and KOBO_DUMP_OUT.
