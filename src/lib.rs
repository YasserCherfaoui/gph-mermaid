//! Pure-Rust, zero-dependency Mermaid parser, layout engine, SVG & ASCII renderer.

pub mod ast;
pub mod layout;
pub mod parser;
pub mod render_ascii;
pub mod render_svg;

pub use ast::{
    ClassDef, ClassDiagram, ClassRelation, Diagram, EdgeStyle, ErDiagram, ErEntity, ErRelation,
    FlowDir, FlowEdge, FlowNode, Flowchart, GanttChart, GanttTask, GitCommit, GitGraph, Journey,
    JourneyTask, Mindmap, MindmapNode, NodeShape, PieChart, PieSlice, SequenceArrow,
    SequenceDiagram, SequenceItem, SequenceMessage, SequenceNote, SequenceParticipant,
    StateDiagram, StateTransition, SubgraphDef, Timeline, TimelineEntry,
};
pub use layout::{layout_flowchart, FlowchartLayout, PositionedEdge, PositionedNode, SubgraphBox};
pub use parser::parse;
pub use render_ascii::render_ascii;
pub use render_svg::{render_svg, render_svg_themed, SvgTheme};
