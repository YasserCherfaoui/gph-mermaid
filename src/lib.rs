//! Pure-Rust, zero-dependency Mermaid parser, layout engine, SVG & ASCII renderer.

pub mod ast;
pub mod layout;
pub mod parser;
pub mod render_ascii;
pub mod render_svg;

pub use ast::{
    Diagram, EdgeStyle, FlowDir, FlowEdge, FlowNode, Flowchart, NodeShape, PieChart, PieSlice,
    SequenceDiagram, SequenceMessage, SequenceParticipant, StateDiagram, StateTransition,
};
pub use layout::{layout_flowchart, FlowchartLayout, PositionedEdge, PositionedNode};
pub use parser::parse;
pub use render_ascii::render_ascii;
pub use render_svg::render_svg;
