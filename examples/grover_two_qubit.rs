//! Two-qubit Grover search for the marked basis state |10>.
//!
//! The oracle and diffuser use only QCI gates supported by the current
//! statevector reference backend. Qubit 0 is the least-significant bit.

use quantulate_x_qci::{Circuit, Gate, GateOperation, Operation};
use quantulate_x_qsim::{
    BackendId, BackendRegistry, ExecutionMode, ExecutionOutput, ExecutionRequest,
};

fn gate(circuit: &mut Circuit, gate: Gate, target: u32) {
    circuit
        .operations
        .push(Operation::Gate(GateOperation::new(gate, vec![target])));
}

fn cz(circuit: &mut Circuit, first: u32, second: u32) {
    circuit.operations.push(Operation::Gate(GateOperation::new(
        Gate::Cz,
        vec![first, second],
    )));
}

fn grover_for_marked_10() -> Circuit {
    let mut circuit = Circuit::new(2);

    // Uniform superposition.
    gate(&mut circuit, Gate::H, 0);
    gate(&mut circuit, Gate::H, 1);

    // Oracle for |10>: flip q0 so that CZ marks |11>, then undo the flip.
    gate(&mut circuit, Gate::X, 0);
    cz(&mut circuit, 0, 1);
    gate(&mut circuit, Gate::X, 0);

    // Diffusion: H^2 X^2 CZ X^2 H^2.
    gate(&mut circuit, Gate::H, 0);
    gate(&mut circuit, Gate::H, 1);
    gate(&mut circuit, Gate::X, 0);
    gate(&mut circuit, Gate::X, 1);
    cz(&mut circuit, 0, 1);
    gate(&mut circuit, Gate::X, 0);
    gate(&mut circuit, Gate::X, 1);
    gate(&mut circuit, Gate::H, 0);
    gate(&mut circuit, Gate::H, 1);

    circuit
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let circuit = grover_for_marked_10();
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

    for (basis, amplitude) in state.iter().enumerate() {
        println!("|{basis:02b}>: {amplitude}");
    }

    // |10> is basis index 2 because q0 is the least-significant bit.
    let success_probability = state[2].norm_sqr();
    println!("P(|10>) = {success_probability:.12}");
    assert!((success_probability - 1.0).abs() < 1.0e-10);
    Ok(())
}
