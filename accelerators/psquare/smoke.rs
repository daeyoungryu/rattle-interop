use psquare11::estimate_v11;
fn main() {
    let x = [2.,9.,3.,7.,6.,7.,8.,9.,11.,10.,14.];
    assert_eq!(estimate_v11(&x, 50.), Some(7.6875));
    assert!(estimate_v11(&[], 0.).unwrap().is_nan());
    assert_eq!(estimate_v11(&[f64::NAN], 50.), None);
    assert_eq!(estimate_v11(&x, 101.), None);
    assert_eq!(psquare11::estimate_once(&x, 50.), Some(8.577835648148149));
    assert_eq!(psquare11::estimate_once(&[f64::INFINITY], 50.), None);
    println!("Rust passed");
}
