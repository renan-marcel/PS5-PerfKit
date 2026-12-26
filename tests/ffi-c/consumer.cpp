// SPDX-License-Identifier: MIT OR Apache-2.0
#include "perfkit.h"

#include <cstdio>
#include <cstdlib>

namespace {
uint64_t g_fake_clock = 10000;
uint64_t fake_clock() {
    g_fake_clock += 250;
    return g_fake_clock;
}

void require(bool cond, const char *msg) {
    if (!cond) {
        std::fprintf(stderr, "C++20 consumer FAIL: %s\n", msg);
        std::exit(1);
    }
}
} // namespace

int main() {
    require(perfkit_abi_version() == PERFKIT_ABI_VERSION, "ABI version");
    require(perfkit_set_mode(PERFKIT_MODE_FULL) == PERFKIT_OK, "set mode FULL");
    require(perfkit_record_scope(11, 5000, 8250, 9) == PERFKIT_OK, "record scope");
    {
        perfkit::ScopedZone zone(12, 9, fake_clock);
        (void)zone;
    }

    perfkit_scope_event_t buf[4]{};
    std::size_t written = 0;
    require(perfkit_drain_scopes(buf, 4, &written) == PERFKIT_OK, "drain scopes");
    require(written == 2 && buf[0].scope_id == 11 && (buf[0].end_ns - buf[0].start_ns) == 3250,
            "event 0 values");
    require(buf[1].scope_id == 12 && (buf[1].end_ns - buf[1].start_ns) == 250,
            "C++ RAII ScopedZone values");

    require(perfkit_drain_scopes(buf, 2, nullptr) == PERFKIT_ERR_INVALID_ARGUMENT,
            "null out_written rejected");
    require(perfkit_set_mode(PERFKIT_MODE_OFF) == PERFKIT_OK, "reset OFF");

    std::printf("C++20 consumer PASS (ABI v%u, alignof(MetricSample)=%zu)\n",
                perfkit_abi_version(), alignof(perfkit_metric_sample_t));
    return 0;
}
