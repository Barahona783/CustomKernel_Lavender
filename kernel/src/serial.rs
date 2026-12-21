use core::fmt::{self, Write};

/// Dirección base por defecto para pruebas UART en ARM64 (ajustable según plataforma).
#[allow(dead_code)]
pub const DEFAULT_UART_BASE: usize = 0x0900_0000;

/// Offsets estándar para UART tipo PL011.
const UART_DR_OFFSET: usize = 0x00;
const UART_FR_OFFSET: usize = 0x18;

/// Banderas en UARTFR.
const UART_FR_RXFE: u32 = 1 << 4; // Receive FIFO Empty
const UART_FR_TXFF: u32 = 1 << 5; // Transmit FIFO Full

/// Límite de reintentos al esperar espacio en la FIFO TX.
const TX_WAIT_SPIN_LIMIT: u32 = 1_000_000;

pub struct SerialPort {
    base_addr: usize,
}

impl SerialPort {
    pub const fn new(base_addr: usize) -> Self {
        Self { base_addr }
    }

    #[allow(dead_code)]
    pub const fn base_addr(&self) -> usize {
        self.base_addr
    }

    fn read_flags(&self) -> u32 {
        let fr = self.base_addr.saturating_add(UART_FR_OFFSET) as *const u32;
        unsafe {
            core::arch::asm!("dmb sy", options(nostack, preserves_flags));
            let val = core::ptr::read_volatile(fr);
            core::arch::asm!("dmb sy", options(nostack, preserves_flags));
            val
        }
    }

    pub fn write_byte(&self, byte: u8) {
        let mut spins = 0u32;
        while (self.read_flags() & UART_FR_TXFF) != 0 {
            spins = spins.saturating_add(1);
            if spins >= TX_WAIT_SPIN_LIMIT {
                break;
            }
            core::hint::spin_loop();
        }
        let dr = self.base_addr.saturating_add(UART_DR_OFFSET) as *mut u32;
        unsafe {
            core::arch::asm!("dmb sy", options(nostack, preserves_flags));
            core::ptr::write_volatile(dr, byte as u32);
            core::arch::asm!("dsb sy", options(nostack, preserves_flags));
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

    /// Intenta leer un byte disponible sin bloquear; devuelve `None` si la FIFO RX está vacía.
    #[allow(dead_code)]
    pub fn try_read_byte(&self) -> Option<u8> {
        if (self.read_flags() & UART_FR_RXFE) != 0 {
            return None;
        }
        let dr = self.base_addr.saturating_add(UART_DR_OFFSET) as *const u32;
        Some(unsafe {
            let val = core::ptr::read_volatile(dr);
            core::arch::asm!("dmb sy", options(nostack, preserves_flags));
            (val & 0xFF) as u8
        })
    }

    /// Lee un byte esperando a que haya datos disponibles en la FIFO RX.
    #[allow(dead_code)]
    pub fn read_byte_blocking(&self) -> u8 {
        loop {
            if let Some(b) = self.try_read_byte() {
                return b;
            }
            core::hint::spin_loop();
        }
    }
}

impl Write for SerialPort {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_str_raw(s);
        Ok(())
    }
}

#[allow(dead_code)]
pub fn print_boot_banner() {
    let mut uart = SerialPort::new(DEFAULT_UART_BASE);
    let _ = writeln!(
        uart,
        "[CustomKernel_Lavender] Núcleo Rust iniciado correctamente."
    );
}
