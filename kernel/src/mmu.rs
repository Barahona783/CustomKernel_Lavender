use crate::mm::{align_up, BitmapPageAllocator, PAGE_SIZE};

const ENTRIES_PER_TABLE: usize = 512;
const TABLE_ALIGN: usize = 4096;

// Descriptores de tabla y bloque en ARMv8-A (4KB granule)
const DESC_VALID: u64 = 1 << 0;
const DESC_TABLE: u64 = 1 << 1; // Para entradas PGD / PUD / PMD apuntando a siguiente tabla
const DESC_BLOCK: u64 = 0 << 1; // Para entradas de bloque (en PMD = 2 MB)

// Atributos de bloque (bits [4:2] = AttrIndx, AF = bit 10, SH = bits [9:8], AP = bits [7:6], UXN = 54, PXN = 53)
const ATTR_IDX_DEVICE: u64 = 0 << 2; // Índice 0 -> Device-nGnRnE
const ATTR_IDX_NORMAL: u64 = 1 << 2; // Índice 1 -> Normal Inner/Outer WBWA
const SH_INNER_SHAREABLE: u64 = 3 << 8;
const AP_RW_EL1: u64 = 0 << 6; // Lectura/escritura solo en EL1
#[allow(dead_code)]
const AP_RO_EL1: u64 = 2 << 6; // Solo lectura en EL1
const AF_ACCESSED: u64 = 1 << 10;
const PXN_NO_EXEC: u64 = 1 << 53;
const UXN_NO_EXEC: u64 = 1 << 54;

// MAIR_EL1:
// Attr0 = 0x00 (Device-nGnRnE)
// Attr1 = 0xFF (Normal memory, Inner/Outer Write-Back Read/Write Allocate)
const MAIR_VALUE: u64 = (0x00u64 << 0) | (0xFFu64 << 8);

const BLOCK_2MB_SIZE: usize = 2 * 1024 * 1024;
const BLOCK_2MB_MASK: u64 = !((BLOCK_2MB_SIZE as u64) - 1);
const PUD_1GB_SIZE: usize = 1024 * 1024 * 1024;

pub struct MmuController {
    pgd_addr: usize,
    active: bool,
}

impl MmuController {
    pub const fn new() -> Self {
        Self {
            pgd_addr: 0,
            active: false,
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn pgd_address(&self) -> usize {
        self.pgd_addr
    }

    unsafe fn alloc_zeroed_table(&self, page_alloc: &mut BitmapPageAllocator) -> Option<*mut u64> {
        let addr = page_alloc.alloc_pages(1)?;
        let aligned = align_up(addr, TABLE_ALIGN);
        if aligned != addr {
            return None;
        }
        let ptr = addr as *mut u64;
        let mut i = 0;
        while i < ENTRIES_PER_TABLE {
            ptr.add(i).write_volatile(0);
            i += 1;
        }
        Some(ptr)
    }

    /// Configura un mapeo de identidad de al menos `map_bytes` (cubriendo también el rango del kernel en 0x4000_0000+)
    /// usando bloques de 2 MB en PMD. `device_start..device_end` se marca como Device-nGnRnE.
    pub unsafe fn init_identity_2mb(
        &mut self,
        page_alloc: &mut BitmapPageAllocator,
        map_bytes: usize,
        device_start: usize,
        device_end: usize,
    ) -> Result<(), &'static str> {
        if self.active {
            return Err("MMU ya activa");
        }

        // Asegurar que cubra al menos hasta 0x6000_0000 (1.5 GB) para incluir 0x4000_0000+ (kernel/heap/stack)
        let effective_bytes = map_bytes.max(1536 * 1024 * 1024);
        let total_2mb_blocks = align_up(effective_bytes, BLOCK_2MB_SIZE) / BLOCK_2MB_SIZE;
        if total_2mb_blocks == 0 {
            return Err("Tamano de mapeo invalido");
        }

        let pgd = self
            .alloc_zeroed_table(page_alloc)
            .ok_or("Sin paginas para PGD")?;

        let pud_count = align_up(total_2mb_blocks * BLOCK_2MB_SIZE, PUD_1GB_SIZE) / PUD_1GB_SIZE;
        if pud_count == 0 || pud_count > ENTRIES_PER_TABLE {
            return Err("Rango PUD fuera de limites");
        }

        let mut remaining_blocks = total_2mb_blocks;
        let mut current_pa: usize = 0;

        for pud_idx in 0..pud_count {
            let pud = self
                .alloc_zeroed_table(page_alloc)
                .ok_or("Sin paginas para PUD")?;
            pgd.add(pud_idx)
                .write_volatile((pud as u64) | DESC_VALID | DESC_TABLE);

            let blocks_in_pud = remaining_blocks.min(ENTRIES_PER_TABLE * ENTRIES_PER_TABLE);
            let pmd_count = align_up(blocks_in_pud, ENTRIES_PER_TABLE) / ENTRIES_PER_TABLE;

            for pmd_idx in 0..pmd_count {
                let pmd = self
                    .alloc_zeroed_table(page_alloc)
                    .ok_or("Sin paginas para PMD")?;
                pud.add(pmd_idx)
                    .write_volatile((pmd as u64) | DESC_VALID | DESC_TABLE);

                let blocks_in_pmd = remaining_blocks.min(ENTRIES_PER_TABLE);
                for pmd_entry in 0..blocks_in_pmd {
                    let block_start = current_pa;
                    let block_end = current_pa.saturating_add(BLOCK_2MB_SIZE);
                    let is_device = block_start < device_end && block_end > device_start;

                    let attr = if is_device {
                        ATTR_IDX_DEVICE | UXN_NO_EXEC | PXN_NO_EXEC
                    } else {
                        ATTR_IDX_NORMAL | SH_INNER_SHAREABLE | UXN_NO_EXEC
                    };

                    let desc = ((current_pa as u64) & BLOCK_2MB_MASK)
                        | DESC_VALID
                        | DESC_BLOCK
                        | AF_ACCESSED
                        | AP_RW_EL1
                        | attr;

                    pmd.add(pmd_entry).write_volatile(desc);
                    current_pa = current_pa.saturating_add(BLOCK_2MB_SIZE);
                    remaining_blocks -= 1;
                }
            }
        }

        core::arch::asm!("dsb sy", options(nostack, preserves_flags));

        self.pgd_addr = pgd as usize;

        // TCR_EL1:
        // T0SZ = 16 (48-bit VA)
        // IRGN0 = 0b01 (WBWA), ORGN0 = 0b01 (WBWA), SH0 = 0b11 (Inner Shareable), TG0 = 0b00 (4KB)
        // IPS = 0b010 (40-bit PA)
        let tcr: u64 = (16 << 0)
            | (0b01 << 8)
            | (0b01 << 10)
            | (0b11 << 12)
            | (0b00 << 14)
            | (0b010 << 32);

        core::arch::asm!(
            "msr mair_el1, {mair}",
            "msr tcr_el1, {tcr}",
            "msr ttbr0_el1, {ttbr0}",
            "isb",
            "tlbi vmalle1is",
            "dsb sy",
            "isb",
            mair = in(reg) MAIR_VALUE,
            tcr = in(reg) tcr,
            ttbr0 = in(reg) (self.pgd_addr as u64),
            options(nostack, preserves_flags)
        );

        let mut sctlr: u64;
        core::arch::asm!(
            "mrs {sctlr}, sctlr_el1",
            sctlr = out(reg) sctlr,
            options(nomem, nostack, preserves_flags)
        );

        // Activar M (bit 0) y C (bit 2); mantener I (bit 12) seguro
        sctlr |= (1 << 0) | (1 << 2);

        core::arch::asm!(
            "msr sctlr_el1, {sctlr}",
            "isb",
            "dsb sy",
            sctlr = in(reg) sctlr,
            options(nostack, preserves_flags)
        );

        self.active = true;
        Ok(())
    }
}

pub const fn page_size() -> usize {
    PAGE_SIZE
}
