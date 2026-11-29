// MoveSink bulk abstraction + split pin helpers (D2).
//
// Copies `ultrachess/rust/core/src/movegen.rs:31` bulk pawn and pinned-split
// technique with MIT attribution: `MoveSink::{push_targets,push_pawn_targets_offset,
// push_pawn_promotions_offset,push_one}` with `MoveList {buf:[MaybeUninit<Move>;256]}`
// (512B, skip memset) and `MoveCounter {count}` (`count+=popcount` without `pop_lsb`).
// Also adds `compute_pinned_split → (pinned_hv,pinned_diag)` to avoid per-slider
// `tables::line()` dependent load (`ultrachess/movegen.rs:214`).
//
// SPDX-License-Identifier: MIT
// Attribution: technique copied from ultrachess (MIT) with adaptation to u64
// Chess960 board (plain-data Copy + castle_rook_sq).

use core::mem::MaybeUninit;

use crate::bitboard::{bit, lsb, pop_lsb, popcount};
use crate::moves::Move;

/// Maximum legal moves in any position (hard bound for stack buffer).
pub const MAX_MOVES: usize = 256;

/// Generic sink for generated moves — materialising (`MoveList`) or counting
/// (`MoveCounter`) without branching on the hot path (monomorphised ×2, LTO fat).
pub trait MoveSink {
    /// Push all `targets` from `from` (one square → bitboard of destinations).
    fn push_targets(&mut self, from: u8, targets: u64);
    /// Bulk-pawn push: `targets` are destination squares, `offset = to - from`
    /// (white +8/+7/+9/+16, black −8/−7/−9/−16). Generates one move per target.
    fn push_pawn_targets_offset(&mut self, targets: u64, offset: i8);
    /// Bulk-pawn promotion: each target yields 4 moves (N,B,R,Q) with same offset.
    fn push_pawn_promotions_offset(&mut self, targets: u64, offset: i8);
    /// Push a single fully-formed move (king, castling, en-passant, pinned pawn).
    fn push_one(&mut self, mv: Move);
    /// Four masks produced by ordinary pawn generation: single and double
    /// push targets are disjoint and empty; capture targets are occupied.
    /// The two capture masks may overlap and count separately.
    #[cfg(feature="exp-pawn-batch-count")]
    #[inline(always)]
    fn push_pawn_batch(&mut self,single:u64,double:u64,left:u64,right:u64,promo:u64,step:i8,left_off:i8,right_off:i8){
        let normal=single&!promo;let promoted=single&promo;
        if normal!=0{self.push_pawn_targets_offset(normal,step);}
        if promoted!=0{self.push_pawn_promotions_offset(promoted,step);}
        if double!=0{self.push_pawn_targets_offset(double,step*2);}
        for (targets,offset) in [(left,left_off),(right,right_off)]{
            let normal=targets&!promo;let promoted=targets&promo;
            if normal!=0{self.push_pawn_targets_offset(normal,offset);}
            if promoted!=0{self.push_pawn_promotions_offset(promoted,offset);}
        }
    }
}

/// Stack buffer for materialised movegen: `MaybeUninit<Move,256>` avoids the
/// `memset` that `ArrayVec::new()` would otherwise pay (512B, plain data).
pub struct MoveList {
    pub buf: [MaybeUninit<Move>; MAX_MOVES],
    pub len: usize,
}

impl Default for MoveList {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl MoveList {
    #[inline]
    pub fn new() -> Self {
        Self {
            // SAFETY: array of MaybeUninit need not be initialized.
            buf: unsafe { MaybeUninit::uninit().assume_init() },
            len: 0,
        }
    }

    /// Drains the buffer into an `ArrayVec` for the public `legal_moves()` API.
    #[inline]
    pub fn into_arrayvec(self) -> arrayvec::ArrayVec<Move, MAX_MOVES> {
        let mut out = arrayvec::ArrayVec::new();
        // Bulk copy via `copy_nonoverlapping` (40 B for startpos) vs per-element loop.
        unsafe {
            core::ptr::copy_nonoverlapping(
                self.buf.as_ptr() as *const Move,
                out.as_mut_ptr(),
                self.len,
            );
            out.set_len(self.len);
        }
        out
    }

    #[inline]
    pub fn as_slice(&self) -> &[Move] {
        unsafe { core::slice::from_raw_parts(self.buf.as_ptr() as *const Move, self.len) }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl MoveSink for MoveList {
    #[inline(always)]
    fn push_targets(&mut self, from: u8, mut targets: u64) {
        let from_bits = from as u16;
        while targets != 0 {
            let to = pop_lsb(&mut targets);
            debug_assert!(self.len < MAX_MOVES);
            self.buf[self.len].write(Move(from_bits | ((to as u16) << 6)));
            self.len += 1;
        }
    }

    #[inline(always)]
    fn push_pawn_targets_offset(&mut self, mut targets: u64, offset: i8) {
        let off = offset as i16;
        while targets != 0 {
            let to = pop_lsb(&mut targets);
            let from = (to as i16 - off) as u16;
            debug_assert!(self.len < MAX_MOVES);
            self.buf[self.len].write(Move(from | ((to as u16) << 6)));
            self.len += 1;
        }
    }

    #[inline(always)]
    fn push_pawn_promotions_offset(&mut self, mut targets: u64, offset: i8) {
        let off = offset as i16;
        while targets != 0 {
            let to = pop_lsb(&mut targets);
            let from = (to as i16 - off) as u16;
            let base = from | ((to as u16) << 6);
            for r in 1..=4u16 {
                debug_assert!(self.len < MAX_MOVES);
                self.buf[self.len].write(Move(base | (r << 12)));
                self.len += 1;
            }
        }
    }

    #[inline(always)]
    fn push_one(&mut self, mv: Move) {
        debug_assert!(self.len < MAX_MOVES);
        self.buf[self.len].write(mv);
        self.len += 1;
    }
}

// Two moves per loop iteration; a single length publication and capacity
// check per target bitboard. The typed pair copy avoids assumptions about
// Move layout, alignment or native byte order.
#[cfg(feature="exp-pair-move-store")]
#[inline(always)]
fn emit_pairs<F:Fn(u8)->Move>(out:&mut arrayvec::ArrayVec<Move,MAX_MOVES>,mut targets:u64,encode:F){
    let len=out.len();
    let count=targets.count_ones() as usize;
    assert!(count<=MAX_MOVES-len);
    let mut pos=len;
    let dst=out.as_mut_ptr();
    while targets!=0{
        let first=pop_lsb(&mut targets);
        if targets==0{
            // SAFETY: capacity checked for every set bit, including the tail.
            unsafe{dst.add(pos).write(encode(first));}
            pos+=1;break;
        }
        let second=pop_lsb(&mut targets);
        let pair=[encode(first),encode(second)];
        // SAFETY: exactly two available slots, typed initialized source,
        // disjoint local pair and ArrayVec storage.
        unsafe{core::ptr::copy_nonoverlapping(pair.as_ptr(),dst.add(pos),2);}
        pos+=2;
    }
    debug_assert_eq!(pos,len+count);
    // SAFETY: all newly published entries initialized in ascending order.
    unsafe{out.set_len(pos);}
}

impl MoveSink for arrayvec::ArrayVec<Move, MAX_MOVES> {
    #[inline(always)]
    fn push_targets(&mut self, from: u8, mut targets: u64) {
        #[cfg(feature="exp-pair-move-store")]
        {
            emit_pairs(self,targets,|to|Move(from as u16|((to as u16)<<6)));
            return;
        }
        #[cfg(feature="exp-bulk-write")]
        {
            let len=self.len();let count=targets.count_ones() as usize;
            assert!(count<=MAX_MOVES-len);
            let mut pos=len;
            while targets!=0{
                let to=pop_lsb(&mut targets);
                // SAFETY: checked total capacity, exactly count writes.
                unsafe{self.as_mut_ptr().add(pos).write(Move(from as u16|((to as u16)<<6)));}
                pos+=1;
            }
            unsafe{self.set_len(pos);}
            return;
        }
        #[allow(unreachable_code)]
        let from_bits = from as u16;
        while targets != 0 {
            let to = pop_lsb(&mut targets);
            unsafe { self.push_unchecked(Move(from_bits | ((to as u16) << 6))) };
        }
    }

    #[inline(always)]
    fn push_pawn_targets_offset(&mut self, mut targets: u64, offset: i8) {
        #[cfg(feature="exp-pair-pawn-store")]
        {
            emit_pairs(self,targets,|to|Move(((to as i16-offset as i16) as u16)|((to as u16)<<6)));
            return;
        }
        #[cfg(feature="exp-bulk-write")]
        {
            let len=self.len();let count=targets.count_ones() as usize;
            assert!(count<=MAX_MOVES-len);let mut pos=len;
            while targets!=0{
                let to=pop_lsb(&mut targets);let from=(to as i16-offset as i16) as u16;
                unsafe{self.as_mut_ptr().add(pos).write(Move(from|((to as u16)<<6)));}
                pos+=1;
            }
            unsafe{self.set_len(pos);}
            return;
        }
        #[allow(unreachable_code)]
        let off = offset as i16;
        while targets != 0 {
            let to = pop_lsb(&mut targets);
            let from = (to as i16 - off) as u16;
            unsafe { self.push_unchecked(Move(from | ((to as u16) << 6))) };
        }
    }

    #[inline(always)]
    fn push_pawn_promotions_offset(&mut self, mut targets: u64, offset: i8) {
        #[cfg(feature="exp-promotion-word-store")]
        {
            // Each promotion group is four adjacent transparent u16 moves.
            // Use one unaligned 64-bit store per group, then publish length
            // once. Endianness is explicit so order is platform independent.
            let len=self.len();let count=4*targets.count_ones() as usize;
            assert!(count<=MAX_MOVES-len);
            let mut pos=len;
            while targets!=0{
                let to=pop_lsb(&mut targets);
                let from=(to as i16-offset as i16) as u16;
                let base=from|((to as u16)<<6);
                let bytes=[(base|0x1000).to_ne_bytes(),(base|0x2000).to_ne_bytes(),
                    (base|0x3000).to_ne_bytes(),(base|0x4000).to_ne_bytes()];
                let word=u64::from_ne_bytes([bytes[0][0],bytes[0][1],bytes[1][0],bytes[1][1],
                    bytes[2][0],bytes[2][1],bytes[3][0],bytes[3][1]]);
                // SAFETY: group capacity checked, Move is one u16 and all
                // bit patterns are valid. Unaligned store handles any offset.
                unsafe{self.as_mut_ptr().add(pos).cast::<u64>().write_unaligned(word);}
                pos+=4;
            }
            unsafe{self.set_len(pos);}
            return;
        }
        #[cfg(all(feature="exp-bulk-write",not(feature="exp-promotion-word-store")))]
        {
            let len=self.len();let count=4*targets.count_ones() as usize;
            assert!(count<=MAX_MOVES-len);let mut pos=len;
            while targets!=0{
                let to=pop_lsb(&mut targets);let from=(to as i16-offset as i16) as u16;
                let base=from|((to as u16)<<6);
                let moves=[Move(base|0x1000),Move(base|0x2000),Move(base|0x3000),Move(base|0x4000)];
                unsafe{core::ptr::copy_nonoverlapping(moves.as_ptr(),self.as_mut_ptr().add(pos),4);}
                pos+=4;
            }
            unsafe{self.set_len(pos);}
            return;
        }
        #[allow(unreachable_code)]
        let off = offset as i16;
        while targets != 0 {
            let to = pop_lsb(&mut targets);
            let from = (to as i16 - off) as u16;
            let base = from | ((to as u16) << 6);
            for r in 1..=4u16 {
                unsafe { self.push_unchecked(Move(base | (r << 12))) };
            }
        }
    }

    #[inline(always)]
    fn push_one(&mut self, mv: Move) {
        unsafe { self.push_unchecked(mv) };
    }
}

/// Counting sink for `perft depth==1` and `count_legal_moves()` —
// `count+=popcount` without `pop_lsb` (the `geomean 1.23× vs cozy` win,
// `BENCH.md: caveat 6`).
#[derive(Default, Debug, Clone, Copy)]
pub struct MoveCounter {
    pub count: u32,
}

impl MoveCounter {
    #[inline]
    pub fn new() -> Self {
        Self { count: 0 }
    }
}

impl MoveSink for MoveCounter {
    #[cfg(feature="exp-pawn-batch-count")]
    #[inline(always)]
    fn push_pawn_batch(&mut self,single:u64,double:u64,left:u64,right:u64,promo:u64,_step:i8,_left_off:i8,_right_off:i8){
        #[cfg(feature="exp-pawn-count-union")]
        {
            debug_assert_eq!(single&double,0);
            debug_assert_eq!((single|double)&(left|right),0);
            let targets=single|double|left;
            self.count+=popcount(targets)+popcount(right);
            let p=targets&promo;let q=right&promo;
            #[cfg(feature="exp-pawn-count-promo-gate")]
            if p|q==0{return;}
            self.count+=3*(popcount(p)+popcount(q));
        }
        #[cfg(not(feature="exp-pawn-count-union"))]
        {
            self.count+=popcount(single)+popcount(double)+popcount(left)+popcount(right);
            let p=single&promo;let q=left&promo;let r=right&promo;
            #[cfg(feature="exp-pawn-count-promo-gate")]
            if p|q|r==0{return;}
            self.count+=3*(popcount(p)+popcount(q)+popcount(r));
        }
    }

    #[inline]
    fn push_targets(&mut self, _from: u8, targets: u64) {
        self.count += popcount(targets);
    }

    #[inline]
    fn push_pawn_targets_offset(&mut self, targets: u64, _offset: i8) {
        self.count += popcount(targets);
    }

    #[inline]
    fn push_pawn_promotions_offset(&mut self, targets: u64, _offset: i8) {
        self.count += popcount(targets) * 4;
    }

    #[inline]
    fn push_one(&mut self, _mv: Move) {
        self.count += 1;
    }
}

/// Visitor sink: processes generated moves **without materialising `Move`
/// values** (Gigantua's visitor pattern — "make/unmake and a movelist is not
/// needed and 2× slower"; D1, studied clean-room, MIT-clean per D5).
///
/// Whole bitboards reach the visitor so a counting visitor pays only
/// `popcount` — no `pop_lsb`, no `Move::new`, no stack buffer writes.
/// Shares the exact generator body with [`MoveSink`] via
/// [`VisitorAdapter`] (the monomorphiser duplicates the code per sink,
/// same effect as macro-sharing, `LTO=fat` mitigates bloat).
pub trait MoveVisitor {
    /// Visit all `targets` from `from` (one square → bitboard of destinations).
    fn visit_targets(&mut self, from: u8, targets: u64);
    /// Bulk-pawn push: `targets` are destination squares, `offset = to - from`
    /// (white +8/−8 black, captures ±7/±9, double push ±16). One move per target.
    fn visit_pawn_offset(&mut self, targets: u64, offset: i8);
    /// Bulk-pawn promotion: each target yields 4 moves (N,B,R,Q) with same offset.
    fn visit_promotion_offset(&mut self, targets: u64, offset: i8);
    /// Visit a single fully-formed move (king, castling, en-passant, pinned pawn).
    fn visit_one(&mut self, mv: Move);
}

/// Forwards [`MoveSink`] calls into any [`MoveVisitor`] — this is how
/// `Board::generate_visitor` shares the `generate_moves_into` body
/// (including `compute_pinned_split` and bulk pawn shifts) verbatim.
pub struct VisitorAdapter<V: MoveVisitor>(pub V);

impl<V: MoveVisitor> VisitorAdapter<V> {
    #[inline]
    pub fn new(visitor: V) -> Self {
        Self(visitor)
    }
}

impl<V: MoveVisitor> MoveSink for VisitorAdapter<V> {
    #[inline]
    fn push_targets(&mut self, from: u8, targets: u64) {
        self.0.visit_targets(from, targets);
    }
    #[inline]
    fn push_pawn_targets_offset(&mut self, targets: u64, offset: i8) {
        self.0.visit_pawn_offset(targets, offset);
    }
    #[inline]
    fn push_pawn_promotions_offset(&mut self, targets: u64, offset: i8) {
        self.0.visit_promotion_offset(targets, offset);
    }
    #[inline]
    fn push_one(&mut self, mv: Move) {
        self.0.visit_one(mv);
    }
}

/// Forwarding impl so `&mut S` (the generator's sink parameter shape) is
/// itself a `MoveSink` — lets callers pass `&mut adapter` without an extra
/// deref layer (also handy for `&mut MoveList` style plumbing).
impl<T: MoveSink + ?Sized> MoveSink for &mut T {
    #[inline]
    fn push_targets(&mut self, from: u8, targets: u64) {
        (**self).push_targets(from, targets);
    }
    #[inline]
    fn push_pawn_targets_offset(&mut self, targets: u64, offset: i8) {
        (**self).push_pawn_targets_offset(targets, offset);
    }
    #[inline]
    fn push_pawn_promotions_offset(&mut self, targets: u64, offset: i8) {
        (**self).push_pawn_promotions_offset(targets, offset);
    }
    #[inline]
    fn push_one(&mut self, mv: Move) {
        (**self).push_one(mv);
    }
}

/// Leaf-counting visitor for `perft depth==1` / `count_legal_moves` —
/// `count += popcount` **without `Move` materialisation or `pop_lsb`**
/// (goes one step further than [`MoveCounter`], which is already
/// `popcount`-only but pays the `MoveSink` indirection; D1).
#[derive(Default, Debug, Clone, Copy)]
pub struct CountingVisitor {
    pub count: u32,
}

impl CountingVisitor {
    #[inline]
    pub fn new() -> Self {
        Self { count: 0 }
    }
}

impl MoveVisitor for CountingVisitor {
    #[inline]
    fn visit_targets(&mut self, _from: u8, targets: u64) {
        self.count += popcount(targets);
    }

    #[inline]
    fn visit_pawn_offset(&mut self, targets: u64, _offset: i8) {
        self.count += popcount(targets);
    }

    #[inline]
    fn visit_promotion_offset(&mut self, targets: u64, _offset: i8) {
        self.count += popcount(targets) * 4;
    }

    #[inline]
    fn visit_one(&mut self, _mv: Move) {
        self.count += 1;
    }
}

/// Forwarding impl so `&mut V` is itself a `MoveVisitor` — mirrors the
/// `&mut T: MoveSink` impl above and lets `generate_visitor(&self, visitor:
/// &mut V)` wrap the borrowed visitor in an adapter.
impl<V: MoveVisitor + ?Sized> MoveVisitor for &mut V {
    #[inline]
    fn visit_targets(&mut self, from: u8, targets: u64) {
        (**self).visit_targets(from, targets);
    }
    #[inline]
    fn visit_pawn_offset(&mut self, targets: u64, offset: i8) {
        (**self).visit_pawn_offset(targets, offset);
    }
    #[inline]
    fn visit_promotion_offset(&mut self, targets: u64, offset: i8) {
        (**self).visit_promotion_offset(targets, offset);
    }
    #[inline]
    fn visit_one(&mut self, mv: Move) {
        (**self).visit_one(mv);
    }
}

/// `MoveVisitor` for `MoveList`: materialises every move (delegates to the
/// [`MoveSink`] impl) — lets visitor-generic callers collect when needed.
impl MoveVisitor for MoveList {
    #[inline]
    fn visit_targets(&mut self, from: u8, targets: u64) {
        MoveSink::push_targets(self, from, targets);
    }
    #[inline]
    fn visit_pawn_offset(&mut self, targets: u64, offset: i8) {
        MoveSink::push_pawn_targets_offset(self, targets, offset);
    }
    #[inline]
    fn visit_promotion_offset(&mut self, targets: u64, offset: i8) {
        MoveSink::push_pawn_promotions_offset(self, targets, offset);
    }
    #[inline]
    fn visit_one(&mut self, mv: Move) {
        MoveSink::push_one(self, mv);
    }
}

/// `MoveVisitor` for `MoveCounter`: `count += popcount` (parity with its
/// [`MoveSink`] impl — baseline for the visitor leaf benchmark).
impl MoveVisitor for MoveCounter {
    #[inline]
    fn visit_targets(&mut self, _from: u8, targets: u64) {
        self.count += popcount(targets);
    }
    #[inline]
    fn visit_pawn_offset(&mut self, targets: u64, _offset: i8) {
        self.count += popcount(targets);
    }
    #[inline]
    fn visit_promotion_offset(&mut self, targets: u64, _offset: i8) {
        self.count += popcount(targets) * 4;
    }
    #[inline]
    fn visit_one(&mut self, _mv: Move) {
        self.count += 1;
    }
}

/// Computes `pinned_hv` / `pinned_diag` (ultrachess `compute_pinned_split`).
///
/// Returns `(pinned_hv, pinned_diag)`. Uses `their_occ` (enemy occupancy)
/// for sniper ray to match `ultrachess` `bishop_attacks(king, their_pieces)`
/// — fewer snipers than `occ=0` (all diagonals) and matches the `their_pieces`
/// blocking semantics. Callers use `LINE[ksq][from]` for pinned-slider masking.
#[inline(always)]
pub fn compute_pinned_split(
    ksq: u8,
    occ: u64,
    their_bq: u64,
    their_rq: u64,
    own_occ: u64,
    their_occ: u64,
) -> (u64, u64) {
    use crate::bitboard::BETWEEN;
    use crate::attacks;

    #[cfg(feature = "exp-pin-rays")]
    {
        let (_,hv,diag)=geometry(ksq,occ,their_bq,their_rq,own_occ);
        let _=their_occ;
        return (hv,diag);
    }
    #[allow(unreachable_code)]
    let mut pinned_diag = 0u64;
    let mut pinned_hv = 0u64;

    // Diagonal snipers — enemy occupancy blocks rays (like ultrachess).
    let mut diag_snipers = attacks::bishop_attacks(ksq, their_occ) & their_bq;
    while diag_snipers != 0 {
        let sniper = pop_lsb(&mut diag_snipers);
        let between = BETWEEN[ksq as usize][sniper as usize] & occ;
        if popcount(between) == 1 && between & own_occ != 0 {
            let pinned_sq = lsb(between);
            pinned_diag |= bit(pinned_sq);
        }
    }

    // Orthogonal snipers — enemy occupancy blocks rays.
    let mut orth_snipers = attacks::rook_attacks(ksq, their_occ) & their_rq;
    while orth_snipers != 0 {
        let sniper = pop_lsb(&mut orth_snipers);
        let between = BETWEEN[ksq as usize][sniper as usize] & occ;
        if popcount(between) == 1 && between & own_occ != 0 {
            let pinned_sq = lsb(between);
            pinned_hv |= bit(pinned_sq);
        }
    }

    (pinned_hv, pinned_diag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn movelist_push_targets_roundtrip() {
        let mut list = MoveList::new();
        list.push_targets(10, (1u64 << 20) | (1u64 << 21));
        assert_eq!(list.len(), 2);
        assert_eq!(list.as_slice()[0].from().0, 10);
        assert_eq!(list.as_slice()[1].from().0, 10);
    }

    #[test]
    fn movecounter_popcount() {
        let mut c = MoveCounter::new();
        c.push_targets(0, 0b1011);
        assert_eq!(c.count, 3);
        c.push_pawn_promotions_offset(0b11, 8);
        assert_eq!(c.count, 3 + 8);
    }

    #[test]
    fn pinned_split_no_pinned_startpos() {
        // Startpos has no pinned pieces.
        let ksq = 4u8; // e1
        let occ = 0xFFFF_0000_0000_FFFFu64;
        let their_bq = 0x2C00_0000_0000_0000u64;
        let their_rq = 0x8100_0000_0000_0081u64;
        let own = 0x0000_0000_0000_FFFFu64;
        let their_occ = 0xFFFF_0000_0000_0000u64;
        let (hv, diag) = compute_pinned_split(ksq, occ, their_bq, their_rq, own, their_occ);
        assert_eq!(hv, 0);
        assert_eq!(diag, 0);
    }
}


/// Independently implemented empty-ray scan: a slider checks with zero
/// intervening blockers, and pins with exactly one intervening own piece.
#[cfg(any(feature="exp-pin-rays",feature="exp-fused-geometry"))]
#[inline(always)]
pub(crate) fn geometry(ksq:u8,occ:u64,bq:u64,rq:u64,own:u64)->(u64,u64,u64){
    #[cfg(feature="exp-geometry-union")]
    {
        let diagonal=crate::bitboard::EMPTY_BISHOP_RAYS[ksq as usize]&bq;
        let orthogonal=crate::bitboard::EMPTY_ROOK_RAYS[ksq as usize]&rq;
        let mut candidates=diagonal|orthogonal;
        let mut check=0;let mut pins=0;let mut hv=0;
        while candidates!=0{
            let sniper=pop_lsb(&mut candidates);let b=bit(sniper);
            let between=crate::bitboard::between_for_geometry(ksq as usize,sniper as usize)&occ;
            if between==0{check|=b;}
            else if between&own!=0&&between&(between-1)==0{
                pins|=between;
                if orthogonal&b!=0{hv|=between;}
            }
        }
        return (check,hv,pins&!hv);
    }
    #[allow(unreachable_code)]
    let mut check=0;let mut hv=0;let mut diag=0;
    let mut a=crate::bitboard::EMPTY_BISHOP_RAYS[ksq as usize]&bq;
    while a!=0{
        let sniper=pop_lsb(&mut a);
        let between=crate::bitboard::between_for_geometry(ksq as usize,sniper as usize)&occ;
        if between==0 {check|=bit(sniper);}
        else if between&own!=0 && between&(between-1)==0 {diag|=between;}
    }
    let mut a=crate::bitboard::EMPTY_ROOK_RAYS[ksq as usize]&rq;
    while a!=0{
        let sniper=pop_lsb(&mut a);
        let between=crate::bitboard::between_for_geometry(ksq as usize,sniper as usize)&occ;
        if between==0 {check|=bit(sniper);}
        else if between&own!=0 && between&(between-1)==0 {hv|=between;}
    }
    (check,hv,diag)
}


#[cfg(all(test,feature="exp-pair-move-store"))]
mod pair_store_tests{
    use super::*;
    #[test]
    fn pair_emission_preserves_order_and_existing_prefix(){
        let mut seed=0xafd524d183b34217u64;
        for n in 0..8192{
            seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;
            let targets=match n%5{0=>0,1=>1u64<<(n%64),2=>u64::MAX,_=>seed};
            let from=(n%64) as u8;
            let mut expected=MoveList::new();
            let mut actual=arrayvec::ArrayVec::<Move,MAX_MOVES>::new();
            for _ in 0..n%7{expected.push_one(Move::NULL);actual.push_one(Move::NULL);}
            expected.push_targets(from,targets);actual.push_targets(from,targets);
            assert_eq!(actual.as_slice(),expected.as_slice());
            for offset in [-16i8,-9,-8,-7,7,8,9,16]{
                let valid=if offset<0{targets>>(offset.unsigned_abs())}else{targets<<(offset as u32)};
                let mut e=MoveList::new();let mut a=arrayvec::ArrayVec::<Move,MAX_MOVES>::new();
                e.push_pawn_targets_offset(valid,offset);a.push_pawn_targets_offset(valid,offset);
                assert_eq!(a.as_slice(),e.as_slice());
            }
        }
    }
    #[test]
    fn pair_emission_exact_capacity(){
        let mut out=arrayvec::ArrayVec::<Move,MAX_MOVES>::new();
        for _ in 0..MAX_MOVES-64{out.push(Move::NULL);}
        out.push_targets(7,u64::MAX);
        assert_eq!(out.len(),MAX_MOVES);
        for (i,m) in out[MAX_MOVES-64..].iter().enumerate(){
            assert_eq!(*m,Move(7|((i as u16)<<6)));
        }
    }
    #[test]
    #[should_panic]
    fn pair_emission_over_capacity_rejected(){
        let mut out=arrayvec::ArrayVec::<Move,MAX_MOVES>::new();
        for _ in 0..MAX_MOVES-1{out.push(Move::NULL);}
        out.push_targets(7,3);
    }
}
