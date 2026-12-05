# q9x end-to-end workflows

These workflows use the separately built `q9x` binary from [quantulate-x/cli](https://github.com/quantulate-x/cli). They complement the library-level examples in this repository.

## Run and plan

```sh
q9x validate --example bell
q9x run --example bell --mode shots --shots 1000 --seed 42 --report bell.tex
```

This composes QCI validation, QPlanner's deterministic CPU backend selection, QSim execution, and QReport LaTeX source generation. The report is an output artifact, not the platform's central purpose.

## Propose an optimization

```sh
q9x optimize propose --example redundant-x --report proposals.tex
```

QOpt emits proposals from its pinned QProof catalog. The CLI does not apply a candidate; the input circuit remains unchanged.

## Shrink a failure predicate

```sh
q9x shrink --example measured-one --seed 42 --report shrink.tex
```

The CLI supplies a QSim-backed oracle. The sample predicate is deterministic and illustrative; it is not evidence of an actual simulator defect.

## Optional CUDA backend

Build the CLI with its opt-in CUDA feature and explicitly select the statevector backend:

```sh
cargo run --release --features cuda -- run --example bell --mode statevector --backend nvidia.cuda.statevector --report cuda.tex
```

QCUDA currently supports statevector execution only. The command requires a compatible NVIDIA driver and NVRTC runtime. It does not fall back to a CPU backend when explicit CUDA selection fails.
