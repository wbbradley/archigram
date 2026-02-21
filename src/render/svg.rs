use std::fmt::Write;

use crate::layout::geometry::{Point, Rect};

pub fn open_svg(width: f64, height: f64) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}">"##
    )
}

pub fn close_svg() -> &'static str {
    "</svg>\n"
}

pub fn defs_with_gradient_and_markers() -> String {
    let mut s = String::new();
    s.push_str("<defs>\n");

    // Component gradient.
    s.push_str(r##"  <linearGradient id="comp-grad" x1="0" y1="0" x2="0" y2="1">"##);
    s.push('\n');
    s.push_str(r##"    <stop offset="0%" stop-color="#5B9BD5"/>"##);
    s.push('\n');
    s.push_str(r##"    <stop offset="100%" stop-color="#2E75B6"/>"##);
    s.push('\n');
    s.push_str("  </linearGradient>\n");

    // Adjacent arrow marker.
    s.push_str(r##"  <marker id="arrow-adj" viewBox="0 0 10 10" refX="10" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse">"##);
    s.push('\n');
    s.push_str(r##"    <path d="M 0 0 L 10 5 L 0 10 z" fill="#555555"/>"##);
    s.push('\n');
    s.push_str("  </marker>\n");

    // Skip-level arrow marker.
    s.push_str(r##"  <marker id="arrow-skip" viewBox="0 0 10 10" refX="10" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse">"##);
    s.push('\n');
    s.push_str(r##"    <path d="M 0 0 L 10 5 L 0 10 z" fill="#E67E22"/>"##);
    s.push('\n');
    s.push_str("  </marker>\n");

    s.push_str("</defs>\n");
    s
}

pub fn rect_element(rect: &Rect, fill: &str, rx: f64) -> String {
    format!(
        r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{rx}" fill="{fill}"/>"#,
        rect.x, rect.y, rect.width, rect.height
    )
}

pub fn rounded_rect_gradient(rect: &Rect, gradient_id: &str, rx: f64) -> String {
    format!(
        r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{rx}" fill="url(#{gradient_id})"/>"##,
        rect.x, rect.y, rect.width, rect.height
    )
}

pub fn text_element(
    x: f64,
    y: f64,
    text: &str,
    font_size: f64,
    fill: &str,
    font_family: &str,
    extra_attrs: &str,
) -> String {
    let escaped = escape_xml(text);
    format!(
        r#"<text x="{x}" y="{y}" font-size="{font_size}" fill="{fill}" font-family="{font_family}" {extra_attrs}>{escaped}</text>"#,
    )
}

pub fn line_element_no_marker(start: Point, end: Point, color: &str, width: f64) -> String {
    format!(
        r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{color}" stroke-width="{width}"/>"#,
        start.x, start.y, end.x, end.y
    )
}

pub fn line_element(start: Point, end: Point, color: &str, width: f64, marker_id: &str) -> String {
    format!(
        r##"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{color}" stroke-width="{width}" marker-end="url(#{marker_id})"/>"##,
        start.x, start.y, end.x, end.y
    )
}

pub fn cubic_bezier_element(
    start: Point,
    cp1: Point,
    cp2: Point,
    end: Point,
    color: &str,
    width: f64,
    marker_id: &str,
) -> String {
    let mut s = String::new();
    write!(
        s,
        r##"<path d="M {},{} C {},{} {},{} {},{}" fill="none" stroke="{color}" stroke-width="{width}" marker-end="url(#{marker_id})"/>"##,
        start.x, start.y, cp1.x, cp1.y, cp2.x, cp2.y, end.x, end.y
    )
    .unwrap();
    s
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
