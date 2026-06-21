# PlyCAD Agent Guide

## Project Structure

PlyCAD is a Rust 2024 application using `eframe`/`egui` for both native and web UI.

- `src/main.rs` starts the native app. The wasm target uses an empty `main`.
- `src/web.rs` contains the wasm startup hook and browser canvas bootstrap.
- `src/lib.rs` wires the library modules and exports the app/model types.
- `src/app.rs` owns the `PlycadApp` runtime state, file dialogs, save/load actions, and frame UI flow.
- `src/model.rs` contains persistent application state and simple domain enums.
- `src/project.rs` handles `.plycad` project encoding/decoding as gzipped JSON.
- `src/view.rs` contains immediate-mode egui rendering and menu/debug/workspace UI.
- `index.html` and `Trunk.toml` support the web build.

## Commands

Prefix shell commands with `rtk` unless deliberately debugging raw output.

- Format: `rtk cargo fmt --all`
- Test: `rtk cargo test`
- Coverage HTML: `rtk cargo llvm-cov --workspace --html`
- Coverage LCOV: `rtk cargo llvm-cov --workspace --lcov --output-path lcov.info`
- Web run: `rtk trunk serve`

Generated build, web, proptest, and coverage artifacts should stay untracked.

## Testing

Use focused unit tests near the code they exercise. Prefer property tests with `proptest` when a behavior is invariant across many inputs, especially serialization, round trips, parser/decoder rejection, and small pure helpers.

Project persistence has an important convention: `AppModel::debug` is local runtime state and must not be serialized into project files.

## Style Guide

- Keep code straightforward and close to the current module boundaries.
- Prefer small pure helpers when they make behavior testable without UI setup.
- Keep serde changes backward-compatible where possible by using defaults for newly added model fields.
- Keep native and web support working where possible. Any feature touching files, dialogs, platform APIs, threads, or browser APIs should account for both `not(target_arch = "wasm32")` and `target_arch = "wasm32"`.
- Avoid broad refactors unless they directly support the requested change.
- Keep comments sparse and useful; explain non-obvious decisions, not ordinary syntax.
- Use ASCII text in source and docs unless the file already has a reason to use Unicode.

## Product and Design Direction

Do not make creative product, UX, CAD workflow, branding, or visual-design decisions independently. The project owner wants to be involved in those choices.

Use LLM assistance mainly to get Rust, egui, wasm, testing, and tooling syntax right, and to implement decisions that have already been made.
