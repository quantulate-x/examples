//! Inspect the exact-equivalence rewrite neighborhood available to QShrink.

use quantulate_x_qci::{Circuit, Gate, GateOperation, Operation};
use quantulate_x_qshrink::proof_rewrite_candidates;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut circuit = Circuit::new(1);
    circuit
        .operations
        .push(Operation::Gate(GateOperation::new(Gate::X, vec![0])));
    circuit
        .operations
        .push(Operation::Gate(GateOperation::new(Gate::X, vec![0])));
    circuit.validate()?;

    let scan = proof_rewrite_candidates(&circuit)?;
    println!("QProof context: {:?}", scan.context_status);
    for candidate in scan.candidates {
        println!(
            "rule={:?}, source={:?}, replacement={:?}",
            candidate.rule_id, candidate.source_indices, candidate.replacement.gate
        );
        println!("theorem: {}", candidate.theorem_ref);
        println!("context theorem: {}", candidate.context_theorem_ref);
    }
    Ok(())
}
