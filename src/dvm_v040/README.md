# DAMN v0.4.0 — DVM Core, Milestone 1

This package contains the first DVM foundation modules:

- `bytecode.rs`: typed VM instruction set.
- `chunk.rs`: instruction stream, constant pool, source-line mapping, and jump patching.
- `mod.rs`: module exports.

## Integration

Copy the `src/vm/` directory into the DAMN repository. Do not change `main.rs`
for this milestone; the existing v0.3.0 interpreter remains the active runtime.

When ready to expose the module in the crate, add `mod vm;` to `main.rs`.
The next milestone will implement AST-to-bytecode compilation and the executor,
then add parity tests before switching the default runtime.
