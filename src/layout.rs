use std::collections::{BTreeMap, VecDeque};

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
}

#[derive(Debug, Clone, PartialEq)]
pub struct FlowchartLayout {
    pub width: f32,
    pub height: f32,
    pub layers: Vec<Vec<PositionedNode>>,
    pub nodes: BTreeMap<String, PositionedNode>,
    pub edges: Vec<PositionedEdge>,
}

/// Compute a simple topological layered layout for a Mermaid `Flowchart`.
pub fn layout_flowchart(fc: &Flowchart) -> FlowchartLayout {
    let mut indegree: BTreeMap<String, usize> = fc.nodes.keys().map(|k| (k.clone(), 0)).collect();
    let mut adj: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for edge in &fc.edges {
        if let Some(d) = indegree.get_mut(&edge.to) {
            *d += 1;
        }
        adj.entry(edge.from.clone())
            .or_default()
            .push(edge.to.clone());
    }

    // Kahn's topological layering with longest-path layer assignment.
    let mut layer_of: BTreeMap<String, usize> = fc.nodes.keys().map(|k| (k.clone(), 0)).collect();
    let mut queue: VecDeque<String> = indegree
        .iter()
        .filter_map(|(k, &d)| (d == 0).then(|| k.clone()))
        .collect();
    let mut remaining = indegree;

    while let Some(u) = queue.pop_front() {
        let u_layer = layer_of.get(&u).copied().unwrap_or(0);
        if let Some(neighbors) = adj.get(&u) {
            for v in neighbors {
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

    let max_layer = layer_of.values().copied().max().unwrap_or(0);
    let mut raw_layers: Vec<Vec<String>> = vec![Vec::new(); max_layer + 1];
    for (id, &l) in &layer_of {
        raw_layers[l].push(id.clone());
    }

    let pad = 28.0_f32;
    let gap_main = 64.0_f32;
    let gap_cross = 28.0_f32;
    let node_h = 40.0_f32;

    let mut nodes_out: BTreeMap<String, PositionedNode> = BTreeMap::new();
    let mut layers_out: Vec<Vec<PositionedNode>> = Vec::new();
    let mut max_w = 0.0_f32;
    let mut max_h = 0.0_f32;

    for (l_idx, ids) in raw_layers.into_iter().enumerate() {
        let mut layer_nodes = Vec::new();
        let mut cross_cursor = pad;
        for id in ids {
            let n = &fc.nodes[&id];
            let node_w = (n.label.chars().count() as f32 * 8.2 + 32.0).max(88.0);
            let (x, y) = match fc.dir {
                FlowDir::Horizontal => (pad + l_idx as f32 * (150.0 + gap_main), cross_cursor),
                FlowDir::Vertical => (cross_cursor, pad + l_idx as f32 * (node_h + gap_main)),
            };
            let positioned = PositionedNode {
                id: n.id.clone(),
                label: n.label.clone(),
                shape: n.shape,
                subgraph: n.subgraph.clone(),
                layer: l_idx,
                x,
                y,
                width: node_w,
                height: node_h,
            };
            max_w = max_w.max(x + node_w + pad);
            max_h = max_h.max(y + node_h + pad);
            cross_cursor += match fc.dir {
                FlowDir::Horizontal => node_h + gap_cross,
                FlowDir::Vertical => node_w + gap_cross,
            };
            nodes_out.insert(positioned.id.clone(), positioned.clone());
            layer_nodes.push(positioned);
        }
        layers_out.push(layer_nodes);
    }

    let edges_out = fc
        .edges
        .iter()
        .filter_map(|e| {
            let src = nodes_out.get(&e.from)?;
            let dst = nodes_out.get(&e.to)?;
            let (x1, y1, x2, y2) = match fc.dir {
                FlowDir::Horizontal => (
                    src.x + src.width,
                    src.y + src.height / 2.0,
                    dst.x,
                    dst.y + dst.height / 2.0,
                ),
                FlowDir::Vertical => (
                    src.x + src.width / 2.0,
                    src.y + src.height,
                    dst.x + dst.width / 2.0,
                    dst.y,
                ),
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
            })
        })
        .collect();

    FlowchartLayout {
        width: max_w.max(200.0),
        height: max_h.max(100.0),
        layers: layers_out,
        nodes: nodes_out,
        edges: edges_out,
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
}
