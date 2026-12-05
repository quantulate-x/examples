# Quantulate-X Examples

A runnable, version-pinned collection demonstrating the Quantulate-X platform as it exists today. The examples progress from circuit construction to simulation, backend planning, proof-aware optimization, failure-preserving shrinking, and LaTeX reporting.

**This repository is an executable companion to the component specifications, not a promise that every planned platform feature already exists.** Rust is the current implementation language. Haskell and Elixir integrations are not implemented here; Cap'n Proto remains the planned cross-language interchange boundary.

## Quick start

Requirements: stable Rust (1.85 or newer) and Git.

```sh
git clone https://github.com/quantulate-x/examples
cd examples
cargo run --example bell_statevector
cargo run --example grover_two_qubit
cargo run --example qft_two_qubit
cargo run --example bell_shots
cargo run --example trajectory_measurement_reset
cargo run --example backend_planning
cargo run --example proof_aware_optimization
cargo run --example failure_shrinking
cargo run --example proof_rewrite_scan
cargo run --example latex_execution_report
cargo run --features qci-archive --example qci_rkyv_archive
```

All examples use typed QCI builders. QCI intentionally has no JSON parser or general text-file interchange format yet, so these examples do not invent one.

## Runnable examples

| Example | Demonstrates | Components |
|---|---|---|
| [Bell statevector](examples/bell_statevector.rs) | Build and validate a Bell circuit, then inspect its dense state vector | QCI, QSim |
| [Two-qubit Grover](examples/grover_two_qubit.rs) | Search four basis states and verify unit probability on the marked item | QCI, QSim |
| [Two-qubit QFT](examples/qft_two_qubit.rs) | Apply QFT to |01} and verify its complex amplitudes | QCI, QSim |
| [Bell shots](examples/bell_shots.rs) | Measure a Bell state over reproducible shots and aggregate classical outcomes | QCI, QSim |
| [Trajectory + reset](examples/trajectory_measurement_reset.rs) | Inspect seeded measurement, classical writes, and reset | QCI, QSim |
| [QCI rkyv archive](examples/qci_rkyv_archive.rs) | Round-trip QCI through the optional Rust archive profile | QCI (archive feature) |
| [Backend planning](examples/backend_planning.rs) | Profile a circuit, select a compatible backend, then dispatch the exact planned request | QCI, QPlanner, QSim |
| [Proof-aware optimization](examples/proof_aware_optimization.rs) | Generate deterministic rewrite proposals with QProof theorem metadata | QCI, QOpt, QProof catalog |
| [Failure shrinking](examples/failure_shrinking.rs) | Use a seeded QSim trajectory as a caller-owned failure oracle and reduce a circuit | QCI, QSim, QShrink |
| [QShrink proof rewrite scan](examples/proof_rewrite_scan.rs) | Inspect proof-backed rewrite candidates available to QShrink without running an oracle | QCI, QShrink, QProof catalog |
| [LaTeX execution report](examples/latex_execution_report.rs) | Turn a circuit, execution plan, and result into quantikz/physics LaTeX source | QCI, QPlanner, QSim, QReport |
| [CUDA statevector](examples/cuda_statevector.rs) | Explicitly register and select the optional NVIDIA statevector backend | QCI, QSim, QPlanner, QCUDA |

Run the optional CUDA example only on a machine with a compatible NVIDIA driver and NVRTC runtime:

```sh
cargo run --features cuda --example cuda_statevector
```

The CUDA example is compiled by all-feature CI but is not executed there. It requires actual GPU hardware and runtime libraries.

## Workflows

### Optimize, then inspect

```sh
cargo run --example proof_aware_optimization
```

QOpt v1 is proposal-only. The example prints the pinned QProof catalog revision, rule identifier, source indices, theorem reference, and proof status. It does not apply the candidate or mutate the input circuit.

### Reproduce and shrink a failure predicate

```sh
cargo run --example failure_shrinking
```

The sample oracle defines FAIL as “the first classical measurement bit is true.” It is a deterministic demonstration of the oracle contract, not a report of a simulator defect. QShrink reports whether the enabled reduction neighborhood reached ONE-MINIMAL or terminated incomplete.

### Produce a report

```sh
cargo run --example latex_execution_report
```

The program writes `bell-execution.tex` in the current directory. QReport generates LaTeX source; it does not invoke a TeX engine. The default configuration enables quantikz and physics. Install a compatible TeX distribution and packages separately if you want to compile the file to PDF.

## Repository map

- `examples/`: independently runnable Rust programs.
- `docs/component-coverage.md`: current component coverage and boundaries.
- `docs/example-conventions.md`: conventions for adding examples.
- `fixtures/`: fixture policy and future interchange-format notes.
- `workflows/`: end-to-end workflows using the q9x CLI.

## Validation

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
```

The standard CI compiles all examples, including the optional CUDA example, but does not require a GPU or run CUDA kernels. No TeX installation is needed because report examples validate generated source only.

## Not implemented yet

The following are intentionally not presented as runnable examples:

- Cap'n Proto cross-language serialization: the architecture direction exists, but a normative schema and generated bindings are not yet available.
- Haskell compiler/planner integration.
- Elixir runtime, distributed scheduling, and fault supervision.
- QOrchestrator job lifecycle and distributed workers.
- Python SDK.
- External QPU execution.

These should become executable examples only after their APIs and compatibility contracts exist.
