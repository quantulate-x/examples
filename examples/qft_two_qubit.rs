//! Exact two-qubit QFT of |01>, decomposed into the current QCI gate set.
//!
//! Controlled phase is synthesized from controlled-Rz, CNOT, and local Rz
//! operations. The decomposition differs from controlled-phase by a global
//! phase, which does not affect this standalone circuit's measurement results.

use quantulate_x_qci::{Circuit, Control, Gate, GateOperation, Operation, Parameter};
use quantulate_x_qsim::{
    BackendId, BackendRegistry, ExecutionMode, ExecutionOutput, ExecutionRequest,
};
use std::f64::consts::FRAC_PI_2;

fn single(circuit: &mut Circuit, gate: Gate, target: u32) {
    circuit
        .operations
        .push(Operation::Gate(GateOperation::new(gate, vec![target])));
}

fn rz(circuit: &mut Circuit, target: u32, angle: f64) {
    let mut operation = GateOperation::new(Gate::Rz, vec![target]);
    operation.params.push(Parameter::angle_radians(angle));
    circuit.operations.push(Operation::Gate(operation));
}

fn cnot(circuit: &mut Circuit, control: u32, target: u32) {
    let mut operation = GateOperation::new(Gate::X, vec![target]);
    operation.controls.push(Control {
        qubit: control,
        value: true,
    });
    circuit.operations.push(Operation::Gate(operation));
}

fn controlled_phase(circuit: &mut Circuit, control: u32, target: u32, angle: f64) {
    // e^(i angle/4) Rz_control(angle/2) CRz(angle)
    // CRz(angle) = Rz_target(angle/2) · CNOT · Rz_target(-angle/2) · CNOT
    rz(circuit, control, angle / 2.0);
    rz(circuit, target, angle / 2.0);
    cnot(circuit, control, target);
    rz(circuit, target, -angle / 2.0);
    cnot(circuit, control, target);
}

fn qft_of_one() -> Circuit {
    let mut circuit = Circuit::new(2);

    // Prepare |01> (q0 is the least-significant bit).
    single(&mut circuit, Gate::X, 0);

    // Two-qubit QFT with the final bit-reversal SWAP.
    single(&mut circuit, Gate::H, 1);
    controlled_phase(&mut circuit, 0, 1, FRAC_PI_2);
    single(&mut circuit, Gate::H, 0);
    circuit
        .operations
        .push(Operation::Gate(GateOperation::new(Gate::Swap, vec![0, 1])));

    circuit
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let circuit = qft_of_one();
    circuit.validate()?;

    let registry = BackendRegistry::new();
    let output = registry.execute_by_id(
        &BackendId::new("cpu.statevector")?,
        &circuit,
        ExecutionRequest::new(ExecutionMode::StateVector, 0),
    )?;
    let ExecutionOutput::StateVector(state) = output else {
        return Err("statevector backend returned an unexpected output".into());
    };

    let expected = [(0.5, 0.0), (0.0, 0.5), (-0.5, 0.0), (0.0, -0.5)];
    let global_phase = FRAC_PI_2 / 4.0;
    let phase_re = global_phase.cos();
    let phase_im = -global_phase.sin();

    for (basis, amplitude) in state.iter().enumerate() {
        println!("|{basis:02b}>: {amplitude}");
        let (expected_re, expected_im) = expected[basis];
        let phased_re = expected_re * phase_re - expected_im * phase_im;
        let phased_im = expected_re * phase_im + expected_im * phase_re;
        assert!((amplitude.re - phased_re).abs() < 1.0e-10);
        assert!((amplitude.im - phased_im).abs() < 1.0e-10);
    }

    println!("QFT(|01>) matches [1, i, -1, -i] / 2");
    Ok(())
}
