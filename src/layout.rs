pub mod geometry;

use std::collections::HashMap;

use geometry::{Point, Rect, estimate_text_width};

use crate::model::Diagram;

const FONT_SIZE: f64 = 16.0;
const BOX_PADDING_X: f64 = 28.0;
const BOX_MIN_WIDTH: f64 = 100.0;
const BOX_HEIGHT: f64 = 44.0;
const LAYER_GAP: f64 = 80.0;
const COMPONENT_GAP: f64 = 32.0;
const LEFT_MARGIN_MIN: f64 = 40.0;
const LEFT_MARGIN_PADDING: f64 = 24.0;
const LAYER_LABEL_FONT_SIZE: f64 = 14.0;
const LAYER_LABEL_X: f64 = 12.0;
const TOP_MARGIN: f64 = 40.0;
const TITLE_HEIGHT: f64 = 50.0;
const LAYER_BAND_PADDING_Y: f64 = 20.0;
const RIGHT_MARGIN: f64 = 40.0;
const BOTTOM_MARGIN: f64 = 30.0;
const SKIP_LEVEL_CURVES: bool = false;
const LANE_DIVIDER_GAP: f64 = 24.0;

#[derive(Debug)]
pub struct LayoutDiagram {
    pub width: f64,
    pub height: f64,
    pub title: Option<String>,
    pub rows: Vec<LayoutRow>,
    pub arrows: Vec<LayoutArrow>,
}

#[derive(Debug)]
pub struct LayoutRow {
    pub band: Rect,
    pub lanes: Vec<LayoutLane>,
    /// X-coordinates of vertical dividers between lanes.
    pub dividers: Vec<f64>,
}

#[derive(Debug)]
pub struct LayoutLane {
    pub name: String,
    pub region: Rect,
    pub components: Vec<LayoutComponent>,
    pub is_multi_lane: bool,
}

#[derive(Debug)]
pub struct LayoutComponent {
    pub label: String,
    pub rect: Rect,
}

#[derive(Debug)]
pub struct LayoutArrow {
    pub kind: ArrowKind,
    pub start: Point,
    pub end: Point,
    /// Control points for bezier curves (skip-level arrows).
    pub control_points: Option<(Point, Point)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArrowKind {
    Adjacent,
    SameLayer,
    SkipLevel,
}

pub fn layout(diagram: &Diagram) -> LayoutDiagram {
    // Build a map from component id -> row index.
    let mut comp_row: HashMap<&str, usize> = HashMap::new();
    for (row_idx, row) in diagram.rows.iter().enumerate() {
        for lane in &row.lanes {
            for comp in &lane.components {
                comp_row.insert(&comp.id, row_idx);
            }
        }
    }

    let title_offset = if diagram.title.is_some() {
        TITLE_HEIGHT
    } else {
        0.0
    };

    // Compute left margin from single-lane row label widths.
    let left_margin = diagram
        .rows
        .iter()
        .filter(|row| row.lanes.len() == 1)
        .map(|row| {
            LAYER_LABEL_X
                + estimate_text_width(&row.lanes[0].name, LAYER_LABEL_FONT_SIZE)
                + LEFT_MARGIN_PADDING
        })
        .fold(LEFT_MARGIN_MIN, f64::max);

    // Count cross-row edges per component (inbound + outbound).
    let mut edge_count: HashMap<&str, usize> = HashMap::new();
    for dep in &diagram.dependencies {
        let from_row = comp_row.get(dep.from.as_str()).copied();
        let to_row = comp_row.get(dep.to.as_str()).copied();
        if let (Some(fr), Some(tr)) = (from_row, to_row)
            && fr != tr
        {
            *edge_count.entry(&dep.from).or_default() += 1;
            *edge_count.entry(&dep.to).or_default() += 1;
        }
    }

    // Compute minimum width needed for each row.
    let min_row_widths: Vec<f64> = diagram
        .rows
        .iter()
        .map(|row| {
            let lane_widths: f64 = row
                .lanes
                .iter()
                .map(|lane| {
                    let total: f64 = lane
                        .components
                        .iter()
                        .map(|c| {
                            let text_w = estimate_text_width(&c.label, FONT_SIZE);
                            (text_w + BOX_PADDING_X * 2.0).max(BOX_MIN_WIDTH)
                        })
                        .sum::<f64>()
                        + COMPONENT_GAP * lane.components.len().saturating_sub(1) as f64;
                    total
                })
                .sum();
            let divider_gaps = LANE_DIVIDER_GAP * row.lanes.len().saturating_sub(1) as f64;
            lane_widths + divider_gaps
        })
        .collect();

    let max_row_width = min_row_widths
        .iter()
        .copied()
        .fold(0.0f64, f64::max)
        .max(300.0);
    let content_width = left_margin + max_row_width + RIGHT_MARGIN;

    // Position rows and components.
    let mut layout_rows = Vec::new();
    let mut comp_rects: HashMap<String, Rect> = HashMap::new();
    let mut y = TOP_MARGIN + title_offset;

    for row in &diagram.rows {
        let band_top = y;
        let comp_y = y + LAYER_BAND_PADDING_Y;
        let is_multi_lane = row.lanes.len() > 1;

        // Available width for all lanes in this row.
        let available_width = max_row_width;
        let total_divider_gaps = LANE_DIVIDER_GAP * row.lanes.len().saturating_sub(1) as f64;
        let distributable_width = available_width - total_divider_gaps;

        // Compute each lane's minimum width and proportionally distribute extra space.
        let lane_min_widths: Vec<f64> = row
            .lanes
            .iter()
            .map(|lane| {
                let total: f64 = lane
                    .components
                    .iter()
                    .map(|c| {
                        let text_w = estimate_text_width(&c.label, FONT_SIZE);
                        (text_w + BOX_PADDING_X * 2.0).max(BOX_MIN_WIDTH)
                    })
                    .sum::<f64>()
                    + COMPONENT_GAP * lane.components.len().saturating_sub(1) as f64;
                total.max(BOX_MIN_WIDTH)
            })
            .collect();

        let total_lane_min: f64 = lane_min_widths.iter().sum();
        let extra = (distributable_width - total_lane_min).max(0.0);

        // Distribute extra space proportionally to lane min widths.
        let lane_widths: Vec<f64> = lane_min_widths
            .iter()
            .map(|&min_w| {
                min_w
                    + if total_lane_min > 0.0 {
                        extra * min_w / total_lane_min
                    } else {
                        0.0
                    }
            })
            .collect();

        let mut lane_x = left_margin;
        let mut layout_lanes = Vec::new();
        let mut dividers = Vec::new();

        for (lane_idx, lane) in row.lanes.iter().enumerate() {
            let lane_width = lane_widths[lane_idx];
            let lane_region = Rect {
                x: lane_x,
                y: band_top,
                width: lane_width,
                height: LAYER_BAND_PADDING_Y + BOX_HEIGHT + LAYER_BAND_PADDING_Y,
            };

            // Layout components within this lane using edge-weighted sizing.
            let comp_info: Vec<(f64, f64)> = lane
                .components
                .iter()
                .map(|c| {
                    let text_w = estimate_text_width(&c.label, FONT_SIZE);
                    let min_w = (text_w + BOX_PADDING_X * 2.0).max(BOX_MIN_WIDTH);
                    let weight = (*edge_count.get(c.id.as_str()).unwrap_or(&0)).max(1) as f64;
                    (min_w, weight)
                })
                .collect();

            let total_gaps = COMPONENT_GAP * lane.components.len().saturating_sub(1) as f64;
            let total_min: f64 = comp_info.iter().map(|(w, _)| w).sum();
            let slack = (lane_width - total_gaps - total_min).max(0.0);
            let total_weight: f64 = comp_info.iter().map(|(_, w)| w).sum();

            let mut cx = lane_x;
            let mut layout_comps = Vec::new();
            for (i, comp) in lane.components.iter().enumerate() {
                let (min_w, weight) = comp_info[i];
                let w = min_w
                    + if total_weight > 0.0 {
                        slack * weight / total_weight
                    } else {
                        0.0
                    };
                let rect = Rect {
                    x: cx,
                    y: comp_y,
                    width: w,
                    height: BOX_HEIGHT,
                };
                comp_rects.insert(comp.id.clone(), rect);
                layout_comps.push(LayoutComponent {
                    label: comp.label.clone(),
                    rect,
                });
                cx += w + COMPONENT_GAP;
            }

            layout_lanes.push(LayoutLane {
                name: lane.name.clone(),
                region: lane_region,
                components: layout_comps,
                is_multi_lane,
            });

            lane_x += lane_width;

            // Add divider between lanes (not after the last lane).
            if lane_idx < row.lanes.len() - 1 {
                dividers.push(lane_x + LANE_DIVIDER_GAP / 2.0);
                lane_x += LANE_DIVIDER_GAP;
            }
        }

        let band_height = LAYER_BAND_PADDING_Y + BOX_HEIGHT + LAYER_BAND_PADDING_Y;
        layout_rows.push(LayoutRow {
            band: Rect {
                x: 0.0,
                y: band_top,
                width: content_width,
                height: band_height,
            },
            lanes: layout_lanes,
            dividers,
        });

        y = band_top + band_height + LAYER_GAP;
    }

    let total_height = y - LAYER_GAP + BOTTOM_MARGIN;

    // Route arrows.
    let mut arrows = Vec::new();
    for dep in &diagram.dependencies {
        let from_row_idx = comp_row.get(dep.from.as_str()).copied();
        let to_row_idx = comp_row.get(dep.to.as_str()).copied();
        let from_rect = comp_rects.get(&dep.from);
        let to_rect = comp_rects.get(&dep.to);

        if let (Some(from_row_idx), Some(to_row_idx), Some(from_rect), Some(to_rect)) =
            (from_row_idx, to_row_idx, from_rect, to_rect)
        {
            let row_gap = to_row_idx.abs_diff(from_row_idx);
            let kind = if row_gap > 1 {
                ArrowKind::SkipLevel
            } else if row_gap == 0 {
                ArrowKind::SameLayer
            } else {
                ArrowKind::Adjacent
            };

            let (start, end) = if from_row_idx == to_row_idx {
                // Horizontal: right side of left box -> left side of right box.
                let (left, right) = if from_rect.x < to_rect.x {
                    (from_rect, to_rect)
                } else {
                    (to_rect, from_rect)
                };
                (
                    Point {
                        x: left.right(),
                        y: left.center_y(),
                    },
                    Point {
                        x: right.x,
                        y: right.center_y(),
                    },
                )
            } else if from_row_idx < to_row_idx {
                // Arrow goes downward.
                (
                    Point {
                        x: from_rect.center_x(),
                        y: from_rect.bottom(),
                    },
                    Point {
                        x: to_rect.center_x(),
                        y: to_rect.top(),
                    },
                )
            } else {
                // Arrow goes upward.
                (
                    Point {
                        x: from_rect.center_x(),
                        y: from_rect.top(),
                    },
                    Point {
                        x: to_rect.center_x(),
                        y: to_rect.bottom(),
                    },
                )
            };

            let control_points = if kind == ArrowKind::SkipLevel && SKIP_LEVEL_CURVES {
                // Bezier curve offset to the right side.
                let offset_x = 60.0;
                Some((
                    Point {
                        x: start.x + offset_x,
                        y: start.y + (end.y - start.y) * 0.25,
                    },
                    Point {
                        x: end.x + offset_x,
                        y: start.y + (end.y - start.y) * 0.75,
                    },
                ))
            } else {
                None
            };

            arrows.push(LayoutArrow {
                kind,
                start,
                end,
                control_points,
            });
        }
    }

    LayoutDiagram {
        width: content_width,
        height: total_height,
        title: diagram.title.clone(),
        rows: layout_rows,
        arrows,
    }
}
