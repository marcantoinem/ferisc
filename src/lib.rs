use marlin::spade::prelude::*;

#[spade(src = "src/osp.spade", name = "osp_unit")]
pub struct OspUnit;

#[spade(src = "src/ferisc.spade", name = "ferisc")]
pub struct FeRISC;
