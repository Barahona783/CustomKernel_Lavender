#include "device_info.hpp"

namespace lavender::hal {

namespace {
    constexpr DeviceProfile kDefaultProfile {
        "Generic ARM64 Target",
        "arm64",
        "generic-arm64",
        4
    };

    lavender_size_t cstr_len(const char* s) noexcept {
        if (s == nullptr) {
            return 0U;
        }
        lavender_size_t len = 0U;
        while (s[len] != '\0') {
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

lavender_size_t lavender_hal_device_name_len(void) noexcept {
    return lavender::hal::cstr_len(lavender::hal::get_device_name());
}

lavender_size_t lavender_hal_device_arch_len(void) noexcept {
    return lavender::hal::cstr_len(lavender::hal::get_device_arch());
}

lavender_size_t lavender_hal_page_size(void) noexcept {
    return 4096U;
}

lavender_size_t lavender_hal_align_up(lavender_size_t addr, lavender_size_t align) noexcept {
    if (align == 0U) {
        return addr;
    }
    lavender_size_t rem = addr % align;
    if (rem == 0U) {
        return addr;
    }
    lavender_size_t add = align - rem;
    constexpr lavender_size_t kMaxSize = static_cast<lavender_size_t>(-1);
    if (addr > kMaxSize - add) {
        return kMaxSize;
    }
    return addr + add;
}

int lavender_hal_is_aligned(lavender_size_t addr, lavender_size_t align) noexcept {
    if (align == 0U) {
        return 1;
    }
    return ((addr % align) == 0U) ? 1 : 0;
}

} // extern "C"
