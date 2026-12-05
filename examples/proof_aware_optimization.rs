//! Generate QProof-backed rewrite proposals without mutating the source circuit.

use quantulate_x_qci::{Circuit, Gate, GateOperation, Operation};
use quantulate_x_qopt::{generate_candidates, ProofCatalog};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut circuit = Circuit::new(1);
    let mut first = GateOperation::new(Gate::X, vec![0]);
    first.op_id = Some("x-first".into());
    let mut second = GateOperation::new(Gate::X, vec![0]);
    second.op_id = Some("x-second".into());
    circuit.operations = vec![Operation::Gate(first), Operation::Gate(second)];
    circuit.validate()?;

    let original = circuit.clone();
    let result = generate_candidates(&circuit, &ProofCatalog::qproof_v1())?;

    println!("QProof catalog revision: {}", result.proof_catalog_revision);
    println!("candidate count: {}", result.candidates.len());
    for candidate in &result.candidates {
        println!(
            "{} v{} at {:?}: local={:?}, circuit-context={:?}",
            candidate.rule_id.stable_name(),
            candidate.rule_version,
            candidate.source_indices,
            candidate.local_proof_status,
            candidate.circuit_context_proof_status,
        );
        println!("theorem: {}", candidate.theorem_ref);
        println!("fingerprint: {:02x?}", candidate.fingerprint);
    }

    assert_eq!(circuit, original, "QOpt must not mutate its input");
    Ok(())
}
