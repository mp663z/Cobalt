# Headphones coverage fallback

U+1F3A7 from OFL Noto Sans Symbols2, subset to one character with fontTools, hinting removed, renamed Cobalt Headphones Subset. License distributed beside font. Source https://github.com/google/fonts/tree/main/ofl/notosanssymbols2 . Font source license https://github.com/google/fonts/blob/main/ofl/notosanssymbols2/OFL.txt .

Own red coverage test now green; kobo-text55pass; browser293pass8ignored301 inventory. Actual NPR https://text.npr.org/ Page-view route passes; pixels inspected and headphones outline replaces tofu.

ARM release build controlled baseline6049780B vs6051484B with subset, delta1704B. Documented limit apps/browser/BUDGETS.md: browser <= hello+5MiB. Qualification hello1270604B gives6513484B total,462000B remaining for this font build. Emulated build size, not device performance.

Broad CJK is not bundled. Experimental GB2312level1+kana+punctuation4011codepoint subset1228284B unhinted (792918B compressed) exceeds current headroom. Optional separately loaded CJK font planned; absent glyphs keep the visible tofu fallback, no transliteration.

Subset sha256 eff470c81457864b26e367fa94b75c18d5aa198eaa1a489d32112a65ed060a11
