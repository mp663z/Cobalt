# Generic bounded SVG path renderer

Decoder-only interface: `svg_image::render(bytes, target) -> Option<Raster>`.
Raster holds width, height and straight RGBA for alpha compositing by the caller.
Not yet wired to background/image supply. No HN-specific path or triangle drawing.
The actual HN SVG path is a test fixture; inspected preview has the correct grey
triangle, viewBox crop and transparent outside area composited on white.

Accepts SVG namespace root, explicit integer intrinsic size or viewBox dimensions,
default xMidYMid meet or none, direct path children, M/L/H/V/C/Q/Z absolute or
relative commands, solid fills, fill-rule and opacity. Refuses whole image for
unknown elements/attributes, transforms, stroke, CSS, scripts, external refs,
text, filters, arcs, smooth curves or animation. DTD/entities refused.

Limits: 64 KiB source, 32 paths, 512 commands total, intrinsic sides <=256,
target sides <=512 and <=65,536 pixels. Finite bounded coordinates, viewBox
spans >=0.01 and transformed path bounds <=8192px. These are intentionally
narrow limits, not a full SVG compatibility claim. Blank path is refused.

Five tests pass. Debug host crossing-path raster ~6.5ms, device timing unverified.
Reachability-forced ARM opt-level=z size: 6,095,908 bytes, +272,168 over the
5,823,740-byte download-enabled build and below the 6,513,484 limit by417,576.
A temporary startup render probe forced retention for this measurement; it was
removed afterward. Ordinary opt-level release size is not qualified here.
No new lockfile packages, roxmltree0.20/svgtypes0.15/tiny-skia0.11 already locked.
