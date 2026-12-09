// Sliding attack generation.
//
// Two interchangeable indexing schemes share one table layout:
//  - Fancy Magic (default, portable): index = ((occ & mask) * magic) >> shift
//  - Hardware PEXT (feature = "pext", x86-64 BMI2): index = pext(occ, mask)
//
// Attack tables are generated at build time. The `pext` feature additionally
// verifies BMI2 support at runtime and transparently falls back to the
// cache-compact Fancy Magic path on unsupported CPUs (ARM / Apple Silicon).
//
// SPDX-License-Identifier: MIT

#[cfg(test)]
use crate::bitboard::popcount;

pub use crate::bitboard::{BETWEEN, LINE};

#[cfg(test)]
const ROOK_DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
#[cfg(test)]
const BISHOP_DIRS: [(i32, i32); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];

mod static_sliders {
    include!(concat!(env!("OUT_DIR"), "/static_sliders.rs"));
}

// A mismatched build script and indexer can return plausible but incorrect attacks.
const _: () = assert!(
    static_sliders::STATIC_PEXT
        == cfg!(all(
            target_arch = "x86_64",
            target_feature = "bmi2",
            feature = "pext"
        ))
);

#[inline(always)]
fn static_index(sq: u8, occ: u64, desc: &[(u64, u64, u32, usize); 64]) -> usize {
    let (mask, magic, shift, base) = desc[sq as usize];
    #[cfg(all(target_arch = "x86_64", target_feature = "bmi2", feature = "pext"))]
    {
        let _ = (magic, shift);
        base + unsafe { pext(occ, mask) } as usize
    }
    #[cfg(not(all(target_arch = "x86_64", target_feature = "bmi2", feature = "pext")))]
    {
        base + ((occ & mask).wrapping_mul(magic) >> shift) as usize
    }
}

/// Relevant blocker squares for rook attacks. Edge squares are excluded.
#[inline]
pub fn rook_blocker_mask(sq: crate::Square) -> u64 {
    static_sliders::ROOK_DESC[sq.index()].0
}

/// Relevant blocker squares for bishop attacks. Edge squares are excluded.
#[inline]
pub fn bishop_blocker_mask(sq: crate::Square) -> u64 {
    static_sliders::BISHOP_DESC[sq.index()].0
}

/// Whether the active slider backend uses hardware PEXT.
/// On unsupported CPUs and without the feature, the answer is false.
#[inline]
pub fn uses_hardware_pext() -> bool {
    pext_available()
}

#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "bmi2")]
unsafe fn pext(x: u64, mask: u64) -> u64 {
    std::arch::x86_64::_pext_u64(x, mask)
}

#[inline]
fn pext_available() -> bool {
    #[cfg(all(target_arch = "x86_64", feature = "pext"))]
    {
        std::arch::is_x86_feature_detected!("bmi2")
    }
    #[cfg(not(all(target_arch = "x86_64", feature = "pext")))]
    {
        false
    }
}

// Hyperbola quintessence, independently implemented from the standard
// arithmetic identity: subtract the origin in forward/reversed line
// order, XOR the results, and mask to the line. Source is excluded from
// occupancy before subtraction. Byte reversal reverses file/diagonal
// ordering because there is at most one square per rank on those lines.

const HQ_LINES: [[u64; 4]; 64] = {
    let mut out = [[0; 4]; 64];
    let mut sq = 0;
    while sq < 64 {
        let mut other = 0;
        while other < 64 {
            if sq != other {
                let df = (other % 8) as i32 - (sq % 8) as i32;
                let dr = (other / 8) as i32 - (sq / 8) as i32;
                if df == 0 {
                    out[sq][0] |= 1u64 << other;
                }
                if dr == 0 {
                    out[sq][1] |= 1u64 << other;
                }
                if df == dr {
                    out[sq][2] |= 1u64 << other;
                }
                if df == -dr {
                    out[sq][3] |= 1u64 << other;
                }
            }
            other += 1;
        }
        sq += 1;
    }
    out
};

#[inline(always)]
fn hq_reverse(x: u64) -> u64 {
    {
        x.swap_bytes()
    }
}

#[inline(always)]
fn hq_line(occ: u64, mask: u64, origin: u64, reverse_origin: u64) -> u64 {
    let b = occ & mask;
    (b.wrapping_sub(origin) ^ hq_reverse(hq_reverse(b).wrapping_sub(reverse_origin))) & mask
}

const HQ_RANK: [[u8; 256]; 8] = {
    let mut out = [[0; 256]; 8];
    let mut f = 0;
    while f < 8 {
        let mut occ = 0;
        while occ < 256 {
            let mut a = 0u8;
            let mut q = f + 1;
            while q < 8 {
                a |= 1u8 << q;
                if occ & (1 << q) != 0 {
                    break;
                }
                q += 1;
            }
            let mut q = f;
            while q > 0 {
                q -= 1;
                a |= 1u8 << q;
                if occ & (1 << q) != 0 {
                    break;
                }
            }
            out[f][occ] = a;
            occ += 1;
        }
        f += 1;
    }
    out
};

#[inline(always)]
pub(crate) fn hq_bishop(sq: u8, occ: u64) -> u64 {
    let origin = 1u64 << sq;
    let rev = hq_reverse(origin);
    let row = &HQ_LINES[sq as usize];
    hq_line(occ, row[2], origin, rev) | hq_line(occ, row[3], origin, rev)
}

#[inline(always)]
pub(crate) fn hq_rook(sq: u8, occ: u64) -> u64 {
    let origin = 1u64 << sq;
    let rev = hq_reverse(origin);
    let row = &HQ_LINES[sq as usize];
    let file = hq_line(occ, row[0], origin, rev);

    {
        let shift = sq & 56;
        file | ((HQ_RANK[(sq & 7) as usize][((occ >> shift) & 255) as usize] as u64) << shift)
    }
}

// Exact first occupied square per direction. The four ascending
// directions use lowbit; the four descending directions use highbit.
// A candidate slider attacks iff it is the first occupied square on
// its ray. No dependent candidate-index -> BETWEEN lookup.

#[inline(always)]
pub fn rook_attacks(sq: u8, occ: u64) -> u64 {
    {
        const ADJ: [u64; 64] = {
            let mut t = [0; 64];
            let mut i = 0;
            while i < 64 {
                t[i] = crate::bitboard::KING_ATT[i] & crate::bitboard::EMPTY_ROOK_RAYS[i];
                i += 1;
            }
            t
        };
        let adj = ADJ[sq as usize];
        if adj & occ == adj {
            return adj;
        }
    }

    {
        #[cfg(all(target_arch = "x86_64", not(target_feature = "bmi2"), feature = "pext"))]
        if pext_available() {
            let (mask, _, _, base) = static_sliders::ROOK_PEXT_DESC[sq as usize];
            let idx = base + unsafe { pext(occ, mask) } as usize;
            return static_sliders::ROOK_PEXT_DATA[idx];
        }
        let idx = static_index(sq, occ, &static_sliders::ROOK_DESC);

        // SAFETY: generated descriptor offsets are validated by exhaustive
        // blocker enumeration; the mask/magic shift bounds the index.
        return unsafe { *static_sliders::ROOK_DATA.get_unchecked(idx) };
    }
}

#[inline(always)]
pub fn bishop_attacks(sq: u8, occ: u64) -> u64 {
    {
        const ADJ: [u64; 64] = {
            let mut t = [0; 64];
            let mut i = 0;
            while i < 64 {
                t[i] = crate::bitboard::KING_ATT[i] & crate::bitboard::EMPTY_BISHOP_RAYS[i];
                i += 1;
            }
            t
        };
        let adj = ADJ[sq as usize];
        if adj & occ == adj {
            return adj;
        }
    }

    {
        #[cfg(all(target_arch = "x86_64", not(target_feature = "bmi2"), feature = "pext"))]
        if pext_available() {
            let (mask, _, _, base) = static_sliders::BISHOP_PEXT_DESC[sq as usize];
            let idx = base + unsafe { pext(occ, mask) } as usize;
            return static_sliders::BISHOP_PEXT_DATA[idx];
        }
        let idx = static_index(sq, occ, &static_sliders::BISHOP_DESC);

        // SAFETY: generated descriptor offsets are validated by exhaustive
        // blocker enumeration; the mask/magic shift bounds the index.
        return unsafe { *static_sliders::BISHOP_DATA.get_unchecked(idx) };
    }
}

/// Queen attack set (rook | bishop) for `occ` occupancy from `sq`.
#[inline]
pub fn queen_attacks(sq: u8, occ: u64) -> u64 {
    rook_attacks(sq, occ) | bishop_attacks(sq, occ)
}

/// Independent reference ray-walk attack for tests.
#[cfg(test)]
fn slow_attacks(sq: u8, occ: u64, dirs: &[(i32, i32); 4]) -> u64 {
    let (f, r) = ((sq % 8) as i32, (sq / 8) as i32);
    let mut out = 0u64;
    for &(df, dr) in dirs {
        let (mut nf, mut nr) = (f + df, r + dr);
        while (0..8).contains(&nf) && (0..8).contains(&nr) {
            let s = (nr * 8 + nf) as u8;
            out |= 1u64 << s;
            if occ & (1u64 << s) != 0 {
                break;
            }
            nf += df;
            nr += dr;
        }
    }
    out
}

/// Relevant occupancy mask: blocker squares whose presence can truncate the
/// ray, excluding each ray's final edge square.
#[cfg(test)]
fn relevant_mask(sq: u8, dirs: &[(i32, i32); 4]) -> u64 {
    let (f, r) = ((sq % 8) as i32, (sq / 8) as i32);
    let mut out = 0u64;
    for &(df, dr) in dirs {
        let (mut nf, mut nr) = (f + df, r + dr);
        while (0..8).contains(&nf) && (0..8).contains(&nr) {
            let s = 1u64 << (nr * 8 + nf);
            nf += df;
            nr += dr;
            if !(0..8).contains(&nf) || !(0..8).contains(&nr) {
                break; // last square on this ray: irrelevant for occupancy
            }
            out |= s;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bitboard::bit;

    fn xorshift(state: &mut u64) -> u64 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *state
    }

    #[test]
    fn slider_tables_match_ray_walk_reference() {
        let mut state = 0x1234_5678_9ABC_DEF0u64;
        for _ in 0..2000 {
            let occ = xorshift(&mut state) & xorshift(&mut state);
            let sq = (xorshift(&mut state) % 64) as u8;
            assert_eq!(
                rook_attacks(sq, occ),
                slow_attacks(sq, occ, &ROOK_DIRS),
                "rook mismatch sq={} occ={:#x}",
                sq,
                occ
            );
            assert_eq!(
                bishop_attacks(sq, occ),
                slow_attacks(sq, occ, &BISHOP_DIRS),
                "bishop mismatch sq={} occ={:#x}",
                sq,
                occ
            );
        }
        // Empty board: rook on d4 reaches 14 squares (rank+file), bishop 13.
        let d4 = 27u8;
        assert_eq!(popcount(rook_attacks(d4, 0)), 14);
        assert_eq!(popcount(bishop_attacks(d4, 0)), 13);
        // Fully blocked: only the four adjacent capturable squares remain.
        assert_eq!(
            rook_attacks(d4, u64::MAX),
            bit(28) | bit(26) | bit(35) | bit(19)
        );
        assert_eq!(
            bishop_attacks(d4, u64::MAX),
            bit(18) | bit(20) | bit(34) | bit(36)
        );
        // Queen = rook | bishop.
        assert_eq!(
            queen_attacks(d4, 0),
            rook_attacks(d4, 0) | bishop_attacks(d4, 0)
        );
    }

    #[test]
    fn table_sizes_are_cache_compact() {
        let rook_entries: usize = (0..64)
            .map(|sq| 1usize << popcount(rook_blocker_mask(crate::Square::new(sq))))
            .sum();
        assert_eq!(rook_entries, static_sliders::ROOK_DATA.len());
        assert_eq!(rook_entries, 102_400);
        let bishop_entries: usize = (0..64)
            .map(|sq| 1usize << popcount(bishop_blocker_mask(crate::Square::new(sq))))
            .sum();
        assert_eq!(bishop_entries, static_sliders::BISHOP_DATA.len());
        assert_eq!(bishop_entries, 5_248);
        for sq in 0..64 {
            let square = crate::Square::new(sq);
            assert_eq!(rook_blocker_mask(square), relevant_mask(sq, &ROOK_DIRS));
            assert_eq!(bishop_blocker_mask(square), relevant_mask(sq, &BISHOP_DIRS));
        }
    }

    #[test]
    fn relevant_masks_exclude_ray_edges() {
        // Corner rook: 6 squares per ray, edge squares excluded.
        assert_eq!(popcount(relevant_mask(0, &ROOK_DIRS)), 12);
        // Center rook d4: 3+2 (rank, h4/a4 excluded) + 3+2 (file, d8/d1 excluded).
        assert_eq!(popcount(relevant_mask(27, &ROOK_DIRS)), 10);
        // Corner bishop: two diagonals minus the two edge squares.
        assert_eq!(popcount(relevant_mask(0, &BISHOP_DIRS)), 6);
        // Center bishop d4: 3+2+2+2.
        assert_eq!(popcount(relevant_mask(27, &BISHOP_DIRS)), 9);
    }
}

#[cfg(test)]
#[test]
fn hyperbola_matches_all_line_blockers_and_source_occupancy() {
    for sq in 0..64u8 {
        for (diag, dirs) in [(true, &BISHOP_DIRS), (false, &ROOK_DIRS)] {
            let mask = slow_attacks(sq, 0, dirs);
            let mut occ = 0;
            loop {
                for o in [occ, occ | (1u64 << sq), occ | !mask] {
                    let expected = slow_attacks(sq, o, dirs);

                    if diag {
                        assert_eq!(hq_bishop(sq, o), expected, "bishop {sq} {o:x}");
                    }

                    if !diag {
                        assert_eq!(hq_rook(sq, o), expected, "rook {sq} {o:x}");
                    }
                }
                occ = occ.wrapping_sub(mask) & mask;
                if occ == 0 {
                    break;
                }
            }
        }
    }
}
