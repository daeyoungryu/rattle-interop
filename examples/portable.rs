use rattle_interop::{portable, score, Metric};

fn main() {
    assert_eq!(portable::dtw(&[0], &[1, 2]), Some(3));
    assert_eq!(portable::edit("서울", "서울시"), Some(1));
    assert_eq!(portable::luhn(b"123455"), Some(true));
    assert_eq!(portable::tile_id(1, 1, 1), Some(3));
    assert_eq!(score(Metric::Lcs, b"ABC", b"BCD"), Some(2));
    println!("Rust native calls passed");
}
