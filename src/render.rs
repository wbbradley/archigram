pub mod svg;
pub mod theme;

use crate::layout::{ArrowKind, LayoutDiagram, geometry::Rect};

pub fn render(diagram: &LayoutDiagram) -> String {
    let mut out = String::new();

    out.push_str(&svg::open_svg(diagram.width, diagram.height));
    out.push('\n');
    out.push_str(&svg::defs_with_gradient_and_markers());

    // Background.
    out.push_str(&svg::rect_element(
        &Rect {
            x: 0.0,
            y: 0.0,
            width: diagram.width,
            height: diagram.height,
        },
        theme::BACKGROUND,
        0.0,
    ));
    out.push('\n');

    // Title.
    if let Some(title) = &diagram.title {
        out.push_str(&svg::text_element(
            diagram.width / 2.0,
            32.0,
            title,
            theme::TITLE_FONT_SIZE,
            theme::TITLE_COLOR,
            theme::FONT_FAMILY,
            r#"text-anchor="middle" font-weight="bold""#,
        ));
        out.push('\n');
    }

    // Row bands and lane labels (bottom of z-order, right after background).
    for (i, row) in diagram.rows.iter().enumerate() {
        let band_fill = if i % 2 == 0 {
            theme::LAYER_BAND_EVEN
        } else {
            theme::LAYER_BAND_ODD
        };

        out.push_str(&svg::rect_element(&row.band, band_fill, 0.0));
        out.push('\n');

        // Lane labels.
        for lane in &row.lanes {
            if lane.is_multi_lane {
                // Multi-lane: label centered horizontally, in the bottom padding below components.
                let label_x = lane.region.x + lane.region.width / 2.0;
                let label_y = lane.region.y + lane.region.height - 6.0;
                out.push_str(&svg::text_element(
                    label_x,
                    label_y,
                    &lane.name,
                    theme::LAYER_LABEL_FONT_SIZE,
                    theme::LAYER_LABEL_COLOR,
                    theme::FONT_FAMILY,
                    r#"text-anchor="middle" font-style="italic""#,
                ));
            } else {
                // Single-lane: label in the left margin, vertically centered.
                let label_y = lane.region.y + lane.region.height / 2.0 + 5.0;
                out.push_str(&svg::text_element(
                    12.0,
                    label_y,
                    &lane.name,
                    theme::LAYER_LABEL_FONT_SIZE,
                    theme::LAYER_LABEL_COLOR,
                    theme::FONT_FAMILY,
                    r#"font-style="italic""#,
                ));
            }
            out.push('\n');
        }

        // Vertical dividers between lanes.
        for &divider_x in &row.dividers {
            out.push_str(&svg::line_element_no_marker(
                crate::layout::geometry::Point {
                    x: divider_x,
                    y: row.band.y,
                },
                crate::layout::geometry::Point {
                    x: divider_x,
                    y: row.band.y + row.band.height,
                },
                theme::LANE_DIVIDER_COLOR,
                theme::LANE_DIVIDER_WIDTH,
            ));
            out.push('\n');
        }
    }

    // Skip-level arrows (behind boxes, but on top of bands).
    for arrow in &diagram.arrows {
        if arrow.kind == ArrowKind::SkipLevel {
            if let Some((cp1, cp2)) = arrow.control_points {
                out.push_str(&svg::cubic_bezier_element(
                    arrow.start,
                    cp1,
                    cp2,
                    arrow.end,
                    theme::SKIP_ARROW_COLOR,
                    theme::SKIP_ARROW_WIDTH,
                    "arrow-skip",
                ));
            } else {
                out.push_str(&svg::line_element(
                    arrow.start,
                    arrow.end,
                    theme::SKIP_ARROW_COLOR,
                    theme::SKIP_ARROW_WIDTH,
                    "arrow-skip",
                ));
            }
            out.push('\n');
        }
    }

    // Component boxes and text (on top of arrows).
    for row in &diagram.rows {
        for lane in &row.lanes {
            for comp in &lane.components {
                out.push_str(&svg::rounded_rect_gradient(
                    &comp.rect,
                    "comp-grad",
                    theme::COMPONENT_CORNER_RADIUS,
                ));
                out.push('\n');

                let text_x = comp.rect.x + comp.rect.width / 2.0;
                let text_y = comp.rect.y + comp.rect.height / 2.0 + 5.5;
                out.push_str(&svg::text_element(
                    text_x,
                    text_y,
                    &comp.label,
                    theme::FONT_SIZE,
                    theme::COMPONENT_TEXT_COLOR,
                    theme::FONT_FAMILY,
                    r#"text-anchor="middle" font-weight="bold""#,
                ));
                out.push('\n');
            }
        }
    }

    // Adjacent and same-layer arrows (rendered on top).
    for arrow in &diagram.arrows {
        if arrow.kind == ArrowKind::Adjacent || arrow.kind == ArrowKind::SameLayer {
            out.push_str(&svg::line_element(
                arrow.start,
                arrow.end,
                theme::ADJACENT_ARROW_COLOR,
                theme::ADJACENT_ARROW_WIDTH,
                "arrow-adj",
            ));
            out.push('\n');
        }
    }

    out.push_str(svg::close_svg());
    out
}
