# Corpus sources

Real pages, fetched once and shrunk with `minimize.py`. The shrinking keeps
what the browser reads; before these were committed, each shrunk page was
checked to give the same title, warnings, visible text and link list as the
page it came from.

All were fetched on 2026-09-25 (UTC) with plain `curl -L`, HTTP 200, no
cookies.

| File | Fetched from | Licence of the content |
| --- | --- | --- |
| `wikipedia-e-reader.html` | https://en.wikipedia.org/wiki/E-reader | CC BY-SA 4.0, Wikipedia contributors |
| `wikipedia-search.html` | https://en.wikipedia.org/w/index.php?search=e-ink+display&fulltext=1&ns0=1 | CC BY-SA 4.0, Wikipedia contributors |
| `rust-book-installation.html` | https://doc.rust-lang.org/book/ch01-01-installation.html | MIT or Apache 2.0, The Rust Project |
| `rust-std-option.html` | https://doc.rust-lang.org/std/option/index.html | MIT or Apache 2.0, The Rust Project |
| `rust-blog-post.html` | https://blog.rust-lang.org/2025/02/20/Rust-1.85.0/ | MIT or Apache 2.0, The Rust Project |
| `python-tutorial-intro.html` | https://docs.python.org/3/tutorial/introduction.html | PSF License 2, Python Software Foundation |

Two bad pages are made from these, not fetched:

- `cut-short.html`: the Wikipedia article cut off inside a link's start tag,
  a little under 60 KB in, as a dropped connection leaves it.
- `windows-1252.html`: the Python tutorial page re-encoded as Windows-1252,
  its charset declaration changed to match.

Hacker News was fetched too but is not included: its content has no licence
that allows copying it here.

## Authored pages

Three pages here were written for this corpus rather than fetched. Each one
freezes a shape that the fetched pages did not exercise, and each was checked
against Chrome 160 rendering the same bytes at 800px with scripts and network
off before its expected reading was blessed.

- `narrow-box-overwide-word.html`: a 40px box holding one word wider than the
  box, a 60px box holding two words, and a 60px box holding one. Chrome paints
  the overwide word on a single line that overflows the box (137px of ink in a
  40px box) and breaks the two-word box at the space. Our breaker used to split
  the overwide word across four lines; this page makes that a red corpus.
- `skip-link-idiom.html`: a skip link hidden by `:not(:focus)`, the way
  Wikipedia hides "Jump to content". Chrome paints two paragraphs and no link.
  A cascade that cannot resolve the state pseudo paints the link and this page
  goes red.
- `narrow-table-cell-long-token.html`: a fixed-layout table whose 60px key cell
  sits next to a cell holding a 45-character token. Chrome keeps each row at one
  line with the token overflowing its cell; the table does not grow and the rows
  do not gain lines.
