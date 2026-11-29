# Live Internet Archive 30 MB download and reader handoff

Actual browser simulator, live URL:
https://archive.org/download/prideprejudice00aust/prideprejudice00aust.epub
30238894 bytes saved; persisted shelf SHA256:
dbf650c604d736712bb192fb04d9812d09f86e9cc559507bdfc5383dbc34bdd4
Matches the separately downloaded original exactly. Explicit Open renders readable
Archive prose,655pages. Saved and reader full images inspected. No local fixture
used for this run. Private simulator shelf, not physical device visible root.

Live256KiB ranged transfer takes several minutes;60s wait-idle alone is too short.
The outer command timeout interrupted the harness, but its simulator process
continued. Subsequent drive commands targeted the same session and observed
12MiB,21MiB, then all30,238,894bytes, before explicit Open. Reader parse exceeded
the default10s drive callback diagnostic; later90s override/wait succeeded. This
is not a device latency/RSS qualification, and no hardware execution is claimed.

Browser now retries only transient Unreachable/TimedOut chunk reads, same last
acknowledged disk offset, maximum2/chunk and8/transfer with2s then4s delay. No
storage write retry, no speculative saved progress. The successful live run did
not report failed tasks in observed telemetry, so retry causation is NOT claimed.
Focused transfer tests14pass, includes retry ceiling regression. Local optzARM
6,120,044B,112B smaller than prior local6,120,156; independent qualification may
differ, no global profile changed. Source/pixel evidence is a host qualification.
