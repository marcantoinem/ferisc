//! Calls on `ferisc::Builder`, with their arguments known.

use super::give_up::{Eval, GiveUp};
use super::value::Value;
use ferisc_core::builder::{Builder, Emitted};
use ferisc_core::isa::{Cond, InSource, MovDest, MovOp, MovSource, OutDest, SetDest, WaitSource};

/// `builder.op(..).side(..).delay(..).synthetic()`.
pub struct BuilderCall {
    pub method: String,
    pub args: Vec<Value>,
    /// The methods called on the instruction, in source order.
    pub modifiers: Vec<(String, Vec<Value>)>,
}

impl BuilderCall {
    /// A side-set or a delay is unknown. Only these change the timing: an
    /// unknown operand elsewhere (a pin value, a bit count) does not.
    pub fn has_unknown_timing(&self) -> bool {
        let mut timed = self
            .modifiers
            .iter()
            .filter(|(name, _)| name == "side" || name == "delay");
        timed.any(|(_, values)| values.contains(&Value::Unknown))
    }

    /// Makes the call on `builder`. Returns what it returns.
    pub fn apply(&self, builder: &mut Builder) -> Eval<Value> {
        match self.method.as_str() {
            "label" => return Ok(Value::Label(builder.label())),
            "here" => return Ok(Value::Label(builder.here())),
            "bind" => builder.bind(self.arg(0)?.to_label()?),
            "name" => builder.name(self.arg(0)?.to_label()?, self.arg(1)?.as_str()?),
            "wrap_target" => builder.wrap_target(),
            "wrap" => builder.wrap(),
            "place" => builder.place(self.address()?),
            _ => self.modify(self.emit(builder)?)?,
        }
        Ok(Value::Unit)
    }
}

impl BuilderCall {
    fn arg(&self, index: usize) -> Eval<&Value> {
        self.args.get(index).ok_or(GiveUp)
    }

    fn flag(&self, index: usize) -> Eval<bool> {
        self.arg(index)?.to_bool()
    }

    /// An operand for which 0 is always valid.
    fn operand(&self, index: usize) -> Eval<i64> {
        self.arg(index)?.to_operand(0)
    }

    /// A bit count, for which 1 is always valid.
    fn bit_count(&self, index: usize) -> Eval<i64> {
        self.arg(index)?.to_operand(1)
    }

    fn address(&self) -> Eval<i64> {
        i64::try_from(self.arg(0)?.to_int()?).map_err(|_| GiveUp)
    }

    fn emit<'b>(&self, builder: &'b mut Builder) -> Eval<Emitted<'b>> {
        Ok(match self.method.as_str() {
            "jmp" => builder.jmp(
                self.arg(0)?.to_variant(Cond::ALL, "Cond")?,
                self.arg(1)?.to_label()?,
            ),
            "wait" => builder.wait(
                self.operand(0)?,
                self.arg(1)?.to_variant(WaitSource::ALL, "WaitSource")?,
                self.operand(2)?,
            ),
            "input" => builder.input(
                self.arg(0)?.to_variant(InSource::ALL, "InSource")?,
                self.bit_count(1)?,
            ),
            "out" => builder.out(
                self.arg(0)?.to_variant(OutDest::ALL, "OutDest")?,
                self.bit_count(1)?,
            ),
            "push" => builder.push(self.flag(0)?, self.flag(1)?),
            "pull" => builder.pull(self.flag(0)?, self.flag(1)?),
            "mov" => builder.mov(
                self.arg(0)?.to_variant(MovDest::ALL, "MovDest")?,
                self.arg(1)?.to_variant(MovOp::ALL, "MovOp")?,
                self.arg(2)?.to_variant(MovSource::ALL, "MovSource")?,
            ),
            "irq" => builder.irq(self.flag(0)?, self.operand(1)?),
            "set" => builder.set(
                self.arg(0)?.to_variant(SetDest::ALL, "SetDest")?,
                self.operand(1)?,
            ),
            "nop" => builder.nop(),
            _ => return Err(GiveUp),
        })
    }

    fn modify(&self, emitted: Emitted) -> Eval<()> {
        let modified = self
            .modifiers
            .iter()
            .try_fold(emitted, |emitted, (name, values)| {
                match (name.as_str(), values.as_slice()) {
                    ("side", [value]) => Ok(emitted.side(value.to_operand(0)?)),
                    // Whether a jump can be dropped depends on its delay.
                    ("delay", [Value::Unknown]) if self.method == "jmp" => Err(GiveUp),
                    ("delay", [value]) => Ok(emitted.delay(value.to_operand(0)?)),
                    ("synthetic", []) => Ok(emitted.synthetic()),
                    _ => Err(GiveUp),
                }
            });
        modified.map(drop)
    }
}
