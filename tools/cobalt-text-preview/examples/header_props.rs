//! Emit computed values for every element in the header subtree, one CSV row per element,
//! in document order, for side-by-side comparison with Chrome's getComputedStyle.
use kobo_web_document::{parse_basic_style_tree, Limits, MediaContext, SupplyBudget};

fn walk(tree: &kobo_web_document::style_tree::StyleTree, idx: usize, out: &mut Vec<usize>) {
    if !tree.nodes[idx].tag.starts_with('#') {
        out.push(idx);
    }
    for &c in &tree.nodes[idx].children {
        walk(tree, c, out);
    }
}

fn main() {
    let dir = std::env::args().nth(1).expect("dir");
    let width: u32 = std::env::args().nth(2).expect("width").parse().unwrap();
    let bytes = std::fs::read(format!("{dir}/page.html")).expect("page");
    let mut sheets = Vec::new();
    let mut i = 0;
    while let Ok(s) = std::fs::read(format!("{dir}/sheet-{i}.css")) {
        sheets.push(s);
        i += 1;
    }
    let media = MediaContext::new(width).unwrap().with_light_scheme();
    let tree = parse_basic_style_tree(
        &bytes, &sheets, &Limits::default(), Some(media),
        SupplyBudget { max_linked_sheets: 48, max_sheet_bytes: 2 * 1024 * 1024, max_aggregate_bytes: 16 * 1024 * 1024 },
        None,
    );
    let root = tree.nodes.iter().position(|n| n.tag == "header").expect("header");
    let mut order = Vec::new();
    walk(&tree, root, &mut order);
    println!("idx\ttag\tclass\tdisplay\twidth\theight\tfont_size\tcolor\tmargin_left\tmargin_right\tmargin_top\tmargin_bottom\tmin_width\tmin_height\tvertical_align\tflex_grow\tflex_shrink\tflex_basis\tcolumn_gap");
    for (k, &n) in order.iter().enumerate() {
        let node = &tree.nodes[n];
        let s = &node.style;
        let class = tree.nodes[n].tag.clone();
        let _ = class;
        println!(
            "{}\t{}\t{:?}\t{:?}\t{:?}\t{:?}\t{}\t{:06x}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{}\t{}\t{:?}\t{:?}",
            k, node.tag, node.style.display, s.display, s.width, s.height, s.font_size, s.color,
            s.margin_left, s.margin_right, s.margin_top, s.margin_bottom, s.min_width, s.min_height,
            s.vertical_align, s.flex_grow, s.flex_shrink, s.flex_basis, s.column_gap
        );
    }
}
