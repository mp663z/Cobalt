# Browser background resource wiring

Imported CSS worker background longhand/paint/resource inventory commits, then
wired fetched background URLs into capped HTTPS image supply and data URIs into
bounded decode. SVG uses generic path decoder and resolved tile size. PNG alpha
is preserved through RGBA decode, verified by red/half-alpha over blue = purple.
PNG/JPEG preflight rejects oversized decoded dimensions before allocation.

At most 16 distinct fetched sources, 1MiB each/4MiB body total shared with img.
Background decode has a separate 1Mpx/4MiB source budget, at most256 requests;
excess or failed requests increment skips. This is up to2Mpx combined with img,
not a claim of a single shared pixel pool. Malformed URI and unsupported SVG
fail closed. Unsupported/blank SVG cannot enter supply merely by its signature.

Inspected pixel fixture: green repeated triangles, red/blue PNG tiling, right/top
large triangle. Added fetched SVG + alpha PNG inventory/compositing test.
Browser314 pass/8ignored/3 long tests split, focused image supply18pass/2ignored.
Opt-level=z integrated ARM6,112,820B, below6,513,484 old limit by400,664.
No global profile change, no device performance claim.

Not yet HN arrow proof: background:url shorthand support is pending from worker.
