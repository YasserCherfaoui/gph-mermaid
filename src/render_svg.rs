use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::fmt::Write;

use crate::ast::*;
use crate::layout::{layout_flowchart, PositionedEdge, PositionedNode};

/// Theme palette for SVG output so diagrams match the host editor theme.
#[derive(Debug, Clone)]
pub struct SvgTheme {
    pub bg: String,
    pub surface: String,
    pub node_fill: String,
    pub border: String,
    pub text: String,
    pub accent: String,
    pub muted: String,
    pub note_fill: String,
    pub note_border: String,
}

impl SvgTheme {
    pub fn dark() -> Self {
        Self {
            bg: "#141417".to_string(),
            surface: "#1c1c22".to_string(),
            node_fill: "#2e2545".to_string(),
            border: "#8b5cf6".to_string(),
            text: "#e8e8ee".to_string(),
            accent: "#a78bfa".to_string(),
            muted: "#8e8e9e".to_string(),
            note_fill: "#3a3220".to_string(),
            note_border: "#d9a441".to_string(),
        }
    }

    pub fn light() -> Self {
        Self {
            bg: "#f5f5f7".to_string(),
            surface: "#ffffff".to_string(),
            node_fill: "#ede9fe".to_string(),
            border: "#6d28d9".to_string(),
            text: "#1c1c24".to_string(),
            accent: "#6d28d9".to_string(),
            muted: "#626273".to_string(),
            note_fill: "#fef9c3".to_string(),
            note_border: "#ca8a04".to_string(),
        }
    }
}

const CHART_PALETTE: &[&str] = &[
    "#8b5cf6", "#60a5fa", "#34d399", "#fbbf24", "#f87171", "#f472b6", "#2dd4bf", "#a3e635",
];

/// Render any parsed Mermaid `Diagram` into a standalone SVG string using default dark/light theme.
pub fn render_svg(diagram: &Diagram, dark: bool) -> String {
    let theme = if dark {
        SvgTheme::dark()
    } else {
        SvgTheme::light()
    };
    render_svg_themed(diagram, &theme)
}

/// Render any parsed Mermaid `Diagram` into a standalone SVG string with custom colors.
pub fn render_svg_themed(diagram: &Diagram, t: &SvgTheme) -> String {
    match diagram {
        Diagram::Flowchart(fc) => render_flowchart_svg(fc, t),
        Diagram::Sequence(seq) => render_sequence_svg(seq, t),
        Diagram::State(st) => render_state_svg(st, t),
        Diagram::Pie(pie) => render_pie_svg(pie, t),
        Diagram::Class(cls) => render_class_svg(cls, t),
        Diagram::Er(er) => render_er_svg(er, t),
        Diagram::Gantt(g) => render_gantt_svg(g, t),
        Diagram::GitGraph(gg) => render_git_svg(gg, t),
        Diagram::Mindmap(mm) => render_mindmap_svg(mm, t),
        Diagram::Timeline(tl) => render_timeline_svg(tl, t),
        Diagram::Journey(j) => render_journey_svg(j, t),
    }
}

fn svg_open(svg: &mut String, width: f32, height: f32, bg: &str) {
    let _ = writeln!(
        svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width:.1} {height:.1}" width="{width:.0}" height="{height:.0}" font-family="sans-serif">"#
    );
    let _ = writeln!(
        svg,
        r#"<rect x="0" y="0" width="{width:.1}" height="{height:.1}" rx="8" fill="{bg}"/>"#
    );
}

fn write_markers(svg: &mut String, accent: &str) {
    let _ = writeln!(
        svg,
        r#"<defs>
<marker id="arr" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M 0 1 L 10 5 L 0 9 z" fill="{accent}"/></marker>
<marker id="arr-open" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path d="M 1 1 L 9 5 L 1 9" fill="none" stroke="{accent}" stroke-width="1.6"/></marker>
<marker id="arr-dot" viewBox="0 0 10 10" refX="5" refY="5" markerWidth="6" markerHeight="6"><circle cx="5" cy="5" r="3.5" fill="{accent}"/></marker>
<marker id="arr-x" viewBox="0 0 10 10" refX="5" refY="5" markerWidth="7" markerHeight="7"><path d="M 2 2 L 8 8 M 8 2 L 2 8" stroke="{accent}" stroke-width="1.8"/></marker>
</defs>"#
    );
}

fn write_multiline_text(
    svg: &mut String,
    cx: f32,
    cy: f32,
    text: &str,
    fill: &str,
    font_size: f32,
) {
    let lines: Vec<&str> = text.split('\n').collect();
    if lines.len() == 1 {
        let _ = writeln!(
            svg,
            r#"<text x="{cx:.1}" y="{:.1}" fill="{fill}" font-size="{font_size:.0}" text-anchor="middle">{}</text>"#,
            cy + font_size * 0.35,
            escape_xml(lines[0])
        );
        return;
    }
    let line_h = font_size * 1.3;
    let start_y = cy - ((lines.len() - 1) as f32 * line_h) / 2.0 + font_size * 0.35;
    for (i, line) in lines.iter().enumerate() {
        let y = start_y + i as f32 * line_h;
        let _ = writeln!(
            svg,
            r#"<text x="{cx:.1}" y="{y:.1}" fill="{fill}" font-size="{font_size:.0}" text-anchor="middle">{}</text>"#,
            escape_xml(line)
        );
    }
}

fn render_flowchart_svg(fc: &Flowchart, t: &SvgTheme) -> String {
    let layout = layout_flowchart(fc);
    let mut svg = String::new();
    svg_open(&mut svg, layout.width, layout.height, &t.bg);
    write_markers(&mut svg, &t.accent);

    // Subgraph containers
    for sg in &layout.subgraph_boxes {
        let _ = writeln!(
            svg,
            r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="8" fill="{}" stroke="{}" stroke-width="1.2" stroke-dasharray="5,4"/>"#,
            sg.x, sg.y, sg.width, sg.height, t.surface, t.muted
        );
        let _ = writeln!(
            svg,
            r#"<text x="{:.1}" y="{:.1}" fill="{}" font-size="11" font-weight="bold">{}</text>"#,
            sg.x + 12.0,
            sg.y + 18.0,
            t.muted,
            escape_xml(&sg.title)
        );
    }

    // Edges
    for e in &layout.edges {
        write_flow_edge(&mut svg, e, layout.dir, t);
    }

    // Nodes
    for n in layout.nodes.values() {
        write_flow_node(&mut svg, n, t, false);
    }

    svg.push_str("</svg>");
    svg
}

fn write_flow_edge(svg: &mut String, e: &PositionedEdge, dir: FlowDir, t: &SvgTheme) {
    let dash = if e.style == EdgeStyle::Dashed {
        r#" stroke-dasharray="5,4""#
    } else {
        ""
    };
    let sw = if e.style == EdgeStyle::Thick {
        "2.8"
    } else {
        "1.6"
    };
    let markers = match e.style {
        EdgeStyle::Undirected => "",
        EdgeStyle::Bidirectional => r#" marker-start="url(#arr)" marker-end="url(#arr)""#,
        EdgeStyle::CircleEnd => r#" marker-end="url(#arr-dot)""#,
        EdgeStyle::CrossEnd => r#" marker-end="url(#arr-x)""#,
        _ => r#" marker-end="url(#arr)""#,
    };

    let (d, lx, ly) = if e.is_back_edge {
        if dir == FlowDir::Horizontal {
            let cy = e.y1.max(e.y2) + 42.0;
            (
                format!(
                    "M {:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}",
                    e.x1, e.y1, e.x1, cy, e.x2, cy, e.x2, e.y2
                ),
                (e.x1 + e.x2) / 2.0,
                cy - 10.0,
            )
        } else {
            let cx = e.x1.max(e.x2) + 46.0;
            (
                format!(
                    "M {:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}",
                    e.x1, e.y1, cx, e.y1, cx, e.y2, e.x2, e.y2
                ),
                cx - 6.0,
                (e.y1 + e.y2) / 2.0,
            )
        }
    } else if dir == FlowDir::Horizontal {
        let mid_x = (e.x1 + e.x2) / 2.0;
        (
            format!(
                "M {:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}",
                e.x1, e.y1, mid_x, e.y1, mid_x, e.y2, e.x2, e.y2
            ),
            mid_x,
            (e.y1 + e.y2) / 2.0,
        )
    } else {
        let mid_y = (e.y1 + e.y2) / 2.0;
        (
            format!(
                "M {:.1} {:.1} C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}",
                e.x1, e.y1, e.x1, mid_y, e.x2, mid_y, e.x2, e.y2
            ),
            (e.x1 + e.x2) / 2.0,
            mid_y,
        )
    };

    let _ = writeln!(
        svg,
        r#"<path d="{d}" fill="none" stroke="{}" stroke-width="{sw}"{dash}{markers}/>"#,
        t.accent
    );

    if let Some(lbl) = &e.label {
        let lw = lbl.chars().count() as f32 * 6.8 + 12.0;
        let _ = writeln!(
            svg,
            r#"<rect x="{:.1}" y="{:.1}" width="{lw:.1}" height="18" rx="4" fill="{}" stroke="{}" stroke-width="0.6"/>"#,
            lx - lw / 2.0,
            ly - 9.0,
            t.bg,
            t.border
        );
        let _ = writeln!(
            svg,
            r#"<text x="{lx:.1}" y="{:.1}" fill="{}" font-size="11" text-anchor="middle">{}</text>"#,
            ly + 4.0,
            t.text,
            escape_xml(lbl)
        );
    }
}

fn write_flow_node(svg: &mut String, n: &PositionedNode, t: &SvgTheme, is_state_dot: bool) {
    let cx = n.x + n.width / 2.0;
    let cy = n.y + n.height / 2.0;

    if is_state_dot {
        let _ = writeln!(
            svg,
            r#"<circle cx="{cx:.1}" cy="{cy:.1}" r="10" fill="{}" stroke="{}" stroke-width="2"/>"#,
            t.accent, t.border
        );
        return;
    }

    match n.shape {
        NodeShape::Diamond => {
            let pts = format!(
                "{cx:.1},{:.1} {:.1},{cy:.1} {cx:.1},{:.1} {:.1},{cy:.1}",
                n.y,
                n.x + n.width,
                n.y + n.height,
                n.x
            );
            let _ = writeln!(
                svg,
                r#"<polygon points="{pts}" fill="{}" stroke="{}" stroke-width="1.6"/>"#,
                t.node_fill, t.border
            );
        }
        NodeShape::Hexagon => {
            let inset = 14.0;
            let pts = format!(
                "{:.1},{:.1} {:.1},{:.1} {:.1},{cy:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{cy:.1}",
                n.x + inset,
                n.y,
                n.x + n.width - inset,
                n.y,
                n.x + n.width,
                n.x + n.width - inset,
                n.y + n.height,
                n.x + inset,
                n.y + n.height,
                n.x
            );
            let _ = writeln!(
                svg,
                r#"<polygon points="{pts}" fill="{}" stroke="{}" stroke-width="1.6"/>"#,
                t.node_fill, t.border
            );
        }
        NodeShape::Parallelogram => {
            let slant = 12.0;
            let pts = format!(
                "{:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1}",
                n.x + slant,
                n.y,
                n.x + n.width,
                n.y,
                n.x + n.width - slant,
                n.y + n.height,
                n.x,
                n.y + n.height
            );
            let _ = writeln!(
                svg,
                r#"<polygon points="{pts}" fill="{}" stroke="{}" stroke-width="1.6"/>"#,
                t.node_fill, t.border
            );
        }
        NodeShape::Trapezoid => {
            let slant = 12.0;
            let pts = format!(
                "{:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1}",
                n.x + slant,
                n.y,
                n.x + n.width - slant,
                n.y,
                n.x + n.width,
                n.y + n.height,
                n.x,
                n.y + n.height
            );
            let _ = writeln!(
                svg,
                r#"<polygon points="{pts}" fill="{}" stroke="{}" stroke-width="1.6"/>"#,
                t.node_fill, t.border
            );
        }
        NodeShape::Asymmetric => {
            let notch = 12.0;
            let pts = format!(
                "{:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{cy:.1}",
                n.x,
                n.y,
                n.x + n.width,
                n.y,
                n.x + n.width,
                n.y + n.height,
                n.x,
                n.y + n.height,
                n.x + notch
            );
            let _ = writeln!(
                svg,
                r#"<polygon points="{pts}" fill="{}" stroke="{}" stroke-width="1.6"/>"#,
                t.node_fill, t.border
            );
        }
        NodeShape::Circle => {
            let r = n.width.min(n.height) / 2.0;
            let _ = writeln!(
                svg,
                r#"<circle cx="{cx:.1}" cy="{cy:.1}" r="{r:.1}" fill="{}" stroke="{}" stroke-width="1.6"/>"#,
                t.node_fill, t.border
            );
        }
        NodeShape::DoubleCircle => {
            let r = n.width.min(n.height) / 2.0;
            let _ = writeln!(
                svg,
                r#"<circle cx="{cx:.1}" cy="{cy:.1}" r="{r:.1}" fill="{}" stroke="{}" stroke-width="1.6"/>"#,
                t.node_fill, t.border
            );
            let _ = writeln!(
                svg,
                r#"<circle cx="{cx:.1}" cy="{cy:.1}" r="{:.1}" fill="none" stroke="{}" stroke-width="1.2"/>"#,
                (r - 4.0).max(4.0),
                t.border
            );
        }
        NodeShape::Cylinder => {
            let rx = n.width / 2.0;
            let ry = 7.0_f32;
            let top = n.y + ry;
            let bot = n.y + n.height - ry;
            let _ = writeln!(
                svg,
                r#"<path d="M {:.1} {top:.1} L {:.1} {bot:.1} A {rx:.1} {ry:.1} 0 0 0 {:.1} {bot:.1} L {:.1} {top:.1}" fill="{}" stroke="{}" stroke-width="1.6"/>"#,
                n.x,
                n.x,
                n.x + n.width,
                n.x + n.width,
                t.node_fill,
                t.border
            );
            let _ = writeln!(
                svg,
                r#"<ellipse cx="{cx:.1}" cy="{top:.1}" rx="{rx:.1}" ry="{ry:.1}" fill="{}" stroke="{}" stroke-width="1.6"/>"#,
                t.node_fill, t.border
            );
        }
        NodeShape::Subroutine => {
            let _ = writeln!(
                svg,
                r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="3" fill="{}" stroke="{}" stroke-width="1.6"/>"#,
                n.x, n.y, n.width, n.height, t.node_fill, t.border
            );
            let _ = writeln!(
                svg,
                r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="1.2"/>"#,
                n.x + 8.0,
                n.y,
                n.x + 8.0,
                n.y + n.height,
                t.border
            );
            let _ = writeln!(
                svg,
                r#"<line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="1.2"/>"#,
                n.x + n.width - 8.0,
                n.y,
                n.x + n.width - 8.0,
                n.y + n.height,
                t.border
            );
        }
        NodeShape::Rounded => {
            let _ = writeln!(
                svg,
                r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="10" fill="{}" stroke="{}" stroke-width="1.6"/>"#,
                n.x, n.y, n.width, n.height, t.node_fill, t.border
            );
        }
        NodeShape::Stadium => {
            let _ = writeln!(
                svg,
                r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="{:.1}" fill="{}" stroke="{}" stroke-width="1.6"/>"#,
                n.x,
                n.y,
                n.width,
                n.height,
                n.height / 2.0,
                t.node_fill,
                t.border
            );
        }
        NodeShape::Rect => {
            let _ = writeln!(
                svg,
                r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="4" fill="{}" stroke="{}" stroke-width="1.6"/>"#,
                n.x, n.y, n.width, n.height, t.node_fill, t.border
            );
        }
    }

    write_multiline_text(svg, cx, cy, &n.label, &t.text, 12.0);
}

fn render_sequence_svg(seq: &SequenceDiagram, t: &SvgTheme) -> String {
    let col_w = 156.0_f32;
    let pad_x = 32.0_f32;
    let width = (seq.participants.len() as f32 * col_w + pad_x * 2.0).max(320.0);
    let top_box_y = 20.0_f32;
    let row_h = 44.0_f32;
    let start_y = 92.0_f32;

    let item_count = seq.items.len().max(seq.messages.len());
    let lifeline_end = start_y + item_count as f32 * row_h + 16.0;
    let height = lifeline_end + 56.0;

    let mut svg = String::new();
    svg_open(&mut svg, width, height, &t.bg);
    write_markers(&mut svg, &t.accent);

    let p_cx = |id: &str| -> f32 {
        let idx = seq.participants.iter().position(|p| p.id == id).unwrap_or(0);
        pad_x + idx as f32 * col_w + col_w / 2.0
    };

    // Lifelines
    for p in &seq.participants {
        let cx = p_cx(&p.id);
        let _ = writeln!(
            svg,
            r#"<line x1="{cx:.1}" y1="{:.1}" x2="{cx:.1}" y2="{lifeline_end:.1}" stroke="{}" stroke-dasharray="4,4" stroke-width="1.1"/>"#,
            top_box_y + 34.0,
            t.muted
        );
    }

    // Top and bottom participant boxes
    for box_y in [top_box_y, lifeline_end] {
        for p in &seq.participants {
            let cx = p_cx(&p.id);
            let bw = (p.label.chars().count() as f32 * 7.8 + 28.0).clamp(96.0, 144.0);
            if p.is_actor && box_y == top_box_y {
                let _ = writeln!(
                    svg,
                    r#"<circle cx="{cx:.1}" cy="{:.1}" r="8" fill="none" stroke="{}" stroke-width="1.6"/>"#,
                    box_y + 6.0,
                    t.border
                );
                let _ = writeln!(
                    svg,
                    r#"<path d="M {cx:.1} {:.1} L {cx:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1} M {cx:.1} {:.1} L {:.1} {:.1} M {cx:.1} {:.1} L {:.1} {:.1}" stroke="{}" stroke-width="1.5"/>"#,
                    box_y + 14.0,
                    box_y + 24.0,
                    cx - 9.0,
                    box_y + 18.0,
                    cx + 9.0,
                    box_y + 18.0,
                    box_y + 24.0,
                    cx - 7.0,
                    box_y + 32.0,
                    box_y + 24.0,
                    cx + 7.0,
                    box_y + 32.0,
                    t.border
                );
                let _ = writeln!(
                    svg,
                    r#"<text x="{cx:.1}" y="{:.1}" fill="{}" font-size="11" text-anchor="middle">{}</text>"#,
                    box_y + 44.0,
                    t.text,
                    escape_xml(&p.label)
                );
            } else {
                let _ = writeln!(
                    svg,
                    r#"<rect x="{:.1}" y="{box_y:.1}" width="{bw:.1}" height="34" rx="6" fill="{}" stroke="{}" stroke-width="1.5"/>"#,
                    cx - bw / 2.0,
                    t.node_fill,
                    t.border
                );
                write_multiline_text(svg_ref(&mut svg), cx, box_y + 17.0, &p.label, &t.text, 12.0);
            }
        }
    }

    // Track open blocks for loop/alt/opt frames
    let mut block_stack: Vec<(String, String, f32)> = Vec::new();
    let mut msg_num = 0usize;
    let mut y = start_y;

    for item in &seq.items {
        match item {
            SequenceItem::BlockStart { kind, label } => {
                block_stack.push((kind.clone(), label.clone(), y - 16.0));
                y += 18.0;
            }
            SequenceItem::BlockElse { label } => {
                let _ = writeln!(
                    svg,
                    r#"<line x1="20" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-dasharray="6,3" stroke-width="1"/>"#,
                    y - 10.0,
                    width - 20.0,
                    y - 10.0,
                    t.muted
                );
                if !label.is_empty() {
                    let _ = writeln!(
                        svg,
                        r#"<text x="28" y="{:.1}" fill="{}" font-size="10">[{}]</text>"#,
                        y + 4.0,
                        t.muted,
                        escape_xml(label)
                    );
                }
                y += 16.0;
            }
            SequenceItem::BlockEnd => {
                if let Some((kind, label, start_by)) = block_stack.pop() {
                    let bh = (y - start_by - 4.0).max(28.0);
                    let _ = writeln!(
                        svg,
                        r#"<rect x="20" y="{start_by:.1}" width="{:.1}" height="{bh:.1}" rx="4" fill="none" stroke="{}" stroke-width="1.2"/>"#,
                        width - 40.0,
                        t.muted
                    );
                    let badge = if label.is_empty() {
                        kind
                    } else {
                        format!("{kind} · {label}")
                    };
                    let bw = (badge.chars().count() as f32 * 6.5 + 16.0).min(width - 60.0);
                    let _ = writeln!(
                        svg,
                        r#"<rect x="20" y="{start_by:.1}" width="{bw:.1}" height="18" rx="2" fill="{}" stroke="{}" stroke-width="1"/>"#,
                        t.surface, t.muted
                    );
                    let _ = writeln!(
                        svg,
                        r#"<text x="28" y="{:.1}" fill="{}" font-size="10" font-weight="bold">{}</text>"#,
                        start_by + 12.5,
                        t.accent,
                        escape_xml(&badge)
                    );
                }
                y += 10.0;
            }
            SequenceItem::Note(note) => {
                let first_x = p_cx(&note.participants[0]);
                let last_x = p_cx(note.participants.last().unwrap_or(&note.participants[0]));
                let nw = (note.text.chars().count() as f32 * 6.8 + 24.0).max(96.0);
                let nx = match note.placement.as_str() {
                    "left" => first_x - nw - 12.0,
                    "right" => first_x + 12.0,
                    _ => (first_x + last_x) / 2.0 - nw / 2.0,
                }
                .clamp(12.0, (width - nw - 12.0).max(12.0));
                let _ = writeln!(
                    svg,
                    r#"<rect x="{nx:.1}" y="{:.1}" width="{nw:.1}" height="28" rx="4" fill="{}" stroke="{}" stroke-width="1.1"/>"#,
                    y - 16.0,
                    t.note_fill,
                    t.note_border
                );
                let _ = writeln!(
                    svg,
                    r#"<text x="{:.1}" y="{:.1}" fill="{}" font-size="11" text-anchor="middle">{}</text>"#,
                    nx + nw / 2.0,
                    y + 2.0,
                    t.text,
                    escape_xml(&note.text)
                );
                y += row_h;
            }
            SequenceItem::Message(m) => {
                msg_num += 1;
                let x1 = p_cx(&m.from);
                let x2 = p_cx(&m.to);
                let dash = if m.dashed {
                    r#" stroke-dasharray="5,3""#
                } else {
                    ""
                };
                let marker = match m.arrow {
                    SequenceArrow::OpenSolid | SequenceArrow::OpenDashed => {
                        r#" marker-end="url(#arr-open)""#
                    }
                    SequenceArrow::CrossSolid | SequenceArrow::CrossDashed => {
                        r#" marker-end="url(#arr-x)""#
                    }
                    _ => r#" marker-end="url(#arr)""#,
                };
                let label = if seq.autonumber {
                    format!("{msg_num}. {}", m.text)
                } else {
                    m.text.clone()
                };
                if m.from == m.to {
                    let loop_w = 40.0;
                    let _ = writeln!(
                        svg,
                        r#"<path d="M {x1:.1} {y:.1} L {:.1} {y:.1} L {:.1} {:.1} L {x1:.1} {:.1}" fill="none" stroke="{}" stroke-width="1.6"{dash}{marker}/>"#,
                        x1 + loop_w,
                        x1 + loop_w,
                        y + 18.0,
                        y + 18.0,
                        t.accent
                    );
                    let _ = writeln!(
                        svg,
                        r#"<text x="{:.1}" y="{:.1}" fill="{}" font-size="11">{}</text>"#,
                        x1 + loop_w + 6.0,
                        y + 12.0,
                        t.text,
                        escape_xml(&label)
                    );
                } else {
                    let _ = writeln!(
                        svg,
                        r#"<line x1="{x1:.1}" y1="{y:.1}" x2="{x2:.1}" y2="{y:.1}" stroke="{}" stroke-width="1.6"{dash}{marker}/>"#,
                        t.accent
                    );
                    if !label.is_empty() {
                        let mx = (x1 + x2) / 2.0;
                        let _ = writeln!(
                            svg,
                            r#"<text x="{mx:.1}" y="{:.1}" fill="{}" font-size="11" text-anchor="middle">{}</text>"#,
                            y - 7.0,
                            t.text,
                            escape_xml(&label)
                        );
                    }
                }
                y += row_h;
            }
        }
    }

    svg.push_str("</svg>");
    svg
}

fn svg_ref(s: &mut String) -> &mut String {
    s
}

fn render_state_svg(st: &StateDiagram, t: &SvgTheme) -> String {
    let mut nodes: BTreeMap<String, FlowNode> = BTreeMap::new();
    let mut edges = Vec::new();
    let mut dot_counter = 0usize;
    let mut ensure_state = |raw: &str| -> String {
        if raw == "[*]" {
            dot_counter += 1;
            let id = format!("__dot_{dot_counter}");
            nodes.insert(
                id.clone(),
                FlowNode {
                    id: id.clone(),
                    label: String::new(),
                    shape: NodeShape::Circle,
                    subgraph: None,
                },
            );
            id
        } else {
            let label = st.aliases.get(raw).cloned().unwrap_or_else(|| raw.to_string());
            nodes.entry(raw.to_string()).or_insert_with(|| FlowNode {
                id: raw.to_string(),
                label,
                shape: NodeShape::Rounded,
                subgraph: None,
            });
            raw.to_string()
        }
    };

    for tr in &st.transitions {
        let from = ensure_state(&tr.from);
        let to = ensure_state(&tr.to);
        edges.push(FlowEdge {
            from,
            to,
            label: tr.label.clone(),
            style: EdgeStyle::Solid,
        });
    }

    let fc = Flowchart {
        dir: st.dir,
        reversed: false,
        nodes,
        edges,
        subgraphs: Vec::new(),
        subgraph_defs: Vec::new(),
    };
    let layout = layout_flowchart(&fc);
    let mut svg = String::new();
    svg_open(&mut svg, layout.width, layout.height, &t.bg);
    write_markers(&mut svg, &t.accent);
    for e in &layout.edges {
        write_flow_edge(&mut svg, e, layout.dir, t);
    }
    for n in layout.nodes.values() {
        write_flow_node(&mut svg, n, t, n.id.starts_with("__dot_"));
    }
    svg.push_str("</svg>");
    svg
}

fn render_pie_svg(pie: &PieChart, t: &SvgTheme) -> String {
    let total: f64 = pie.slices.iter().map(|s| s.value).sum::<f64>().max(1e-9);
    let has_title = pie.title.is_some();
    let title_h = if has_title { 36.0 } else { 14.0 };
    let r = 82.0_f64;
    let cx = 112.0_f64;
    let cy = title_h as f64 + r + 14.0;
    let legend_h = pie.slices.len() as f32 * 24.0 + 24.0;
    let chart_h = (r * 2.0 + 28.0) as f32;
    let height = title_h + chart_h.max(legend_h) + 12.0;
    let width = 440.0_f32;

    let mut svg = String::new();
    svg_open(&mut svg, width, height, &t.bg);

    if let Some(title) = &pie.title {
        let _ = writeln!(
            svg,
            r#"<text x="{:.1}" y="26" fill="{}" font-size="14" font-weight="bold" text-anchor="middle">{}</text>"#,
            width / 2.0,
            t.text,
            escape_xml(title)
        );
    }

    let mut angle = -PI / 2.0;
    for (i, s) in pie.slices.iter().enumerate() {
        let frac = s.value / total;
        let color = CHART_PALETTE[i % CHART_PALETTE.len()];
        if frac >= 0.9999 {
            let _ = writeln!(
                svg,
                r#"<circle cx="{cx:.1}" cy="{cy:.1}" r="{r:.1}" fill="{color}" stroke="{}" stroke-width="1.5"/>"#,
                t.bg
            );
        } else if frac > 0.0 {
            let end_angle = angle + frac * 2.0 * PI;
            let x1 = cx + r * angle.cos();
            let y1 = cy + r * angle.sin();
            let x2 = cx + r * end_angle.cos();
            let y2 = cy + r * end_angle.sin();
            let large = if frac > 0.5 { 1 } else { 0 };
            let _ = writeln!(
                svg,
                r#"<path d="M {cx:.1} {cy:.1} L {x1:.2} {y1:.2} A {r:.1} {r:.1} 0 {large} 1 {x2:.2} {y2:.2} Z" fill="{color}" stroke="{}" stroke-width="1.5"/>"#,
                t.bg
            );
            angle = end_angle;
        }
    }

    // Legend
    let lx = 224.0_f32;
    let mut ly = title_h + 26.0;
    for (i, s) in pie.slices.iter().enumerate() {
        let pct = s.value / total * 100.0;
        let color = CHART_PALETTE[i % CHART_PALETTE.len()];
        let label = if pie.show_data {
            format!("{} ({}, {:.1}%)", s.label, s.value, pct)
        } else {
            format!("{} ({:.1}%)", s.label, pct)
        };
        let _ = writeln!(
            svg,
            r#"<rect x="{lx:.1}" y="{:.1}" width="12" height="12" rx="3" fill="{color}"/>"#,
            ly - 10.0
        );
        let _ = writeln!(
            svg,
            r#"<text x="{:.1}" y="{ly:.1}" fill="{}" font-size="11">{}</text>"#,
            lx + 18.0,
            t.text,
            escape_xml(&label)
        );
        ly += 24.0;
    }

    svg.push_str("</svg>");
    svg
}

fn render_class_svg(cls: &ClassDiagram, t: &SvgTheme) -> String {
    let mut x = 24.0_f32;
    let y = 24.0_f32;
    let mut max_h = 80.0_f32;
    let mut boxes = Vec::new();
    for c in cls.classes.values() {
        let max_len = c
            .members
            .iter()
            .map(|m| m.chars().count())
            .max()
            .unwrap_or(0)
            .max(c.name.chars().count());
        let w = (max_len as f32 * 7.2 + 28.0).max(120.0);
        let h = 32.0 + c.members.len() as f32 * 18.0 + 10.0;
        max_h = max_h.max(h);
        boxes.push((c, x, y, w, h));
        x += w + 28.0;
    }
    let rel_h = cls.relations.len() as f32 * 20.0 + if cls.relations.is_empty() { 0.0 } else { 24.0 };
    let width = x.max(300.0);
    let height = y + max_h + 24.0 + rel_h;

    let mut svg = String::new();
    svg_open(&mut svg, width, height, &t.bg);
    for (c, bx, by, bw, bh) in &boxes {
        let _ = writeln!(
            svg,
            r#"<rect x="{bx:.1}" y="{by:.1}" width="{bw:.1}" height="{bh:.1}" rx="5" fill="{}" stroke="{}" stroke-width="1.5"/>"#,
            t.node_fill, t.border
        );
        let _ = writeln!(
            svg,
            r#"<line x1="{bx:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="1"/>"#,
            by + 28.0,
            bx + bw,
            by + 28.0,
            t.border
        );
        let _ = writeln!(
            svg,
            r#"<text x="{:.1}" y="{:.1}" fill="{}" font-size="12" font-weight="bold" text-anchor="middle">{}</text>"#,
            bx + bw / 2.0,
            by + 19.0,
            t.text,
            escape_xml(&c.name)
        );
        for (mi, m) in c.members.iter().enumerate() {
            let _ = writeln!(
                svg,
                r#"<text x="{:.1}" y="{:.1}" fill="{}" font-size="11">{}</text>"#,
                bx + 10.0,
                by + 45.0 + mi as f32 * 18.0,
                t.text,
                escape_xml(m)
            );
        }
    }
    let mut ry = y + max_h + 26.0;
    for r in &cls.relations {
        let txt = match &r.label {
            Some(l) => format!("{} {} {} : {l}", r.from, r.arrow, r.to),
            None => format!("{} {} {}", r.from, r.arrow, r.to),
        };
        let _ = writeln!(
            svg,
            r#"<text x="24" y="{ry:.1}" fill="{}" font-size="11">{}</text>"#,
            t.muted,
            escape_xml(&txt)
        );
        ry += 20.0;
    }
    svg.push_str("</svg>");
    svg
}

fn render_er_svg(er: &ErDiagram, t: &SvgTheme) -> String {
    let mut x = 24.0_f32;
    let y = 24.0_f32;
    let mut max_h = 70.0_f32;
    let mut boxes = Vec::new();
    for e in er.entities.values() {
        let max_len = e
            .attributes
            .iter()
            .map(|a| a.chars().count())
            .max()
            .unwrap_or(0)
            .max(e.name.chars().count());
        let w = (max_len as f32 * 7.2 + 28.0).max(120.0);
        let h = 32.0 + e.attributes.len() as f32 * 18.0 + 10.0;
        max_h = max_h.max(h);
        boxes.push((e, x, y, w, h));
        x += w + 28.0;
    }
    let rel_h = er.relations.len() as f32 * 20.0 + if er.relations.is_empty() { 0.0 } else { 24.0 };
    let width = x.max(300.0);
    let height = y + max_h + 24.0 + rel_h;

    let mut svg = String::new();
    svg_open(&mut svg, width, height, &t.bg);
    for (e, bx, by, bw, bh) in &boxes {
        let _ = writeln!(
            svg,
            r#"<rect x="{bx:.1}" y="{by:.1}" width="{bw:.1}" height="{bh:.1}" rx="4" fill="{}" stroke="{}" stroke-width="1.5"/>"#,
            t.node_fill, t.border
        );
        let _ = writeln!(
            svg,
            r#"<line x1="{bx:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" stroke="{}" stroke-width="1"/>"#,
            by + 28.0,
            bx + bw,
            by + 28.0,
            t.border
        );
        let _ = writeln!(
            svg,
            r#"<text x="{:.1}" y="{:.1}" fill="{}" font-size="12" font-weight="bold" text-anchor="middle">{}</text>"#,
            bx + bw / 2.0,
            by + 19.0,
            t.text,
            escape_xml(&e.name)
        );
        for (ai, a) in e.attributes.iter().enumerate() {
            let _ = writeln!(
                svg,
                r#"<text x="{:.1}" y="{:.1}" fill="{}" font-size="11">{}</text>"#,
                bx + 10.0,
                by + 45.0 + ai as f32 * 18.0,
                t.text,
                escape_xml(a)
            );
        }
    }
    let mut ry = y + max_h + 26.0;
    for r in &er.relations {
        let txt = format!("{} {} {} : {}", r.from, r.cardinality, r.to, r.label);
        let _ = writeln!(
            svg,
            r#"<text x="24" y="{ry:.1}" fill="{}" font-size="11">{}</text>"#,
            t.muted,
            escape_xml(&txt)
        );
        ry += 20.0;
    }
    svg.push_str("</svg>");
    svg
}

fn render_gantt_svg(g: &GanttChart, t: &SvgTheme) -> String {
    let max_end = g
        .tasks
        .iter()
        .map(|tk| tk.start_idx + tk.duration)
        .max()
        .unwrap_or(1)
        .max(1);
    let label_w = 150.0_f32;
    let chart_w = 320.0_f32;
    let width = label_w + chart_w + 36.0;
    let title_h = if g.title.is_some() { 34.0 } else { 14.0 };
    let height = title_h + g.tasks.len() as f32 * 30.0 + 24.0;

    let mut svg = String::new();
    svg_open(&mut svg, width, height, &t.bg);
    if let Some(title) = &g.title {
        let _ = writeln!(
            svg,
            r#"<text x="20" y="24" fill="{}" font-size="14" font-weight="bold">{}</text>"#,
            t.text,
            escape_xml(title)
        );
    }
    for (i, tk) in g.tasks.iter().enumerate() {
        let y = title_h + 12.0 + i as f32 * 30.0;
        let bx = label_w + 16.0 + (tk.start_idx as f32 / max_end as f32) * chart_w;
        let bw = ((tk.duration as f32 / max_end as f32) * chart_w).max(16.0);
        let fill = if tk.crit {
            "#f87171"
        } else if tk.done {
            "#34d399"
        } else if tk.active {
            "#60a5fa"
        } else {
            &t.border
        };
        let _ = writeln!(
            svg,
            r#"<text x="16" y="{:.1}" fill="{}" font-size="11">{}</text>"#,
            y + 13.0,
            t.text,
            escape_xml(&tk.label)
        );
        let _ = writeln!(
            svg,
            r#"<rect x="{bx:.1}" y="{y:.1}" width="{bw:.1}" height="18" rx="4" fill="{fill}"/>"#
        );
    }
    svg.push_str("</svg>");
    svg
}

fn render_git_svg(gg: &GitGraph, t: &SvgTheme) -> String {
    let lane_h = 36.0_f32;
    let step_x = 58.0_f32;
    let label_w = 88.0_f32;
    let width = (label_w + gg.commits.len() as f32 * step_x + 36.0).max(260.0);
    let height = (gg.branches.len() as f32 * lane_h + 44.0).max(90.0);

    let mut svg = String::new();
    svg_open(&mut svg, width, height, &t.bg);

    let lane_y = |b: &str| -> f32 {
        let idx = gg.branches.iter().position(|x| x == b).unwrap_or(0);
        28.0 + idx as f32 * lane_h
    };
    for (i, b) in gg.branches.iter().enumerate() {
        let y = 28.0 + i as f32 * lane_h;
        let col = CHART_PALETTE[i % CHART_PALETTE.len()];
        let _ = writeln!(
            svg,
            r#"<text x="14" y="{:.1}" fill="{col}" font-size="11" font-weight="bold">{}</text>"#,
            y + 4.0,
            escape_xml(b)
        );
        let _ = writeln!(
            svg,
            r#"<line x1="{label_w:.1}" y1="{y:.1}" x2="{:.1}" y2="{y:.1}" stroke="{col}" stroke-width="2" stroke-opacity="0.45"/>"#,
            width - 20.0
        );
    }
    for (ci, c) in gg.commits.iter().enumerate() {
        let cx = label_w + 20.0 + ci as f32 * step_x;
        let cy = lane_y(&c.branch);
        let bi = gg.branches.iter().position(|x| x == &c.branch).unwrap_or(0);
        let col = CHART_PALETTE[bi % CHART_PALETTE.len()];
        if let Some(mf) = &c.merge_from {
            let fy = lane_y(mf);
            let _ = writeln!(
                svg,
                r#"<path d="M {:.1} {fy:.1} C {:.1} {fy:.1}, {:.1} {cy:.1}, {cx:.1} {cy:.1}" fill="none" stroke="{col}" stroke-width="1.8" stroke-dasharray="4,3"/>"#,
                (cx - step_x).max(label_w),
                cx - step_x * 0.4,
                cx - step_x * 0.4
            );
        }
        let _ = writeln!(
            svg,
            r#"<circle cx="{cx:.1}" cy="{cy:.1}" r="7" fill="{col}" stroke="{}" stroke-width="2"/>"#,
            t.bg
        );
        let _ = writeln!(
            svg,
            r#"<text x="{cx:.1}" y="{:.1}" fill="{}" font-size="10" text-anchor="middle">{}</text>"#,
            cy + 20.0,
            t.muted,
            escape_xml(&c.id)
        );
    }
    svg.push_str("</svg>");
    svg
}

fn render_mindmap_svg(mm: &Mindmap, t: &SvgTheme) -> String {
    let row_h = 28.0_f32;
    let width = 420.0_f32;
    let height = mm.nodes.len() as f32 * row_h + 32.0;
    let mut svg = String::new();
    svg_open(&mut svg, width, height, &t.bg);

    for (i, n) in mm.nodes.iter().enumerate() {
        let x = 24.0 + n.depth as f32 * 26.0;
        let y = 24.0 + i as f32 * row_h;
        let col = CHART_PALETTE[n.depth % CHART_PALETTE.len()];
        if n.depth > 0 {
            let _ = writeln!(
                svg,
                r#"<line x1="{:.1}" y1="{y:.1}" x2="{x:.1}" y2="{y:.1}" stroke="{col}" stroke-width="1.5"/>"#,
                x - 16.0
            );
        }
        let bw = (n.label.chars().count() as f32 * 7.2 + 18.0).max(60.0);
        let _ = writeln!(
            svg,
            r#"<rect x="{x:.1}" y="{:.1}" width="{bw:.1}" height="22" rx="11" fill="{}" stroke="{col}" stroke-width="1.4"/>"#,
            y - 11.0,
            t.node_fill
        );
        let _ = writeln!(
            svg,
            r#"<text x="{:.1}" y="{:.1}" fill="{}" font-size="11" text-anchor="middle">{}</text>"#,
            x + bw / 2.0,
            y + 4.0,
            t.text,
            escape_xml(&n.label)
        );
    }
    svg.push_str("</svg>");
    svg
}

fn render_timeline_svg(tl: &Timeline, t: &SvgTheme) -> String {
    let col_w = 136.0_f32;
    let width = (tl.entries.len() as f32 * col_w + 40.0).max(280.0);
    let max_ev = tl.entries.iter().map(|e| e.events.len()).max().unwrap_or(1);
    let title_h = if tl.title.is_some() { 34.0 } else { 14.0 };
    let height = title_h + 76.0 + max_ev as f32 * 22.0;

    let mut svg = String::new();
    svg_open(&mut svg, width, height, &t.bg);
    if let Some(title) = &tl.title {
        let _ = writeln!(
            svg,
            r#"<text x="20" y="24" fill="{}" font-size="14" font-weight="bold">{}</text>"#,
            t.text,
            escape_xml(title)
        );
    }
    let axis_y = title_h + 36.0;
    let _ = writeln!(
        svg,
        r#"<line x1="24" y1="{axis_y:.1}" x2="{:.1}" y2="{axis_y:.1}" stroke="{}" stroke-width="2"/>"#,
        width - 24.0,
        t.accent
    );
    for (i, e) in tl.entries.iter().enumerate() {
        let cx = 20.0 + i as f32 * col_w + col_w / 2.0;
        let _ = writeln!(
            svg,
            r#"<circle cx="{cx:.1}" cy="{axis_y:.1}" r="6" fill="{}" stroke="{}" stroke-width="2"/>"#,
            t.border, t.bg
        );
        let _ = writeln!(
            svg,
            r#"<text x="{cx:.1}" y="{:.1}" fill="{}" font-size="11" font-weight="bold" text-anchor="middle">{}</text>"#,
            axis_y - 12.0,
            t.text,
            escape_xml(&e.period)
        );
        for (ei, ev) in e.events.iter().enumerate() {
            let _ = writeln!(
                svg,
                r#"<text x="{cx:.1}" y="{:.1}" fill="{}" font-size="10" text-anchor="middle">{}</text>"#,
                axis_y + 24.0 + ei as f32 * 20.0,
                t.muted,
                escape_xml(ev)
            );
        }
    }
    svg.push_str("</svg>");
    svg
}

fn render_journey_svg(j: &Journey, t: &SvgTheme) -> String {
    let col_w = 132.0_f32;
    let width = (j.tasks.len() as f32 * col_w + 40.0).max(280.0);
    let title_h = if j.title.is_some() { 34.0 } else { 14.0 };
    let height = title_h + 110.0;

    let mut svg = String::new();
    svg_open(&mut svg, width, height, &t.bg);
    if let Some(title) = &j.title {
        let _ = writeln!(
            svg,
            r#"<text x="20" y="24" fill="{}" font-size="14" font-weight="bold">{}</text>"#,
            t.text,
            escape_xml(title)
        );
    }
    for (i, tk) in j.tasks.iter().enumerate() {
        let x = 20.0 + i as f32 * col_w;
        let bar_h = tk.score as f32 * 14.0;
        let bar_y = title_h + 76.0 - bar_h;
        let color = if tk.score >= 4 {
            "#34d399"
        } else if tk.score == 3 {
            "#fbbf24"
        } else {
            "#f87171"
        };
        let _ = writeln!(
            svg,
            r#"<rect x="{:.1}" y="{bar_y:.1}" width="84" height="{bar_h:.1}" rx="4" fill="{color}"/>"#,
            x + 12.0
        );
        let _ = writeln!(
            svg,
            r#"<text x="{:.1}" y="{:.1}" fill="{}" font-size="10" text-anchor="middle">{}/5</text>"#,
            x + 54.0,
            bar_y - 4.0,
            t.text,
            tk.score
        );
        let _ = writeln!(
            svg,
            r#"<text x="{:.1}" y="{:.1}" fill="{}" font-size="10" text-anchor="middle">{}</text>"#,
            x + 54.0,
            title_h + 94.0,
            t.muted,
            escape_xml(&tk.label)
        );
    }
    svg.push_str("</svg>");
    svg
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
    fn renders_valid_svg_for_all_diagram_types() {
        let samples = [
            "flowchart LR\nsubgraph S [Core]\nA[In] -->|ok| B{Check}\nB ==> C[(DB)]\nend",
            "sequenceDiagram\nautonumber\nAlice->>Bob: Hi\nBob-->>Alice: Hello\nNote over Alice,Bob: Done",
            "stateDiagram-v2\n[*] --> Idle\nIdle --> Active : start",
            "pie showData title Stack\n\"Rust\" : 70\n\"TS\" : 30",
            "classDiagram\nAnimal <|-- Duck\nclass Duck {\n+swim()\n}",
            "erDiagram\nCUSTOMER ||--o{ ORDER : places",
            "gantt\ntitle Plan\nDesign : done, 4d",
            "gitGraph\ncommit\nbranch dev\ncommit\ncheckout main\nmerge dev",
            "mindmap\nroot((App))\n  Core\n  UI",
            "timeline\ntitle Releases\n2026 : v1",
            "journey\ntitle Day\nCoffee : 5 : Me",
        ];
        for src in samples {
            let d = parse(src).unwrap_or_else(|| panic!("failed to parse: {src}"));
            let svg = render_svg(&d, true);
            assert!(svg.starts_with("<svg"), "invalid svg start for: {src}");
            assert!(svg.ends_with("</svg>"), "invalid svg end for: {src}");
        }
    }
}
