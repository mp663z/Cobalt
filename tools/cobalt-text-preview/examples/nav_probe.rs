//! Scratch probe: print the box widths around a text node and its ancestors.
use kobo_web_document::basic_page::normalize_for_basic_full;
use kobo_web_document::box_tree::{BoxTree, VerticalPass, WidthPass};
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
    let ((bytes, _), _, _) = normalize_for_basic_full(&bytes, 800);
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
    println!("after from_style unsupported={} truncated={}", boxes.unsupported, boxes.truncated);
    if std::env::var_os("NAV_STOP").is_some() { return; }
    // The real faces the app path uses: bundled regular (serif and sans) and monospace.
    let fonts = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/kobo-text/fonts");
    let regular = kobo_text::page_font_session::PageFontSession::from_bytes(
        &std::fs::read(fonts.join("AtkinsonHyperlegible-Regular.ttf")).unwrap(),
        &std::fs::read(fonts.join("AtkinsonHyperlegible-Bold.ttf")).unwrap(),
    )
    .unwrap();
    let mono = kobo_text::page_font_session::PageFontSession::from_bytes(
        &std::fs::read(fonts.join("DejaVuSansMono.ttf")).unwrap(),
        &std::fs::read(fonts.join("DejaVuSansMono-Bold.ttf")).unwrap(),
    )
    .unwrap();
    let mut measure = |ch: char, size: u32, bold: bool, family: Option<kobo_web_document::computed_style::GenericFamily>| {
        match family {
            Some(kobo_web_document::computed_style::GenericFamily::Monospace) => mono.advance(ch, size, bold, false),
            _ => regular.advance(ch, size, bold, false),
        }
    };
    let widths = WidthPass::from_boxes_with_measurer(&boxes, width, Some(&mut measure));
    println!("flex_intrinsic_refusals={}", kobo_web_document::box_tree::flex_intrinsic_refusals());
    let vertical = VerticalPass::from_boxes(&boxes, width, 524);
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
            println!(
                "  {} {p} <{tag}> {:?} display={:?} content={:?} y={:?} children={} grow={} basis={:?} pad={}+{} size={}",
                " ".repeat(depth),
                pb.kind,
                pb.style.display,
                w(p),
                vertical.content_y.get(p).copied().flatten(),
                pb.children.len(),
                pb.style.flex_grow,
                pb.style.flex_basis,
                pb.style.padding_left,
                pb.style.padding_right,
                pb.style.font_size
            );
            cur = pb.parent;
            depth += 1;
        }
    }

    // Why each flex container on the path refuses its children, check by check.
    use kobo_web_document::computed_style::{BoxSizing, Direction, Length, Margin, Position};
    let mut seen = std::collections::BTreeSet::new();
    for (i, b) in boxes.boxes.iter().enumerate() {
        if b.kind != kobo_web_document::box_tree::BoxKind::Flex || b.children.is_empty() {
            continue;
        }
        if !seen.insert(i) {
            continue;
        }
        let mut failures: Vec<String> = Vec::new();
        if b.style.direction != Direction::Ltr {
            failures.push("container direction not Ltr".into());
        }
        if !matches!(b.style.positioned.position, Position::Static | Position::Relative) {
            failures.push(format!("container position {:?}", b.style.positioned.position));
        }
        if let Length::Percent(_) = b.style.column_gap {
            failures.push("column-gap percent".into());
        }
        for &c in &b.children {
            let item = &boxes.boxes[c];
            let tag = item.source.map_or_else(|| "anon".to_string(), |s| tree.nodes[s].tag.clone());
            if !matches!(
                (item.style.margin_left, item.style.margin_right, item.style.margin_top, item.style.margin_bottom),
                (Margin::Px(0..), Margin::Px(0..), Margin::Px(0..), Margin::Px(0..))
            ) {
                failures.push(format!("child {c} <{tag}> margin not non-negative px: {:?} {:?} {:?} {:?}", item.style.margin_left, item.style.margin_right, item.style.margin_top, item.style.margin_bottom));
            }
            if !matches!(item.kind, kobo_web_document::box_tree::BoxKind::Block | kobo_web_document::box_tree::BoxKind::Flex) {
                failures.push(format!("child {c} <{tag}> kind {:?}", item.kind));
            }
            if item.style.positioned.position != Position::Static {
                failures.push(format!("child {c} <{tag}> positioned"));
            }

            if !matches!(item.style.height, Length::Auto | Length::Px(_) | Length::Percent(_)) {
                failures.push(format!("child {c} <{tag}> height {:?}", item.style.height));
            }
            if !matches!(item.style.width, Length::Auto | Length::Px(_) | Length::Percent(_)) {
                failures.push(format!("child {c} <{tag}> width {:?}", item.style.width));
            }
            if !matches!(item.style.flex_basis, Length::Auto | Length::Px(_) | Length::Percent(_)) {
                failures.push(format!("child {c} <{tag}> flex-basis {:?}", item.style.flex_basis));
            }
        }
        println!("flex container {i} children={} failures={:?}", b.children.len(), failures);
    }


    // Why intrinsic sizing refuses: walk each flex item's subtree for the first box this cannot measure.
    fn why(boxes: &BoxTree, tree: &kobo_web_document::style_tree::StyleTree, i: usize, depth: usize, out: &mut Vec<String>) {
        use kobo_web_document::box_tree::BoxKind;
        use kobo_web_document::computed_style::{Length, Position};
        if depth > 32 { out.push(format!("{i} depth")); return; }
        let b = &boxes.boxes[i];
        let tag = b.source.map_or_else(|| "anon".to_string(), |s| tree.nodes[s].tag.clone());
        match b.kind {
            BoxKind::Text => {}
            BoxKind::Inline => {}
            BoxKind::Block | BoxKind::ListItem | BoxKind::Flex | BoxKind::AnonymousBlock => {
                if b.style.positioned.position != Position::Static {
                    out.push(format!("{i} <{tag}> positioned {:?}", b.style.positioned.position));
                }
                if !matches!(b.style.width, Length::Auto) {
                    out.push(format!("{i} <{tag}> width {:?}", b.style.width));
                }
            }
            other => out.push(format!("{i} <{tag}> kind {other:?}")),
        }
        for &c in &b.children { why(boxes, tree, c, depth + 1, out); }
    }
    for (i, b) in boxes.boxes.iter().enumerate() {
        if b.kind != kobo_web_document::box_tree::BoxKind::Flex { continue; }
        for &c in &b.children {
            let mut out = Vec::new();
            why(&boxes, &tree, c, 0, &mut out);
            if !out.is_empty() {
                println!("intrinsic-refusal container {i} item {c}: {:?}", &out[..out.len().min(4)]);
            }
        }
    }


    // The icon spans inside the personal-tools list: what our tree makes of them.
    for (i, b) in boxes.boxes.iter().enumerate() {
        let Some(src) = b.source else { continue };
        let node = &tree.nodes[src];
        if node.tag != "span" { continue; }
        let inside = {
            let mut cur = b.parent; let mut found = false; let mut depth = 0;
            while let Some(p) = cur { depth += 1; if depth > 20 { break; }
                if p == 115 || p == 116 { found = true; break; }
                cur = boxes.boxes[p].parent; }
            found
        };
        if !inside { continue; }
        println!("icon-candidate {i} <span> kind={:?} display={:?} position={:?} width={:?} height={:?} pad={}+{}",
            b.kind, b.style.display, b.style.positioned.position, b.style.width, b.style.height,
            b.style.padding_left, b.style.padding_right);
    }

    println!("boxes={} unsupported={} truncated={}", boxes.boxes.len(), boxes.unsupported, boxes.truncated);
}
