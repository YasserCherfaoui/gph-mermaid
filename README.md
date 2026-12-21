# `gph-mermaid`

Pure-Rust, **zero-dependency** Mermaid diagram parser, layered layout engine, SVG renderer, and Unicode/ASCII terminal renderer built for [Graphene (`gph`)](https://github.com/YasserCherfaoui/gph).

## Supported Diagram Types

- **Flowchart / Graph** (`flowchart TD|TB|BT|LR|RL`, `graph ...`):
  - Shapes: `[Rect]`, `(Rounded)`, `{Diamond}`, `([Stadium])`, `((Circle))`
  - Edges: `-->`, `---`, `-.->`, `==>`, `->` with optional `|label|`
  - Subgraphs (`subgraph Title ... end`)
  - Topological layered layout (`layout_flowchart`)
- **Sequence Diagram** (`sequenceDiagram`):
  - Participants (`participant A as Alice`) and messages (`->>`, `-->>`, `->`, `-->`)
- **State Diagram** (`stateDiagram`, `stateDiagram-v2`):
  - Start/end `[*]`, state names, transitions (`S1 --> S2 : event`)
- **Pie Chart** (`pie` with optional `title`):
  - Labeled slices with numeric values

## Renderers

- **`render_svg(&diagram, dark)`** — Clean, theme-aware standalone SVG string.
- **`render_ascii(&diagram)`** — Unicode box-drawing output for terminals (e.g., `gph` TUI).
- **`layout_flowchart(&flowchart)`** — Layered `(x, y, width, height)` coordinates for native GPU renderers (e.g., `gph-gpui`).

## Usage

```rust
let diagram = gph_mermaid::parse("flowchart LR\n  A[Start] -->|go| B{Done?}\n").unwrap();
let svg = gph_mermaid::render_svg(&diagram, true);
let text = gph_mermaid::render_ascii(&diagram);
```

## Build & Test

```bash
cargo test --locked
```

## License

MIT
