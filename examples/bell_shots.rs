//! Measure a Bell state over reproducible stabilizer shots.

use quantulate_x_qci::{Circuit, Control, Gate, GateOperation, Operation};
use quantulate_x_qsim::{
    BackendId, BackendRegistry, ExecutionMode, ExecutionOutput, ExecutionRequest, ShotOutput,
};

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
    let registry = BackendRegistry::new();
    let output = registry.execute_by_id(
        &BackendId::new("cpu.stabilizer")?,
        &circuit,
        ExecutionRequest::new(
            ExecutionMode::Shots {
                shots: 1_000,
                output: ShotOutput::AggregatedCounts,
            },
            42,
        ),
    )?;

    match output {
        ExecutionOutput::ShotCounts(counts) => {
            println!("shots: {}", counts.shots);
            for (bits, count) in counts.counts {
                let key: String = bits
                    .iter()
                    .map(|bit| if *bit { '1' } else { '0' })
                    .collect();
                println!("{key}: {count}");
            }
        }
        other => return Err(format!("unexpected output: {other:?}").into()),
    }
    Ok(())
}
