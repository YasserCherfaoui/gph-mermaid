use std::collections::{BTreeMap, HashSet, VecDeque};

use crate::ast::{EdgeStyle, FlowDir, Flowchart, NodeShape};

#[derive(Debug, Clone, PartialEq)]
pub struct PositionedNode {
    pub id: String,
    pub label: String,
    pub shape: NodeShape,
    pub subgraph: Option<String>,
    pub layer: usize,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PositionedEdge {
    pub from: String,
    pub to: String,
    pub label: Option<String>,
    pub style: EdgeStyle,
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub is_back_edge: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SubgraphBox {
    pub title: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FlowchartLayout {
    pub width: f32,
    pub height: f32,
    pub dir: FlowDir,
    pub layers: Vec<Vec<PositionedNode>>,
    pub nodes: BTreeMap<String, PositionedNode>,
    pub edges: Vec<PositionedEdge>,
    pub subgraph_boxes: Vec<SubgraphBox>,
}

/// Compute a cycle-safe, centered topological layered layout for a Mermaid `Flowchart`.
pub fn layout_flowchart(fc: &Flowchart) -> FlowchartLayout {
    let mut indegree: BTreeMap<String, usize> = fc.nodes.keys().map(|k| (k.clone(), 0)).collect();
    let mut adj: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for edge in &fc.edges {
        if edge.from == edge.to {
            continue;
        }
        if let Some(d) = indegree.get_mut(&edge.to) {
            *d += 1;
        }
        adj.entry(edge.from.clone())
            .or_default()
            .push(edge.to.clone());
    }

    // Cycle-safe Kahn's topological layering with longest-path assignment.
    let mut layer_of: BTreeMap<String, usize> = fc.nodes.keys().map(|k| (k.clone(), 0)).collect();
    let mut placed: HashSet<String> = HashSet::new();
    let mut remaining = indegree;
    let mut queue: VecDeque<String> = remaining
        .iter()
        .filter_map(|(k, &d)| (d == 0).then(|| k.clone()))
        .collect();

    let total_nodes = fc.nodes.len();
    while placed.len() < total_nodes {
        if queue.is_empty() {
            // Break cycle by picking the unplaced node with the smallest remaining in-degree.
            if let Some(pick) = fc
                .nodes
                .keys()
                .filter(|k| !placed.contains(*k))
                .min_by_key(|k| remaining.get(*k).copied().unwrap_or(usize::MAX))
                .cloned()
            {
                queue.push_back(pick);
            } else {
                break;
            }
        }

        while let Some(u) = queue.pop_front() {
            if !placed.insert(u.clone()) {
                continue;
            }
            let u_layer = layer_of.get(&u).copied().unwrap_or(0);
            if let Some(neighbors) = adj.get(&u) {
                for v in neighbors {
                    if placed.contains(v) {
                        continue;
                    }
                    if let Some(vl) = layer_of.get_mut(v) {
                        if u_layer + 1 > *vl {
                            *vl = u_layer + 1;
                        }
                    }
                    if let Some(deg) = remaining.get_mut(v) {
                        *deg = deg.saturating_sub(1);
                        if *deg == 0 {
                            queue.push_back(v.clone());
                        }
                    }
                }
            }
        }
    }

    let max_layer = layer_of.values().copied().max().unwrap_or(0);
    if fc.reversed && max_layer > 0 {
        for l in layer_of.values_mut() {
            *l = max_layer - *l;
        }
    }

    let mut raw_layers: Vec<Vec<String>> = vec![Vec::new(); max_layer + 1];
    for (id, &l) in &layer_of {
        raw_layers[l].push(id.clone());
    }

    // Measure every node.
    let mut node_sizes: BTreeMap<String, (f32, f32)> = BTreeMap::new();
    for (id, n) in &fc.nodes {
        let lines: Vec<&str> = n.label.split('\n').collect();
        let max_chars = lines.iter().map(|l| l.chars().count()).max().unwrap_or(1);
        let line_count = lines.len().max(1);
        let (extra_w, extra_h) = match n.shape {
            NodeShape::Diamond => (46.0, 26.0),
            NodeShape::Hexagon => (34.0, 12.0),
            NodeShape::Circle | NodeShape::DoubleCircle => (24.0, 24.0),
            NodeShape::Cylinder => (16.0, 16.0),
            _ => (16.0, 6.0),
        };
        let mut w = (max_chars as f32 * 7.8 + 26.0 + extra_w).max(86.0);
        let mut h = (line_count as f32 * 16.0 + 18.0 + extra_h).max(40.0);
        if matches!(n.shape, NodeShape::Circle | NodeShape::DoubleCircle) {
            let d = w.max(h).min(110.0);
            w = d;
            h = d;
        }
        node_sizes.insert(id.clone(), (w, h));
    }

    let pad = if fc.subgraphs.is_empty() { 32.0 } else { 52.0 };
    let gap_main = 66.0_f32;
    let gap_cross = 30.0_f32;

    // Compute per-layer extents along main and cross axes so we can center each layer.
    let mut layer_main_extents = Vec::with_capacity(raw_layers.len());
    let mut layer_cross_extents = Vec::with_capacity(raw_layers.len());
    for ids in &raw_layers {
        let mut main_ext = 0.0_f32;
        let mut cross_ext = 0.0_f32;
        for (idx, id) in ids.iter().enumerate() {
            let (w, h) = node_sizes[id];
            match fc.dir {
                FlowDir::Horizontal => {
                    main_ext = main_ext.max(w);
                    cross_ext += h + if idx > 0 { gap_cross } else { 0.0 };
                }
                FlowDir::Vertical => {
                    main_ext = main_ext.max(h);
                    cross_ext += w + if idx > 0 { gap_cross } else { 0.0 };
                }
            }
        }
        layer_main_extents.push(main_ext);
        layer_cross_extents.push(cross_ext);
    }

    let max_cross = layer_cross_extents
        .iter()
        .copied()
        .fold(0.0_f32, f32::max);

    let mut nodes_out: BTreeMap<String, PositionedNode> = BTreeMap::new();
    let mut layers_out: Vec<Vec<PositionedNode>> = Vec::new();
    let mut main_cursor = pad;
    let mut max_w = 0.0_f32;
    let mut max_h = 0.0_f32;

    for (l_idx, ids) in raw_layers.into_iter().enumerate() {
        let cross_ext = layer_cross_extents[l_idx];
        let main_ext = layer_main_extents[l_idx];
        let mut cross_cursor = pad + (max_cross - cross_ext) / 2.0;
        let mut layer_nodes = Vec::new();

        for id in ids {
            let n = &fc.nodes[&id];
            let (w, h) = node_sizes[&id];
            let (x, y) = match fc.dir {
                FlowDir::Horizontal => (main_cursor + (main_ext - w) / 2.0, cross_cursor),
                FlowDir::Vertical => (cross_cursor, main_cursor + (main_ext - h) / 2.0),
            };
            let positioned = PositionedNode {
                id: n.id.clone(),
                label: n.label.clone(),
                shape: n.shape,
                subgraph: n.subgraph.clone(),
                layer: l_idx,
                x,
                y,
                width: w,
                height: h,
            };
            max_w = max_w.max(x + w + pad);
            max_h = max_h.max(y + h + pad);
            cross_cursor += match fc.dir {
                FlowDir::Horizontal => h + gap_cross,
                FlowDir::Vertical => w + gap_cross,
            };
            nodes_out.insert(positioned.id.clone(), positioned.clone());
            layer_nodes.push(positioned);
        }

        main_cursor += main_ext + gap_main;
        layers_out.push(layer_nodes);
    }

    // Compute subgraph bounding boxes.
    let mut subgraph_boxes = Vec::new();
    for title in &fc.subgraphs {
        let members: Vec<&PositionedNode> = nodes_out
            .values()
            .filter(|n| n.subgraph.as_deref() == Some(title.as_str()))
            .collect();
        if members.is_empty() {
            continue;
        }
        let min_x = members.iter().map(|n| n.x).fold(f32::INFINITY, f32::min);
        let min_y = members.iter().map(|n| n.y).fold(f32::INFINITY, f32::min);
        let max_x = members
            .iter()
            .map(|n| n.x + n.width)
            .fold(f32::NEG_INFINITY, f32::max);
        let max_y = members
            .iter()
            .map(|n| n.y + n.height)
            .fold(f32::NEG_INFINITY, f32::max);
        let sg_pad_x = 18.0;
        let sg_pad_top = 30.0;
        let sg_pad_bottom = 16.0;
        let bx = (min_x - sg_pad_x).max(8.0);
        let by = (min_y - sg_pad_top).max(8.0);
        let bw = (max_x - min_x) + sg_pad_x * 2.0;
        let bh = (max_y - min_y) + sg_pad_top + sg_pad_bottom;
        max_w = max_w.max(bx + bw + 16.0);
        max_h = max_h.max(by + bh + 16.0);
        subgraph_boxes.push(SubgraphBox {
            title: title.clone(),
            x: bx,
            y: by,
            width: bw,
            height: bh,
        });
    }

    let edges_out = fc
        .edges
        .iter()
        .filter_map(|e| {
            let src = nodes_out.get(&e.from)?;
            let dst = nodes_out.get(&e.to)?;
            let is_back_edge = dst.layer <= src.layer;
            let (x1, y1, x2, y2) = match fc.dir {
                FlowDir::Horizontal => {
                    if !is_back_edge {
                        (
                            src.x + src.width,
                            src.y + src.height / 2.0,
                            dst.x,
                            dst.y + dst.height / 2.0,
                        )
                    } else {
                        (
                            src.x + src.width / 2.0,
                            src.y + src.height,
                            dst.x + dst.width / 2.0,
                            dst.y + dst.height,
                        )
                    }
                }
                FlowDir::Vertical => {
                    if !is_back_edge {
                        (
                            src.x + src.width / 2.0,
                            src.y + src.height,
                            dst.x + dst.width / 2.0,
                            dst.y,
                        )
                    } else {
                        (
                            src.x + src.width,
                            src.y + src.height / 2.0,
                            dst.x + dst.width,
                            dst.y + dst.height / 2.0,
                        )
                    }
                }
            };
            Some(PositionedEdge {
                from: e.from.clone(),
                to: e.to.clone(),
                label: e.label.clone(),
                style: e.style,
                x1,
                y1,
                x2,
                y2,
                is_back_edge,
            })
        })
        .collect();

    FlowchartLayout {
        width: max_w.max(220.0),
        height: max_h.max(120.0),
        dir: fc.dir,
        layers: layers_out,
        nodes: nodes_out,
        edges: edges_out,
        subgraph_boxes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Diagram;
    use crate::parser::parse;

    #[test]
    fn assigns_topological_layers_and_coordinates() {
        let Some(Diagram::Flowchart(fc)) = parse("flowchart TD\nA --> B\nB --> C\nA --> C") else {
            panic!("expected flowchart");
        };
        let layout = layout_flowchart(&fc);
        assert_eq!(layout.nodes["A"].layer, 0);
        assert_eq!(layout.nodes["B"].layer, 1);
        assert_eq!(layout.nodes["C"].layer, 2);
        assert!(layout.nodes["C"].y > layout.nodes["A"].y);
        assert_eq!(layout.edges.len(), 3);
    }

    #[test]
    fn handles_cycles_without_panicking() {
        let Some(Diagram::Flowchart(fc)) = parse("flowchart LR\nA --> B\nB --> C\nC --> A") else {
            panic!("expected flowchart");
        };
        let layout = layout_flowchart(&fc);
        assert_eq!(layout.nodes.len(), 3);
        assert_eq!(layout.edges.len(), 3);
    }
}
