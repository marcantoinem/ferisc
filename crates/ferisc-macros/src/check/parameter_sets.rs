//! The parameter values a timing check tries.

use super::parameter_bounds::ParameterBounds;
use super::value::Value;
use crate::parameter::Parameter;
use syn::Block;

/// Most sets tried, to keep compiling fast. The program is still checked
/// against its contract each time it is built.
const SET_LIMIT_COUNT: usize = 1024;

/// Every combination of the values of each parameter, those of the first
/// parameter changing fastest.
pub struct ParameterSets {
    /// Values to try, by parameter. Position Usage.
    lists: Vec<(String, Vec<Value>)>,
    /// Position in each list of the next set, `None` after the last. Position
    /// Usage.
    next: Option<Vec<usize>>,
}

impl ParameterSets {
    /// The values an `assert!` of `body` names for each parameter, else every
    /// value up to 255 for a single parameter, 63 for two, 15 for three and 7
    /// for more (a delay holds at most 31; larger values go into counted
    /// loops, which the walk treats alike). `None` when a parameter is
    /// neither an integer nor a `bool`.
    pub fn from_parameters(parameters: &[Parameter], body: &Block) -> Option<Self> {
        let bounds = ParameterBounds::from_block(body);
        let free = parameters.iter().filter(|parameter| {
            let bounded = bounds.values_of(&parameter.name.to_string()).is_some();
            parameter.kind.as_deref() != Some("bool") && !bounded
        });
        let top = match free.count() {
            0 | 1 => 255,
            2 => 63,
            3 => 15,
            _ => 7,
        };
        let lists: Option<Vec<_>> = parameters
            .iter()
            .map(|parameter| values(parameter, &bounds, top))
            .collect();
        Some(Self::from_lists(thinned(lists?)))
    }

    fn from_lists(lists: Vec<(String, Vec<Value>)>) -> Self {
        let is_possible = lists.iter().all(|(_, values)| !values.is_empty());
        ParameterSets {
            next: is_possible.then(|| vec![0; lists.len()]),
            lists,
        }
    }

    /// The positions after `positions`, odometer style.
    fn after(&self, mut positions: Vec<usize>) -> Option<Vec<usize>> {
        for (position, (_, values)) in positions.iter_mut().zip(&self.lists) {
            *position += 1;
            if *position < values.len() {
                return Some(positions);
            }
            *position = 0;
        }
        None
    }
}

impl Iterator for ParameterSets {
    type Item = Vec<(String, Value)>;

    fn next(&mut self) -> Option<Self::Item> {
        let positions = self.next.take()?;
        let named = self.lists.iter().zip(&positions);
        let set = named.map(|((name, values), &at)| (name.clone(), values[at].clone()));
        let set = set.collect();
        self.next = self.after(positions);
        Some(set)
    }
}

/// The values to try for `parameter`, up to `top` when nothing bounds it.
fn values(
    parameter: &Parameter,
    bounds: &ParameterBounds,
    top: i128,
) -> Option<(String, Vec<Value>)> {
    let (name, kind) = (parameter.name.to_string(), parameter.kind.as_deref()?);
    if kind == "bool" {
        return Some((name, vec![Value::Bool(false), Value::Bool(true)]));
    }
    let named = bounds.values_of(&name).map(<[i128]>::to_vec);
    let values = named.unwrap_or_else(|| (0..=top).collect()).into_iter();
    let held = values.filter(|&n| Value::wrapped(n, kind) == Some(n));
    Some((name, held.map(Value::Int).collect()))
}

/// The longest list keeps half of its values, evenly spread, its first and
/// last among them, until the sets are few enough.
fn thinned(mut lists: Vec<(String, Vec<Value>)>) -> Vec<(String, Vec<Value>)> {
    let count = |lists: &[(String, Vec<Value>)]| lists.iter().map(|(_, v)| v.len()).product();
    let mut set_count: usize = count(&lists);
    while set_count > SET_LIMIT_COUNT {
        let longest = lists.iter_mut().max_by_key(|(_, values)| values.len());
        let (_, longest) = longest.expect("a parameter");
        if longest.len() <= 2 {
            break;
        }
        *longest = every_other(longest);
        set_count = count(&lists);
    }
    lists
}

fn every_other(values: &[Value]) -> Vec<Value> {
    let (keep, last) = (values.len().div_ceil(2), values.len() - 1);
    (0..keep)
        .map(|i| values[i * last / (keep - 1)].clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::{ItemFn, parse_quote};

    fn sets(function: ItemFn) -> Option<ParameterSets> {
        let parameters = Parameter::from_function(&function);
        ParameterSets::from_parameters(&parameters, &function.block)
    }

    fn values(sets: Option<ParameterSets>) -> Vec<Vec<Value>> {
        let sets = sets.expect("integer parameters");
        sets.map(|set| set.into_iter().map(|(_, value)| value).collect())
            .collect()
    }

    #[test]
    fn the_first_parameter_changes_fastest() {
        let sets = sets(parse_quote!(
            fn f(n: u8, b: bool) {
                assert!([1, 4].contains(&n));
            }
        ));
        let (one, four) = (Value::Int(1), Value::Int(4));
        let (no, yes) = (Value::Bool(false), Value::Bool(true));
        assert_eq!(
            values(sets),
            [
                [one.clone(), no.clone()],
                [four.clone(), no],
                [one, yes.clone()],
                [four, yes],
            ]
        );
    }

    #[test]
    fn a_function_without_parameters_has_one_set() {
        assert_eq!(
            values(sets(parse_quote!(
                fn f() {}
            ))),
            [[]; 1]
        );
    }

    #[test]
    fn values_the_type_cannot_hold_are_dropped() {
        let sets = sets(parse_quote!(
            fn f(n: u8) {
                assert!((300..400).contains(&n));
            }
        ));
        assert!(values(sets).is_empty());
    }

    #[test]
    fn many_sets_are_thinned_to_their_ends() {
        let sets = values(sets(parse_quote!(
            fn f(a: u8, b: u8) {}
        )));
        assert_eq!(sets.len(), 32 * 32);
        assert_eq!(sets[0], [Value::Int(0), Value::Int(0)]);
        assert_eq!(sets[1023], [Value::Int(63), Value::Int(63)]);
    }

    #[test]
    fn another_type_cannot_be_tried() {
        assert!(
            sets(parse_quote!(
                fn f(text: &str) {}
            ))
            .is_none()
        );
    }
}
