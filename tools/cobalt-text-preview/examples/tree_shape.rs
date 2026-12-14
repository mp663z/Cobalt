//! Where the nested body-header went: print every `header` element with its ancestor chain.
use kobo_web_document::{parse_basic_style_tree, Limits, MediaContext, SupplyBudget};

fn main() {
    let dir = std::env::args().nth(1).expect("dir");
    let width: u32 = std::env::args().nth(2).unwrap_or_else(|| "489".into()).parse().unwrap();
    let bytes = std::fs::read(format!("{dir}/page.html")).expect("page");
    let mut sheets = Vec::new();
    let mut i = 0;
    while let Ok(s) = std::fs::read(format!("{dir}/sheet-{i}.css")) { sheets.push(s); i += 1; }
    let media = MediaContext::new(width).unwrap().with_light_scheme();
    let tree = parse_basic_style_tree(&bytes, &sheets, &Limits::default(), Some(media),
        SupplyBudget { max_linked_sheets: 48, max_sheet_bytes: 2*1024*1024, max_aggregate_bytes: 16*1024*1024 }, None);
    let chain = |mut idx: usize| {
        let mut parts = Vec::new();
        loop {
            let n = &tree.nodes[idx];
            parts.push(format!("{}({})", n.tag, n.children.len()));
            match n.parent { Some(p) => idx = p, None => break }
        }
        parts.reverse(); parts.join(" > ")
    };
    let mut headers = 0;
    for (idx, n) in tree.nodes.iter().enumerate() {
        if n.tag == "header" { headers += 1; println!("HEADER#{headers} idx={idx} chain={}", chain(idx)); }
    }
    println!("total style nodes={} header count={}", tree.nodes.len(), headers);
    for (idx, n) in tree.nodes.iter().enumerate() {
        if n.tag == "h1" { println!("H1 idx={idx} chain={}", chain(idx)); }
    }
}
