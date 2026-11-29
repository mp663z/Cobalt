# Live Sphinx search and link audit

At5ce08365, normal-budget actual-app simulator routes:
- Quick search field accepts lists and submits GET to
  https://docs.python.org/3/search.html?q=lists
- The resulting page explicitly requires JavaScript. This browser does not
  execute it, so Sphinx search results are UNSUPPORTED, not a search pass.
- Native next link opens controlflow chapter, Back returns introduction.

Inspected all four PNGs. Route exit0 means actions finished, not search worked.
No runtime changes, no full Sphinx/device/JS-engine claim. Original source:
https://docs.python.org/3/tutorial/introduction.html
Next destination: https://docs.python.org/3/tutorial/controlflow.html
