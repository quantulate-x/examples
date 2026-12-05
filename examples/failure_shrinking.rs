//! Reduce a circuit while preserving a caller-defined QSim measurement predicate.

use quantulate_x_qci::{Circuit, Gate, GateOperation, Operation};
use quantulate_x_qshrink::{CompletionStatus, OracleOutcome, ShrinkConfig, ShrinkRequest, shrink};
use quantulate_x_qsim::run_trajectory;

fn measured_one() -> Circuit {
    let mut circuit = Circuit::new(2);
    circuit.num_clbits = 1;
    circuit
        .operations
        .push(Operation::Gate(GateOperation::new(Gate::X, vec![0])));
    circuit
        .operations
        .push(Operation::Gate(GateOperation::new(Gate::H, vec![1])));
    circuit.operations.push(Operation::Measure {
        qubit: 0,
        target: 0,
        op_id: Some("measure-q0".into()),
    });
    circuit
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let circuit = measured_one();
    circuit.validate()?;
    let seed = 42_u64;

    // FAIL means the first classical measurement bit remains true.
    // This is an illustrative predicate, not a claim of a simulator defect.
    let mut oracle = |candidate: &Circuit| match run_trajectory(candidate, seed) {
        Ok(result) if result.classical_bits.first().copied() == Some(true) => OracleOutcome::Fail,
        Ok(_) => OracleOutcome::Pass,
        Err(error) => OracleOutcome::Inconclusive {
            reason: error.to_string(),
        },
    };

    let result = shrink(ShrinkRequest {
        circuit: &circuit,
        oracle: &mut oracle,
        config: ShrinkConfig::default(),
        cancellation: None,
    })?;

    println!("status: {:?}", result.status);
    println!(
        "operations: {} -> {}",
        result.original_operation_count, result.final_operation_count
    );
    println!(
        "qubits: {} -> {}",
        result.original_num_qubits, result.final_num_qubits
    );
    println!("oracle calls: {}", result.oracle_calls);
    if result.status != CompletionStatus::OneMinimal {
        return Err(format!("expected OneMinimal, got {:?}", result.status).into());
    }
    Ok(())
}
