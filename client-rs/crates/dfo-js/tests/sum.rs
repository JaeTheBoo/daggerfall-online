#[test]
fn sum_folds_from_plus_zero() {
    assert!(dfo_js::sum([]).is_sign_positive());
    assert!(dfo_js::sum([-0.0, -0.0]).is_sign_positive());
    assert_eq!(dfo_js::sum([0.1, 0.2, 0.3]), 0.1 + 0.2 + 0.3);
    assert!(dfo_js::sum([f64::NAN, 1.0]).is_nan());
}
