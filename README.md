# esther-research

A locket app: a WebAssembly component that exports `wasi:http/handler@0.3.2` and answers
`src/index.html` at `/`.

| Path | Is |
|---|---|
| `world.wit` | The component's world |
| `deps/` | The WIT of WASI's packages the world resolves against |
| `component.toml` | What the component requires: its memory |
| `src/lib.rs` | The component |
| `flake.nix` | `components.esther-research`, the directory of its world, `deps/` and `component.toml`; `packages.<platform>.esther-research`, whose output holds its `component.wasm` |
