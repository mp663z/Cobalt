# Sections cancel keeps painted page

Opening Sections previously destroyed painted Page immediately, even if the
user cancelled. Keep Page/scroll until actual section selection. Selection
still deliberately enters native section layout and disables paint_requested
so a delayed sheet cannot override that choice. New test covers Done, Back,
scroll retention and actual selection. Fullbrowser330tests321pass9ignored.

Live Python normal-budget app route: enter2of17, Sections, Done; returned
frame is pixel-identical2of17, inspected cancelled.png. Source:
https://docs.python.org/3/tutorial/introduction.html
Initial audit used unavailable named Back instead of visible Done, corrected
and reran; no hidden action claimed. Localz6131492B,+16, profile unchanged.
Shared unchanged sincefde0c499,155integration1050pass15ignored458unitpass3ignored.
