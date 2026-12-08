use core::fmt::{self, Write};

/// Dirección base por defecto para pruebas UART en ARM64 (ajustable según plataforma).
pub const DEFAULT_UART_BASE: usize = 0x0900_0000;

pub struct SerialPort {
    base_addr: usize,
}

impl SerialPort {
    pub const fn new(base_addr: usize) -> Self {
        Self { base_addr }
    }

    pub fn write_byte(&self, byte: u8) {
        let dr = self.base_addr as *mut u8;
        unsafe {
            core::ptr::write_volatile(dr, byte);
        }
    }

    pub fn write_str_raw(&self, s: &str) {
        for b in s.bytes() {
            if b == b'\n' {
                self.write_byte(b'\r');
            }
            self.write_byte(b);
        }
    }
}

impl Write for SerialPort {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_str_raw(s);
        Ok(())
    }
}

pub fn print_boot_banner() {
    let mut uart = SerialPort::new(DEFAULT_UART_BASE);
    let _ = writeln!(uart, "[CustomKernel_Lavender] Núcleo Rust iniciado correctamente.");
}
