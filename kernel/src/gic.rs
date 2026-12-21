use core::ptr::{read_volatile, write_volatile};

/// Interrupción privada (PPI) típica del temporizador físico no seguro EL1 en ARMv8 `virt`.
pub const TIMER_PHYS_EL1_IRQ: u32 = 30;

/// Direcciones MMIO por defecto en máquinas `virt` de QEMU AArch64.
pub const GICV2_DIST_BASE: usize = 0x0800_0000;
pub const GICV2_CPU_BASE: usize = 0x0801_0000;
#[allow(dead_code)]
pub const GICV3_DIST_BASE: usize = 0x0800_0000;
#[allow(dead_code)]
pub const GICV3_REDIST_BASE: usize = 0x080A_0000;

// Offsets clave de GIC Distributor (GICD)
const GICD_CTLR: usize = 0x0000;
#[allow(dead_code)]
const GICD_TYPER: usize = 0x0004;
const GICD_ISENABLER0: usize = 0x0100;
#[allow(dead_code)]
const GICD_ICENABLER0: usize = 0x0180;
const GICD_IPRIORITYR0: usize = 0x0400;

// Offsets clave de GICv2 CPU Interface (GICC)
const GICC_CTLR: usize = 0x0000;
const GICC_PMR: usize = 0x0004;
const GICC_IAR: usize = 0x000C;
const GICC_EOIR: usize = 0x0010;

// Offsets clave de GICv3 Redistributor (GICR)
const GICR_WAKER: usize = 0x0014;
const GICR_SGI_BASE: usize = 0x1_0000;
const GICR_ISENABLER0: usize = GICR_SGI_BASE + 0x0100;
#[allow(dead_code)]
const GICR_ICENABLER0: usize = GICR_SGI_BASE + 0x0180;
const GICR_IPRIORITYR0: usize = GICR_SGI_BASE + 0x0400;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum GicVersion {
    V2,
    V3,
}

pub struct GicController {
    version: GicVersion,
    dist_base: usize,
    cpu_or_redist_base: usize,
}

unsafe impl Sync for GicController {}

impl GicController {
    /// Crea un controlador configurado para GICv2 (MMIO en Distributor y CPU interface).
    pub const fn new_v2(dist_base: usize, cpu_base: usize) -> Self {
        Self {
            version: GicVersion::V2,
            dist_base,
            cpu_or_redist_base: cpu_base,
        }
    }

    /// Crea un controlador configurado para GICv3 (Distributor MMIO + Redistributor MMIO + ICC sysregs).
    #[allow(dead_code)]
    pub const fn new_v3(dist_base: usize, redist_base: usize) -> Self {
        Self {
            version: GicVersion::V3,
            dist_base,
            cpu_or_redist_base: redist_base,
        }
    }

    #[allow(dead_code)]
    pub const fn version(&self) -> GicVersion {
        self.version
    }

    /// Inicializa Distributor y CPU/Redistributor de forma segura para EL1.
    /// Requiere que las regiones MMIO correspondientes estén mapeadas (por ejemplo en la MMU).
    pub unsafe fn init(&self) {
        match self.version {
            GicVersion::V2 => {
                // Habilita Distributor (Group 0/1)
                let gicd_ctlr = (self.dist_base + GICD_CTLR) as *mut u32;
                let cur_d = read_volatile(gicd_ctlr);
                write_volatile(gicd_ctlr, cur_d | 0x1);

                // Máscara de prioridad mínima (permite todas las prioridades < 0xFF)
                let gicc_pmr = (self.cpu_or_redist_base + GICC_PMR) as *mut u32;
                write_volatile(gicc_pmr, 0xFF);

                // Habilita CPU interface
                let gicc_ctlr = (self.cpu_or_redist_base + GICC_CTLR) as *mut u32;
                let cur_c = read_volatile(gicc_ctlr);
                write_volatile(gicc_ctlr, cur_c | 0x1);
            }
            GicVersion::V3 => {
                // Habilita System Register interface (SRE) si es posible en EL1
                let mut sre: u64;
                core::arch::asm!(
                    "mrs {sre}, icc_sre_el1",
                    sre = out(reg) sre,
                    options(nomem, nostack, preserves_flags)
                );
                sre |= 0x1;
                core::arch::asm!(
                    "msr icc_sre_el1, {sre}",
                    "isb",
                    sre = in(reg) sre,
                    options(nostack, preserves_flags)
                );

                // Despierta el Redistributor (limpia ProcessorSleep = bit 1 y espera ChildrenAsleep = bit 2)
                let waker = (self.cpu_or_redist_base + GICR_WAKER) as *mut u32;
                let mut w = read_volatile(waker);
                w &= !(1 << 1);
                write_volatile(waker, w);
                while (read_volatile(waker) & (1 << 2)) != 0 {
                    core::hint::spin_loop();
                }

                // Habilita Distributor en GICv3 (EnableGrp1NS = bit 1, EnableGrp1A = bit 0 o 0x3)
                let gicd_ctlr = (self.dist_base + GICD_CTLR) as *mut u32;
                let cur_d = read_volatile(gicd_ctlr);
                write_volatile(gicd_ctlr, cur_d | 0x3);

                // Configura prioridad mínima y habilita Group 1 en ICC sysregs
                let pmr: u64 = 0xFF;
                let group_enable: u64 = 0x1;
                core::arch::asm!(
                    "msr icc_pmr_el1, {pmr}",
                    "msr icc_igrpen1_el1, {group_enable}",
                    "isb",
                    pmr = in(reg) pmr,
                    group_enable = in(reg) group_enable,
                    options(nostack, preserves_flags)
                );
            }
        }
    }

    /// Habilita y asigna prioridad media (0x80) a una IRQ dada (por ejemplo `TIMER_PHYS_EL1_IRQ`).
    pub unsafe fn enable_irq(&self, irq: u32) {
        let reg_idx = (irq / 32) as usize;
        let bit_mask: u32 = 1 << (irq % 32);

        match self.version {
            GicVersion::V2 => {
                let prio_ptr = (self.dist_base + GICD_IPRIORITYR0 + (irq as usize)) as *mut u8;
                write_volatile(prio_ptr, 0x80);

                let en_ptr = (self.dist_base + GICD_ISENABLER0 + reg_idx * 4) as *mut u32;
                let cur = read_volatile(en_ptr);
                write_volatile(en_ptr, cur | bit_mask);
            }
            GicVersion::V3 => {
                if irq < 32 {
                    // PPI / SGI viven en el Redistributor
                    let prio_ptr =
                        (self.cpu_or_redist_base + GICR_IPRIORITYR0 + (irq as usize)) as *mut u8;
                    write_volatile(prio_ptr, 0x80);

                    let en_ptr =
                        (self.cpu_or_redist_base + GICR_ISENABLER0 + reg_idx * 4) as *mut u32;
                    let cur = read_volatile(en_ptr);
                    write_volatile(en_ptr, cur | bit_mask);
                } else {
                    // SPI viven en el Distributor
                    let prio_ptr = (self.dist_base + GICD_IPRIORITYR0 + (irq as usize)) as *mut u8;
                    write_volatile(prio_ptr, 0x80);

                    let en_ptr = (self.dist_base + GICD_ISENABLER0 + reg_idx * 4) as *mut u32;
                    let cur = read_volatile(en_ptr);
                    write_volatile(en_ptr, cur | bit_mask);
                }
            }
        }
    }

    #[allow(dead_code)]
    pub unsafe fn disable_irq(&self, irq: u32) {
        let reg_idx = (irq / 32) as usize;
        let bit_mask: u32 = 1 << (irq % 32);
        match self.version {
            GicVersion::V2 => {
                let disable_ptr = (self.dist_base + GICD_ICENABLER0 + reg_idx * 4) as *mut u32;
                write_volatile(disable_ptr, bit_mask);
            }
            GicVersion::V3 => {
                let disable_base = if irq < 32 {
                    self.cpu_or_redist_base + GICR_ICENABLER0
                } else {
                    self.dist_base + GICD_ICENABLER0
                };
                let disable_ptr = (disable_base + reg_idx * 4) as *mut u32;
                write_volatile(disable_ptr, bit_mask);
            }
        }
    }

    /// Lee y reconoce la interrupción activa (`IAR`). Devuelve el ID de IRQ (bits `[9:0]` o `[23:0]`).
    pub unsafe fn ack_irq(&self) -> u32 {
        match self.version {
            GicVersion::V2 => {
                let iar = (self.cpu_or_redist_base + GICC_IAR) as *const u32;
                read_volatile(iar) & 0x03FF
            }
            GicVersion::V3 => {
                let iar: u64;
                core::arch::asm!(
                    "mrs {iar}, icc_iar1_el1",
                    iar = out(reg) iar,
                    options(nomem, nostack, preserves_flags)
                );
                (iar & 0x00FF_FFFF) as u32
            }
        }
    }

    /// Señala el fin de atención de la interrupción (`EOIR`).
    pub unsafe fn end_irq(&self, irq: u32) {
        match self.version {
            GicVersion::V2 => {
                let eoir = (self.cpu_or_redist_base + GICC_EOIR) as *mut u32;
                write_volatile(eoir, irq & 0x03FF);
            }
            GicVersion::V3 => {
                let val: u64 = (irq & 0x00FF_FFFF) as u64;
                core::arch::asm!(
                    "msr icc_eoir1_el1, {val}",
                    "isb",
                    val = in(reg) val,
                    options(nostack, preserves_flags)
                );
            }
        }
    }

    /// Lee `GICD_TYPER` para inspección diagnóstica.
    #[allow(dead_code)]
    pub unsafe fn typer(&self) -> u32 {
        read_volatile((self.dist_base + GICD_TYPER) as *const u32)
    }
}

/// Desenmascara las interrupciones IRQ en EL1 (`DAIF.I = 0`).
pub unsafe fn unmask_el1_irq() {
    core::arch::asm!("msr daifclr, #2", "isb", options(nostack, preserves_flags));
}

/// Enmascara las interrupciones IRQ en EL1 (`DAIF.I = 1`).
#[allow(dead_code)]
pub unsafe fn mask_el1_irq() {
    core::arch::asm!("msr daifset, #2", "isb", options(nostack, preserves_flags));
}
