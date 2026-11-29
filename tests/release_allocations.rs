// SPDX-License-Identifier: MIT
//! Allocation regression gate for warmed core operations (not string/batch APIs).
use gigachess::{fen::parse_fen, Board};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    hint::black_box,
};

struct Counting;
thread_local! { static COUNT: Cell<Option<usize>> = const { Cell::new(None) }; }
fn record() {
    let _ = COUNT.try_with(|c| {
        if let Some(n) = c.get() {
            c.set(Some(n + 1));
        }
    });
}
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        record();
        unsafe { System.alloc(l) }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        record();
        unsafe { System.alloc_zeroed(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        record();
        unsafe { System.realloc(p, l, n) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[test]
fn warmed_core_has_no_heap_allocations() {
    for start in [
        Board::startpos(),
        parse_fen("4k3/P7/8/3pP3/8/8/8/4K3 w - d6 17 42").unwrap(),
        parse_fen("r1k2r2/8/8/8/8/8/8/R1K2R2 w AFaf - 2 20").unwrap(),
    ] {
        black_box(start.perft(2));
        let moves = start.legal_moves();
        COUNT.with(|c| c.set(Some(0)));
        for _ in 0..100 {
            black_box(start.legal_moves());
            black_box(start.count_legal_moves());
            black_box(start.perft(2));
            for &m in &moves {
                let mut b = start;
                let u = b.make_move_unchecked(m);
                black_box(b);
                b.unmake_move(m, u);
                black_box(b);
            }
        }
        let n = COUNT.with(|c| c.replace(None).unwrap());
        assert_eq!(n, 0, "warmed core allocation");
    }
}
