use std::fmt::Write;

use crate::ast::{Diagram, EdgeStyle, NodeShape};
use crate::layout::layout_flowchart;

/// Render any parsed Mermaid `Diagram` into a standalone, theme-aware SVG string.
pub fn render_svg(diagram: &Diagram, dark: bool) -> String {
    let (bg, node_fill, border, text, accent, muted) = if dark {
        ("#141417", "#2e2545", "#8b5cf6", "#e8e8ee", "#a78bfa", "#8e8e9e")
    } else {
        ("#f5f5f7", "#ede9fe", "#6d28d9", "#1c1c24", "#6d28d9", "#626273")
    };

    match diagram {
        Diagram::Flowchart(fc) => {
            let layout = layout_flowchart(fc);
            let mut svg = String::new();
            let _ = writeln!(
                svg,
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}" width="{}" height="{}" style="background:{bg};font-family:sans-serif">"##,
                layout.width, layout.height, layout.width, layout.height
            );
            let _ = writeln!(
                svg,
                r##"<defs><marker id="arr" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse"><path d="M 0 0 L 10 5 L 0 10 z" fill="{accent}"/></marker></defs>"##
            );

            for e in &layout.edges {
                let dash = if e.style == EdgeStyle::Dashed {
                    r#" stroke-dasharray="5,4""#
                } else {
                    ""
                };
                let sw = if e.style == EdgeStyle::Thick { "2.8" } else { "1.6" };
                let marker = if e.style == EdgeStyle::Undirected {
                    ""
                } else {
                    r#" marker-end="url(#arr)""#
                };
                let _ = writeln!(
                    svg,
                    r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{accent}" stroke-width="{sw}"{dash}{marker}/>"#,
                    e.x1, e.y1, e.x2, e.y2
                );
                if let Some(lbl) = &e.label {
                    let mx = (e.x1 + e.x2) / 2.0;
                    let my = (e.y1 + e.y2) / 2.0 - 6.0;
                    let _ = writeln!(
                        svg,
                        r#"<text x="{mx:.1}" y="{my:.1}" fill="{muted}" font-size="11" text-anchor="middle">{}</text>"#,
                        escape_xml(lbl)
                    );
                }
            }

            for n in layout.nodes.values() {
                let rx = match n.shape {
                    NodeShape::Rounded => 10.0,
                    NodeShape::Stadium | NodeShape::Circle => n.height / 2.0,
                    _ => 4.0,
                };
                let _ = writeln!(
                    svg,
                    r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{rx:.1}" fill="{node_fill}" stroke="{border}" stroke-width="1.5"/>"#,
                    n.x, n.y, n.width, n.height
                );
                let _ = writeln!(
                    svg,
                    r#"<text x="{:.1}" y="{:.1}" fill="{text}" font-size="12" text-anchor="middle" dominant-baseline="middle">{}</text>"#,
                    n.x + n.width / 2.0,
                    n.y + n.height / 2.0,
                    escape_xml(&n.label)
                );
            }
            svg.push_str("</svg>");
            svg
        }
        Diagram::Sequence(seq) => {
            let col_w = 150.0_f32;
            let width = (seq.participants.len() as f32 * col_w).max(260.0);
            let height = 90.0 + seq.messages.len() as f32 * 44.0;
            let mut svg = String::new();
            let _ = writeln!(
                svg,
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" style="background:{bg};font-family:sans-serif">"##
            );
            for (i, p) in seq.participants.iter().enumerate() {
                let cx = i as f32 * col_w + col_w / 2.0;
                let _ = writeln!(
                    svg,
                    r#"<rect x="{:.1}" y="16" width="110" height="32" rx="6" fill="{node_fill}" stroke="{border}"/>"#,
                    cx - 55.0
                );
                let _ = writeln!(
                    svg,
                    r#"<text x="{cx:.1}" y="32" fill="{text}" font-size="12" text-anchor="middle" dominant-baseline="middle">{}</text>"#,
                    escape_xml(&p.label)
                );
                let _ = writeln!(
                    svg,
                    r#"<line x1="{cx:.1}" y1="48" x2="{cx:.1}" y2="{:.1}" stroke="{muted}" stroke-dasharray="4,4"/>"#,
                    height - 16.0
                );
            }
            for (mi, m) in seq.messages.iter().enumerate() {
                let y = 78.0 + mi as f32 * 44.0;
                let fi = seq.participants.iter().position(|p| p.id == m.from).unwrap_or(0);
                let ti = seq.participants.iter().position(|p| p.id == m.to).unwrap_or(0);
                let x1 = fi as f32 * col_w + col_w / 2.0;
                let x2 = ti as f32 * col_w + col_w / 2.0;
                let dash = if m.dashed { r#" stroke-dasharray="5,3""# } else { "" };
                let _ = writeln!(
                    svg,
                    r#"<line x1="{x1:.1}" y1="{y:.1}" x2="{x2:.1}" y2="{y:.1}" stroke="{accent}" stroke-width="1.5"{dash}/>"#
                );
                let _ = writeln!(
                    svg,
                    r#"<text x="{:.1}" y="{:.1}" fill="{text}" font-size="11" text-anchor="middle">{}</text>"#,
                    (x1 + x2) / 2.0,
                    y - 7.0,
                    escape_xml(&m.text)
                );
            }
            svg.push_str("</svg>");
            svg
        }
        Diagram::State(st) => {
            let height = 40.0 + st.transitions.len() as f32 * 44.0;
            let mut svg = String::new();
            let _ = writeln!(
                svg,
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 {height}" width="420" height="{height}" style="background:{bg};font-family:sans-serif">"##
            );
            for (i, tr) in st.transitions.iter().enumerate() {
                let y = 26.0 + i as f32 * 44.0;
                let txt = match &tr.label {
                    Some(l) => format!("{}  →  {}  :  {}", tr.from, tr.to, l),
                    None => format!("{}  →  {}", tr.from, tr.to),
                };
                let _ = writeln!(
                    svg,
                    r#"<rect x="20" y="{:.1}" width="380" height="30" rx="6" fill="{node_fill}" stroke="{border}"/>"#,
                    y - 10.0
                );
                let _ = writeln!(
                    svg,
                    r#"<text x="36" y="{:.1}" fill="{text}" font-size="12" dominant-baseline="middle">{}</text>"#,
                    y + 5.0,
                    escape_xml(&txt)
                );
            }
            svg.push_str("</svg>");
            svg
        }
        Diagram::Pie(pie) => {
            let total: f64 = pie.slices.iter().map(|s| s.value).sum::<f64>().max(1.0);
            let colors = ["#8b5cf6", "#60a5fa", "#34d399", "#fbbf24", "#f87171", "#f472b6"];
            let height = 56.0 + pie.slices.len() as f32 * 28.0;
            let mut svg = String::new();
            let _ = writeln!(
                svg,
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 {height}" width="420" height="{height}" style="background:{bg};font-family:sans-serif">"##
            );
            if let Some(title) = &pie.title {
                let _ = writeln!(
                    svg,
                    r#"<text x="20" y="24" fill="{text}" font-size="14" font-weight="bold">{}</text>"#,
                    escape_xml(title)
                );
            }
            for (i, s) in pie.slices.iter().enumerate() {
                let pct = s.value / total;
                let bar_w = (pct * 220.0) as f32;
                let y = 44.0 + i as f32 * 28.0;
                let color = colors[i % colors.len()];
                let _ = writeln!(
                    svg,
                    r#"<rect x="20" y="{y:.1}" width="{bar_w:.1}" height="16" rx="4" fill="{color}"/>"#
                );
                let _ = writeln!(
                    svg,
                    r#"<text x="252" y="{:.1}" fill="{text}" font-size="11" dominant-baseline="middle">{} ({:.1}%)</text>"#,
                    y + 8.0,
                    escape_xml(&s.label),
                    pct * 100.0
                );
            }
            svg.push_str("</svg>");
            svg
        }
    }
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    #[test]
    fn renders_valid_svg_for_flowchart_and_pie() {
        let fc = parse("flowchart LR\nA[In] --> B[Out]").unwrap();
        let svg = render_svg(&fc, true);
        assert!(svg.starts_with("<svg"));
        assert!(svg.contains("Out"));
        assert!(svg.ends_with("</svg>"));

        let pie = parse("pie\n\"A\" : 10\n\"B\" : 30").unwrap();
        let pie_svg = render_svg(&pie, false);
        assert!(pie_svg.contains("75.0%"));
    }
}
