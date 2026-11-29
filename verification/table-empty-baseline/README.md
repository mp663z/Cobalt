# Proven empty cell baseline

CSS2.2 17.5.3 defines the baseline of a cell without a line box/table row as
its bottom content edge. Apply this only to proven empty inline-content cells,
using natural/declared/minimum height minus reserved bottom edge. Unknown
baseline-bearing structures retain fallback, with positioned-child controls.
Source: https://www.w3.org/TR/CSS22/tables.html#height-layout

456unit47table11flex pass,3unit ignored;19focused browser pass.
Inspected host.png content-edge baseline and HN pixels. HN top-align fallback
count drops4to2 through supported empty cells, not counter deletion. Other
categories30background4border30minwidth stay,30bitmaps4pages,skips{},no truncation.
Local z ARM6124140B,+160vs1830bcf6. No profile/device/performance claim.

Full followup at7b9a9d34:153shared integration suites1040pass15ignored.
Browser split exact327tests318pass9ignored. Live actual-app HN Page route
passes; inspected app-hn.png and app-hn-second.png for readable rows/arrows
and1of4to2of4 navigation.90sdiagnostic callback, not default/device latency.
