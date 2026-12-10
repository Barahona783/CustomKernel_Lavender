#ifndef CUSTOMKERNEL_LAVENDER_DEVICE_INFO_HPP
#define CUSTOMKERNEL_LAVENDER_DEVICE_INFO_HPP

#include <cstddef>
#include <cstdint>

namespace lavender::hal {

struct DeviceProfile {
    const char* name;
    const char* arch;
    const char* platform;
    std::uint8_t cpu_cores;
};

const DeviceProfile& get_active_device_profile() noexcept;
const char* get_device_name() noexcept;
const char* get_device_arch() noexcept;

} // namespace lavender::hal

extern "C" {
    const char* lavender_hal_device_name(void) noexcept;
    const char* lavender_hal_device_arch(void) noexcept;
    std::size_t lavender_hal_device_name_len(void) noexcept;
    std::size_t lavender_hal_device_arch_len(void) noexcept;

    std::size_t lavender_hal_page_size(void) noexcept;
    std::size_t lavender_hal_align_up(std::size_t addr, std::size_t align) noexcept;
    int lavender_hal_is_aligned(std::size_t addr, std::size_t align) noexcept;
}

#endif // CUSTOMKERNEL_LAVENDER_DEVICE_INFO_HPP
extern "C" {

std::size_t lavender_hal_page_size(void) noexcept {
    return 4096U;
}

std::size_t lavender_hal_align_up(std::size_t addr, std::size_t align) noexcept {
    if (align == 0U) {
        return addr;
    }
    std::size_t rem = addr % align;
    if (rem == 0U) {
        return addr;
    }
    return addr + (align - rem);
}

int lavender_hal_is_aligned(std::size_t addr, std::size_t align) noexcept {
    if (align == 0U) {
        return 1;
    }
    return ((addr % align) == 0U) ? 1 : 0;
}

}
