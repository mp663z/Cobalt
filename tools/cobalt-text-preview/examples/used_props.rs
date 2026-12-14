//! Used values from OUR layout for every element in the header subtree, for side-by-side
//! comparison with Chrome's used values. Routed around WidthPass::from_boxes_with_measurer
//! (lost commit) by using WidthPass::from_boxes / VerticalPass::from_boxes / UsedHeightPass::from_boxes.
use kobo_web_document::box_tree::{BoxTree, UsedHeightPass, VerticalPass, WidthPass};
use kobo_web_document::{parse_basic_style_tree, Limits, MediaContext, SupplyBudget};

fn walk(tree: &kobo_web_document::style_tree::StyleTree, idx: usize, out: &mut Vec<usize>) {
    if !tree.nodes[idx].tag.starts_with('#') { out.push(idx); }
    for &c in &tree.nodes[idx].children { walk(tree, c, out); }
}

fn main() {
    let dir = std::env::args().nth(1).expect("dir");
    let width: u32 = std::env::args().nth(2).unwrap_or_else(|| "489".into()).parse().unwrap();
    let height: u32 = std::env::args().nth(3).unwrap_or_else(|| "900".into()).parse().unwrap();
    let bytes = std::fs::read(format!("{dir}/page.html")).expect("page");
    let mut sheets = Vec::new();
    let mut i = 0;
    while let Ok(s) = std::fs::read(format!("{dir}/sheet-{i}.css")) { sheets.push(s); i += 1; }
    let media = MediaContext::new(width).unwrap().with_light_scheme();
    let tree = parse_basic_style_tree(&bytes, &sheets, &Limits::default(), Some(media),
        SupplyBudget { max_linked_sheets: 48, max_sheet_bytes: 2*1024*1024, max_aggregate_bytes: 16*1024*1024 }, None);
    let root = tree.nodes.iter().position(|n| n.tag == "header").expect("header");
    let mut order = Vec::new();
    walk(&tree, root, &mut order);
    let boxes = BoxTree::from_style(&tree);
    let widths = WidthPass::from_boxes(&boxes, width);
    let vertical = VerticalPass::from_boxes(&boxes, width, height);
    let heights = UsedHeightPass::from_boxes(&boxes, width, height);
    // box index by style node
    let mut by_node: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    for (bi, b) in boxes.boxes.iter().enumerate() {
        if let Some(s) = b.source { by_node.entry(s).or_insert(bi); }
    }
    println!("idx\ttag\tdisplay\tused_w\tml\tmr\tcontent_x\tcontent_y\tused_h\tbox");
    for (k, &n) in order.iter().enumerate() {
        let node = &tree.nodes[n];
        let bi = by_node.get(&n).copied();
        let (w, ml, mr, cx, cy, h) = match bi {
            Some(b) => (
                widths.widths.get(b).and_then(|o| *o).map(|u| u.content.to_string()).unwrap_or_else(|| "-".into()),
                widths.widths.get(b).and_then(|o| *o).map(|u| u.margin_left.to_string()).unwrap_or_else(|| "-".into()),
                widths.widths.get(b).and_then(|o| *o).map(|u| u.margin_right.to_string()).unwrap_or_else(|| "-".into()),
                widths.content_x.get(b).and_then(|o| *o).map(|v| v.to_string()).unwrap_or_else(|| "-".into()),
                vertical.content_y.get(b).and_then(|o| *o).map(|v| v.to_string()).unwrap_or_else(|| "-".into()),
                heights.heights.get(b).and_then(|o| *o).map(|v| v.to_string()).unwrap_or_else(|| "-".into()),
            ),
            None => ("-".into(),"-".into(),"-".into(),"-".into(),"-".into(),"-".into()),
        };
        println!("{k}\t{}\t{:?}\t{w}\t{ml}\t{mr}\t{cx}\t{cy}\t{h}\t{}", node.tag, node.style.display, bi.map(|b| b.to_string()).unwrap_or_else(|| "-".into()));
    }
    eprintln!("boxes={} truncated={} widths_unsupported={} heights_unsupported={}",
        boxes.boxes.len(), boxes.truncated, widths.unsupported, heights.unsupported);
}
