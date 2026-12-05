//! Round-trip a validated QCI circuit through the optional Rust archive profile.

use quantulate_x_qci::{Circuit, Gate, GateOperation, Operation};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut circuit = Circuit::new(1);
    circuit
        .operations
        .push(Operation::Gate(GateOperation::new(Gate::H, vec![0])));
    circuit.validate()?;

    let archive = circuit.to_archive()?;
    let view = Circuit::archive_view(archive.as_slice())?;
    println!("QCI archive profile: {}", view.profile_version());

    let decoded = Circuit::from_archive(archive.as_slice())?;
    assert_eq!(decoded, circuit);
    println!(
        "round-trip preserved {} operations",
        decoded.operations.len()
    );
    Ok(())
}
