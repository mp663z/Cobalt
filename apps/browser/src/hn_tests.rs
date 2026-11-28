//! Real-page dumps through the shipped PageMode route. Ignored by default.
use crate::page_mode::PageMode;

/// `KOBO_DUMP_DIR` holds page.html and sheet-N.css; `KOBO_DUMP_OUT` is the PNG prefix.
#[test]
#[ignore]
fn dump_real_page_through_page_mode() {
    kobo_text::install(kobo_ui::CLARA_BW_METRICS).expect("fonts");
    let dir = std::env::var("KOBO_DUMP_DIR").expect("KOBO_DUMP_DIR");
    let out = std::env::var("KOBO_DUMP_OUT").expect("KOBO_DUMP_OUT");
    let html = std::fs::read(format!("{dir}/page.html")).unwrap();
    let sheets: Vec<Vec<u8>> = (0..)
        .map_while(|n| std::fs::read(format!("{dir}/sheet-{n}.css")).ok())
        .collect();
    let mode = PageMode::build_zoom_with_sheets(&html, &sheets, "t", &kobo_ui::CLARA_BW_METRICS, 100)
        .expect("page mode");
    let (w, h) = mode.view.screen_device_px();
    eprintln!("pages={} px={w}x{h}", mode.view.pages());
    for page in 0..mode.view.pages().min(6) {
        let rgb = mode.view.raster_page_rgb(page);
        std::fs::write(format!("{out}-{page}.png"), kobo_image::encode_png_rgb(w, h, &rgb).unwrap()).unwrap();
    }
}
