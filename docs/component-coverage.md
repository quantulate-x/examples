# Component coverage

This matrix describes what this repository demonstrates, not the full roadmap status of every component.

| Component | Example coverage | Status and boundary |
|---|---|---|
| QCI | Bell and measured circuits | Typed construction and structural validation; no general file parser |
| QSim | Statevector, seeded trajectory, aggregated shots, Grover, QFT | CPU reference/stabilizer execution for supported gates; algorithm examples are small exact circuits |
| QPlanner | Automatic CPU backend planning | Capability-based selection; no runtime prediction or resource reservation |
| QCUDA | Optional statevector registration and explicit selection | Compile-time coverage only in standard CI; real-device validation remains separate |
| QOpt | Proof-aware candidate generation | Proposal-only; no candidate application |
| QProof | Pinned Rust catalog and Lean theorem references | Theorem scope is limited to the documented v1 subset |
| QShrink | Failure-oracle reduction | One-minimal relative to enabled operators; caller owns oracle semantics |
| QReport | Typed execution adapter and LaTeX rendering | Generates .tex source; no TeX engine invocation |
| QOrchestrator | None | Future component |
| Python SDK | None | Future component |
| Cap'n Proto | None | Planned cross-language boundary; schema/bindings not yet implemented |
| Haskell / Elixir | None | Not current implementation dependencies |

## Interpretation

A green example CI means the Rust examples compile and their tests pass against the pinned Git revisions. It does not establish GPU hardware correctness, TeX PDF compilation, cross-language conformance, QPU availability, or production readiness.
