# Long Wikipedia article, negative compatibility audit

Actual-app https://en.wikipedia.org/wiki/Internet_Archive at1d27f99f runs its
navigation route, but inspected native-first.png/native-second.png are native
Reader fallback dominated by the language list, not styled article success.
Several scripts lack glyphs. Harness exit0 is not a rendering-completeness claim.

Current public HTML1268442bytes and two CSS sheets209542/6782bytes were captured
for host diagnostics. HTML user-agent/source response may vary from app fetch.
At original source head, diagnostics hit4000001match attempts,18787DOMnodes,
10412style nodes, intake_truncated=true. Fallback is correct and limits unchanged.

A reversible Page-only completed-selector-result reuse experiment reduced work
to3083915 and retained18771style nodes, but oversize-sibling refusal still marked
intake incomplete. Experiment was reverted, not adopted or pushed as code.
Both diagnostic logs retained, clearly labelled. Existing gates not weakened.
This article is a wider-site compatibility gap, not a baseline regression proof.
