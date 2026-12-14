//! Page view: an over-long `data-*` value is an inert loss only when no sheet
//! or inline style mentions that attribute name. Everything else still refuses.
use kobo_web_document::{Limits, MediaContext, SupplyBudget};
fn page(sheet: &str, attrs: &str) -> kobo_web_document::style_tree::StyleTree {
    let html = format!("<!doctype html><html><head><style>{sheet}</style></head><body><span {attrs}>x</span></body></html>");
    kobo_web_document::parse_basic_style_tree(html.as_bytes(), &[], &Limits::DEFAULT,
        MediaContext::new(430).map(MediaContext::with_light_scheme), SupplyBudget::CANONICAL, None)
}
// Above the per-attribute cap (64 KiB), so the value really is oversize. The cap was 2048 when
// these tests were written; it is 64 KiB now because real Wikipedia data-mw values reach 41 KB,
// and the document-wide attribute budget bounds the total instead.
fn big() -> String { "v".repeat(70 * 1024) }
#[test]
fn unreferenced_data_attr_loss_is_inert_in_page_view() {
    let t = page("p{color:red}", &format!("data-mw='{}'", big()));
    assert!(!t.truncated && t.diagnostics.dropped_attributes == 1 && t.diagnostics.inert_data_attributes == 1);
}
#[test]
fn name_prefix_of_a_longer_referenced_name_is_still_inert() {
    let t = page("li::marker{content:attr(data-mw-footnote-number)}", &format!("data-mw='{}'", big()));
    assert!(!t.truncated);
}
#[test]
fn referenced_data_attr_loss_still_refuses() {
    for sheet in ["span[data-mw]{color:red}", "span[DATA-MW=a]{color:red}", ".a:not([data-mw]){color:red}", "p{content:attr(data-mw)}"] {
        let t = page(sheet, &format!("data-mw='{}'", big()));
        assert!(t.truncated, "{sheet}");
    }
}
#[test]
fn non_data_oversize_and_count_cap_still_refuse() {
    assert!(page("p{color:red}", &format!("title='{}'", big())).truncated);
    assert!(page("p{color:red}", &format!("class='{}'", big())).truncated);
    let many: String = (0..40).map(|i| format!("data-n{i}=a ")).collect();
    assert!(page("p{color:red}", &many).truncated);
}
#[test]
fn default_entry_is_unchanged() {
    let html = format!("<!doctype html><span data-mw='{}'>x</span>", big());
    assert!(kobo_web_document::parse_style_tree(html.as_bytes(), &[], &Limits::DEFAULT).truncated);
}

#[test]
fn escaped_sheet_references_keep_conservative_refusal() {
    assert!(page(r"span[data-\6dw]{color:red}", &format!("data-mw='{}'", big())).truncated);
}

#[test]
fn inline_style_reference_or_escape_prevents_inert_loss() {
    for style in ["content:attr(data-mw)",r"content:attr(data-\6dw)"] {
        assert!(page("p{color:red}",&format!("data-mw='{}' style='{style}'",big())).truncated);
    }
}
