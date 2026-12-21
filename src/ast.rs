use std::collections::BTreeMap;

/// Parsed Mermaid diagram AST.
#[derive(Debug, Clone, PartialEq)]
pub enum Diagram {
    Flowchart(Flowchart),
    Sequence(SequenceDiagram),
    State(StateDiagram),
    Pie(PieChart),
    Class(ClassDiagram),
    Er(ErDiagram),
    Gantt(GanttChart),
    GitGraph(GitGraph),
    Mindmap(Mindmap),
    Timeline(Timeline),
    Journey(Journey),
}

/// Primary flow axis of a Mermaid `flowchart` / `graph`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowDir {
    Horizontal, // LR / RL
    Vertical,   // TD / TB / BT
}

/// Visual shape of a flowchart node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeShape {
    Rect,          // A[Label]
    Rounded,       // A(Label)
    Stadium,       // A([Label])
    Subroutine,    // A[[Label]]
    Cylinder,      // A[(Label)]
    Circle,        // A((Label))
    DoubleCircle,  // A(((Label)))
    Diamond,       // A{Label}
    Hexagon,       // A{{Label}}
    Asymmetric,    // A>Label]
    Parallelogram, // A[/Label/]
    Trapezoid,     // A[/Label\] or A[\Label/]
}

/// Stroke/arrowhead style of a flowchart edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeStyle {
    Solid,
    Dashed,
    Thick,
    Undirected,
    Bidirectional,
    CircleEnd,
    CrossEnd,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowNode {
    pub id: String,
    pub label: String,
    pub shape: NodeShape,
    pub subgraph: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowEdge {
    pub from: String,
    pub to: String,
    pub label: Option<String>,
    pub style: EdgeStyle,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubgraphDef {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flowchart {
    pub dir: FlowDir,
    pub reversed: bool,
    pub nodes: BTreeMap<String, FlowNode>,
    pub edges: Vec<FlowEdge>,
    pub subgraphs: Vec<String>,
    pub subgraph_defs: Vec<SubgraphDef>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequenceParticipant {
    pub id: String,
    pub label: String,
    pub is_actor: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequenceArrow {
    Solid,
    Dashed,
    OpenSolid,
    OpenDashed,
    CrossSolid,
    CrossDashed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequenceMessage {
    pub from: String,
    pub to: String,
    pub text: String,
    pub dashed: bool,
    pub arrow: SequenceArrow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequenceNote {
    pub participants: Vec<String>,
    pub placement: String, // "left", "right", "over"
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SequenceItem {
    Message(SequenceMessage),
    Note(SequenceNote),
    BlockStart { kind: String, label: String },
    BlockElse { label: String },
    BlockEnd,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequenceDiagram {
    pub participants: Vec<SequenceParticipant>,
    pub messages: Vec<SequenceMessage>,
    pub items: Vec<SequenceItem>,
    pub autonumber: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateTransition {
    pub from: String,
    pub to: String,
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateDiagram {
    pub dir: FlowDir,
    pub aliases: BTreeMap<String, String>,
    pub transitions: Vec<StateTransition>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PieSlice {
    pub label: String,
    pub value: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PieChart {
    pub title: Option<String>,
    pub show_data: bool,
    pub slices: Vec<PieSlice>,
}

// --- Class Diagram ---

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassDef {
    pub name: String,
    pub members: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassRelation {
    pub from: String,
    pub to: String,
    pub arrow: String,
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassDiagram {
    pub classes: BTreeMap<String, ClassDef>,
    pub relations: Vec<ClassRelation>,
}

// --- ER Diagram ---

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErEntity {
    pub name: String,
    pub attributes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErRelation {
    pub from: String,
    pub to: String,
    pub cardinality: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErDiagram {
    pub entities: BTreeMap<String, ErEntity>,
    pub relations: Vec<ErRelation>,
}

// --- Gantt Chart ---

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GanttTask {
    pub section: String,
    pub label: String,
    pub done: bool,
    pub active: bool,
    pub crit: bool,
    pub start_idx: usize,
    pub duration: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GanttChart {
    pub title: Option<String>,
    pub tasks: Vec<GanttTask>,
}

// --- Git Graph ---

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitCommit {
    pub id: String,
    pub branch: String,
    pub merge_from: Option<String>,
    pub tag: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitGraph {
    pub branches: Vec<String>,
    pub commits: Vec<GitCommit>,
}

// --- Mindmap ---

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MindmapNode {
    pub depth: usize,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mindmap {
    pub nodes: Vec<MindmapNode>,
}

// --- Timeline ---

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineEntry {
    pub period: String,
    pub events: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timeline {
    pub title: Option<String>,
    pub entries: Vec<TimelineEntry>,
}

// --- Journey ---

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneyTask {
    pub section: String,
    pub label: String,
    pub score: u8,
    pub actors: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Journey {
    pub title: Option<String>,
    pub tasks: Vec<JourneyTask>,
}
