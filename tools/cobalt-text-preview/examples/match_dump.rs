//! Dump the matched declarations for the Vector 2022 icon spans on a pinned page.
use kobo_web_document::style_diagnostics::RefusalReason as R;
use kobo_web_document::{parse_basic_style_tree, Limits, MediaContext, SupplyBudget};

fn main() {
    let dir = std::env::args().nth(1).expect("dir");
    let width: u32 = std::env::args().nth(2).expect("width").parse().unwrap();
    let bytes = std::fs::read(format!("{dir}/page.html")).expect("page");
    let mut sheets = Vec::new();
    let mut index = 0;
    while let Ok(sheet) = std::fs::read(format!("{dir}/sheet-{index}.css")) {
        sheets.push(sheet);
        index += 1;
    }
    println!("sheets={index} html_bytes={}", bytes.len());
    let media = MediaContext::new(width).unwrap().with_light_scheme();
    let tree = parse_basic_style_tree(
        &bytes,
        &sheets,
        &Limits::default(),
        Some(media),
        SupplyBudget {
            max_linked_sheets: 48,
            max_sheet_bytes: 2 * 1024 * 1024,
            max_aggregate_bytes: 16 * 1024 * 1024,
        },
        None,
    );
    println!("style_nodes={} unsupported={} resource_limited={} first_reason={:?}", tree.nodes.len(), tree.unsupported, tree.diagnostics.resource_limited, tree.diagnostics.first_reason());
    for r in [R::InputBytes, R::DomNodes, R::DroppedAttributes, R::DroppedText, R::Encoding, R::Quirks,
              R::MissingStylesheet, R::StylesheetCount, R::StylesheetMedia, R::StylesheetEncoding,
              R::CssScanBudget, R::CssMalformed, R::CssAtRule, R::CssCondition, R::CssSelector,
              R::CssSelectorGroup, R::CssDeclaration, R::ExpandedRules, R::MatchWork,
              R::MatchedDeclarations, R::InlineDeclarations, R::RetainedNodes, R::ComputedValue] {
        let n = tree.diagnostics.count(r);
        if n > 0 { println!("REASON {:?} = {}", r, n); }
    }
}
