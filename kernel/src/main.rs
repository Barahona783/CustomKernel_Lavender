#![no_std]
#![no_main]

mod gic;
mod mm;
mod mmu;
mod serial;
mod timer;

use core::fmt::Write;
use core::panic::PanicInfo;
use core::slice;
use core::str;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use gic::{unmask_el1_irq, GicController, GICV2_CPU_BASE, GICV2_DIST_BASE, TIMER_PHYS_EL1_IRQ};
use mm::{align_up, BitmapPageAllocator, EarlyAllocator, KernelHeap, PAGE_SIZE};
use mmu::{page_size, MmuController};
use serial::{print_boot_banner, SerialPort, DEFAULT_UART_BASE};
use timer::ArmTimer;

const DEVICE_MMIO_START: usize = 0x0800_0000;
const DEVICE_MMIO_END: usize = 0x0A00_0000;

static TIMER_TICKS: AtomicU64 = AtomicU64::new(0);
static GIC: GicController = GicController::new_v2(GICV2_DIST_BASE, GICV2_CPU_BASE);
static UART_BUSY: AtomicBool = AtomicBool::new(false);

extern "C" {
    static __kernel_end: u8;

    fn init_exception_vectors();
    fn lavender_hal_device_name() -> *const u8;
    fn lavender_hal_device_arch() -> *const u8;
    fn lavender_hal_device_name_len() -> usize;
    fn lavender_hal_device_arch_len() -> usize;

    fn lavender_hal_page_size() -> usize;
    fn lavender_hal_align_up(addr: usize, align: usize) -> usize;
    fn lavender_hal_is_aligned(addr: usize, align: usize) -> i32;
}

fn early_uart_putc(byte: u8) {
    unsafe {
        let dr = DEFAULT_UART_BASE as *mut u32;
        core::arch::asm!("dmb sy", options(nostack, preserves_flags));
        core::ptr::write_volatile(dr, byte as u32);
        core::arch::asm!("dsb sy", options(nostack, preserves_flags));
    }
}

fn try_log_uart(line: &str) {
    if UART_BUSY
        .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
        .is_ok()
    {
        let mut uart = SerialPort::new(DEFAULT_UART_BASE);
        let _ = writeln!(uart, "{}", line);
        UART_BUSY.store(false, Ordering::Release);
    }
}

fn c_bytes_to_str<'a>(ptr: *const u8, len: usize) -> &'a str {
    if ptr.is_null() || len == 0 {
        return "unknown";
    }
    unsafe {
        let bytes = slice::from_raw_parts(ptr, len);
        str::from_utf8(bytes).unwrap_or("invalid-utf8")
    }
}

fn decode_esr_ec(esr: u64) -> (u64, u64, &'static str) {
    let ec = (esr >> 26) & 0x3f;
    let iss = esr & 0x01ff_ffff;
    let reason = match ec {
        0x00 => "Unknown/Illegal",
        0x21 => "Instruction Abort (EL1)",
        0x22 => "PC Alignment Fault",
        0x25 => "Data Abort (EL1)",
        0x26 => "SP Alignment Fault",
        0x3c => "BRK Instruction",
        _ => "Other EC",
    };
    (ec, iss, reason)
}

#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    early_uart_putc(b'K');

    print_boot_banner();

    let mut uart = SerialPort::new(DEFAULT_UART_BASE);
    let _ = writeln!(uart, "[dbg] 1/3 Antes de init_exception_vectors()");

    unsafe {
        init_exception_vectors();
        core::arch::asm!("isb", options(nostack, preserves_flags));
    }

    let _ = writeln!(uart, "[dbg] 2/3 Despues de init_exception_vectors(), antes de hal_cpp");

    let name_ptr = unsafe { lavender_hal_device_name() };
    let _ = writeln!(uart, "[dbg] 2a lavender_hal_device_name() ok");

    let name_len = unsafe { lavender_hal_device_name_len() };
    let _ = writeln!(uart, "[dbg] 2b lavender_hal_device_name_len() ok");

    let arch_ptr = unsafe { lavender_hal_device_arch() };
    let _ = writeln!(uart, "[dbg] 2c lavender_hal_device_arch() ok");

    let arch_len = unsafe { lavender_hal_device_arch_len() };
    let _ = writeln!(uart, "[dbg] 2d lavender_hal_device_arch_len()={}", arch_len);

    let device_name = c_bytes_to_str(name_ptr, name_len);
    let device_arch = c_bytes_to_str(arch_ptr, arch_len);
    let _ = writeln!(
        uart,
        "[hal_cpp] Dispositivo: {} | Arquitectura: {}",
        device_name,
        device_arch
    );

    let kernel_end_addr = unsafe { &__kernel_end as *const u8 as usize };

    let cpp_page_sz = unsafe { lavender_hal_page_size() };
    let _ = writeln!(uart, "[dbg] 2e lavender_hal_page_size()=0x{:x}", cpp_page_sz);

    let aligned_demo = unsafe { lavender_hal_align_up(kernel_end_addr, cpp_page_sz) };
    let is_al = unsafe { lavender_hal_is_aligned(aligned_demo, cpp_page_sz) };
    let _ = writeln!(
        uart,
        "[hal_cpp] PageSz=0x{:x} | align_up(0x{:x})=0x{:x} | aligned={}",
        cpp_page_sz,
        kernel_end_addr,
        aligned_demo,
        is_al
    );

    let mut allocator = EarlyAllocator::new(kernel_end_addr, kernel_end_addr + (16 * 1024 * 1024));

    if let Some(page_addr) = allocator.alloc_pages(2) {
        let _ = writeln!(
            uart,
            "[mm] Reservadas 2 páginas (0x{:x} bytes) en 0x{:x}",
            2 * PAGE_SIZE,
            page_addr
        );
    } else {
        let _ = writeln!(uart, "[mm] Error al reservar páginas iniciales.");
    }

    let pool_start = align_up(kernel_end_addr + (16 * 1024 * 1024), PAGE_SIZE);
    let pool_end = pool_start + (8 * 1024 * 1024);

    if let Some(mut bmp_alloc) = unsafe { BitmapPageAllocator::new(pool_start, pool_end) } {
        let p1 = bmp_alloc.alloc_pages(4);
        let p1_addr = p1.unwrap_or(0);
        let _ = writeln!(
            uart,
            "[mm-bmp] Reservadas 4 páginas en 0x{:x} | Libres: 0x{:x}/0x{:x} | Usadas: 0x{:x}",
            p1_addr,
            bmp_alloc.free_pages_count(),
            bmp_alloc.total_pages(),
            bmp_alloc.used_pages_count()
        );

        if let Some(addr) = p1 {
            let freed = bmp_alloc.free_pages(addr, 4);
            let _ = writeln!(
                uart,
                "[mm-bmp] Liberadas 4 páginas ({}) | Libres ahora: 0x{:x}/0x{:x}",
                freed,
                bmp_alloc.free_pages_count(),
                bmp_alloc.total_pages()
            );
        }

        let mut heap = KernelHeap::new();
        let b1 = heap.alloc_bytes(&mut bmp_alloc, 128, 16);
        let b2 = heap.alloc_bytes(&mut bmp_alloc, 512, 16);
        let b1_val = b1.map(|p| p as usize).unwrap_or(0);
        let b2_val = b2.map(|p| p as usize).unwrap_or(0);
        let _ = writeln!(
            uart,
            "[heap] b1=0x{:x}, b2=0x{:x} | usados=0x{:x} B | paginas_heap=0x{:x}",
            b1_val,
            b2_val,
            heap.used_bytes(),
            heap.allocated_pages_count()
        );
        heap.reset(&mut bmp_alloc);
        let _ = writeln!(
            uart,
            "[heap] Reset aplicado | Libres ahora: 0x{:x}/0x{:x}",
            bmp_alloc.free_pages_count(),
            bmp_alloc.total_pages()
        );

        let mut mmu = MmuController::new();
        match unsafe {
            mmu.init_identity_2mb(
                &mut bmp_alloc,
                512 * 1024 * 1024,
                DEVICE_MMIO_START,
                DEVICE_MMIO_END,
            )
        } {
            Ok(()) => {
                let _ = writeln!(
                    uart,
                    "[mmu] Activa={} | PGD=0x{:x} | PageSz=0x{:x} | Libres=0x{:x}/0x{:x}",
                    mmu.is_active(),
                    mmu.pgd_address(),
                    page_size(),
                    bmp_alloc.free_pages_count(),
                    bmp_alloc.total_pages()
                );
            }
            Err(msg) => {
                let _ = writeln!(uart, "[mmu] Error: {}", msg);
            }
        }
    } else {
        let _ = writeln!(uart, "[mm-bmp] Error al inicializar BitmapPageAllocator.");
    }

    let arm_timer = ArmTimer::new();
    let _ = writeln!(
        uart,
        "[timer] CNTFRQ_EL0=0x{:x} Hz | CNT=0x{:x}",
        arm_timer.freq_hz(),
        ArmTimer::read_counter()
    );
    unsafe {
        GIC.init();
        GIC.enable_irq(TIMER_PHYS_EL1_IRQ);
        unmask_el1_irq();
    }
    arm_timer.set_interval_ms(50, true);
    let _ = writeln!(
        uart,
        "[timer] Intervalo periódico 50 ms habilitado (GIC IRQ 0x{:x})",
        TIMER_PHYS_EL1_IRQ
    );

    loop {
        unsafe {
            core::arch::asm!("wfe", options(nomem, nostack, preserves_flags));
        }
    }
}

#[no_mangle]
pub extern "C" fn arm64_exception_handler(kind: u64, esr: u64, elr: u64) {
    let label = match kind {
        1 | 11 | 21 | 31 => "SYNC",
        2 | 12 | 22 | 32 => "IRQ",
        3 | 13 | 23 | 33 => "FIQ",
        4 | 14 | 24 | 34 => "SERROR",
        _ => "UNKNOWN",
    };

    if label == "IRQ" {
        unsafe {
            let irq = GIC.ack_irq();
            if irq == TIMER_PHYS_EL1_IRQ {
                let arm_timer = ArmTimer::new();
                arm_timer.reload_ms(50);
                let ticks = TIMER_TICKS.fetch_add(1, Ordering::Relaxed) + 1;
                if ticks % 20 == 0 {
                    try_log_uart("[irq] Tick periódico atendido");
                }
            }
            GIC.end_irq(irq);
        }
        return;
    }

    let (ec, iss, reason) = decode_esr_ec(esr);
    if UART_BUSY
        .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
        .is_ok()
    {
        let mut uart = SerialPort::new(DEFAULT_UART_BASE);
        let _ = writeln!(
            uart,
            "[exc] {} (code=0x{:x}) ESR_EL1=0x{:x} [EC=0x{:x} ({}) ISS=0x{:x}] ELR_EL1=0x{:x}",
            label,
            kind,
            esr,
            ec,
            reason,
            iss,
            elr
        );
        UART_BUSY.store(false, Ordering::Release);
    }

    if label == "SYNC" || label == "SERROR" {
        loop {
            unsafe {
                core::arch::asm!("wfe", options(nomem, nostack, preserves_flags));
            }
        }
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    UART_BUSY.store(false, Ordering::Release);
    let mut uart = SerialPort::new(DEFAULT_UART_BASE);
    let _ = writeln!(uart, "[PANIC] {}", info);
    loop {
        unsafe {
            core::arch::asm!("wfe", options(nomem, nostack, preserves_flags));
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn memcpy(dest: *mut u8, src: *const u8, n: usize) -> *mut u8 {
    if dest.is_null() || src.is_null() || n == 0 {
        return dest;
    }
    let mut i = 0;
    while i < n {
        *dest.add(i) = *src.add(i);
        i += 1;
    }
    dest
}

#[no_mangle]
pub unsafe extern "C" fn memset(s: *mut u8, c: i32, n: usize) -> *mut u8 {
    if s.is_null() || n == 0 {
        return s;
    }
    let byte = c as u8;
    let mut i = 0;
    while i < n {
        *s.add(i) = byte;
        i += 1;
    }
    s
}

#[no_mangle]
pub unsafe extern "C" fn memcmp(s1: *const u8, s2: *const u8, n: usize) -> i32 {
    if n == 0 || s1 == s2 {
        return 0;
    }
    if s1.is_null() {
        return -1;
    }
    if s2.is_null() {
        return 1;
    }
    let mut i = 0;
    while i < n {
        let a = *s1.add(i);
        let b = *s2.add(i);
        if a != b {
            return (a as i32) - (b as i32);
        }
        i += 1;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn bcmp(s1: *const u8, s2: *const u8, n: usize) -> i32 {
    memcmp(s1, s2, n)
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
