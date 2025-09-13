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
    values: Column<Advice>,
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
        let advice = meta.advice_column();
        meta.enable_equality(advice);

        let instance = meta.instance_column();
        meta.enable_equality(instance);

        let selector = meta.selector();

        meta.create_gate("check equality", |meta| {
            let s = meta.query_selector(selector);
            let prev_prev = meta.query_advice(advice, Rotation(0));
            let prev = meta.query_advice(advice, Rotation(1));
            let current = meta.query_advice(advice, Rotation(2));
            vec![s * (prev_prev + prev - current)]
        });

        FiboConfig {
            values: advice,
            selector,
            public: instance,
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
                let mut prev_prev = self.start[0];
                let mut prev = self.start[1];

                let mut last_cell = None;

                region.assign_advice(|| "prev prev", config.values, 0, || self.start[0])?;
                region.assign_advice(|| "prev", config.values, 1, || self.start[1])?;

                for i in 0..N {
                    if i < N - 2 {
                        config.selector.enable(&mut region, i)?;
                    }

                    let current = prev_prev + prev;
                    last_cell =
                        Some(region.assign_advice(|| "value", config.values, i, || current)?);
                    prev_prev = prev;
                    prev = current;
                }

                Ok(last_cell.unwrap())
            },
        )?;

        layouter.constrain_instance(out.cell(), config.public, 0)?;

        Ok(())
    }
}
