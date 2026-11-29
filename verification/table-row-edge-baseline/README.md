# First-row baseline without baseline-aligned cells

CSS2.2 17.5.3 uses the lowest cell bottom content edge when no row cell is
baseline-aligned. Nested-table metadata now carries that edge after actual
middle/bottom positioning. Only automatic cell heights/min-heights admitted;
explicit-height cases keep unknown baseline and counted fallback pending
separate sizing work. Mixed unknown baseline-aligned rows stay unknown.
Source: https://www.w3.org/TR/CSS22/tables.html#height-layout

456unit49table11nested-flex pass,3unit ignored;19focused browser pass.
Controls cover top/middle/bottom, lowest of multiple cells and explicit-height
refusal. Inspected host.png: B follows blue content bottom, not A's baseline;
inner/outer cell borders remain fixed. HN pixels/census unchanged from7b9a9d34.
Local z ARM6124884B,+744, no global profile/device/performance claim.
Full prior regression remainsc31d3082 evidence; current change focused only.

Full followup at0dcb8a23:153shared integration suites1042pass15ignored.
Browser327tests318pass9ignored. visibility_hidden first attempt hit linker
disk exhaustion; cleared only incremental cache and reran successfully.
Live HN Page route passes; app-hn.png/app-hn-second.png inspected, readable
rows/arrows and1of4to2of4 navigation.90sdiagnostic notdevice/defaultlatencyproof.
