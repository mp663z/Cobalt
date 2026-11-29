# Native coloured heading fragment fit

The native Python Numbers section failed because the coloured paragraph mark
fragment had width25 after subtracting independently rounded prefix widths,
but painting/measuring that fragment by itself needs26. Reserve the larger
of prefix delta and standalone fragment measurement. No diagnostics bypass.
Heading line breaks, flow height and fragment origins are unchanged.

Browser regression reproduces the original failure using the frozen Python
source and real fonts on1264x1680@300dpi, then checks30 native page turns.
Full browser333tests324pass9ignored. Shared UI304tests302pass2ignored.
Document engine unchanged, previous458unitpass3ignored and155integration
1050pass15ignored. LocalARMz6131676B,+72,profile unchanged/deviceUNVERIFIED.

Actual live normal-budget app route: Page2of17, Reader, Sections, Numbers,
native4of24 with heading, prose and code, Page fresh1of17. Inspected numbers.png;
no diagnostic issues. Both app and simulator must be rebuilt for shared UI
changes. An intermediate audit with old simulator still refused the old
25px node, not treated as green. Source:
https://docs.python.org/3/tutorial/introduction.html

Native section jumps land on the page containing the heading, not necessarily
with the heading at its top. Native/Page semantic alignment remains absent.
