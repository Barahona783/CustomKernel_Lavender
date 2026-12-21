use crate::board::FramebufferConfig;

pub struct Framebuffer {
    config: FramebufferConfig,
}

impl Framebuffer {
    pub const fn new(config: FramebufferConfig) -> Self {
        Self { config }
    }

    pub fn clear(&mut self, color: u32) {
        self.fill_rect(0, 0, self.config.width, self.config.height, color);
    }

    pub fn fill_rect(&mut self, x: usize, y: usize, width: usize, height: usize, color: u32) {
        let Some(right) = x.checked_add(width) else {
            return;
        };
        let Some(bottom) = y.checked_add(height) else {
            return;
        };
        let right = right.min(self.config.width);
        let bottom = bottom.min(self.config.height);
        let left = x.min(self.config.width);
        let top = y.min(self.config.height);
        if left >= right || top >= bottom || self.config.stride_pixels < self.config.width {
            return;
        }

        for row in top..bottom {
            let row_offset = match row.checked_mul(self.config.stride_pixels) {
                Some(offset) => offset,
                None => return,
            };
            for column in left..right {
                let Some(pixel_index) = row_offset.checked_add(column) else {
                    return;
                };
                let Some(byte_offset) = pixel_index.checked_mul(core::mem::size_of::<u32>()) else {
                    return;
                };
                let Some(address) = self.config.base.checked_add(byte_offset) else {
                    return;
                };
                unsafe {
                    core::ptr::write_volatile(address as *mut u32, color);
                }
            }
        }
    }

    pub fn draw_boot_bars(&mut self) {
        if self.config.width == 0 || self.config.height == 0 {
            return;
        }
        let colors = [0x00FF_0000, 0x0000_FF00, 0x0000_00FF, 0x00FF_FFFF];
        let bar_width = (self.config.width / colors.len()).max(1);
        for (index, color) in colors.iter().enumerate() {
            let x = index * bar_width;
            if x >= self.config.width {
                break;
            }
            self.fill_rect(x, 0, bar_width, self.config.height, *color);
        }
    }
}
