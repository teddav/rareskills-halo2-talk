use halo2_proofs::{
    circuit::{Layouter, SimpleFloorPlanner, Value},
    halo2curves::bn256::Fr as Fp,
    plonk::{
        Advice, Circuit, Column, ConstraintSystem, ErrorFront, Expression, Instance, Selector,
        TableColumn,
    },
    poly::Rotation,
};

#[derive(Debug, Default, Clone, Copy)]
pub struct LookCircuit {
    pub a: Value<Fp>,
    pub b: Value<Fp>,
}

#[derive(Clone, Debug)]
pub struct LookConfig {
    advice: Column<Advice>,
    instance: Column<Instance>,
    lookup_table: TableColumn,
    myselector: Selector,
    lookup_selector: Selector,
}

impl Circuit<Fp> for LookCircuit {
    type Config = LookConfig;
    type FloorPlanner = SimpleFloorPlanner;

    fn without_witnesses(&self) -> Self {
        Self::default()
    }

    fn configure(meta: &mut ConstraintSystem<Fp>) -> Self::Config {
        let advice = meta.advice_column();
        let instance = meta.instance_column();
        meta.enable_equality(advice);
        meta.enable_equality(instance);

        let lookup_table = meta.lookup_table_column();

        let myselector = meta.selector();
        let lookup_selector = meta.complex_selector();

        meta.create_gate("sum constaint", |meta| {
            let s = meta.query_selector(myselector);
            let a = meta.query_advice(advice, Rotation::cur());
            let b = meta.query_advice(advice, Rotation::next());
            let c = meta.query_advice(advice, Rotation(2));
            vec![s * (a + b - c)]
        });

        meta.lookup("range check constraint", |meta| {
            let s = meta.query_selector(lookup_selector);
            let value = meta.query_advice(advice, Rotation::cur());
            vec![(value, lookup_table)]
        });

        LookConfig {
            advice,
            instance,
            lookup_table,
            myselector,
            lookup_selector,
        }
    }

    fn synthesize(
        &self,
        config: Self::Config,
        mut layouter: impl Layouter<Fp>,
    ) -> Result<(), ErrorFront> {
        layouter.assign_table(
            || "assign lookup table",
            |mut table| {
                for (i, v) in (0..8).into_iter().enumerate() {
                    table.assign_cell(
                        || "assign cell in lookup table",
                        config.lookup_table,
                        i,
                        || Value::known(Fp::from(v as u64)),
                    )?;
                }
                Ok(())
            },
        )?;

        let out = layouter.assign_region(
            || "main region",
            |mut region| {
                config.myselector.enable(&mut region, 0)?;
                config.lookup_selector.enable(&mut region, 0)?;
                config.lookup_selector.enable(&mut region, 1)?;
                config.lookup_selector.enable(&mut region, 2)?;

                let a = region.assign_advice(|| "a", config.advice, 0, || self.a)?;
                let b = region.assign_advice(|| "b", config.advice, 1, || self.b)?;
                return region.assign_advice(|| "out", config.advice, 2, || a.value() + b.value());
            },
        )?;

        layouter.constrain_instance(out.cell(), config.instance, 0)?;

        Ok(())
    }
}
