//! Demonstrate seeded measurement, classical-bit writes, and reset in QSim.

use quantulate_x_qci::{Circuit, Gate, GateOperation, Operation};
use quantulate_x_qsim::run_trajectory;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut circuit = Circuit::new(1);
    circuit.num_clbits = 1;
    circuit
        .operations
        .push(Operation::Gate(GateOperation::new(Gate::H, vec![0])));
    circuit.operations.push(Operation::Measure {
        qubit: 0,
        target: 0,
        op_id: Some("first-measurement".into()),
    });
    circuit.operations.push(Operation::Reset {
        qubit: 0,
        op_id: Some("reset-q0".into()),
    });
    circuit.validate()?;

    let result = run_trajectory(&circuit, 2026)?;
    println!("classical bits: {:?}", result.classical_bits);
    println!("measurement events: {:#?}", result.measurements);
    println!("final state-vector dimension: {}", result.state.len());
    Ok(())
}
