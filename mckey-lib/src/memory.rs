//! Process-wide heap tracking via a wrapping global allocator.
//!
//! Install in the binary crate:
//!
//! ```ignore
//! #[global_allocator]
//! static GLOBAL: mckey_lib::TrackingAllocator = mckey_lib::TrackingAllocator;
//! ```
//!
//! Without that, counters stay at zero and [`crate::measure`] reports `0` MB.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Live bytes currently held by the allocator (sum of outstanding `alloc` sizes).
static CURRENT: AtomicUsize = AtomicUsize::new(0);
/// High-water mark of [`CURRENT`] since the last reset.
static PEAK: AtomicUsize = AtomicUsize::new(0);

/// System allocator wrapper that tracks live and peak heap usage.
///
/// Must be installed once with `#[global_allocator]` in the final binary.
pub struct TrackingAllocator;

impl TrackingAllocator {
    /// Bytes currently allocated and not yet freed.
    pub fn current_bytes() -> usize {
        CURRENT.load(Ordering::Relaxed)
    }

    /// Peak live bytes since the last [`reset_peak`].
    pub fn peak_bytes() -> usize {
        PEAK.load(Ordering::Relaxed)
    }

    /// Sets the peak watermark to the current live total.
    ///
    /// Call immediately before the work you want to measure so subsequent
    /// peak growth reflects only that window.
    pub fn reset_peak() {
        PEAK.store(CURRENT.load(Ordering::Relaxed), Ordering::Relaxed);
    }
}

#[inline]
fn record_alloc(size: usize) {
    let prev = CURRENT.fetch_add(size, Ordering::Relaxed);
    let now = prev + size;
    let mut peak = PEAK.load(Ordering::Relaxed);
    while now > peak {
        match PEAK.compare_exchange_weak(peak, now, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => break,
            Err(observed) => peak = observed,
        }
    }
}

#[inline]
fn record_dealloc(size: usize) {
    CURRENT.fetch_sub(size, Ordering::Relaxed);
}

// SAFETY: all operations forward to `System` and only adjust atomics on success.
unsafe impl GlobalAlloc for TrackingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            record_alloc(layout.size());
        }
        ptr
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc_zeroed(layout) };
        if !ptr.is_null() {
            record_alloc(layout.size());
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
        record_dealloc(layout.size());
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let old_size = layout.size();
        let new_ptr = unsafe { System.realloc(ptr, layout, new_size) };
        if new_ptr.is_null() {
            return new_ptr;
        }
        if new_size > old_size {
            record_alloc(new_size - old_size);
        } else if new_size < old_size {
            record_dealloc(old_size - new_size);
        }
        new_ptr
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::alloc::{GlobalAlloc, Layout};

    #[test]
    fn peak_tracks_live_allocations() {
        let alloc = TrackingAllocator;
        let layout = Layout::from_size_align(1024, 8).unwrap();

        let before = TrackingAllocator::current_bytes();
        TrackingAllocator::reset_peak();

        let ptr = unsafe { alloc.alloc(layout) };
        assert!(!ptr.is_null());

        assert_eq!(
            TrackingAllocator::current_bytes(),
            before + 1024,
            "current should grow by allocation size"
        );
        assert!(
            TrackingAllocator::peak_bytes() >= before + 1024,
            "peak should include the new allocation"
        );

        unsafe { alloc.dealloc(ptr, layout) };
        assert_eq!(
            TrackingAllocator::current_bytes(),
            before,
            "current should return after free"
        );
        assert!(
            TrackingAllocator::peak_bytes() >= before + 1024,
            "peak should keep the high-water mark after free"
        );
    }
}
