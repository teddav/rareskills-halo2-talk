use halo2_proofs::{
    circuit::Value,
    dev::{CircuitLayout, MockProver},
    halo2curves::bn256::Fr as Fp,
};

mod fibo;
mod fibo2;
mod look;

use fibo::FiboCircuit;
use fibo2::FiboCircuit as Fibo2Circuit;
use look::LookCircuit;

fn main() {
    // fibo();
    // fibo2();
    look();
    // generate_graph();
}

fn fibo() {
    let circuit = FiboCircuit::<5> {
        start: [Value::known(Fp::from(0)), Value::known(Fp::from(2))],
    };

    let final_value = Fp::from(13);

    let k = 4;
    let prover = MockProver::run(k, &circuit, vec![vec![final_value]]).unwrap();
    println!("prover: {:#?}", prover);
    assert!(prover.verify().is_ok());
}

fn fibo2() {
    let circuit = Fibo2Circuit::<7> {
        start: [Value::known(Fp::from(1)), Value::known(Fp::from(1))],
    };

    let final_value = Fp::from(34);

    let k = 4;
    let prover = MockProver::run(k, &circuit, vec![vec![final_value]]).unwrap();
    println!("prover: {:#?}", prover);
    assert!(prover.verify().is_ok());
}

fn look() {
    let circuit = LookCircuit {
        a: Value::known(Fp::from(2)),
        b: Value::known(Fp::from(3)),
    };
    let public_value = Fp::from(5);

    let k = 4;
    let prover = MockProver::run(k, &circuit, vec![vec![public_value]]).unwrap();
    println!("prover: {:#?}", prover);

    println!("verification {:#?}", prover.verify());

    assert!(prover.verify().is_ok());
}

fn generate_graph() {
    use plotters::prelude::*;

    let circuit = Fibo2Circuit::<7> {
        start: [Value::known(Fp::from(1)), Value::known(Fp::from(1))],
    };

    let k = 4;

    let root = BitMapBackend::new("layout.png", (2000, 2000)).into_drawing_area();
    root.fill(&WHITE).unwrap();
    let root = root
        .titled("Example Circuit Layout", ("sans-serif", 60))
        .unwrap();

    CircuitLayout::default().render(k, &circuit, &root).unwrap();
}
