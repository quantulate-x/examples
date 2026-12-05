//! Explicitly register and plan the optional NVIDIA CUDA statevector backend.
//! Run only on a machine with a compatible NVIDIA driver and NVRTC runtime.

use quantulate_x_qci::{Circuit, Control, Gate, GateOperation, Operation};
use quantulate_x_qcuda::CudaBackend;
use quantulate_x_qplanner::{BackendSelection, Planner};
use quantulate_x_qsim::{BackendId, BackendRegistry, ExecutionMode, ExecutionRequest};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut circuit = Circuit::new(2);
    circuit
        .operations
        .push(Operation::Gate(GateOperation::new(Gate::H, vec![0])));
    let mut cnot = GateOperation::new(Gate::X, vec![1]);
    cnot.controls.push(Control {
        qubit: 0,
        value: true,
    });
    circuit.operations.push(Operation::Gate(cnot));
    circuit.validate()?;

    let mut registry = BackendRegistry::new();
    let backend_id = BackendId::new("nvidia.cuda.statevector")?;
    registry.register(backend_id.clone(), CudaBackend::new(0)?)?;

    let request = ExecutionRequest::new(ExecutionMode::StateVector, 0);
    let plan = Planner::new().plan_with_registry(
        &circuit,
        request,
        BackendSelection::Explicit(backend_id),
        &registry,
    )?;
    let output = registry.execute_by_id(&plan.backend, &circuit, plan.request)?;
    println!("backend: {}", plan.backend.as_str());
    println!("output: {output:#?}");
    Ok(())
}
