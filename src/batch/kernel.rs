//! Scalar arithmetic kernels; operation order is part of the batch contract.
use crate::Float;
pub(crate) fn axpy<T: Float>(acc: &mut [T], s: T, x: &[T]) {
    if T::axpy(acc, s, x) {
        return;
    }
    for (dst, &x) in acc.iter_mut().zip(x) {
        *dst = *dst + s * x;
    }
}
pub(crate) fn mul3<T: Float>(a: &[T], b: &[T], c: &[T], out: &mut [T]) {
    if T::mul3(a, b, c, out) {
        return;
    }
    for (((dst, &a), &b), &c) in out.iter_mut().zip(a).zip(b).zip(c) {
        *dst = a * b * c;
    }
}
pub(crate) fn sub_div<T: Float>(a: &[T], b: &[T], d: &[T], out: &mut [T]) {
    if T::sub_div(a, b, d, out) {
        return;
    }
    for (((dst, &a), &b), &d) in out.iter_mut().zip(a).zip(b).zip(d) {
        *dst = (a - b) / d;
    }
}
