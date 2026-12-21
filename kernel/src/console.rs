use crate::board::BoardConfig;
use crate::serial::SerialPort;
use core::fmt::Write;
use core::sync::atomic::{AtomicU64, Ordering};

pub struct KernelSnapshot<'a> {
    pub board: &'a BoardConfig,
    pub device_name: &'a str,
    pub device_arch: &'a str,
    pub memory_start: usize,
    pub memory_end: usize,
    pub free_pages: usize,
    pub total_pages: usize,
    pub heap_used_bytes: usize,
    pub heap_pages: usize,
    pub mmu_active: bool,
    pub pgd_address: usize,
}

pub struct SerialConsole {
    uart: SerialPort,
    line: [u8; 128],
    len: usize,
    skip_lf: bool,
}

impl SerialConsole {
    pub const fn new(uart_base: usize) -> Self {
        Self {
            uart: SerialPort::new(uart_base),
            line: [0; 128],
            len: 0,
            skip_lf: false,
        }
    }

    pub fn print_prompt(&mut self) {
        let _ = self.uart.write_str("kernel> ");
    }

    pub fn try_read_byte(&self) -> Option<u8> {
        self.uart.try_read_byte()
    }

    pub fn poll(&mut self, ticks: &AtomicU64, snapshot: &KernelSnapshot<'_>) {
        while let Some(byte) = self.try_read_byte() {
            if self.skip_lf {
                self.skip_lf = false;
                if byte == b'\n' {
                    continue;
                }
            }
            match byte {
                b'\r' => {
                    self.skip_lf = true;
                    self.finish_line(ticks, snapshot);
                }
                b'\n' => self.finish_line(ticks, snapshot),
                0x08 | 0x7f => {
                    if self.len > 0 {
                        self.len -= 1;
                        let _ = self.uart.write_str("\x08 \x08");
                    }
                }
                0x20..=0x7e if self.len < self.line.len() => {
                    self.line[self.len] = byte;
                    self.len += 1;
                    self.uart.write_byte(byte);
                }
                _ => {}
            }
        }
    }

    fn finish_line(&mut self, ticks: &AtomicU64, snapshot: &KernelSnapshot<'_>) {
        let _ = self.uart.write_str("\r\n");
        self.dispatch(ticks, snapshot);
        self.len = 0;
        self.print_prompt();
    }

    pub fn dispatch(&mut self, ticks: &AtomicU64, snapshot: &KernelSnapshot<'_>) {
        let command = core::str::from_utf8(&self.line[..self.len]).unwrap_or("");
        match command.trim() {
            "help" => {
                let _ = self.uart.write_str("help info ticks mem mmu clear\r\n");
            }
            "info" => {
                let _ = writeln!(
                    self.uart,
                    "board={} device={} arch={}",
                    snapshot.board.name, snapshot.device_name, snapshot.device_arch
                );
            }
            "ticks" => {
                let _ = writeln!(self.uart, "ticks={}", ticks.load(Ordering::Relaxed));
            }
            "mem" => {
                let _ = writeln!(
                    self.uart,
                    "ram=[0x{:x},0x{:x}) pages={}/{} heap={} bytes/{} pages",
                    snapshot.memory_start,
                    snapshot.memory_end,
                    snapshot.free_pages,
                    snapshot.total_pages,
                    snapshot.heap_used_bytes,
                    snapshot.heap_pages
                );
            }
            "mmu" => {
                let _ = writeln!(
                    self.uart,
                    "active={} pgd=0x{:x}",
                    snapshot.mmu_active, snapshot.pgd_address
                );
            }
            "clear" => {
                let _ = self.uart.write_str("\x1b[2J\x1b[H");
            }
            "" => {}
            _ => {
                let _ = self.uart.write_str("Comando desconocido; use help\r\n");
            }
        }
    }
}
