use ferisc_test::OspUnit;
use marlin::{
    spade::prelude::*,
    verilator::tracing::{TraceFile, Waveform},
};
use snafu::{ResultExt, Whatever};

fn tick(unit: &mut OspUnit<'_>, trace: &mut TraceFile<'_>, time: &mut u64) {
    for clk in [0, 1] {
        unit.clk = clk;
        unit.eval();
        // Verilator uses 1 ps trace ticks: 2.5 ns per half-cycle (200 MHz).
        *time += 2_500;
        trace.dump(*time);
    }
}

#[test]
#[snafu::report]
fn osp_unit_waveform() -> Result<(), Whatever> {
    let root = std::env::current_dir().whatever_context("Cannot locate project directory")?;
    let wave = root.join("build/osp_unit.vcd");
    let state = root.join("build/state.bincode");
    std::fs::write(
        "build/surfer.ron",
        format!(
            "(state_file: {state:?}, top_names: {{\n\
             \"build/osp_unit.vcd\": \"ferisc::osp::osp_unit\",\n\
             \"./build/osp_unit.vcd\": \"ferisc::osp::osp_unit\",\n\
             {wave:?}: \"ferisc::osp::osp_unit\",\n\
             }})\n"
        ),
    )
    .whatever_context("Cannot write Spade translator metadata")?;
    let runtime = SpadeRuntime::new(SpadeRuntimeOptions::default())?;
    let config =
        SpadeModelConfig::default().with_inner(|config| config.enable_tracing(Some(Waveform::Vcd)));
    let mut unit = runtime.create_model::<OspUnit>(&config)?;
    let mut trace = unit.open_trace("build/osp_unit.vcd");
    let mut time = 0;

    unit.clk = 0;
    unit.rst = 1;
    unit.eval();
    trace.dump(time);
    for _ in 0..2 {
        tick(&mut unit, &mut trace, &mut time);
        assert_eq!(unit.gpio, 0, "reset must clear every GPIO");
    }

    unit.rst = 0;
    for _ in 0..64 {
        tick(&mut unit, &mut trace, &mut time);
    }

    unit.rst = 1;
    tick(&mut unit, &mut trace, &mut time);
    drop(trace);
    println!("Waveform: build/osp_unit.vcd (surfer build/osp_unit.vcd)");
    Ok(())
}
