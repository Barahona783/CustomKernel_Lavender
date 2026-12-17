use crate::mm::{align_up, BitmapPageAllocator, PAGE_SIZE};
use core::ptr::write_bytes;

pub const BLOCK_2MB: usize = 2 * 1024 * 1024;
const ENTRIES_PER_TABLE: usize = 512;

// Descriptores de tabla/bloque ARMv8-A (4KB granule, 48-bit VA)
const DESC_TYPE_BLOCK: u64 = 0b01;
const DESC_TYPE_TABLE: u64 = 0b11;
const DESC_VALID: u64 = 0b1;
const DESC_AF: u64 = 1 << 10;
const DESC_SH_INNER: u64 = 0b11 << 8;
const DESC_SH_OUTER: u64 = 0b10 << 8;

// Índices en MAIR_EL1
const MAIR_ATTR_NORMAL_WB_IDX: u64 = 0;
const MAIR_ATTR_DEVICE_NGNRE_IDX: u64 = 1;

const MAIR_VALUE: u64 = (0xFF << (MAIR_ATTR_NORMAL_WB_IDX * 8))
    | (0x00 << (MAIR_ATTR_DEVICE_NGNRE_IDX * 8));

// Bits de TCR_EL1 para VA de 48 bits (48 - 48 = 0 en T0SZ) y gránulo de 4KB (TG0 = 0b00)
const TCR_T0SZ_48BIT: u64 = 16;
const TCR_TG0_4KB: u64 = 0b00 << 14;
const TCR_SH0_INNER: u64 = 0b11 << 12;
const TCR_ORGN0_WB_WA: u64 = 0b01 << 10;
const TCR_IRGN0_WB_WA: u64 = 0b01 << 8;
const TCR_IPS_40BIT: u64 = 0b010 << 32;

pub struct MmuController {
    pgd_pa: usize,
    active: bool,
}

impl MmuController {
    pub const fn new() -> Self {
        Self {
            pgd_pa: 0,
            active: false,
        }
    }

    pub const fn is_active(&self) -> bool {
        self.active
    }

    pub const fn pgd_address(&self) -> usize {
        self.pgd_pa
    }

    unsafe fn alloc_zeroed_table(&self, allocator: &mut BitmapPageAllocator) -> Option<usize> {
        let pa = allocator.alloc_pages(1)?;
        write_bytes(pa as *mut u8, 0, PAGE_SIZE);
        Some(pa)
    }

    unsafe fn get_or_create_table(
        &self,
        table_pa: usize,
        index: usize,
        allocator: &mut BitmapPageAllocator,
    ) -> Option<usize> {
        let entries = table_pa as *mut u64;
        let cur = *entries.add(index);
        if (cur & DESC_VALID) != 0 {
            return Some((cur as usize) & 0x0000_FFFF_FFFF_F000);
        }

        let next_pa = self.alloc_zeroed_table(allocator)?;
        let desc = (next_pa as u64 & 0x0000_FFFF_FFFF_F000) | DESC_TYPE_TABLE | DESC_VALID;
        *entries.add(index) = desc;
        Some(next_pa)
    }

    unsafe fn map_block_2mb(
        &self,
        pgd_pa: usize,
        va: usize,
        pa: usize,
        is_device: bool,
        allocator: &mut BitmapPageAllocator,
    ) -> Result<(), &'static str> {
        let pud_idx = (va >> 30) & 0x1FF;
        let pmd_idx = (va >> 21) & 0x1FF;

        let pud_pa = self
            .get_or_create_table(pgd_pa, pud_idx, allocator)
            .ok_or("sin memoria para tabla PUD")?;
        let pmd_pa = self
            .get_or_create_table(pud_pa, pmd_idx, allocator)
            .ok_or("sin memoria para tabla PMD")?;

        let attr_idx = if is_device {
            MAIR_ATTR_DEVICE_NGNRE_IDX
        } else {
            MAIR_ATTR_NORMAL_WB_IDX
        };
        let shareability = if is_device {
            DESC_SH_OUTER
        } else {
            DESC_SH_INNER
        };

        let block_pa = (pa as u64) & 0x0000_FFFF_FFE0_0000;
        let desc = block_pa
            | (attr_idx << 2)
            | shareability
            | DESC_AF
            | DESC_TYPE_BLOCK
            | DESC_VALID;

        let pmd_entries = pmd_pa as *mut u64;
        *pmd_entries.add(pmd_idx) = desc;
        Ok(())
    }

    /// Construye un mapeo de identidad con bloques de 2MB para RAM normal y regiones MMIO de dispositivo,
    /// y habilita `MMU` en EL1 (`SCTLR_EL1.M = 1`).
    pub unsafe fn init_identity_2mb(
        &mut self,
        allocator: &mut BitmapPageAllocator,
        map_bytes: usize,
        mmio_start: usize,
        mmio_end: usize,
    ) -> Result<(), &'static str> {
        let pgd_pa = self
            .alloc_zeroed_table(allocator)
            .ok_or("sin memoria para tabla PGD")?;

        let total_span = align_up(map_bytes, BLOCK_2MB);
        let mut addr = 0usize;
        while addr < total_span {
            let in_mmio = addr >= mmio_start && addr < mmio_end;
            self.map_block_2mb(pgd_pa, addr, addr, in_mmio, allocator)?;
            addr = addr.saturating_add(BLOCK_2MB);
            if addr == 0 {
                break;
            }
        }

        if mmio_end > mmio_start {
            let mmio_aligned_start = mmio_start & !(BLOCK_2MB - 1);
            let mmio_aligned_end = align_up(mmio_end, BLOCK_2MB);
            let mut m_addr = mmio_aligned_start;
            while m_addr < mmio_aligned_end {
                self.map_block_2mb(pgd_pa, m_addr, m_addr, true, allocator)?;
                m_addr = m_addr.saturating_add(BLOCK_2MB);
                if m_addr == 0 {
                    break;
                }
            }
        }

        let tcr: u64 = TCR_T0SZ_48BIT
            | TCR_TG0_4KB
            | TCR_SH0_INNER
            | TCR_ORGN0_WB_WA
            | TCR_IRGN0_WB_WA
            | TCR_IPS_40BIT;

        core::arch::asm!(
            "msr mair_el1, {mair}",
            "msr tcr_el1, {tcr}",
            "msr ttbr0_el1, {ttbr0}",
            "isb",
            "tlbi vmalle1",
            "dsb sy",
            "isb",
            "mrs {sctlr}, sctlr_el1",
            "orr {sctlr}, {sctlr}, #(1 << 0)",
            "orr {sctlr}, {sctlr}, #(1 << 2)",
            "orr {sctlr}, {sctlr}, #(1 << 12)",
            "msr sctlr_el1, {sctlr}",
            "isb",
            mair = in(reg) MAIR_VALUE,
            tcr = in(reg) tcr,
            ttbr0 = in(reg) pgd_pa as u64,
            sctlr = out(reg) _,
            options(nostack, preserves_flags)
        );

        self.pgd_pa = pgd_pa;
        self.active = true;
        Ok(())
    }
}

pub const fn page_size() -> usize {
    PAGE_SIZE
}

#[allow(dead_code)]
pub const fn table_entries() -> usize {
    ENTRIES_PER_TABLE
}
