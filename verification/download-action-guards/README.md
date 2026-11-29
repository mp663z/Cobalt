Download callbacks now gate actions by phase: a repeated/stale Start or Retry
cannot replace an active transfer and leave its partial orphaned. Repeated Open
does not queue a second readback. Done cannot hide an active transfer. Download
listing selection accepts only the currently visible page's files.
Two new integration regressions cover those paths, focused download tests13/13.
No visual appearance changed. Earlier list/cancel image evidence still applies.
