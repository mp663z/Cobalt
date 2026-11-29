# Boolean selected preview parity

The shipped sample select was Large in native controls but Small in painted
preview. The normalizer previously tested a quoted nonempty value, not HTML
attribute presence. A bounded quote-aware attribute walk now handles boolean,
empty, unquoted and mixed-case selected attributes, without matching attribute
names in quoted data or longer names. Other normalization stays unchanged.
Source: https://html.spec.whatwg.org/multipage/form-elements.html#attr-option-selected

458unit pass3ignored,35focused browser tests pass. Tests pin attribute forms,
false positives and normalized select output. Actual-app local sample route
passed at normal callback budget: authored preview now Large, native controls
Large, text edit saved as paperq. Inspected app-authored.png/app-edited.png and
host.png. Host census attached, no complete browser/device claim.
Local z ARM6125924B,+1040vs0dcb8a23, global profile unchanged.

Full followup at56208072:153shared integration suites1042pass15ignored;
browser327tests318pass9ignored.458unitpass3ignored already above.
