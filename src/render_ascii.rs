use crate::ast::{Diagram, EdgeStyle, FlowDir};

/// Render any parsed Mermaid `Diagram` into clean Unicode/ASCII text for terminals.
pub fn render_ascii(diagram: &Diagram) -> String {
    match diagram {
        Diagram::Flowchart(fc) => {
            let mut lines = Vec::new();
            let arrow_for = |style: EdgeStyle| match (fc.dir, style) {
                (FlowDir::Horizontal, EdgeStyle::Dashed) => "-.->",
                (FlowDir::Horizontal, EdgeStyle::Thick) => "==>",
                (FlowDir::Horizontal, EdgeStyle::Undirected) => "---",
                (FlowDir::Horizontal, EdgeStyle::Solid) => "-->",
                (FlowDir::Vertical, EdgeStyle::Dashed) => "⇣",
                (FlowDir::Vertical, EdgeStyle::Thick) => "⇓",
                (FlowDir::Vertical, EdgeStyle::Undirected) => "│",
                (FlowDir::Vertical, EdgeStyle::Solid) => "↓",
            };
            for e in &fc.edges {
                let from_lbl = fc.nodes.get(&e.from).map(|n| n.label.as_str()).unwrap_or(&e.from);
                let to_lbl = fc.nodes.get(&e.to).map(|n| n.label.as_str()).unwrap_or(&e.to);
                let arr = arrow_for(e.style);
                let line = match &e.label {
                    Some(lbl) => format!("[{from_lbl}] {arr} ({lbl}) {arr} [{to_lbl}]"),
                    None => format!("[{from_lbl}] {arr} [{to_lbl}]"),
                };
                lines.push(line);
            }
            lines.join("\n")
        }
        Diagram::Sequence(seq) => seq
            .messages
            .iter()
            .map(|m| {
                let arr = if m.dashed { "-->" } else { "->>" };
                format!("{} {arr} {}: {}", m.from, m.to, m.text)
            })
            .collect::<Vec<_>>()
            .join("\n"),
        Diagram::State(st) => st
            .transitions
            .iter()
            .map(|t| match &t.label {
                Some(l) => format!("({}) --> ({}) : {l}", t.from, t.to),
                None => format!("({}) --> ({})", t.from, t.to),
            })
            .collect::<Vec<_>>()
            .join("\n"),
        Diagram::Pie(pie) => {
            let total: f64 = pie.slices.iter().map(|s| s.value).sum::<f64>().max(1.0);
            let mut out = Vec::new();
            if let Some(title) = &pie.title {
                out.push(title.clone());
            }
            for s in &pie.slices {
                let pct = s.value / total * 100.0;
                let filled = ((pct / 100.0) * 16.0).round() as usize;
                let bar = "█".repeat(filled);
                out.push(format!("{:<14} {bar} {pct:.1}%", s.label));
            }
            out.join("\n")
        }
    }
}
