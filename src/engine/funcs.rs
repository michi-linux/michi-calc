//! Functions of one value.

use super::{Angle, Func};

/// `None` when the input is outside the function's domain or the result is not finite.
pub fn apply(func: Func, x: f64, _inv: bool, _hyp: bool, _angle: Angle) -> Option<f64> {
    let r = match func {
        Func::Sqrt => x.sqrt(),
        Func::Recip => 1.0 / x,
        _ => return None,
    };
    r.is_finite().then_some(r)
}
