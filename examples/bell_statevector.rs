//! Build a Bell state and execute it with QSim's dense statevector backend.

use quantulate_x_qci::{Circuit, Control, Gate, GateOperation, Operation};
use quantulate_x_qsim::{
    BackendId, BackendRegistry, ExecutionMode, ExecutionOutput, ExecutionRequest,
};

fn bell_circuit() -> Circuit {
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
    circuit
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let circuit = bell_circuit();
    circuit.validate()?;

    let registry = BackendRegistry::new();
    let output = registry.execute_by_id(
        &BackendId::new("cpu.statevector")?,
        &circuit,
        ExecutionRequest::new(ExecutionMode::StateVector, 0),
    )?;

    match output {
        ExecutionOutput::StateVector(state) => {
            println!("Bell state amplitudes:");
            for (basis, amplitude) in state.iter().enumerate() {
                println!("|{basis:02b}>: {amplitude}");
            }
        }
        other => return Err(format!("unexpected output: {other:?}").into()),
    }
    Ok(())
}
