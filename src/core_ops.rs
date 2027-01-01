// Shared by the Rust library and the optional Rattle worker.
pub const MAX_UNITS: usize = 8192;
#[derive(Clone, Copy, Debug)]
pub enum Metric {
    Edit,
    Lcs,
    LcsDistance,
}

/// Returns None for inputs exceeding MAX_UNITS. No decoding or normalization.
pub fn score<T: Copy + Into<u16>>(kind: Metric, a: &[T], b: &[T]) -> Option<usize> {
    if a.len().max(b.len()) > MAX_UNITS {
        return None;
    }
    let (x, y) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let n = x.len();
    if n == 0 {
        return Some(if matches!(kind, Metric::Lcs) {
            0
        } else {
            y.len()
        });
    }
    if n <= 64 {
        return Some(one_word(kind, x, y));
    }
    let words = n.div_ceil(64);
    // Row 0 is all zeros. Allocate only for symbols occurring in the pattern.
    let high = x.iter().map(|&c| usize::from(c.into())).max().unwrap_or(0);
    let mut row = vec![0u16; high + 1];
    let mut next = 1usize;
    for &c in x {
        let p = &mut row[usize::from(c.into())];
        if *p == 0 {
            *p = next as u16;
            next += 1;
        }
    }
    let mut masks = vec![0u64; next * words];
    for (i, &c) in x.iter().enumerate() {
        let r = usize::from(row[usize::from(c.into())]);
        masks[r * words + i / 64] |= 1u64 << (i % 64);
    }
    let lookup = |c: T| {
        let r = usize::from(row.get(usize::from(c.into())).copied().unwrap_or(0));
        &masks[r * words..(r + 1) * words]
    };
    if matches!(kind, Metric::Edit) {
        // Myers: update the vertical positive and negative difference vectors.
        // The addition and both left shifts propagate from low to high limbs.
        let mut pv = vec![u64::MAX; words];
        let mut mv = vec![0u64; words];
        let last = 1u64 << ((n - 1) % 64);
        let mut dist = n;
        for &c in y {
            let eq = lookup(c);
            let (mut add, mut hp, mut hm) = (false, 1u64, 0u64);
            for k in 0..words {
                let (p, m, e) = (pv[k], mv[k], eq[k]);
                let xv = e | m;
                let (t, o1) = (e & p).overflowing_add(p);
                let (sum, o2) = t.overflowing_add(add as u64);
                add = o1 || o2;
                let xh = (sum ^ p) | e;
                let plus = m | !(xh | p);
                let minus = p & xh;
                if k + 1 == words {
                    dist += usize::from(plus & last != 0);
                    dist -= usize::from(minus & last != 0);
                }
                let (ps, ms) = ((plus << 1) | hp, (minus << 1) | hm);
                hp = plus >> 63;
                hm = minus >> 63;
                pv[k] = ms | !(xv | ps);
                mv[k] = ps & xv;
            }
        }
        return Some(dist);
    }
    // LCS row differences. State = X & !(X - ((state << 1) | 1)).
    let mut state = vec![0u64; words];
    for &c in y {
        let eq = lookup(c);
        let (mut carry, mut borrow) = (1u64, false);
        for k in 0..words {
            let xk = eq[k] | state[k];
            let yk = (state[k] << 1) | carry;
            carry = state[k] >> 63;
            let (t, o1) = xk.overflowing_sub(yk);
            let (diff, o2) = t.overflowing_sub(borrow as u64);
            borrow = o1 || o2;
            state[k] = xk & !diff;
        }
    }
    let lcs: usize = state.iter().map(|v| v.count_ones() as usize).sum();
    Some(if matches!(kind, Metric::Lcs) {
        lcs
    } else {
        n + y.len() - 2 * lcs
    })
}

/// The short side fits into one word. Avoid the heap and the per-limb carry loop.
/// Symbols are byte values or original UTF-16 code units, never normalized.
fn one_word<T: Copy + Into<u16>>(kind: Metric, x: &[T], y: &[T]) -> usize {
    debug_assert!(!x.is_empty() && x.len() <= 64);
    let n = x.len();
    #[inline(always)]
    fn run<T: Copy>(kind: Metric, n: usize, y: &[T], mask: impl Fn(T) -> u64) -> usize {
        if matches!(kind, Metric::Edit) {
            let (mut pv, mut mv, mut dist) = (!0_u64, 0_u64, n);
            let bit = 1_u64 << (n - 1);
            for &c in y {
                let e = mask(c);
                let xv = e | mv;
                let xh = ((e & pv).wrapping_add(pv) ^ pv) | e;
                let plus = mv | !(xh | pv);
                let minus = pv & xh;
                dist += usize::from(plus & bit != 0);
                dist -= usize::from(minus & bit != 0);
                let shifted = (plus << 1) | 1;
                pv = (minus << 1) | !(xv | shifted);
                mv = shifted & xv;
            }
            return dist;
        }
        let mut state = 0_u64;
        for &c in y {
            let v = state | mask(c);
            state = v & !v.wrapping_sub((state << 1) | 1);
        }
        let length = state.count_ones() as usize;
        if matches!(kind, Metric::Lcs) {
            length
        } else {
            n + y.len() - 2 * length
        }
    }
    let mut masks = [0_u64; 256];
    if x.iter().all(|&c| c.into() < 256) {
        for (i, &c) in x.iter().enumerate() {
            masks[usize::from(c.into())] |= 1_u64 << i;
        }
        return run(kind, n, y, |c| {
            masks.get(usize::from(c.into())).copied().unwrap_or(0)
        });
    }
    // At most 64 occupied slots. A nonzero mask indicates a used slot.
    // Tags distinguish UTF-16 units with the same initial bucket, including NUL.
    let mut tags = [0_u16; 256];
    #[inline(always)]
    fn slot(c: u16, tags: &[u16; 256], masks: &[u64; 256]) -> usize {
        let mut i = usize::from(c.wrapping_mul(40503) >> 8);
        while masks[i] != 0 && tags[i] != c {
            i = (i + 1) & 255;
        }
        i
    }
    for (j, &unit) in x.iter().enumerate() {
        let c = unit.into();
        let i = slot(c, &tags, &masks);
        tags[i] = c;
        masks[i] |= 1_u64 << j;
    }
    run(kind, n, y, |unit| masks[slot(unit.into(), &tags, &masks)])
}
