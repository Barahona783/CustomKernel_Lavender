#ifndef CUSTOMKERNEL_LAVENDER_DEVICE_INFO_HPP
#define CUSTOMKERNEL_LAVENDER_DEVICE_INFO_HPP

#include <stdint.h>

using lavender_size_t = __SIZE_TYPE__;

namespace lavender::hal {

struct DeviceProfile {
    const char* name;
    const char* arch;
    const char* platform;
    uint8_t cpu_cores;
};

const DeviceProfile& get_active_device_profile() noexcept;
const char* get_device_name() noexcept;
const char* get_device_arch() noexcept;

} // namespace lavender::hal

extern "C" {
    const char* lavender_hal_device_name(void) noexcept;
    const char* lavender_hal_device_arch(void) noexcept;
    lavender_size_t lavender_hal_device_name_len(void) noexcept;
    lavender_size_t lavender_hal_device_arch_len(void) noexcept;

    lavender_size_t lavender_hal_page_size(void) noexcept;
    lavender_size_t lavender_hal_align_up(lavender_size_t addr, lavender_size_t align) noexcept;
    int lavender_hal_is_aligned(lavender_size_t addr, lavender_size_t align) noexcept;
}

#endif // CUSTOMKERNEL_LAVENDER_DEVICE_INFO_HPP
