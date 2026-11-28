use kobo_web_document::{parse_basic_style_tree, Limits, SupplyBudget};

#[test]
fn absent_required_class_avoids_irrelevant_relational_fuel_refusal() {
    let body = "<span>x</span>".repeat(3000);
    let css = b".client-js .mw-collapsible:has(.toggle,.placeholder){color:red}".to_vec();
    let html = format!("<!doctype html><html class='client-nojs'><head><link rel=stylesheet href=/x.css></head><body><div class=mw-collapsible>{body}</div><p>complete tail</p></body></html>");
    let tree = parse_basic_style_tree(html.as_bytes(), &[css.clone()], &Limits::DEFAULT, None, SupplyBudget::CANONICAL, None);
    assert!(!tree.truncated, "globally absent mandatory class proves the expensive selector false: {:?}", tree.diagnostics);
    assert!(tree.nodes.iter().any(|n| n.text.as_deref()==Some("complete tail")));
    let positive = html.replace("client-nojs", "client-js");
    let tree = parse_basic_style_tree(positive.as_bytes(), &[css], &Limits::DEFAULT, None, SupplyBudget::CANONICAL, None);
    assert!(tree.truncated, "a potentially matching relational scan still obeys its fuel bound");
}
