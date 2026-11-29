# Internet Archive native adapter and downloads

Official API-native search and item pages, not execution of Archive's JavaScript UI.
Actual app simulator evidence in this folder: search, item, confirmation, saved and
Cobalt reader. Original Archive URLs remain in address/history. Metadata escapes
all untrusted text; private, LCP and encrypted EPUB names are not offered.

Live proof: https://archive.org/details/aliceinblunderla28069gut downloaded the
687,817-byte pg28069-images.epub, saved it, explicitly opened it and rendered prose
plus the cover (128 reader pages). This uses the simulator's private shelf. Runtime
visible root routing is compile/test checked, not executed on device. Default
visible root is /mnt/onboard/Downloads/Cobalt, configurable through
/mnt/onboard/.adds/cobalt/downloads-root. Private page cache and cjk.ttf stay private.
Runtime directory quotas are per directory, not combined across visible/private.

32 MiB transfer/readback cap; advisory reserve before bytes, 256 KiB chunks,
progress only after write acknowledgement, atomic last-chunk publication, remove
acknowledgement on cancellation, explicit reader opening and saved-file listing.
Known 30,238,894-byte prideprejudice00aust.epub is admitted but its live transfer is
not qualified: one run failed Unreachable, another exceeded a 60-second route wait
after over 5 MiB. No claim of successful large-file completion or device RSS.

Browser tests: 303 passed + three separately run long tests passed = 306 passed,
8 ignored. The three split tests are library fit, painted touch at every zoom,
and painted history buttons. Logs included. Standard ARM 6,716,420 bytes exceeds
old limit; opt-level=z 5,823,404 bytes fits, global profile unchanged. See BUDGETS.

Optional CJK shelf path also passes in the actual app simulator with direct font
file loading disabled via a deliberately nonexistent path. Private shelf cjk.ttf
is read in chunks; inspected Japanese/Chinese glyphs, Latin and headphones render.
Evidence optional-cjk.png/json and cjk-shelf-result.json. The reproduction script
uses the separately distributed optional font under /tmp/font-budget, not an
embedded font. Device provisioning/execution remains unverified.
