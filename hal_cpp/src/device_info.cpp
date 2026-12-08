#include "device_info.hpp"

namespace lavender::hal {

namespace {
    constexpr DeviceProfile kDefaultProfile {
        "Generic ARM64 Target",
        "arm64",
        "generic-arm64",
        4
    };

    constexpr std::size_t cstr_len(const char* s) noexcept {
        std::size_t len = 0;
        while (s != nullptr && s[len] != '\0') {
            ++len;
        }
        return len;
    }
} // namespace

const DeviceProfile& get_active_device_profile() noexcept {
    return kDefaultProfile;
}

const char* get_device_name() noexcept {
    return kDefaultProfile.name;
}

const char* get_device_arch() noexcept {
    return kDefaultProfile.arch;
}

} // namespace lavender::hal

extern "C" {

const char* lavender_hal_device_name(void) noexcept {
    return lavender::hal::get_device_name();
}

const char* lavender_hal_device_arch(void) noexcept {
    return lavender::hal::get_device_arch();
}

std::size_t lavender_hal_device_name_len(void) noexcept {
    return lavender::hal::cstr_len(lavender::hal::get_device_name());
}

std::size_t lavender_hal_device_arch_len(void) noexcept {
    return lavender::hal::cstr_len(lavender::hal::get_device_arch());
}

} // extern "C"
