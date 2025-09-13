use halo2_proofs::{
    circuit::{Layouter, SimpleFloorPlanner, Value},
    halo2curves::bn256::Fr as Fp,
    plonk::{Advice, Circuit, Column, ConstraintSystem, ErrorFront, Instance, Selector},
    poly::Rotation,
};

#[derive(Debug, Default, Clone, Copy)]
pub struct FiboCircuit<const N: usize> {
    pub start: [Value<Fp>; 2],
}

#[derive(Clone, Debug)]
pub struct FiboConfig {
    prev_prev: Column<Advice>,
    prev: Column<Advice>,
    current: Column<Advice>,
    selector: Selector,
    public: Column<Instance>,
}

impl<const N: usize> Circuit<Fp> for FiboCircuit<N> {
    type Config = FiboConfig;
    type FloorPlanner = SimpleFloorPlanner;

    fn without_witnesses(&self) -> Self {
        Self::default()
    }

    fn configure(meta: &mut ConstraintSystem<Fp>) -> Self::Config {
        let prev_prev = meta.advice_column();
        let prev = meta.advice_column();
        let current = meta.advice_column();
        meta.enable_equality(prev_prev);
        meta.enable_equality(prev);
        meta.enable_equality(current);

        let public = meta.instance_column();
        meta.enable_equality(public);

        let selector = meta.selector();

        meta.create_gate("check equality", |meta| {
            let s = meta.query_selector(selector);
            let prev_prev = meta.query_advice(prev_prev, Rotation::cur());
            let prev = meta.query_advice(prev, Rotation::cur());
            let current = meta.query_advice(current, Rotation::cur());
            vec![s * (prev_prev + prev - current)]
        });

        FiboConfig {
            prev_prev,
            prev,
            current,
            selector,
            public,
        }
    }

    fn synthesize(
        &self,
        config: Self::Config,
        mut layouter: impl Layouter<Fp>,
    ) -> Result<(), ErrorFront> {
        let out = layouter.assign_region(
            || "fibo region",
            |mut region| {
                // assign first row
                config.selector.enable(&mut region, 0)?;
                region.assign_advice(|| "prev prev", config.prev_prev, 0, || self.start[0])?;
                let mut cell_prev =
                    region.assign_advice(|| "prev", config.prev, 0, || self.start[1])?;
                let mut cell_current = region.assign_advice(
                    || "current",
                    config.current,
                    0,
                    || self.start[0] + self.start[1],
                )?;

                let mut last_cell = None;

                for i in 1..N {
                    config.selector.enable(&mut region, i)?;

                    let cell_prev_prev = cell_prev.copy_advice(
                        || "previous prev to prev prev",
                        &mut region,
                        config.prev_prev,
                        i,
                    )?;
                    cell_prev = cell_current.copy_advice(
                        || "previous current to prev",
                        &mut region,
                        config.prev,
                        i,
                    )?;

                    let current = cell_prev_prev.value() + cell_prev.value();

                    cell_current =
                        region.assign_advice(|| "current", config.current, i, || current)?;

                    last_cell = Some(cell_current.clone());
                }

                Ok(last_cell.unwrap())
            },
        )?;

        layouter.constrain_instance(out.cell(), config.public, 0)?;

        Ok(())
    }
}
