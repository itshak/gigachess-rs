//! Standalone experiment. Copy into examples/ on each revision.
use gigachess::database::MoveStats;
use std::{alloc::{GlobalAlloc, Layout, System}, collections::HashMap, sync::atomic::{AtomicUsize, Ordering}};

struct Accounting;
static LIVE: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Accounting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: Forward the allocator's original layout without modification.
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() { LIVE.fetch_add(layout.size(), Ordering::Relaxed); }
        ptr
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        // SAFETY: Forward the same pointer and layout received at deallocation.
        unsafe { System.dealloc(ptr, layout) }
    }
}
#[global_allocator]
static ALLOCATOR: Accounting = Accounting;

fn main() {
    for n in [17_728,1_000_000] {
        let before = LIVE.load(Ordering::Relaxed);
        let mut m = HashMap::with_capacity(n);
        for i in 0..n {
            m.insert(i as u64, MoveStats::default());
        }
        let live = LIVE.load(Ordering::Relaxed) - before;
        println!("entries={n} capacity={} size={} live_bytes={live}",m.capacity(),std::mem::size_of::<MoveStats>());
        std::hint::black_box(&m);
    }
}
