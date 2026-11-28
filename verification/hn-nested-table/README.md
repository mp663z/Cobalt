# Hacker News table integration

Verified source b81698ff. Own gates: webdoc 1458 passed, 18 ignored across 153 groups; browser 293 passed, 8 ignored, 301 inventory; table grid 34 passed. Standalone fuzz all-bin locked build passed. Thirteen frozen corpus censuses match and every full composite PNG is pixel-identical to the Wikipedia-filter baseline.

Actual app screenshot: live https://news.ycombinator.com/ in Page view on the Libra Colour simulator. Route passes; inspected dense four-screen article list, title/rank columns and full row backgrounds. Remaining gaps: login is still not far right in this app route, vote sprite absent. Native table support is bounded; unsupported cases retain counted fallback. Legacy width/alignment are intake approximations, not a complete HTML presentation-hint cascade.
