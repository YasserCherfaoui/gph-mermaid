use std::collections::BTreeMap;

use crate::ast::*;

/// Parse a Mermaid diagram source string. Returns `None` if empty or unsupported.
pub fn parse(source: &str) -> Option<Diagram> {
    let lines: Vec<&str> = source
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("%%"))
        .collect();
    let header = *lines.first()?;
    let lower = header.to_ascii_lowercase();

    if lower.starts_with("flowchart") || lower.starts_with("graph") {
        parse_flowchart(&lines).map(Diagram::Flowchart)
    } else if lower.starts_with("sequencediagram") {
        parse_sequence(&lines[1..]).map(Diagram::Sequence)
    } else if lower.starts_with("statediagram") {
        parse_state(&lines[1..]).map(Diagram::State)
    } else if lower.starts_with("pie") {
        parse_pie(&lines).map(Diagram::Pie)
    } else {
        None
    }
}

fn parse_flowchart(lines: &[&str]) -> Option<Flowchart> {
    let lower = lines[0].to_ascii_lowercase();
    let rest = lower
        .strip_prefix("flowchart")
        .or_else(|| lower.strip_prefix("graph"))?
        .trim();
    let dir = match rest {
        "lr" | "rl" => FlowDir::Horizontal,
        "td" | "tb" | "bt" | "" => FlowDir::Vertical,
        _ => return None,
    };

    let mut nodes: BTreeMap<String, FlowNode> = BTreeMap::new();
    let mut edges = Vec::new();
    let mut subgraphs = Vec::new();
    let mut current_subgraph: Option<String> = None;

    for &line in &lines[1..] {
        let l_lower = line.to_ascii_lowercase();
        if l_lower.starts_with("subgraph") {
            let title = line[8..].trim().trim_matches('"').to_string();
            let sg_name = if title.is_empty() {
                "Group".to_string()
            } else {
                title
            };
            if !subgraphs.contains(&sg_name) {
                subgraphs.push(sg_name.clone());
            }
            current_subgraph = Some(sg_name);
            continue;
        }
        if l_lower == "end" {
            current_subgraph = None;
            continue;
        }

        if let Some((lhs, style, rhs)) = split_flow_edge(line) {
            let (edge_label, to_raw) = extract_edge_label(rhs);
            let from_id = register_node(lhs, current_subgraph.as_deref(), &mut nodes);
            let to_id = register_node(to_raw, current_subgraph.as_deref(), &mut nodes);
            if !from_id.is_empty() && !to_id.is_empty() {
                edges.push(FlowEdge {
                    from: from_id,
                    to: to_id,
                    label: edge_label,
                    style,
                });
            }
        } else {
            let _ = register_node(line, current_subgraph.as_deref(), &mut nodes);
        }
    }

    if nodes.is_empty() {
        return None;
    }

    Some(Flowchart {
        dir,
        nodes,
        edges,
        subgraphs,
    })
}

fn split_flow_edge(line: &str) -> Option<(&str, EdgeStyle, &str)> {
    let patterns = [
        ("-.->", EdgeStyle::Dashed),
        ("==>", EdgeStyle::Thick),
        ("-->", EdgeStyle::Solid),
        ("---", EdgeStyle::Undirected),
        ("->", EdgeStyle::Solid),
    ];
    for (arrow, style) in patterns {
        if let Some((lhs, rhs)) = line.split_once(arrow) {
            return Some((lhs.trim(), style, rhs.trim()));
        }
    }
    None
}

fn extract_edge_label(rhs: &str) -> (Option<String>, &str) {
    if let Some(after) = rhs.strip_prefix('|') {
        if let Some((lbl, rest)) = after.split_once('|') {
            let clean = lbl.trim();
            return (
                (!clean.is_empty()).then(|| clean.to_string()),
                rest.trim(),
            );
        }
    }
    (None, rhs.trim())
}

fn register_node(
    raw: &str,
    subgraph: Option<&str>,
    nodes: &mut BTreeMap<String, FlowNode>,
) -> String {
    let trimmed = raw.trim().trim_end_matches(';');
    if trimmed.is_empty() {
        return String::new();
    }

    // Order matters: check two-char delimiters before single-char ones.
    let shapes = [
        ("([", "])", NodeShape::Stadium),
        ("((", "))", NodeShape::Circle),
        ("[", "]", NodeShape::Rect),
        ("(", ")", NodeShape::Rounded),
        ("{", "}", NodeShape::Diamond),
    ];

    for (open, close, shape) in shapes {
        if let Some((id_part, rest)) = trimmed.split_once(open) {
            let id = id_part.trim();
            if let Some(inner) = rest.strip_suffix(close) {
                let label = inner.trim().trim_matches('"').to_string();
                let final_label = if label.is_empty() {
                    id.to_string()
                } else {
                    label
                };
                if !id.is_empty() {
                    nodes.insert(
                        id.to_string(),
                        FlowNode {
                            id: id.to_string(),
                            label: final_label,
                            shape,
                            subgraph: subgraph.map(ToString::to_string),
                        },
                    );
                    return id.to_string();
                }
            }
        }
    }

    let id = trimmed.to_string();
    nodes.entry(id.clone()).or_insert_with(|| FlowNode {
        id: id.clone(),
        label: id.clone(),
        shape: NodeShape::Rect,
        subgraph: subgraph.map(ToString::to_string),
    });
    id
}

fn parse_sequence(lines: &[&str]) -> Option<SequenceDiagram> {
    let mut participants: Vec<SequenceParticipant> = Vec::new();
    let mut messages = Vec::new();

    let ensure_participant = |list: &mut Vec<SequenceParticipant>, id: &str, label: Option<&str>| {
        if let Some(existing) = list.iter_mut().find(|p| p.id == id) {
            if let Some(lbl) = label {
                existing.label = lbl.to_string();
            }
        } else {
            list.push(SequenceParticipant {
                id: id.to_string(),
                label: label.unwrap_or(id).to_string(),
            });
        }
    };

    for &line in lines {
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("participant ") || lower.starts_with("actor ") {
            let rest = line.split_once(' ').map(|(_, r)| r.trim()).unwrap_or("");
            if let Some((id, lbl)) = rest.split_once(" as ") {
                ensure_participant(&mut participants, id.trim(), Some(lbl.trim()));
            } else if !rest.is_empty() {
                ensure_participant(&mut participants, rest, None);
            }
            continue;
        }

        let arrow_match = [
            ("-->>", true),
            ("->>", false),
            ("-->", true),
            ("->", false),
        ]
        .into_iter()
        .find_map(|(a, dashed)| line.split_once(a).map(|(l, r)| (l, r, dashed)));

        if let Some((lhs, rhs, dashed)) = arrow_match {
            let from = lhs.trim();
            let (to, text) = match rhs.split_once(':') {
                Some((t, m)) => (t.trim(), m.trim()),
                None => (rhs.trim(), ""),
            };
            if !from.is_empty() && !to.is_empty() {
                ensure_participant(&mut participants, from, None);
                ensure_participant(&mut participants, to, None);
                messages.push(SequenceMessage {
                    from: from.to_string(),
                    to: to.to_string(),
                    text: text.to_string(),
                    dashed,
                });
            }
        }
    }

    if participants.is_empty() && messages.is_empty() {
        return None;
    }
    Some(SequenceDiagram {
        participants,
        messages,
    })
}

fn parse_state(lines: &[&str]) -> Option<StateDiagram> {
    let mut transitions = Vec::new();
    for &line in lines {
        if let Some((lhs, rhs)) = line.split_once("-->") {
            let from = lhs.trim().to_string();
            let (to, label) = match rhs.split_once(':') {
                Some((t, lbl)) => {
                    let clean = lbl.trim();
                    (
                        t.trim().to_string(),
                        (!clean.is_empty()).then(|| clean.to_string()),
                    )
                }
                None => (rhs.trim().to_string(), None),
            };
            if !from.is_empty() && !to.is_empty() {
                transitions.push(StateTransition { from, to, label });
            }
        }
    }
    if transitions.is_empty() {
        None
    } else {
        Some(StateDiagram { transitions })
    }
}

fn parse_pie(lines: &[&str]) -> Option<PieChart> {
    let mut title = None;
    let mut slices = Vec::new();

    for &line in &lines[1..] {
        if let Some(t) = line
            .strip_prefix("title ")
            .or_else(|| line.strip_prefix("TITLE "))
        {
            let clean = t.trim().trim_matches('"');
            if !clean.is_empty() {
                title = Some(clean.to_string());
            }
            continue;
        }
        if let Some((lbl_raw, val_raw)) = line.split_once(':') {
            let label = lbl_raw.trim().trim_matches('"').to_string();
            if let Ok(value) = val_raw.trim().parse::<f64>() {
                if !label.is_empty() && value >= 0.0 {
                    slices.push(PieSlice { label, value });
                }
            }
        }
    }

    if slices.is_empty() {
        None
    } else {
        Some(PieChart { title, slices })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_flowchart_shapes_edges_and_subgraphs() {
        let src = r#"
            flowchart LR
            subgraph Core
              A[Start] -->|parse| B{Valid?}
              B ==>|ok| C([Done])
            end
        "#;
        let Some(Diagram::Flowchart(fc)) = parse(src) else {
            panic!("expected flowchart");
        };
        assert_eq!(fc.dir, FlowDir::Horizontal);
        assert_eq!(fc.subgraphs, vec!["Core"]);
        assert_eq!(fc.nodes["A"].shape, NodeShape::Rect);
        assert_eq!(fc.nodes["B"].shape, NodeShape::Diamond);
        assert_eq!(fc.nodes["C"].shape, NodeShape::Stadium);
        assert_eq!(fc.edges.len(), 2);
        assert_eq!(fc.edges[1].style, EdgeStyle::Thick);
    }

    #[test]
    fn parses_sequence_state_and_pie() {
        let seq = parse("sequenceDiagram\n  participant U as User\n  U->>App: Hello\n  App-->>U: Hi");
        assert!(matches!(seq, Some(Diagram::Sequence(s)) if s.participants.len() == 2 && s.messages.len() == 2));

        let st = parse("stateDiagram-v2\n  [*] --> Idle\n  Idle --> Running : start");
        assert!(matches!(st, Some(Diagram::State(s)) if s.transitions.len() == 2));

        let pie = parse("pie\n  title Stack\n  \"Rust\" : 70\n  \"TS\" : 30");
        assert!(matches!(pie, Some(Diagram::Pie(p)) if p.title.as_deref() == Some("Stack") && p.slices.len() == 2));
    }
}
