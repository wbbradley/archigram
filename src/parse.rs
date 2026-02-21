use anyhow::{Context, Result, bail};

use crate::model::{Component, Dependency, Diagram, Lane, Row};

pub fn parse(input: &str) -> Result<Diagram> {
    let mut title = None;
    let mut rows = Vec::new();
    let mut dependencies = Vec::new();

    let lines: Vec<(usize, &str)> = input
        .lines()
        .enumerate()
        .map(|(i, l)| (i + 1, l.trim()))
        .collect();
    let mut i = 0;

    while i < lines.len() {
        let (line_num, line) = lines[i];

        if line.is_empty() {
            i += 1;
            continue;
        }

        if let Some(comment) = line.strip_prefix('#') {
            if title.is_none() && rows.is_empty() {
                let t = comment.trim();
                if !t.is_empty() {
                    title = Some(t.to_string());
                }
            }
            i += 1;
            continue;
        }

        if let Some(after_row_raw) = line.strip_prefix("row") {
            // Find the opening brace — could be on this line or a subsequent line.
            let after_row = after_row_raw.trim();
            let block_start_line;
            let mut block_content = String::new();

            if let Some(rest) = after_row.strip_prefix('{') {
                // Opening brace on same line as `row`.
                block_content.push_str(rest);
                block_content.push('\n');
                block_start_line = line_num;
                i += 1;
            } else if after_row.is_empty() {
                // Expect `{` on the next non-empty line.
                i += 1;
                while i < lines.len() && lines[i].1.is_empty() {
                    i += 1;
                }
                if i >= lines.len() || !lines[i].1.starts_with('{') {
                    bail!("line {line_num}: expected '{{' after 'row'");
                }
                let brace_line = lines[i].1;
                block_content.push_str(&brace_line[1..]);
                block_content.push('\n');
                block_start_line = lines[i].0;
                i += 1;
            } else {
                bail!("line {line_num}: expected '{{' after 'row'");
            }

            // Accumulate lines until we find the closing `}`.
            let mut found_close = false;
            while i < lines.len() {
                let (_ln, l) = lines[i];
                if let Some(before) = l.strip_suffix('}') {
                    block_content.push_str(before);
                    block_content.push('\n');
                    found_close = true;
                    i += 1;
                    break;
                } else if l == "}" {
                    found_close = true;
                    i += 1;
                    break;
                } else {
                    block_content.push_str(l);
                    block_content.push('\n');
                    i += 1;
                }
            }

            if !found_close {
                bail!("line {block_start_line}: unterminated row block (missing '}}')");
            }

            let mut lanes = Vec::new();
            for block_line in block_content.lines() {
                let bl = block_line.trim();
                if bl.is_empty() {
                    continue;
                }
                if let Some(rest) = bl.strip_prefix("layer ") {
                    let lane = parse_lane(rest)
                        .with_context(|| format!("in row block at line {block_start_line}"))?;
                    lanes.push(lane);
                } else {
                    bail!("line {block_start_line}: unexpected content in row block: {bl}");
                }
            }

            if lanes.is_empty() {
                bail!("line {block_start_line}: row block must contain at least one layer");
            }

            rows.push(Row { lanes });
        } else if let Some(rest) = line.strip_prefix("layer ") {
            let lane = parse_lane(rest).with_context(|| format!("line {line_num}"))?;
            rows.push(Row { lanes: vec![lane] });
            i += 1;
        } else if line.contains(" -> ") {
            let dep = parse_dependency(line).with_context(|| format!("line {line_num}"))?;
            dependencies.push(dep);
            i += 1;
        } else {
            bail!("line {line_num}: unrecognized syntax: {line}");
        }
    }

    Ok(Diagram {
        title,
        rows,
        dependencies,
    })
}

fn parse_lane(input: &str) -> Result<Lane> {
    // Expected: "Name" [comp1, comp2("Label"), ...]
    let input = input.trim();

    let Some(name_start) = input.find('"') else {
        bail!("expected quoted layer name");
    };
    let rest = &input[name_start + 1..];
    let Some(name_end) = rest.find('"') else {
        bail!("unterminated layer name string");
    };
    let name = rest[..name_end].to_string();
    let rest = rest[name_end + 1..].trim();

    let Some(rest) = rest.strip_prefix('[') else {
        bail!("expected '[' after layer name");
    };
    let Some(rest) = rest.strip_suffix(']') else {
        bail!("expected ']' to close component list");
    };

    let components = parse_components(rest)?;

    Ok(Lane { name, components })
}

fn parse_components(input: &str) -> Result<Vec<Component>> {
    let mut components = Vec::new();
    // Split by commas, but respect parentheses
    let mut depth = 0;
    let mut current = String::new();

    for ch in input.chars() {
        match ch {
            '(' => {
                depth += 1;
                current.push(ch);
            }
            ')' => {
                depth -= 1;
                current.push(ch);
            }
            ',' if depth == 0 => {
                let comp = parse_component(current.trim())?;
                components.push(comp);
                current.clear();
            }
            _ => current.push(ch),
        }
    }

    let last = current.trim();
    if !last.is_empty() {
        components.push(parse_component(last)?);
    }

    Ok(components)
}

fn parse_component(input: &str) -> Result<Component> {
    // Either: id("Label") or just id
    if let Some(paren_pos) = input.find('(') {
        let id = input[..paren_pos].trim().to_string();
        let rest = &input[paren_pos + 1..];
        let rest = rest.trim();
        let Some(rest) = rest.strip_prefix('"') else {
            bail!("expected quoted label in component '{id}'");
        };
        let Some(label_end) = rest.find('"') else {
            bail!("unterminated label in component '{id}'");
        };
        let label = rest[..label_end].to_string();
        Ok(Component { id, label })
    } else {
        let id = input.trim().to_string();
        let label = id.clone();
        Ok(Component { id, label })
    }
}

fn parse_dependency(line: &str) -> Result<Dependency> {
    let parts: Vec<&str> = line.splitn(2, " -> ").collect();
    if parts.len() != 2 {
        bail!("expected 'src -> dst' dependency syntax");
    }
    Ok(Dependency {
        from: parts[0].trim().to_string(),
        to: parts[1].trim().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_basic() {
        let input = r#"
# My Diagram

layer "Top" [a("Alpha"), b("Beta")]
layer "Bottom" [c("Gamma")]

a -> c
b -> c
"#;
        let diagram = parse(input).unwrap();
        assert_eq!(diagram.title.as_deref(), Some("My Diagram"));
        assert_eq!(diagram.rows.len(), 2);
        assert_eq!(diagram.rows[0].lanes.len(), 1);
        assert_eq!(diagram.rows[0].lanes[0].components.len(), 2);
        assert_eq!(diagram.rows[0].lanes[0].components[0].id, "a");
        assert_eq!(diagram.rows[0].lanes[0].components[0].label, "Alpha");
        assert_eq!(diagram.dependencies.len(), 2);
    }

    #[test]
    fn test_parse_row_block() {
        let input = r#"
# Multi-Lane Test

layer "Top" [a("Alpha")]

row {
  layer "Left" [b("Beta")]
  layer "Right" [c("Gamma")]
}

layer "Bottom" [d("Delta")]

a -> b
a -> c
b -> d
c -> d
"#;
        let diagram = parse(input).unwrap();
        assert_eq!(diagram.title.as_deref(), Some("Multi-Lane Test"));
        assert_eq!(diagram.rows.len(), 3);
        // First row: single lane
        assert_eq!(diagram.rows[0].lanes.len(), 1);
        assert_eq!(diagram.rows[0].lanes[0].name, "Top");
        // Second row: two lanes
        assert_eq!(diagram.rows[1].lanes.len(), 2);
        assert_eq!(diagram.rows[1].lanes[0].name, "Left");
        assert_eq!(diagram.rows[1].lanes[1].name, "Right");
        // Third row: single lane
        assert_eq!(diagram.rows[2].lanes.len(), 1);
        assert_eq!(diagram.rows[2].lanes[0].name, "Bottom");
        assert_eq!(diagram.dependencies.len(), 4);
    }

    #[test]
    fn test_parse_row_block_brace_on_next_line() {
        let input = r#"
row
{
  layer "A" [x]
  layer "B" [y]
}
"#;
        let diagram = parse(input).unwrap();
        assert_eq!(diagram.rows.len(), 1);
        assert_eq!(diagram.rows[0].lanes.len(), 2);
    }

    #[test]
    fn test_parse_row_block_brace_on_same_line() {
        let input = r#"
row {
  layer "A" [x]
}
"#;
        let diagram = parse(input).unwrap();
        assert_eq!(diagram.rows.len(), 1);
        assert_eq!(diagram.rows[0].lanes.len(), 1);
        assert_eq!(diagram.rows[0].lanes[0].name, "A");
    }
}
