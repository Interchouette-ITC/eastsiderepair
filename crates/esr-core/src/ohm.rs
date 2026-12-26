//! Ohm's law helpers used by the lesson lab and the virtual bench.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OhmTriple {
    pub volts: Option<f64>,
    pub amps: Option<f64>,
    pub ohms: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OhmSolution {
    pub volts: f64,
    pub amps: f64,
    pub ohms: f64,
    pub watts: f64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OhmError {
    NeedTwoValues,
    DivisionByZero,
    Negative,
}

pub fn solve_ohm(input: OhmTriple) -> Result<OhmSolution, OhmError> {
    let known = [
        input.volts.is_some(),
        input.amps.is_some(),
        input.ohms.is_some(),
    ]
    .into_iter()
    .filter(|v| *v)
    .count();
    if known < 2 {
        return Err(OhmError::NeedTwoValues);
    }
    if input.volts.is_some_and(|v| v < 0.0)
        || input.amps.is_some_and(|v| v < 0.0)
        || input.ohms.is_some_and(|v| v < 0.0)
    {
        return Err(OhmError::Negative);
    }

    let (volts, amps, ohms) = match (input.volts, input.amps, input.ohms) {
        (Some(v), Some(i), _) => {
            if i == 0.0 {
                return Err(OhmError::DivisionByZero);
            }
            (v, i, v / i)
        }
        (Some(v), None, Some(r)) => {
            if r == 0.0 {
                return Err(OhmError::DivisionByZero);
            }
            (v, v / r, r)
        }
        (None, Some(i), Some(r)) => (i * r, i, r),
        _ => return Err(OhmError::NeedTwoValues),
    };

    Ok(OhmSolution {
        volts,
        amps,
        ohms,
        watts: volts * amps,
    })
}

pub fn series(resistors: &[f64]) -> f64 {
    resistors.iter().sum()
}

pub fn parallel(resistors: &[f64]) -> Option<f64> {
    if resistors.is_empty() || resistors.iter().any(|r| *r <= 0.0) {
        return None;
    }
    let inv: f64 = resistors.iter().map(|r| 1.0 / r).sum();
    Some(1.0 / inv)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day1_exercise_current() {
        let s = solve_ohm(OhmTriple {
            volts: Some(12.0),
            amps: None,
            ohms: Some(4.0),
        })
        .unwrap();
        assert!((s.amps - 3.0).abs() < 1e-9);
        assert!((s.watts - 36.0).abs() < 1e-9);
    }

    #[test]
    fn series_and_parallel() {
        assert_eq!(series(&[10.0, 10.0]), 20.0);
        let p = parallel(&[10.0, 10.0]).unwrap();
        assert!((p - 5.0).abs() < 1e-9);
    }
}
