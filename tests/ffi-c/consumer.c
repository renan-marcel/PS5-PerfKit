/* SPDX-License-Identifier: MIT OR Apache-2.0 */
#include "perfkit.h"

#include <stdio.h>
#include <stdlib.h>

static void check(int cond, const char *msg) {
    if (!cond) {
        fprintf(stderr, "C consumer FAIL: %s\n", msg);
        exit(1);
    }
}

int main(void) {
    check(perfkit_abi_version() == PERFKIT_ABI_VERSION, "ABI version mismatch");
    check(perfkit_set_mode(999) == PERFKIT_ERR_INVALID_ARGUMENT, "invalid mode rejected");

    perfkit_platform_capabilities_t caps;
    check(perfkit_query_capabilities(PERFKIT_TARGET_HOST_PC, NULL) == PERFKIT_ERR_INVALID_ARGUMENT,
          "null caps rejected");
    check(perfkit_query_capabilities(PERFKIT_TARGET_HOST_PC, &caps) == PERFKIT_OK,
          "caps query ok");
    check(caps.abi_version == PERFKIT_ABI_VERSION, "caps ABI version");
    check(caps.target == PERFKIT_TARGET_HOST_PC, "caps target");

    check(perfkit_set_mode(PERFKIT_MODE_OFF) == PERFKIT_OK, "set mode OFF");
    check(perfkit_record_scope(1, 100, 200, 1) == PERFKIT_ERR_DISABLED, "OFF rejects scope");

    check(perfkit_set_mode(PERFKIT_MODE_LIGHT) == PERFKIT_OK, "set mode LIGHT");
    check(perfkit_get_mode() == PERFKIT_MODE_LIGHT, "get mode LIGHT");
    check(perfkit_record_scope(7, 1000, 2750, 3) == PERFKIT_OK, "record scope ok");
    uint64_t t0 = perfkit_scope_begin(8, 3, 4000);
    check(perfkit_scope_end(8, 3, t0, 4500) == PERFKIT_OK, "explicit begin/end ok");
    check(perfkit_add_counter(2, 42) == PERFKIT_OK, "add counter ok");

    uint64_t val = 0;
    check(perfkit_get_counter(2, &val) == PERFKIT_OK && val == 42, "get counter ok");
    check(perfkit_get_counter(2, NULL) == PERFKIT_ERR_INVALID_ARGUMENT, "null counter ptr rejected");

    perfkit_scope_event_t events[4];
    size_t written = 0;
    check(perfkit_drain_scopes(events, 4, &written) == PERFKIT_OK, "drain ok");
    check(written == 2 && events[0].scope_id == 7 && events[0].end_ns - events[0].start_ns == 1750,
          "drained event 0 verified");
    check(events[1].scope_id == 8 && events[1].end_ns - events[1].start_ns == 500,
          "drained event 1 verified");

    printf("C11 consumer PASS (ABI v%u, sizeof(ScopeEvent)=%zu)\n",
           perfkit_abi_version(), sizeof(perfkit_scope_event_t));
    return 0;
}
