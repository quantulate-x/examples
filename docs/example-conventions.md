# Example conventions

## Goals

Examples should teach a real public API and remain executable against pinned component revisions. Prefer small programs that each demonstrate one capability. Use a separate workflow example when the value comes from composing components.

## Rules

1. Build circuits with QCI's typed Rust API. Do not invent JSON or an undocumented textual circuit format.
2. Validate a circuit before passing it to planning or execution.
3. Keep planning and execution separate: QPlanner returns a plan; QSim executes the preserved request.
4. Do not silently change execution mode, shot count, seed, backend, or output shape.
5. Treat QOpt output as proposals. QOpt v1 does not apply rewrites.
6. Supply QShrink's failure oracle from the caller. Explain the predicate and distinguish FAIL, PASS, and INCONCLUSIVE.
7. Describe ONE-MINIMAL only relative to the enabled reduction operators and completed checks; never call it globally minimum.
8. QProof theorem metadata is only meaningful within its pinned catalog and proven preconditions.
9. CUDA examples must be opt-in and must not run in hardware-free CI.
10. QReport emits LaTeX source; PDF compilation is a separate, caller-controlled step.
11. Mark planned language/runtime integrations as conceptual until a versioned contract and implementation are available.

## Adding an example

- Give the file a descriptive snake_case name.
- Include a short module-level comment describing the capability.
- Keep deterministic seeds explicit where randomness is involved.
- Print useful, bounded output rather than dumping large internal states.
- Add the example to the root README and component coverage matrix.
- Ensure `cargo test --all-targets --all-features` compiles it.
