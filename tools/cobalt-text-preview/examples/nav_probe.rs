//! Scratch probe: print the box widths around a text node and its ancestors.
use kobo_web_document::basic_page::normalize_for_basic_full;
use kobo_web_document::box_tree::{BoxTree, WidthPass};
use kobo_web_document::{parse_basic_style_tree, Limits, MediaContext, SupplyBudget};

fn main() {
    let dir = std::env::args().nth(1).expect("dir");
    let width: u32 = std::env::args().nth(2).expect("width").parse().unwrap();
    let needle = std::env::args().nth(3).expect("needle");
    let bytes = std::fs::read(format!("{dir}/page.html")).expect("page");
    let mut sheets = Vec::new();
    let mut index = 0;
    while let Ok(sheet) = std::fs::read(format!("{dir}/sheet-{index}.css")) {
        sheets.push(sheet);
        index += 1;
    }
    let ((bytes, _), _, _) = normalize_for_basic_full(&bytes);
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
    let boxes = BoxTree::from_style(&tree);
    let widths = WidthPass::from_boxes(&boxes, width);
    let w = |i: usize| widths.widths.get(i).copied().flatten().map(|u| u.content);
    for (i, b) in boxes.boxes.iter().enumerate() {
        let Some(text) = &b.text else { continue };
        if !text.contains(&needle) {
            continue;
        }
        println!("text box {i} {:?} text={:?} content={:?}", b.kind, text.trim(), w(i));
        let mut cur = b.parent;
        let mut depth = 0;
        while let Some(p) = cur {
            let pb = &boxes.boxes[p];
            let tag = pb
                .source
                .map_or_else(|| "anon".to_string(), |s| tree.nodes[s].tag.clone());
            println!("  {} {p} <{tag}> {:?} content={:?} children={}", " ".repeat(depth), pb.kind, w(p), pb.children.len());
            cur = pb.parent;
            depth += 1;
        }
    }
    println!("boxes={} unsupported={} truncated={}", boxes.boxes.len(), boxes.unsupported, boxes.truncated);
}
