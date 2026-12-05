//! Let QPlanner choose a compatible CPU backend, then execute the unchanged request.

use quantulate_x_qci::{Circuit, Gate, GateOperation, Operation};
use quantulate_x_qplanner::{BackendSelection, Planner};
use quantulate_x_qsim::{BackendRegistry, ExecutionMode, ExecutionRequest};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut circuit = Circuit::new(2);
    circuit
        .operations
        .push(Operation::Gate(GateOperation::new(Gate::H, vec![0])));
    circuit
        .operations
        .push(Operation::Gate(GateOperation::new(Gate::T, vec![1])));
    circuit.validate()?;

    let request = ExecutionRequest::new(ExecutionMode::StateVector, 7);
    let registry = BackendRegistry::new();
    let plan =
        Planner::new().plan_with_registry(&circuit, request, BackendSelection::Auto, &registry)?;

    println!("selected backend: {}", plan.backend.as_str());
    println!("selection reason: {:?}", plan.reason);
    println!(
        "profile: {} qubits, {} operations, Clifford={}",
        plan.profile.num_qubits, plan.profile.operation_count, plan.profile.is_clifford
    );
    println!("rejected candidates: {}", plan.rejected_candidates.len());

    let output = registry.execute_by_id(&plan.backend, &circuit, plan.request)?;
    println!("execution output: {output:#?}");
    Ok(())
}
