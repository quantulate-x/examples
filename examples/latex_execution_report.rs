//! Generate quantikz/physics LaTeX from a QCI circuit, QPlanner plan, and QSim output.

use quantulate_x_qci::{Circuit, Control, Gate, GateOperation, Operation};
use quantulate_x_qplanner::{BackendSelection, Planner};
use quantulate_x_qreport::{LatexConfig, execution_report, render};
use quantulate_x_qsim::{BackendRegistry, ExecutionMode, ExecutionRequest, ShotOutput};
use std::fs;

fn measured_bell() -> Circuit {
    let mut circuit = Circuit::new(2);
    circuit.num_clbits = 2;
    circuit
        .operations
        .push(Operation::Gate(GateOperation::new(Gate::H, vec![0])));
    let mut cnot = GateOperation::new(Gate::X, vec![1]);
    cnot.controls.push(Control {
        qubit: 0,
        value: true,
    });
    circuit.operations.push(Operation::Gate(cnot));
    circuit.operations.push(Operation::Measure {
        qubit: 0,
        target: 0,
        op_id: None,
    });
    circuit.operations.push(Operation::Measure {
        qubit: 1,
        target: 1,
        op_id: None,
    });
    circuit
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let circuit = measured_bell();
    circuit.validate()?;
    let request = ExecutionRequest::new(
        ExecutionMode::Shots {
            shots: 128,
            output: ShotOutput::AggregatedCounts,
        },
        42,
    );
    let registry = BackendRegistry::new();
    let plan =
        Planner::new().plan_with_registry(&circuit, request, BackendSelection::Auto, &registry)?;
    let output = registry.execute_by_id(&plan.backend, &circuit, plan.request)?;

    let report = execution_report("bell-shots", 42, &circuit, &plan, &output);
    let tex = render(&report, LatexConfig::default())?;
    fs::write("bell-execution.tex", tex)?;
    println!(
        "wrote bell-execution.tex using backend {}",
        plan.backend.as_str()
    );
    Ok(())
}
