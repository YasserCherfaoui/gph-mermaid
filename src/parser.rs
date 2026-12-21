use std::collections::BTreeMap;

use crate::ast::*;

/// Parse a Mermaid diagram source string. Returns `None` if empty or unsupported.
pub fn parse(source: &str) -> Option<Diagram> {
    let raw_lines: Vec<&str> = source
        .lines()
        .filter(|l| {
            let t = l.trim();
            !t.is_empty() && !t.starts_with("%%")
        })
        .collect();
    let header_raw = raw_lines.first()?.trim();
    let header_lower = header_raw.to_ascii_lowercase();
    let trimmed_lines: Vec<&str> = raw_lines.iter().map(|l| l.trim()).collect();

    if header_lower.starts_with("flowchart") || header_lower.starts_with("graph") {
        parse_flowchart(&trimmed_lines).map(Diagram::Flowchart)
    } else if header_lower.starts_with("sequencediagram") {
        parse_sequence(&trimmed_lines[1..]).map(Diagram::Sequence)
    } else if header_lower.starts_with("statediagram") {
        parse_state(&trimmed_lines[1..]).map(Diagram::State)
    } else if header_lower.starts_with("pie") {
        parse_pie(&trimmed_lines).map(Diagram::Pie)
    } else if header_lower.starts_with("classdiagram") {
        parse_class(&trimmed_lines[1..]).map(Diagram::Class)
    } else if header_lower.starts_with("erdiagram") {
        parse_er(&trimmed_lines[1..]).map(Diagram::Er)
    } else if header_lower.starts_with("gantt") {
        parse_gantt(&trimmed_lines[1..]).map(Diagram::Gantt)
    } else if header_lower.starts_with("gitgraph") {
        parse_git_graph(&trimmed_lines[1..]).map(Diagram::GitGraph)
    } else if header_lower.starts_with("mindmap") {
        parse_mindmap(&raw_lines[1..]).map(Diagram::Mindmap)
    } else if header_lower.starts_with("timeline") {
        parse_timeline(&trimmed_lines[1..]).map(Diagram::Timeline)
    } else if header_lower.starts_with("journey") {
        parse_journey(&trimmed_lines[1..]).map(Diagram::Journey)
    } else {
        None
    }
}

// ============================================================================
// Flowchart / Graph
// ============================================================================

fn parse_flowchart(lines: &[&str]) -> Option<Flowchart> {
    let header_clean = lines[0].trim_end_matches(';').trim().to_ascii_lowercase();
    let rest = header_clean
        .strip_prefix("flowchart")
        .or_else(|| header_clean.strip_prefix("graph"))?
        .trim();
    let (dir, reversed) = match rest {
        "lr" => (FlowDir::Horizontal, false),
        "rl" => (FlowDir::Horizontal, true),
        "td" | "tb" | "" => (FlowDir::Vertical, false),
        "bt" => (FlowDir::Vertical, true),
        _ => (FlowDir::Vertical, false),
    };

    let mut nodes: BTreeMap<String, FlowNode> = BTreeMap::new();
    let mut edges = Vec::new();
    let mut subgraphs = Vec::new();
    let mut subgraph_defs = Vec::new();
    let mut sg_stack: Vec<String> = Vec::new();

    for &raw_line in &lines[1..] {
        // Handle multiple semicolon-separated statements on a single line.
        for stmt in split_semicolons_outside_quotes(raw_line) {
            let line = stmt.trim();
            if line.is_empty() || line.starts_with("%%") {
                continue;
            }
            let l_lower = line.to_ascii_lowercase();

            if l_lower.starts_with("subgraph")
                && line.as_bytes().get(8).is_some_and(|b| b.is_ascii_whitespace())
            {
                let rest = line[8..].trim();
                let (sg_id, sg_title) = parse_subgraph_header(rest);
                if !subgraphs.contains(&sg_title) {
                    subgraphs.push(sg_title.clone());
                }
                subgraph_defs.push(SubgraphDef {
                    id: sg_id,
                    title: sg_title.clone(),
                });
                sg_stack.push(sg_title);
                continue;
            }
            if l_lower == "end" {
                sg_stack.pop();
                continue;
            }
            if is_flowchart_directive(&l_lower) {
                continue;
            }

            let current_sg = sg_stack.last().map(String::as_str);
            let chain = tokenize_flow_chain(line);
            if chain.len() == 1 {
                for node_tok in split_ampersand_outside_delims(chain[0].0) {
                    let _ = register_node(node_tok, current_sg, &mut nodes);
                }
            } else if chain.len() > 1 {
                let mut prev_ids: Vec<String> = Vec::new();
                let mut pending_edge: Option<(EdgeStyle, Option<String>)> = None;
                for (seg, next_edge) in chain {
                    let curr_ids: Vec<String> = split_ampersand_outside_delims(seg)
                        .into_iter()
                        .map(|tok| register_node(tok, current_sg, &mut nodes))
                        .filter(|id| !id.is_empty())
                        .collect();
                    if let Some((style, ref label)) = pending_edge {
                        for from in &prev_ids {
                            for to in &curr_ids {
                                edges.push(FlowEdge {
                                    from: from.clone(),
                                    to: to.clone(),
                                    label: label.clone(),
                                    style,
                                });
                            }
                        }
                    }
                    prev_ids = curr_ids;
                    pending_edge = next_edge;
                }
            }
        }
    }

    if nodes.is_empty() {
        return None;
    }

    Some(Flowchart {
        dir,
        reversed,
        nodes,
        edges,
        subgraphs,
        subgraph_defs,
    })
}

fn is_flowchart_directive(lower: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "style ",
        "classdef ",
        "class ",
        "click ",
        "linkstyle ",
        "direction ",
        "accTitle:",
        "acctitle:",
        "accdescr:",
    ];
    PREFIXES.iter().any(|p| lower.starts_with(p))
}

fn parse_subgraph_header(rest: &str) -> (String, String) {
    if rest.is_empty() {
        return ("group".to_string(), "Group".to_string());
    }
    if let Some((id_part, bracket_rest)) = rest.split_once('[') {
        if let Some(title) = bracket_rest.strip_suffix(']') {
            let id = id_part.trim().to_string();
            let clean_title = title.trim().trim_matches('"').to_string();
            return (
                if id.is_empty() { clean_title.clone() } else { id },
                clean_title,
            );
        }
    }
    let clean = rest.trim().trim_matches('"').to_string();
    (clean.clone(), clean)
}

fn split_semicolons_outside_quotes(line: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut in_quote = false;
    let mut bracket_depth: usize = 0;
    for (i, ch) in line.char_indices() {
        match ch {
            '"' => in_quote = !in_quote,
            '[' | '(' | '{' if !in_quote => bracket_depth += 1,
            ']' | ')' | '}' if !in_quote => bracket_depth = bracket_depth.saturating_sub(1),
            ';' if !in_quote && bracket_depth == 0 => {
                out.push(&line[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&line[start..]);
    out
}

fn split_ampersand_outside_delims(seg: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut in_quote = false;
    let mut depth: usize = 0;
    for (i, ch) in seg.char_indices() {
        match ch {
            '"' => in_quote = !in_quote,
            '[' | '(' | '{' if !in_quote => depth += 1,
            ']' | ')' | '}' if !in_quote => depth = depth.saturating_sub(1),
            '&' if !in_quote && depth == 0 => {
                let piece = seg[start..i].trim();
                if !piece.is_empty() {
                    out.push(piece);
                }
                start = i + 1;
            }
            _ => {}
        }
    }
    let tail = seg[start..].trim();
    if !tail.is_empty() {
        out.push(tail);
    }
    out
}

/// Tokenize a line into a sequence of `(node_expr, Option<(edge_style, edge_label)>)`.
/// Supports chained arrows (`A --> B -->|yes| C`), inline labels (`A -- text --> B`,
/// `A -. text .-> B`, `A == text ==> B`), and all standard Mermaid arrow operators.
fn tokenize_flow_chain(line: &str) -> Vec<(&str, Option<(EdgeStyle, Option<String>)>)> {
    let bytes = line.as_bytes();
    let mut segments: Vec<(&str, Option<(EdgeStyle, Option<String>)>)> = Vec::new();
    let mut seg_start = 0;
    let mut i = 0;
    let mut in_quote = false;
    let mut depth: usize = 0;

    while i < bytes.len() {
        let ch = bytes[i] as char;
        if ch == '"' {
            in_quote = !in_quote;
            i += 1;
            continue;
        }
        if !in_quote {
            if matches!(ch, '[' | '(' | '{') {
                depth += 1;
                i += 1;
                continue;
            }
            if matches!(ch, ']' | ')' | '}') {
                depth = depth.saturating_sub(1);
                i += 1;
                continue;
            }
        }

        if !in_quote && depth == 0 {
            if let Some((consumed, style, inline_lbl)) = match_flow_arrow(&line[i..]) {
                let lhs = line[seg_start..i].trim();
                let mut next_i = i + consumed;
                let mut label = inline_lbl;
                // Check for |label| immediately after the arrow.
                let after_ws = line[next_i..].trim_start();
                let ws_len = line[next_i..].len() - after_ws.len();
                if label.is_none() {
                    if let Some(after_pipe) = after_ws.strip_prefix('|') {
                        if let Some((lbl, _)) = after_pipe.split_once('|') {
                            let clean = lbl.trim();
                            if !clean.is_empty() {
                                label = Some(clean.to_string());
                            }
                            next_i += ws_len + 1 + lbl.len() + 1;
                        }
                    }
                }
                if !lhs.is_empty() {
                    segments.push((lhs, Some((style, label))));
                }
                seg_start = next_i;
                i = next_i;
                continue;
            }
        }
        i += line[i..].chars().next().map_or(1, char::len_utf8);
    }

    let tail = line[seg_start..].trim();
    if !tail.is_empty() {
        segments.push((tail, None));
    }
    segments
}

fn match_flow_arrow(s: &str) -> Option<(usize, EdgeStyle, Option<String>)> {
    // Inline labeled arrows: `-- text -->`, `-. text .->`, `== text ==>`, `-- text ---`
    let inline_patterns: &[(&str, &str, EdgeStyle)] = &[
        ("-- ", " -->", EdgeStyle::Solid),
        ("-- ", " ---", EdgeStyle::Undirected),
        ("-. ", " .->", EdgeStyle::Dashed),
        ("== ", " ==>", EdgeStyle::Thick),
    ];
    for &(open, close, style) in inline_patterns {
        if let Some(rest) = s.strip_prefix(open) {
            if let Some(end_pos) = rest.find(close) {
                let lbl = rest[..end_pos].trim();
                // Ensure the label doesn't span across another arrow delimiter.
                if !lbl.is_empty() && !lbl.contains("-->") && !lbl.contains("==>") && !lbl.contains("-.->") {
                    let total = open.len() + end_pos + close.len();
                    return Some((total, style, Some(lbl.to_string())));
                }
            }
        }
    }

    // Standard arrows (longest prefixes first).
    const ARROWS: &[(&str, EdgeStyle)] = &[
        ("<-->", EdgeStyle::Bidirectional),
        ("o--o", EdgeStyle::CircleEnd),
        ("x--x", EdgeStyle::CrossEnd),
        ("-.->", EdgeStyle::Dashed),
        ("-..->", EdgeStyle::Dashed),
        ("==>", EdgeStyle::Thick),
        ("===>", EdgeStyle::Thick),
        ("-->", EdgeStyle::Solid),
        ("--->", EdgeStyle::Solid),
        ("---", EdgeStyle::Undirected),
        ("===", EdgeStyle::Thick),
        ("-.-", EdgeStyle::Dashed),
        ("--o", EdgeStyle::CircleEnd),
        ("--x", EdgeStyle::CrossEnd),
        ("->", EdgeStyle::Solid),
    ];
    for &(pat, style) in ARROWS {
        if s.starts_with(pat) {
            return Some((pat.len(), style, None));
        }
    }
    None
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

    // Strip trailing :::className shorthand.
    let without_class = match trimmed.find(":::") {
        Some(pos) => trimmed[..pos].trim(),
        None => trimmed,
    };
    if without_class.is_empty() {
        return String::new();
    }

    // Order matters: check longer/multi-char delimiters first.
    const SHAPES: &[(&str, &str, NodeShape)] = &[
        ("(((", ")))", NodeShape::DoubleCircle),
        ("([", "])", NodeShape::Stadium),
        ("[[", "]]", NodeShape::Subroutine),
        ("[(", ")]", NodeShape::Cylinder),
        ("((", "))", NodeShape::Circle),
        ("{{", "}}", NodeShape::Hexagon),
        ("[/", "/]", NodeShape::Parallelogram),
        ("[\\", "\\]", NodeShape::Parallelogram),
        ("[/", "\\]", NodeShape::Trapezoid),
        ("[\\", "/]", NodeShape::Trapezoid),
        ("[", "]", NodeShape::Rect),
        ("(", ")", NodeShape::Rounded),
        ("{", "}", NodeShape::Diamond),
        (">", "]", NodeShape::Asymmetric),
    ];

    for &(open, close, shape) in SHAPES {
        if let Some((id_part, rest)) = without_class.split_once(open) {
            let id = id_part.trim();
            if let Some(inner) = rest.strip_suffix(close) {
                let label = clean_node_label(inner);
                let final_label = if label.is_empty() {
                    id.to_string()
                } else {
                    label
                };
                if !id.is_empty() && !id.contains(' ') {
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

    let id = without_class.to_string();
    nodes.entry(id.clone()).or_insert_with(|| FlowNode {
        id: id.clone(),
        label: id.clone(),
        shape: NodeShape::Rect,
        subgraph: subgraph.map(ToString::to_string),
    });
    id
}

fn clean_node_label(raw: &str) -> String {
    raw.trim()
        .trim_matches('"')
        .replace("<br/>", "\n")
        .replace("<br />", "\n")
        .replace("<br>", "\n")
        .replace("&quot;", "\"")
}

// ============================================================================
// Sequence Diagram
// ============================================================================

fn parse_sequence(lines: &[&str]) -> Option<SequenceDiagram> {
    let mut participants: Vec<SequenceParticipant> = Vec::new();
    let mut messages = Vec::new();
    let mut items = Vec::new();
    let mut autonumber = false;

    let ensure_participant =
        |list: &mut Vec<SequenceParticipant>, id: &str, label: Option<&str>, is_actor: bool| {
            let clean_id = id.trim();
            if clean_id.is_empty() {
                return;
            }
            if let Some(existing) = list.iter_mut().find(|p| p.id == clean_id) {
                if let Some(lbl) = label {
                    existing.label = lbl.trim_matches('"').to_string();
                }
                if is_actor {
                    existing.is_actor = true;
                }
            } else {
                list.push(SequenceParticipant {
                    id: clean_id.to_string(),
                    label: label.unwrap_or(clean_id).trim_matches('"').to_string(),
                    is_actor,
                });
            }
        };

    for &line in lines {
        let lower = line.to_ascii_lowercase();
        if lower == "autonumber" {
            autonumber = true;
            continue;
        }
        if lower.starts_with("activate ")
            || lower.starts_with("deactivate ")
            || lower.starts_with("title ")
        {
            continue;
        }
        if lower.starts_with("participant ") || lower.starts_with("actor ") {
            let is_actor = lower.starts_with("actor ");
            let rest = line.split_once(' ').map(|(_, r)| r.trim()).unwrap_or("");
            if let Some((id, lbl)) = rest.split_once(" as ") {
                ensure_participant(&mut participants, id, Some(lbl.trim()), is_actor);
            } else if !rest.is_empty() {
                ensure_participant(&mut participants, rest, None, is_actor);
            }
            continue;
        }
        if lower.starts_with("note ") {
            if let Some(note) = parse_sequence_note(line) {
                for p in &note.participants {
                    ensure_participant(&mut participants, p, None, false);
                }
                items.push(SequenceItem::Note(note));
            }
            continue;
        }
        for kind in ["loop", "alt", "opt", "par", "critical", "break", "rect"] {
            if lower == kind || lower.starts_with(&format!("{kind} ")) {
                let label = line[kind.len()..].trim().to_string();
                items.push(SequenceItem::BlockStart {
                    kind: kind.to_string(),
                    label,
                });
                break;
            }
        }
        if lower == "else" || lower.starts_with("else ") || lower == "and" || lower.starts_with("and ") {
            let label = line.split_once(' ').map(|(_, r)| r.trim()).unwrap_or("").to_string();
            items.push(SequenceItem::BlockElse { label });
            continue;
        }
        if lower == "end" {
            items.push(SequenceItem::BlockEnd);
            continue;
        }

        const ARROWS: &[(&str, bool, SequenceArrow)] = &[
            ("-->>", true, SequenceArrow::Dashed),
            ("->>", false, SequenceArrow::Solid),
            ("--x", true, SequenceArrow::CrossDashed),
            ("-x", false, SequenceArrow::CrossSolid),
            ("--)", true, SequenceArrow::OpenDashed),
            ("-)", false, SequenceArrow::OpenSolid),
            ("-->", true, SequenceArrow::Dashed),
            ("->", false, SequenceArrow::Solid),
        ];
        let arrow_match = ARROWS
            .iter()
            .find_map(|&(a, dashed, arrow)| line.split_once(a).map(|(l, r)| (l, r, dashed, arrow)));

        if let Some((lhs, rhs, dashed, arrow)) = arrow_match {
            let from = lhs.trim();
            let rhs_clean = rhs.trim_start_matches('+').trim_start_matches('-').trim();
            let (to, text) = match rhs_clean.split_once(':') {
                Some((t, m)) => (t.trim(), m.trim()),
                None => (rhs_clean, ""),
            };
            if !from.is_empty() && !to.is_empty() {
                ensure_participant(&mut participants, from, None, false);
                ensure_participant(&mut participants, to, None, false);
                let msg = SequenceMessage {
                    from: from.to_string(),
                    to: to.to_string(),
                    text: text.to_string(),
                    dashed,
                    arrow,
                };
                messages.push(msg.clone());
                items.push(SequenceItem::Message(msg));
            }
        }
    }

    if participants.is_empty() && messages.is_empty() {
        return None;
    }
    Some(SequenceDiagram {
        participants,
        messages,
        items,
        autonumber,
    })
}

fn parse_sequence_note(line: &str) -> Option<SequenceNote> {
    let (head, text) = line.split_once(':')?;
    let rest = head[5..].trim();
    let lower = rest.to_ascii_lowercase();
    let (placement, target) = if let Some(r) = lower.strip_prefix("right of ") {
        ("right", rest[rest.len() - r.len()..].trim())
    } else if let Some(r) = lower.strip_prefix("left of ") {
        ("left", rest[rest.len() - r.len()..].trim())
    } else if let Some(r) = lower.strip_prefix("over ") {
        ("over", rest[rest.len() - r.len()..].trim())
    } else {
        return None;
    };
    let participants: Vec<String> = target
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if participants.is_empty() {
        return None;
    }
    Some(SequenceNote {
        participants,
        placement: placement.to_string(),
        text: text.trim().to_string(),
    })
}

// ============================================================================
// State Diagram
// ============================================================================

fn parse_state(lines: &[&str]) -> Option<StateDiagram> {
    let mut dir = FlowDir::Vertical;
    let mut aliases: BTreeMap<String, String> = BTreeMap::new();
    let mut transitions = Vec::new();
    let mut prefix_stack: Vec<String> = Vec::new();

    for &line in lines {
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("direction ") {
            let d = lower[10..].trim();
            dir = if matches!(d, "lr" | "rl") {
                FlowDir::Horizontal
            } else {
                FlowDir::Vertical
            };
            continue;
        }
        if lower.starts_with("note ") || lower == "end note" {
            continue;
        }
        if lower.starts_with("state ") {
            let rest = line[6..].trim();
            if let Some(name) = rest.strip_suffix('{') {
                prefix_stack.push(name.trim().to_string());
                continue;
            }
            if let Some((desc, id)) = rest.split_once(" as ") {
                aliases.insert(id.trim().to_string(), desc.trim().trim_matches('"').to_string());
                continue;
            }
        }
        if line == "}" {
            prefix_stack.pop();
            continue;
        }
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
        Some(StateDiagram {
            dir,
            aliases,
            transitions,
        })
    }
}

// ============================================================================
// Pie Chart
// ============================================================================

fn parse_pie(lines: &[&str]) -> Option<PieChart> {
    let header_lower = lines[0].to_ascii_lowercase();
    let show_data = header_lower.contains("showdata");
    let mut title = header_lower
        .find("title ")
        .map(|pos| lines[0][pos + 6..].trim().trim_matches('"').to_string())
        .filter(|s| !s.is_empty());
    let mut slices = Vec::new();

    for &line in &lines[1..] {
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("title ") {
            let clean = line[6..].trim().trim_matches('"');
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
        Some(PieChart {
            title,
            show_data,
            slices,
        })
    }
}

// ============================================================================
// Class Diagram
// ============================================================================

fn parse_class(lines: &[&str]) -> Option<ClassDiagram> {
    let mut classes: BTreeMap<String, ClassDef> = BTreeMap::new();
    let mut relations = Vec::new();
    let mut current_class: Option<String> = None;

    for &line in lines {
        if let Some(ref cls_name) = current_class {
            if line == "}" {
                current_class = None;
            } else if !line.is_empty() {
                classes
                    .entry(cls_name.clone())
                    .or_insert_with(|| ClassDef {
                        name: cls_name.clone(),
                        members: Vec::new(),
                    })
                    .members
                    .push(line.to_string());
            }
            continue;
        }

        if let Some(rest) = line.strip_prefix("class ") {
            let name = rest.trim_end_matches('{').trim();
            if !name.is_empty() {
                classes.entry(name.to_string()).or_insert_with(|| ClassDef {
                    name: name.to_string(),
                    members: Vec::new(),
                });
                if rest.ends_with('{') {
                    current_class = Some(name.to_string());
                }
            }
            continue;
        }

        const REL_ARROWS: &[&str] = &[
            "<|--", "--|>", "<|..", "..|>", "*--", "--*", "o--", "--o", "<--", "-->", "<..", "..>",
            "--", "..",
        ];
        if let Some((lhs, arrow, rhs)) = REL_ARROWS
            .iter()
            .find_map(|&a| line.split_once(a).map(|(l, r)| (l.trim(), a, r.trim())))
        {
            let (to_raw, label) = match rhs.split_once(':') {
                Some((t, lbl)) => (t.trim(), (!lbl.trim().is_empty()).then(|| lbl.trim().to_string())),
                None => (rhs, None),
            };
            let from = lhs.split_whitespace().next().unwrap_or(lhs).to_string();
            let to = to_raw.split_whitespace().next().unwrap_or(to_raw).to_string();
            if !from.is_empty() && !to.is_empty() {
                classes.entry(from.clone()).or_insert_with(|| ClassDef {
                    name: from.clone(),
                    members: Vec::new(),
                });
                classes.entry(to.clone()).or_insert_with(|| ClassDef {
                    name: to.clone(),
                    members: Vec::new(),
                });
                relations.push(ClassRelation {
                    from,
                    to,
                    arrow: arrow.to_string(),
                    label,
                });
            }
            continue;
        }

        if let Some((cls, member)) = line.split_once(':') {
            let name = cls.trim().to_string();
            let m = member.trim();
            if !name.is_empty() && !m.is_empty() && !name.contains(' ') {
                classes
                    .entry(name.clone())
                    .or_insert_with(|| ClassDef {
                        name,
                        members: Vec::new(),
                    })
                    .members
                    .push(m.to_string());
            }
        }
    }

    if classes.is_empty() {
        None
    } else {
        Some(ClassDiagram { classes, relations })
    }
}

// ============================================================================
// ER Diagram
// ============================================================================

fn parse_er(lines: &[&str]) -> Option<ErDiagram> {
    let mut entities: BTreeMap<String, ErEntity> = BTreeMap::new();
    let mut relations = Vec::new();
    let mut current_entity: Option<String> = None;

    for &line in lines {
        if let Some(ref ent) = current_entity {
            if line == "}" {
                current_entity = None;
            } else if !line.is_empty() {
                entities
                    .entry(ent.clone())
                    .or_insert_with(|| ErEntity {
                        name: ent.clone(),
                        attributes: Vec::new(),
                    })
                    .attributes
                    .push(line.to_string());
            }
            continue;
        }

        if let Some(name_part) = line.strip_suffix('{') {
            let name = name_part.trim().to_string();
            if !name.is_empty() {
                entities.entry(name.clone()).or_insert_with(|| ErEntity {
                    name: name.clone(),
                    attributes: Vec::new(),
                });
                current_entity = Some(name);
            }
            continue;
        }

        // Relationship line: `CUSTOMER ||--o{ ORDER : places`
        if let Some((rel_part, label_part)) = line.split_once(':') {
            let tokens: Vec<&str> = rel_part.split_whitespace().collect();
            if tokens.len() >= 3 {
                let from = tokens[0].to_string();
                let cardinality = tokens[1].to_string();
                let to = tokens[2].to_string();
                entities.entry(from.clone()).or_insert_with(|| ErEntity {
                    name: from.clone(),
                    attributes: Vec::new(),
                });
                entities.entry(to.clone()).or_insert_with(|| ErEntity {
                    name: to.clone(),
                    attributes: Vec::new(),
                });
                relations.push(ErRelation {
                    from,
                    to,
                    cardinality,
                    label: label_part.trim().trim_matches('"').to_string(),
                });
            }
        }
    }

    if entities.is_empty() {
        None
    } else {
        Some(ErDiagram {
            entities,
            relations,
        })
    }
}

// ============================================================================
// Gantt Chart
// ============================================================================

fn parse_gantt(lines: &[&str]) -> Option<GanttChart> {
    let mut title = None;
    let mut section = "Tasks".to_string();
    let mut tasks = Vec::new();
    let mut cursor = 0usize;

    for &line in lines {
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("title ") {
            title = Some(line[6..].trim().to_string());
            continue;
        }
        if lower.starts_with("section ") {
            section = line[8..].trim().to_string();
            continue;
        }
        if lower.starts_with("dateformat ") || lower.starts_with("axisformat ") {
            continue;
        }
        if let Some((label_raw, meta)) = line.split_once(':') {
            let label = label_raw.trim().to_string();
            if label.is_empty() {
                continue;
            }
            let parts: Vec<&str> = meta.split(',').map(str::trim).collect();
            let done = parts.iter().any(|p| p.eq_ignore_ascii_case("done"));
            let active = parts.iter().any(|p| p.eq_ignore_ascii_case("active"));
            let crit = parts.iter().any(|p| p.eq_ignore_ascii_case("crit"));
            let dur = parts
                .iter()
                .rev()
                .find_map(|p| p.strip_suffix('d').and_then(|n| n.parse::<usize>().ok()))
                .unwrap_or(2)
                .max(1);
            tasks.push(GanttTask {
                section: section.clone(),
                label,
                done,
                active,
                crit,
                start_idx: cursor,
                duration: dur,
            });
            cursor += (dur / 2).max(1);
        }
    }

    if tasks.is_empty() {
        None
    } else {
        Some(GanttChart { title, tasks })
    }
}

// ============================================================================
// Git Graph
// ============================================================================

fn parse_git_graph(lines: &[&str]) -> Option<GitGraph> {
    let mut branches = vec!["main".to_string()];
    let mut current_branch = "main".to_string();
    let mut commits = Vec::new();
    let mut idx = 1usize;

    for &line in lines {
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("branch ") {
            let name = line[7..].trim().trim_matches('"').to_string();
            if !name.is_empty() {
                if !branches.contains(&name) {
                    branches.push(name.clone());
                }
                current_branch = name;
            }
        } else if lower.starts_with("checkout ") || lower.starts_with("switch ") {
            let name = line.split_once(' ').map(|(_, r)| r.trim()).unwrap_or("").to_string();
            if !name.is_empty() {
                if !branches.contains(&name) {
                    branches.push(name.clone());
                }
                current_branch = name;
            }
        } else if lower.starts_with("merge ") {
            let from = line[6..].split_whitespace().next().unwrap_or("").to_string();
            commits.push(GitCommit {
                id: format!("M{idx}"),
                branch: current_branch.clone(),
                merge_from: (!from.is_empty()).then_some(from),
                tag: None,
            });
            idx += 1;
        } else if lower == "commit" || lower.starts_with("commit ") {
            let id = extract_quoted_attr(line, "id:")
                .unwrap_or_else(|| format!("C{idx}"));
            let tag = extract_quoted_attr(line, "tag:");
            commits.push(GitCommit {
                id,
                branch: current_branch.clone(),
                merge_from: None,
                tag,
            });
            idx += 1;
        }
    }

    if commits.is_empty() {
        None
    } else {
        Some(GitGraph { branches, commits })
    }
}

fn extract_quoted_attr(line: &str, key: &str) -> Option<String> {
    let pos = line.find(key)?;
    let rest = line[pos + key.len()..].trim();
    if let Some(after) = rest.strip_prefix('"') {
        let end = after.find('"')?;
        return Some(after[..end].to_string());
    }
    rest.split_whitespace().next().map(ToString::to_string)
}

// ============================================================================
// Mindmap
// ============================================================================

fn parse_mindmap(raw_lines: &[&str]) -> Option<Mindmap> {
    let mut nodes = Vec::new();
    let mut indents: Vec<usize> = Vec::new();

    for &raw in raw_lines {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with("%%") {
            continue;
        }
        let indent = raw.len() - raw.trim_start().len();
        while let Some(&top) = indents.last() {
            if indent <= top {
                indents.pop();
            } else {
                break;
            }
        }
        let depth = indents.len();
        indents.push(indent);
        let label = strip_mindmap_delims(trimmed);
        nodes.push(MindmapNode { depth, label });
    }

    if nodes.is_empty() {
        None
    } else {
        Some(Mindmap { nodes })
    }
}

fn strip_mindmap_delims(s: &str) -> String {
    let mut out = s.trim();
    for (open, close) in [("((", "))"), ("(", ")"), ("[", "]"), ("{{", "}}"), ("))", "((")] {
        if let Some(inner) = out.strip_prefix(open).and_then(|r| r.strip_suffix(close)) {
            out = inner.trim();
            break;
        }
    }
    // Strip leading `root` prefix if followed by delimiters.
    if let Some(rest) = out.strip_prefix("root") {
        let r = rest.trim();
        if let Some(inner) = r
            .strip_prefix("((")
            .and_then(|x| x.strip_suffix("))"))
            .or_else(|| r.strip_prefix('(').and_then(|x| x.strip_suffix(')')))
            .or_else(|| r.strip_prefix('[').and_then(|x| x.strip_suffix(']')))
        {
            return inner.trim().to_string();
        }
    }
    out.to_string()
}

// ============================================================================
// Timeline
// ============================================================================

fn parse_timeline(lines: &[&str]) -> Option<Timeline> {
    let mut title = None;
    let mut entries: Vec<TimelineEntry> = Vec::new();

    for &line in lines {
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("title ") {
            title = Some(line[6..].trim().to_string());
            continue;
        }
        if lower.starts_with("section ") {
            continue;
        }
        if let Some((period, event)) = line.split_once(':') {
            let p = period.trim();
            let ev = event.trim();
            if p.is_empty() {
                if let Some(last) = entries.last_mut() {
                    if !ev.is_empty() {
                        last.events.push(ev.to_string());
                    }
                }
            } else {
                entries.push(TimelineEntry {
                    period: p.to_string(),
                    events: if ev.is_empty() {
                        Vec::new()
                    } else {
                        vec![ev.to_string()]
                    },
                });
            }
        }
    }

    if entries.is_empty() {
        None
    } else {
        Some(Timeline { title, entries })
    }
}

// ============================================================================
// User Journey
// ============================================================================

fn parse_journey(lines: &[&str]) -> Option<Journey> {
    let mut title = None;
    let mut section = "Journey".to_string();
    let mut tasks = Vec::new();

    for &line in lines {
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("title ") {
            title = Some(line[6..].trim().to_string());
            continue;
        }
        if lower.starts_with("section ") {
            section = line[8..].trim().to_string();
            continue;
        }
        if let Some((label, rest)) = line.split_once(':') {
            let mut parts = rest.split(':').map(str::trim);
            let score = parts
                .next()
                .and_then(|s| s.parse::<u8>().ok())
                .unwrap_or(3)
                .clamp(1, 5);
            let actors = parts.next().unwrap_or("").to_string();
            tasks.push(JourneyTask {
                section: section.clone(),
                label: label.trim().to_string(),
                score,
                actors,
            });
        }
    }

    if tasks.is_empty() {
        None
    } else {
        Some(Journey { title, tasks })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_flowchart_shapes_edges_and_subgraphs() {
        let src = r#"
            flowchart LR
            subgraph Core [Core Engine]
              A[Start] -->|parse| B{Valid?}
              B ==>|ok| C([Done])
            end
        "#;
        let Some(Diagram::Flowchart(fc)) = parse(src) else {
            panic!("expected flowchart");
        };
        assert_eq!(fc.dir, FlowDir::Horizontal);
        assert_eq!(fc.subgraphs, vec!["Core Engine"]);
        assert_eq!(fc.nodes["A"].shape, NodeShape::Rect);
        assert_eq!(fc.nodes["B"].shape, NodeShape::Diamond);
        assert_eq!(fc.nodes["C"].shape, NodeShape::Stadium);
        assert_eq!(fc.edges.len(), 2);
        assert_eq!(fc.edges[1].style, EdgeStyle::Thick);
    }

    #[test]
    fn parses_chained_ampersand_inline_labels_and_skips_directives() {
        let src = r#"
            flowchart TD
            A[One] -- go --> B[(DB)] --> C[[Sub]]
            D & E --> F
            style A fill:#f00
            classDef hi stroke:#0f0
            class B hi
            click C "https://example.com"
        "#;
        let Some(Diagram::Flowchart(fc)) = parse(src) else {
            panic!("expected flowchart");
        };
        assert_eq!(fc.nodes.len(), 6);
        assert_eq!(fc.nodes["B"].shape, NodeShape::Cylinder);
        assert_eq!(fc.nodes["C"].shape, NodeShape::Subroutine);
        assert_eq!(fc.edges.len(), 4);
        assert_eq!(fc.edges[0].label.as_deref(), Some("go"));
    }

    #[test]
    fn parses_sequence_state_and_pie() {
        let seq = parse(
            "sequenceDiagram\n  autonumber\n  participant U as User\n  Note over U: Hi\n  U->>+App: Hello\n  App-->>-U: Hi",
        );
        assert!(matches!(seq, Some(Diagram::Sequence(s)) if s.autonumber && s.participants.len() == 2 && s.messages.len() == 2));

        let st = parse("stateDiagram-v2\n  [*] --> Idle\n  Idle --> Running : start");
        assert!(matches!(st, Some(Diagram::State(s)) if s.transitions.len() == 2));

        let pie = parse("pie showData title Stack\n  \"Rust\" : 70\n  \"TS\" : 30");
        assert!(matches!(pie, Some(Diagram::Pie(p)) if p.show_data && p.title.as_deref() == Some("Stack") && p.slices.len() == 2));
    }

    #[test]
    fn parses_class_er_gantt_git_mindmap_timeline_journey() {
        assert!(matches!(
            parse("classDiagram\n  Animal <|-- Duck\n  class Duck {\n    +swim()\n  }"),
            Some(Diagram::Class(c)) if c.classes.len() == 2 && c.relations.len() == 1
        ));
        assert!(matches!(
            parse("erDiagram\n  CUSTOMER ||--o{ ORDER : places"),
            Some(Diagram::Er(e)) if e.entities.len() == 2 && e.relations.len() == 1
        ));
        assert!(matches!(
            parse("gantt\n  title Plan\n  section S1\n  Design : done, a1, 2026-01-01, 4d"),
            Some(Diagram::Gantt(g)) if g.tasks.len() == 1 && g.tasks[0].done
        ));
        assert!(matches!(
            parse("gitGraph\n  commit id: \"init\"\n  branch feat\n  commit\n  checkout main\n  merge feat"),
            Some(Diagram::GitGraph(g)) if g.branches.len() == 2 && g.commits.len() == 3
        ));
        assert!(matches!(
            parse("mindmap\n  root((Idea))\n    Branch A\n      Leaf"),
            Some(Diagram::Mindmap(m)) if m.nodes.len() == 3 && m.nodes[2].depth == 2
        ));
        assert!(matches!(
            parse("timeline\n  title History\n  2024 : v1"),
            Some(Diagram::Timeline(t)) if t.entries.len() == 1
        ));
        assert!(matches!(
            parse("journey\n  title Day\n  section Morning\n  Coffee: 5: Me"),
            Some(Diagram::Journey(j)) if j.tasks.len() == 1 && j.tasks[0].score == 5
        ));
    }
}
