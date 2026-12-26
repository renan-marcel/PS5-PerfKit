// SPDX-License-Identifier: MIT OR Apache-2.0
//! Optional C11 / C++20 ABI exports for PS5-PerfKit.
//!
//! When built with `--no-default-features` (i.e. `c-abi` disabled), no
//! `perfkit_*` C symbols are emitted.

#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(all(not(feature = "std"), not(test), feature = "panic-handler"))]
#[panic_handler]
fn perfkit_ffi_panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

pub use perfkit_core;

#[cfg(feature = "c-abi")]
mod exports {
    use perfkit_core::{
        ABI_VERSION, InstrumentationMode, LightCollector, PlatformCapabilities, RuntimeTarget,
        ScopeEvent, StatusCode,
    };

    const GLOBAL_EVENTS: usize = 256;
    const GLOBAL_COUNTERS: usize = 32;

    static GLOBAL: LightCollector<GLOBAL_EVENTS, GLOBAL_COUNTERS> =
        LightCollector::new(InstrumentationMode::Off);

    #[unsafe(no_mangle)]
    pub extern "C" fn perfkit_abi_version() -> u32 {
        ABI_VERSION
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn perfkit_compile_mode() -> u32 {
        perfkit_core::COMPILE_TIME_MODE as u32
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn perfkit_set_mode(mode: u32) -> i32 {
        let Some(parsed) = InstrumentationMode::from_u32(mode) else {
            return StatusCode::InvalidArgument as i32;
        };
        if perfkit_core::is_compiled_out() && parsed != InstrumentationMode::Off {
            return StatusCode::Disabled as i32;
        }
        GLOBAL.set_mode(parsed);
        StatusCode::Ok as i32
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn perfkit_get_mode() -> u32 {
        GLOBAL.mode() as u32
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn perfkit_record_scope(
        scope_id: u32,
        start_ns: u64,
        end_ns: u64,
        thread_id: u32,
    ) -> i32 {
        if GLOBAL.mode() == InstrumentationMode::Off {
            return StatusCode::Disabled as i32;
        }
        if GLOBAL.record_scope(scope_id, start_ns, end_ns, thread_id) {
            StatusCode::Ok as i32
        } else {
            StatusCode::BufferFull as i32
        }
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn perfkit_scope_begin(_scope_id: u32, _thread_id: u32, now_ns: u64) -> u64 {
        now_ns
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn perfkit_scope_end(
        scope_id: u32,
        thread_id: u32,
        start_ns: u64,
        end_ns: u64,
    ) -> i32 {
        perfkit_record_scope(scope_id, start_ns, end_ns, thread_id)
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn perfkit_add_counter(counter_id: u32, delta: u64) -> i32 {
        if GLOBAL.mode() == InstrumentationMode::Off {
            return StatusCode::Disabled as i32;
        }
        if GLOBAL.add_counter(counter_id as usize, delta) {
            StatusCode::Ok as i32
        } else {
            StatusCode::InvalidArgument as i32
        }
    }

    /// Read a counter into `out_value`.
    ///
    /// # Safety
    /// `out_value` must be either null (rejected with `InvalidArgument`) or a valid aligned pointer.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn perfkit_get_counter(counter_id: u32, out_value: *mut u64) -> i32 {
        if out_value.is_null() {
            return StatusCode::InvalidArgument as i32;
        }
        let Some(val) = GLOBAL.counter_value(counter_id as usize) else {
            return StatusCode::InvalidArgument as i32;
        };
        // SAFETY: Caller passed a non-null writable pointer.
        unsafe { *out_value = val };
        StatusCode::Ok as i32
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn perfkit_dropped_events() -> u64 {
        GLOBAL.dropped_events()
    }

    /// Drain recorded scope events into `out_buf` (up to `capacity` entries).
    ///
    /// # Safety
    /// If `capacity > 0`, `out_buf` must point to writable memory for `capacity` `ScopeEvent`s.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn perfkit_drain_scopes(
        out_buf: *mut ScopeEvent,
        capacity: usize,
        out_written: *mut usize,
    ) -> i32 {
        if out_written.is_null() || (capacity > 0 && out_buf.is_null()) {
            return StatusCode::InvalidArgument as i32;
        }
        let slice = if capacity == 0 {
            &mut [][..]
        } else {
            // SAFETY: Caller guarantees `out_buf` is valid for `capacity` elements.
            unsafe { core::slice::from_raw_parts_mut(out_buf, capacity) }
        };
        let n = GLOBAL.drain_scopes(slice);
        // SAFETY: `out_written` is checked non-null above.
        unsafe { *out_written = n };
        StatusCode::Ok as i32
    }

    /// Query static capability descriptor for the current target class.
    ///
    /// # Safety
    /// `out_caps` must be either null (rejected) or a valid pointer to `PlatformCapabilities`.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn perfkit_query_capabilities(
        target: u32,
        out_caps: *mut PlatformCapabilities,
    ) -> i32 {
        if out_caps.is_null() {
            return StatusCode::InvalidArgument as i32;
        }
        let Some(target) = RuntimeTarget::from_u32(target) else {
            return StatusCode::InvalidArgument as i32;
        };
        let caps = PlatformCapabilities::new(target, 0, GLOBAL_COUNTERS as u32);
        // SAFETY: `out_caps` is checked non-null above.
        unsafe { *out_caps = caps };
        StatusCode::Ok as i32
    }
}

#[cfg(all(test, feature = "c-abi"))]
mod tests {
    use perfkit_core::{ABI_VERSION, InstrumentationMode, ScopeEvent, StatusCode};

    unsafe extern "C" {
        fn perfkit_abi_version() -> u32;
        fn perfkit_set_mode(mode: u32) -> i32;
        fn perfkit_get_mode() -> u32;
        fn perfkit_record_scope(scope_id: u32, start_ns: u64, end_ns: u64, thread_id: u32) -> i32;
        fn perfkit_drain_scopes(
            out_buf: *mut ScopeEvent,
            capacity: usize,
            out_written: *mut usize,
        ) -> i32;
        fn perfkit_get_counter(counter_id: u32, out_value: *mut u64) -> i32;
    }

    #[test]
    fn c_abi_roundtrip_and_negative_checks() {
        unsafe {
            assert_eq!(perfkit_abi_version(), ABI_VERSION);
            assert_eq!(perfkit_set_mode(99), StatusCode::InvalidArgument as i32);
            assert_eq!(
                perfkit_set_mode(InstrumentationMode::Light as u32),
                StatusCode::Ok as i32
            );
            assert_eq!(perfkit_get_mode(), InstrumentationMode::Light as u32);
            assert_eq!(
                perfkit_record_scope(42, 1000, 2500, 3),
                StatusCode::Ok as i32
            );

            let mut out = [ScopeEvent::EMPTY; 4];
            let mut written = 0usize;
            assert_eq!(
                perfkit_drain_scopes(out.as_mut_ptr(), out.len(), &mut written),
                StatusCode::Ok as i32
            );
            assert_eq!(written, 1);
            assert_eq!(out[0].scope_id, 42);
            assert_eq!(out[0].duration_ns(), Some(1500));

            // Null pointer rejection.
            assert_eq!(
                perfkit_get_counter(0, core::ptr::null_mut()),
                StatusCode::InvalidArgument as i32
            );
            assert_eq!(
                perfkit_set_mode(InstrumentationMode::Off as u32),
                StatusCode::Ok as i32
            );
        }
    }
}
