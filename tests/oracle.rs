use rattle_interop::{score, tc_bytes_v1, tc_u16_v1, Metric, MAX_UNITS};
use std::ptr;

// Independent scalar DP oracle, deliberately no bit operations on the scores.
fn check(a: &[u16], b: &[u16]) {
    let mut edit = (0..=b.len()).collect::<Vec<_>>();
    let mut lcs = vec![0usize; b.len() + 1];
    for (i, x) in a.iter().enumerate() {
        let (mut u, mut v) = (edit[0], 0);
        edit[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let (e, l) = (edit[j + 1], lcs[j + 1]);
            edit[j + 1] = (u + usize::from(x != y)).min(e.min(edit[j]) + 1);
            lcs[j + 1] = if x == y { v + 1 } else { l.max(lcs[j]) };
            (u, v) = (e, l);
        }
    }
    let k = lcs[b.len()];
    for (kind, want) in [
        (Metric::Edit, edit[b.len()]),
        (Metric::Lcs, k),
        (Metric::LcsDistance, a.len() + b.len() - 2 * k),
    ] {
        assert_eq!(score(kind, a, b), Some(want));
        assert_eq!(score(kind, b, a), Some(want));
    }
}
#[test]
fn exhaustive() {
    let words = (1..128u32)
        .map(|i| {
            (0..i.ilog2())
                .map(|k| ((i >> k) & 1) as u16)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    for a in &words {
        for b in &words {
            check(a, b)
        }
    }
}
#[test]
fn word_boundaries() {
    let mut seed = 317u32;
    let mut make = |n, range| {
        (0..n)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                ((seed >> 8) % range) as u16
            })
            .collect::<Vec<_>>()
    };
    let sizes = [
        0, 1, 2, 31, 63, 64, 65, 66, 95, 127, 128, 129, 191, 192, 193, 255, 256, 257, 511, 512, 513,
    ];
    for &n in &sizes {
        for &m in &sizes {
            for range in [1, 2, 17, 256, 65536] {
                check(&make(n, range), &make(m, range));
            }
        }
    }
    check(&[0, 0xffff, 0xd800, 0xdc00, 0], &[0, 0xd800, 0xd800, 0]);
}
#[test]
fn capacity_and_ffi_contract() {
    let a = vec![0u8; MAX_UNITS];
    let b = vec![255u8; MAX_UNITS];
    assert_eq!(score(Metric::Edit, &a, &b), Some(MAX_UNITS));
    assert_eq!(score(Metric::Lcs, &a, &a), Some(MAX_UNITS));
    assert_eq!(score(Metric::LcsDistance, &a, &b), Some(2 * MAX_UNITS));
    assert_eq!(score(Metric::Edit, &a, &vec![0; MAX_UNITS + 1]), None);
    unsafe {
        assert_eq!(tc_bytes_v1(0, ptr::null(), 0, ptr::null(), 0), 0);
        assert_eq!(tc_bytes_v1(0, ptr::null(), 1, b.as_ptr(), b.len()), -1);
        assert_eq!(tc_u16_v1(0, ptr::null(), 0, ptr::null(), usize::MAX), -2);
        assert_eq!(tc_bytes_v1(3, a.as_ptr(), a.len(), b.as_ptr(), 0), -1);
        assert_eq!(tc_bytes_v1(0, a.as_ptr(), a.len(), a.as_ptr(), 2), 8190);
    }
}
#[test]
fn concurrent() {
    let threads: Vec<_> = (0..8)
        .map(|i| {
            std::thread::spawn(move || {
                for n in [63, 64, 65, 128, 255, 512] {
                    check(&vec![i; n], &vec![i + 1; n + 3]);
                }
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap()
    }
}
