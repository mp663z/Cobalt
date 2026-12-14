//! Which flex_min_content precondition fails, for which child, inside the header subtree.
//! Read-only: applies the same guards the engine applies, and names the first failure.
use kobo_web_document::box_tree::{min_content_guard, BoxKind, BoxTree};
use kobo_web_document::{parse_basic_style_tree, Limits, MediaContext, SupplyBudget};

fn main() {
    let dir = std::env::args().nth(1).expect("dir");
    let width: u32 = std::env::args().nth(2).unwrap_or_else(|| "489".into()).parse().unwrap();
    let bytes = std::fs::read(format!("{dir}/page.html")).expect("page");
    let mut sheets = Vec::new();
    let mut i = 0;
    while let Ok(s) = std::fs::read(format!("{dir}/sheet-{i}.css")) { sheets.push(s); i += 1; }
    let media = MediaContext::new(width).unwrap().with_light_scheme();
    let style = parse_basic_style_tree(&bytes, &sheets, &Limits::default(), Some(media),
        SupplyBudget { max_linked_sheets: 48, max_sheet_bytes: 2*1024*1024, max_aggregate_bytes: 16*1024*1024 }, None);
    let tree = BoxTree::from_style(&style);
    // first header box, then every Flex container under it
    let Some(header) = tree.boxes.iter().position(|b| b.source.is_some_and(|s| style.nodes[s].tag == "header")) else {
        eprintln!("no header box"); return;
    };
    let mut stack = vec![header];
    let mut seen = 0;
    while let Some(container) = stack.pop() {
        let node = &tree.boxes[container];
        for &c in &node.children { stack.push(c); }
        if node.kind != BoxKind::Flex { continue; }
        seen += 1;
        let tag = |b: usize| tree.boxes[b].source.map(|s| style.nodes[s].tag.clone()).unwrap_or_else(|| "#anon".into());
        println!("CONTAINER {container} <{}> items={}", tag(container), node.children.len());
        for &child in &node.children {
            let c = &tree.boxes[child];
            // The engine's own guard set: the probe cannot disagree with it by construction.
            let fail = min_content_guard(c).err().map(|g| g.reason().to_string());
            // the same guard set flex_min_content applies to a CHILD of an item
            println!("  item {child} <{}> kind={:?} -> {}", tag(child), c.kind,
                fail.map(|f| format!("REFUSE {f}")).unwrap_or_else(|| "admitted".into()));
        }
    }
    eprintln!("flex containers in header subtree: {seen}");
}
