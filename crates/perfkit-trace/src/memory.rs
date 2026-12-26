// SPDX-License-Identifier: MIT OR Apache-2.0
//! Zero-recursion `#![no_std]` memory tracker and pool snapshot model (`09-MEM`).
//!
//! Mirrors `PS5_PayloadSDK`'s `diagnostics::memory_info` (direct + flexible pools
//! read independently; `direct.total_bytes == None` on Payload) and `heap::stats`
//! while tracking per-owner categories and parent IDs for suballocations without
//! ever allocating or recursing into the global allocator.

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Lifecycle phase at which a memory snapshot was captured.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SnapshotPhase {
    Load = 0,
    Stabilized = 1,
    PostUnload = 2,
    PostFence = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirectPoolSnapshot {
    /// `None` in a PS5 Payload where the kernel provides no direct-memory total.
    pub total_bytes: Option<u64>,
    pub free_bytes: u64,
    pub largest_free_bytes: u64,
    pub free_ranges: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlexiblePoolSnapshot {
    pub configured_bytes: u64,
    pub available_bytes: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeapPoolSnapshot {
    pub mapped_bytes: u64,
    pub in_use_bytes: u64,
    pub peak_bytes: u64,
    pub segments: u32,
    pub arenas: u32,
    pub libc_fallbacks: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnerStats {
    pub owner_id: u16,
    /// `None` for top-level pools/allocations; `Some(parent)` for suballocations inside `parent`.
    pub parent_id: Option<u16>,
    pub reserved_bytes: u64,
    pub live_bytes: u64,
    pub peak_bytes: u64,
    pub allocs: u64,
    pub frees: u64,
}

struct AtomicOwnerSlot {
    active: AtomicBool,
    parent_encoded: AtomicU64, // u64::MAX means None, else parent_id
    reserved: AtomicU64,
    live: AtomicU64,
    peak: AtomicU64,
    allocs: AtomicU64,
    frees: AtomicU64,
}

impl AtomicOwnerSlot {
    const fn new() -> Self {
        Self {
            active: AtomicBool::new(false),
            parent_encoded: AtomicU64::new(u64::MAX),
            reserved: AtomicU64::new(0),
            live: AtomicU64::new(0),
            peak: AtomicU64::new(0),
            allocs: AtomicU64::new(0),
            frees: AtomicU64::new(0),
        }
    }
}

#[inline]
fn atomic_saturating_sub(target: &AtomicU64, delta: u64) {
    let mut cur = target.load(Ordering::Relaxed);
    loop {
        let next = cur.saturating_sub(delta);
        match target.compare_exchange_weak(cur, next, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => break,
            Err(actual) => cur = actual,
        }
    }
}

/// Fixed-capacity `#![no_std]` memory tracker with re-entrancy protection.
pub struct MemoryTracker<const MAX_OWNERS: usize = 32> {
    in_hook: AtomicBool,
    reentrancy_skips: AtomicU64,
    owners: [AtomicOwnerSlot; MAX_OWNERS],
}

impl<const MAX_OWNERS: usize> MemoryTracker<MAX_OWNERS> {
    pub const fn new() -> Self {
        Self {
            in_hook: AtomicBool::new(false),
            reentrancy_skips: AtomicU64::new(0),
            owners: [const { AtomicOwnerSlot::new() }; MAX_OWNERS],
        }
    }

    pub fn register_owner(&self, owner_id: u16, parent_id: Option<u16>) -> bool {
        let Some(slot) = self.owners.get(usize::from(owner_id)) else {
            return false;
        };
        let enc = parent_id.map(u64::from).unwrap_or(u64::MAX);
        slot.parent_encoded.store(enc, Ordering::Release);
        slot.active.store(true, Ordering::Release);
        true
    }

    /// Guarded hook helper preventing allocator recursion.
    #[inline]
    pub fn with_no_recursion(&self, op: impl FnOnce()) -> bool {
        if self
            .in_hook
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            self.reentrancy_skips.fetch_add(1, Ordering::Relaxed);
            return false;
        }
        op();
        self.in_hook.store(false, Ordering::Release);
        true
    }

    pub fn reentrancy_skips(&self) -> u64 {
        self.reentrancy_skips.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn record_reserve(&self, owner_id: u16, bytes: u64) {
        let _ = self.with_no_recursion(|| {
            if let Some(slot) = self.owners.get(usize::from(owner_id)) {
                slot.active.store(true, Ordering::Relaxed);
                slot.reserved.fetch_add(bytes, Ordering::Relaxed);
            }
        });
    }

    #[inline]
    pub fn record_release_reserve(&self, owner_id: u16, bytes: u64) {
        let _ = self.with_no_recursion(|| {
            if let Some(slot) = self.owners.get(usize::from(owner_id)) {
                atomic_saturating_sub(&slot.reserved, bytes);
            }
        });
    }

    #[inline]
    pub fn record_alloc(&self, owner_id: u16, bytes: u64) {
        let _ = self.with_no_recursion(|| {
            if let Some(slot) = self.owners.get(usize::from(owner_id)) {
                slot.active.store(true, Ordering::Relaxed);
                let now = slot.live.fetch_add(bytes, Ordering::Relaxed) + bytes;
                slot.peak.fetch_max(now, Ordering::Relaxed);
                slot.allocs.fetch_add(1, Ordering::Relaxed);
            }
        });
    }

    #[inline]
    pub fn record_free(&self, owner_id: u16, bytes: u64) {
        let _ = self.with_no_recursion(|| {
            if let Some(slot) = self.owners.get(usize::from(owner_id)) {
                atomic_saturating_sub(&slot.live, bytes);
                slot.frees.fetch_add(1, Ordering::Relaxed);
            }
        });
    }

    pub fn snapshot_owners(&self, out: &mut [OwnerStats]) -> usize {
        let mut written = 0usize;
        for (idx, slot) in self.owners.iter().enumerate() {
            if written >= out.len() {
                break;
            }
            if !slot.active.load(Ordering::Acquire) {
                continue;
            }
            let enc = slot.parent_encoded.load(Ordering::Acquire);
            let parent_id = if enc == u64::MAX {
                None
            } else {
                u16::try_from(enc).ok()
            };
            out[written] = OwnerStats {
                owner_id: idx as u16,
                parent_id,
                reserved_bytes: slot.reserved.load(Ordering::Relaxed),
                live_bytes: slot.live.load(Ordering::Relaxed),
                peak_bytes: slot.peak.load(Ordering::Relaxed),
                allocs: slot.allocs.load(Ordering::Relaxed),
                frees: slot.frees.load(Ordering::Relaxed),
            };
            written += 1;
        }
        written
    }
}

impl<const MAX_OWNERS: usize> Default for MemoryTracker<MAX_OWNERS> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_parent_child_suballocations_and_blocks_reentrancy() {
        let tracker: MemoryTracker<8> = MemoryTracker::new();
        assert!(tracker.register_owner(0, None)); // gpu_arena
        assert!(tracker.register_owner(1, Some(0))); // meshes suballocation inside gpu_arena

        tracker.record_reserve(0, 64 << 20);
        tracker.record_alloc(1, 12 << 20);
        tracker.record_free(1, 2 << 20);

        // Simulate nested allocator re-entrancy: inner hook must be skipped cleanly.
        let entered = tracker.with_no_recursion(|| {
            tracker.record_alloc(1, 999);
        });
        assert!(entered);
        assert_eq!(tracker.reentrancy_skips(), 1);

        let mut out = [OwnerStats::default(); 4];
        let n = tracker.snapshot_owners(&mut out);
        assert_eq!(n, 2);
        assert_eq!(out[0].reserved_bytes, 64 << 20);
        assert_eq!(out[1].parent_id, Some(0));
        assert_eq!(out[1].live_bytes, 10 << 20);
        assert_eq!(out[1].peak_bytes, 12 << 20);
    }
}
