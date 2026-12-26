/* SPDX-License-Identifier: MIT OR Apache-2.0 */
#ifndef PERFKIT_H
#define PERFKIT_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define PERFKIT_ABI_VERSION 1u
#define PERFKIT_UNAVAILABLE_U64 UINT64_MAX

typedef enum perfkit_mode {
    PERFKIT_MODE_OFF = 0,
    PERFKIT_MODE_LIGHT = 1,
    PERFKIT_MODE_FULL = 2
} perfkit_mode_t;

typedef enum perfkit_target {
    PERFKIT_TARGET_UNKNOWN = 0,
    PERFKIT_TARGET_HOST_PC = 1,
    PERFKIT_TARGET_PS5_PAYLOAD = 2,
    PERFKIT_TARGET_PS5_TITLE = 3
} perfkit_target_t;

typedef enum perfkit_status {
    PERFKIT_OK = 0,
    PERFKIT_ERR_INVALID_ARGUMENT = -1,
    PERFKIT_ERR_UNSUPPORTED = -2,
    PERFKIT_ERR_BUFFER_FULL = -3,
    PERFKIT_ERR_DISABLED = -4,
    PERFKIT_ERR_ABI_MISMATCH = -5
} perfkit_status_t;

typedef struct perfkit_platform_capabilities {
    uint32_t abi_version;
    uint32_t target;
    uint32_t flags;
    uint32_t max_counters;
} perfkit_platform_capabilities_t;

typedef struct perfkit_scope_event {
    uint32_t scope_id;
    uint32_t thread_id;
    uint64_t start_ns;
    uint64_t end_ns;
    uint32_t flags;
    uint32_t reserved;
} perfkit_scope_event_t;

typedef struct perfkit_counter_slot {
    uint32_t counter_id;
    uint32_t kind;
    uint64_t value;
    uint64_t samples;
} perfkit_counter_slot_t;

typedef struct perfkit_metric_sample {
    uint32_t metric_id;
    uint32_t available;
    uint64_t value;
    uint64_t timestamp_ns;
    uint64_t frame_index;
} perfkit_metric_sample_t;

#if defined(__cplusplus)
static_assert(sizeof(perfkit_platform_capabilities_t) == 16, "PlatformCapabilities size");
static_assert(alignof(perfkit_platform_capabilities_t) == 4, "PlatformCapabilities align");
static_assert(sizeof(perfkit_scope_event_t) == 32, "ScopeEvent size");
static_assert(alignof(perfkit_scope_event_t) == 8, "ScopeEvent align");
static_assert(sizeof(perfkit_counter_slot_t) == 24, "CounterSlot size");
static_assert(alignof(perfkit_counter_slot_t) == 8, "CounterSlot align");
static_assert(sizeof(perfkit_metric_sample_t) == 32, "MetricSample size");
static_assert(alignof(perfkit_metric_sample_t) == 8, "MetricSample align");
#elif defined(__STDC_VERSION__) && __STDC_VERSION__ >= 201112L
_Static_assert(sizeof(perfkit_platform_capabilities_t) == 16, "PlatformCapabilities size");
_Static_assert(_Alignof(perfkit_platform_capabilities_t) == 4, "PlatformCapabilities align");
_Static_assert(sizeof(perfkit_scope_event_t) == 32, "ScopeEvent size");
_Static_assert(_Alignof(perfkit_scope_event_t) == 8, "ScopeEvent align");
_Static_assert(sizeof(perfkit_counter_slot_t) == 24, "CounterSlot size");
_Static_assert(_Alignof(perfkit_counter_slot_t) == 8, "CounterSlot align");
_Static_assert(sizeof(perfkit_metric_sample_t) == 32, "MetricSample size");
_Static_assert(_Alignof(perfkit_metric_sample_t) == 8, "MetricSample align");
#endif

uint32_t perfkit_abi_version(void);
uint32_t perfkit_compile_mode(void);
int32_t perfkit_set_mode(uint32_t mode);
uint32_t perfkit_get_mode(void);
int32_t perfkit_record_scope(uint32_t scope_id, uint64_t start_ns, uint64_t end_ns, uint32_t thread_id);
uint64_t perfkit_scope_begin(uint32_t scope_id, uint32_t thread_id, uint64_t now_ns);
int32_t perfkit_scope_end(uint32_t scope_id, uint32_t thread_id, uint64_t start_ns, uint64_t end_ns);
int32_t perfkit_add_counter(uint32_t counter_id, uint64_t delta);
int32_t perfkit_get_counter(uint32_t counter_id, uint64_t *out_value);
uint64_t perfkit_dropped_events(void);
int32_t perfkit_drain_scopes(perfkit_scope_event_t *out_buf, size_t capacity, size_t *out_written);
int32_t perfkit_query_capabilities(uint32_t target, perfkit_platform_capabilities_t *out_caps);

#ifdef __cplusplus
}

namespace perfkit {
class ScopedZone {
public:
    using ClockFn = uint64_t (*)();
    ScopedZone(uint32_t scope_id, uint32_t thread_id, ClockFn clock_fn) noexcept
        : scope_id_(scope_id),
          thread_id_(thread_id),
          clock_fn_(clock_fn),
          start_ns_(clock_fn ? perfkit_scope_begin(scope_id, thread_id, clock_fn()) : 0) {}

    ScopedZone(const ScopedZone &) = delete;
    ScopedZone &operator=(const ScopedZone &) = delete;

    ~ScopedZone() noexcept {
        if (clock_fn_) {
            (void)perfkit_scope_end(scope_id_, thread_id_, start_ns_, clock_fn_());
        }
    }

private:
    uint32_t scope_id_;
    uint32_t thread_id_;
    ClockFn clock_fn_;
    uint64_t start_ns_;
};
} // namespace perfkit
#endif

#endif /* PERFKIT_H */
