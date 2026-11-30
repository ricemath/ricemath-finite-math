#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn errors_and_reset() {
        args_ptr(4);
        STATE.with(|s| s.borrow_mut().args.copy_from_slice(&[-1.0, 1.0, 0.0, 1.0]));
        assert_eq!(run::<f64>(0, 0), 1);
        STATE.with(|s| {
            let s = s.borrow();
            assert_eq!(&s.error.name[..5], &[114, 97, 116, 101, 0]);
            assert!(s.out.is_empty());
        });
        assert_eq!(run::<f64>(42, 0), 100);
        args_ptr(3);
        assert_eq!(run::<f64>(0, 0), 100);
        args_ptr(4);
        assert_eq!(run::<f64>(0, 2), 100);
        assert_eq!(run::<f64>(0, 0), 0);
        STATE.with(|s| assert_eq!(s.borrow().error, EMPTY));
    }
}
