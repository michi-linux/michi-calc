//! Functions of one value.

use std::f64::consts::PI;

use super::{Angle, Func};

fn to_rad(x: f64, angle: Angle) -> f64 {
    match angle {
        Angle::Degrees => x.to_radians(),
        Angle::Radians => x,
        Angle::Grads => x * PI / 200.0,
    }
}

fn from_rad(r: f64, angle: Angle) -> f64 {
    match angle {
        Angle::Degrees => r.to_degrees(),
        Angle::Radians => r,
        Angle::Grads => r * 200.0 / PI,
    }
}

/// Whether the tangent of `x` is undefined (an odd multiple of a right angle).
fn right_angle(x: f64, angle: Angle) -> bool {
    match angle {
        Angle::Degrees => (x % 180.0).abs() == 90.0,
        Angle::Grads => (x % 200.0).abs() == 100.0,
        Angle::Radians => false,
    }
}

fn trig(func: Func, x: f64, inv: bool, hyp: bool, angle: Angle) -> f64 {
    match (inv, hyp) {
        (false, false) => {
            if func == Func::Tan && right_angle(x, angle) {
                return f64::NAN;
            }
            let r = to_rad(x, angle);
            let v = match func {
                Func::Sin => r.sin(),
                Func::Cos => r.cos(),
                _ => r.tan(),
            };
            // ponytail: values under 1e-15 read as exact zero for degrees and grads (sin 180 = 0); a true value
            // that small is lost. Radians keep the raw result.
            if angle != Angle::Radians && v.abs() < 1e-15 {
                0.0
            } else {
                v
            }
        }
        (false, true) => match func {
            Func::Sin => x.sinh(),
            Func::Cos => x.cosh(),
            _ => x.tanh(),
        },
        (true, false) => from_rad(
            match func {
                Func::Sin => x.asin(),
                Func::Cos => x.acos(),
                _ => x.atan(),
            },
            angle,
        ),
        (true, true) => match func {
            Func::Sin => x.asinh(),
            Func::Cos => x.acosh(),
            _ => x.atanh(),
        },
    }
}

fn factorial(x: f64) -> f64 {
    // The upper bound also keeps the loop short; 171! overflows an f64 anyway.
    if x < 0.0 || x.fract() != 0.0 || x > 170.0 {
        return f64::NAN;
    }
    (1..=x as u32).fold(1.0, |acc, n| acc * f64::from(n))
}

/// `None` when the result is not a finite number, which is how out-of-domain input (ln 0, asin 2) shows up.
pub fn apply(func: Func, x: f64, inv: bool, hyp: bool, angle: Angle) -> Option<f64> {
    let r = match func {
        Func::Sin | Func::Cos | Func::Tan => trig(func, x, inv, hyp, angle),
        Func::Ln if inv => x.exp(),
        Func::Ln => x.ln(),
        Func::Log if inv => 10f64.powf(x),
        Func::Log => x.log10(),
        Func::Cube if inv => x.cbrt(),
        Func::Cube => x * x * x,
        Func::Square if inv => x.sqrt(),
        Func::Square => x * x,
        Func::Fact => factorial(x),
        Func::Sqrt => x.sqrt(),
        Func::Recip => 1.0 / x,
        // x^y is a binary operator and never reaches here.
        Func::XPowY => return None,
    };
    r.is_finite().then_some(r)
}

fn round10(v: f64) -> f64 {
    (v * 1e10).round() / 1e10
}

/// Degrees to d.mmss, or back with `inv`.
pub fn dms(x: f64, inv: bool) -> f64 {
    let (sign, x) = (x.signum(), x.abs());
    let d = x.trunc();
    let (scale, per_minute) = if inv { (100.0, 60.0) } else { (60.0, 100.0) };
    let minutes = round10((x - d) * scale);
    let m = minutes.trunc();
    let s = round10((minutes - m) * scale);
    sign * if inv {
        d + m / per_minute + s / 3600.0
    } else {
        d + m / per_minute + s / 10000.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Angle::*;
    use Func::*;

    fn is(got: Option<f64>, want: f64) -> bool {
        got.is_some_and(|g| (g - want).abs() < 1e-9)
    }

    #[test]
    fn sine_uses_the_angle_unit() {
        assert!(is(apply(Sin, 90.0, false, false, Degrees), 1.0));
        assert!(is(apply(Sin, 100.0, false, false, Grads), 1.0));
        assert!(is(apply(Sin, std::f64::consts::FRAC_PI_2, false, false, Radians), 1.0));
    }

    #[test]
    fn inverse_trig_returns_an_angle_in_the_current_unit() {
        assert!(is(apply(Sin, 1.0, true, false, Degrees), 90.0));
        assert!(is(apply(Cos, 0.0, true, false, Degrees), 90.0));
        assert!(is(apply(Tan, 1.0, true, false, Degrees), 45.0));
        assert!(is(apply(Sin, 1.0, true, false, Grads), 100.0));
    }

    #[test]
    fn hyperbolic_ignores_the_angle_unit() {
        assert!(is(apply(Sin, 1.0, false, true, Radians), 1.1752011936438014));
        assert!(is(apply(Sin, 1.0, false, true, Degrees), 1.1752011936438014));
        assert!(is(apply(Cos, 0.0, false, true, Degrees), 1.0));
        assert!(is(apply(Tan, 0.0, false, true, Degrees), 0.0));
    }

    #[test]
    fn inverse_hyperbolic() {
        assert!(is(apply(Sin, 1.1752011936438014, true, true, Radians), 1.0));
        assert!(is(apply(Cos, 1.0, true, true, Radians), 0.0));
        assert!(is(apply(Tan, 0.0, true, true, Radians), 0.0));
    }

    #[test]
    fn exact_zeros_are_not_float_noise() {
        assert_eq!(apply(Sin, 180.0, false, false, Degrees), Some(0.0));
        assert_eq!(apply(Cos, 90.0, false, false, Degrees), Some(0.0));
    }

    #[test]
    fn tangent_of_a_right_angle_is_invalid() {
        assert_eq!(apply(Tan, 90.0, false, false, Degrees), None);
        assert_eq!(apply(Tan, 100.0, false, false, Grads), None);
    }

    #[test]
    fn inverse_trig_outside_its_domain_is_invalid() {
        assert_eq!(apply(Sin, 2.0, true, false, Degrees), None);
        assert_eq!(apply(Cos, 0.5, true, true, Degrees), None);
    }

    #[test]
    fn logarithms_and_their_inverses() {
        assert!(is(apply(Ln, 1.0, true, false, Degrees), std::f64::consts::E));
        assert_eq!(apply(Log, 2.0, true, false, Degrees), Some(100.0));
        assert!(is(apply(Log, 1000.0, false, false, Degrees), 3.0));
        assert!(is(apply(Ln, std::f64::consts::E, false, false, Degrees), 1.0));
    }

    #[test]
    fn logarithm_of_zero_or_a_negative_is_invalid() {
        assert_eq!(apply(Ln, 0.0, false, false, Degrees), None);
        assert_eq!(apply(Log, -1.0, false, false, Degrees), None);
    }

    #[test]
    fn powers_and_roots() {
        assert_eq!(apply(Square, 9.0, false, false, Degrees), Some(81.0));
        assert_eq!(apply(Square, 9.0, true, false, Degrees), Some(3.0));
        assert_eq!(apply(Square, -9.0, true, false, Degrees), None);
        assert_eq!(apply(Cube, 3.0, false, false, Degrees), Some(27.0));
        assert!(is(apply(Cube, 27.0, true, false, Degrees), 3.0));
        assert!(is(apply(Cube, -8.0, true, false, Degrees), -2.0));
    }

    #[test]
    fn factorial() {
        assert_eq!(apply(Fact, 5.0, false, false, Degrees), Some(120.0));
        assert_eq!(apply(Fact, 0.0, false, false, Degrees), Some(1.0));
        assert!(apply(Fact, 170.0, false, false, Degrees).is_some());
    }

    #[test]
    fn factorial_outside_its_domain_is_invalid() {
        assert_eq!(apply(Fact, -1.0, false, false, Degrees), None);
        assert_eq!(apply(Fact, 2.5, false, false, Degrees), None);
        assert_eq!(apply(Fact, 171.0, false, false, Degrees), None);
    }
}
