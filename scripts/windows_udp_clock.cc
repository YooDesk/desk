// Test-process timer precision. This N-API addon changes no saved system setting.
// Resolve the stable C ABI dynamically so no Node headers/import library are needed.
#include <windows.h>
#include <mmsystem.h>

static void cleanup(void*) { timeEndPeriod(1); }

extern "C" __declspec(dllexport) void* napi_register_module_v1(void* env, void* exports) {
    const auto node = GetModuleHandleW(nullptr);
    const auto add_cleanup = reinterpret_cast<int (*)(void*, void (*)(void*), void*)>(
        GetProcAddress(node, "napi_add_env_cleanup_hook"));
    const auto get_boolean = reinterpret_cast<int (*)(void*, bool, void**)>(
        GetProcAddress(node, "napi_get_boolean"));
    const auto set_property = reinterpret_cast<int (*)(void*, void*, const char*, void*)>(
        GetProcAddress(node, "napi_set_named_property"));
    if (!add_cleanup || !get_boolean || !set_property) return exports;
    // Windows 11 may ignore timer requests for an invisible process. Keep the
    // request effective for this headless test process, without changing other
    // processes' power policy or any persisted system setting.
    PROCESS_POWER_THROTTLING_STATE policy{};
    policy.Version = PROCESS_POWER_THROTTLING_CURRENT_VERSION;
    policy.ControlMask = 0x4; // PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION
    policy.StateMask = 0;
    const bool honored = SetProcessInformation(GetCurrentProcess(), ProcessPowerThrottling,
                                               &policy, sizeof(policy)) != 0;
    bool enabled = timeBeginPeriod(1) == TIMERR_NOERROR;
    if (enabled && add_cleanup(env, cleanup, nullptr) != 0) {
        cleanup(nullptr);
        enabled = false;
    }
    void* value = nullptr;
    if (get_boolean(env, enabled, &value) == 0) set_property(env, exports, "enabled", value);
    if (get_boolean(env, honored, &value) == 0) set_property(env, exports, "honorsTimerRequest", value);
    return exports;
}
