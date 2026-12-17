pub struct ArmTimer {
    freq_hz: u64,
}

impl ArmTimer {
    pub fn new() -> Self {
        let freq_hz = Self::read_freq();
        Self { freq_hz }
    }

    pub fn read_freq() -> u64 {
        let freq: u64;
        unsafe {
            core::arch::asm!(
                "mrs {freq}, cntfrq_el0",
                freq = out(reg) freq,
                options(nomem, nostack, preserves_flags)
            );
        }
        freq
    }

    pub fn read_counter() -> u64 {
        let cnt: u64;
        unsafe {
            core::arch::asm!(
                "isb",
                "mrs {cnt}, cntpct_el0",
                cnt = out(reg) cnt,
                options(nomem, nostack, preserves_flags)
            );
        }
        cnt
    }

    pub fn freq_hz(&self) -> u64 {
        self.freq_hz
    }

    /// Programa el temporizador físico EL1 para expirar tras `ticks` ciclos.
    /// `unmask_irq = true` habilita la señal de interrupción del timer (IMASK = 0).
    pub fn set_interval_ticks(&self, ticks: u64, unmask_irq: bool) {
        let ctl: u64 = if unmask_irq { 1 } else { 1 | (1 << 1) }; // ENABLE=1, IMASK
        let safe_ticks = ticks.max(1);
        unsafe {
            core::arch::asm!(
                "msr cntp_ctl_el0, xzr",
                "msr cntp_tval_el0, {ticks}",
                "msr cntp_ctl_el0, {ctl}",
                "isb",
                ticks = in(reg) safe_ticks,
                ctl = in(reg) ctl,
                options(nostack, preserves_flags)
            );
        }
    }

    /// Programa un intervalo aproximado en milisegundos usando `u128` para evitar pérdida de precisión.
    pub fn set_interval_ms(&self, ms: u64, unmask_irq: bool) {
        if self.freq_hz == 0 || ms == 0 {
            return;
        }
        let ticks_u128 = ((self.freq_hz as u128).saturating_mul(ms as u128)) / 1000u128;
        let ticks = ticks_u128.min(u64::MAX as u128) as u64;
        self.set_interval_ticks(ticks.max(1), unmask_irq);
    }

    /// Reprograma el intervalo en ms manteniendo la interrupción habilitada (IMASK = 0).
    pub fn reload_ms(&self, ms: u64) {
        self.set_interval_ms(ms, true);
    }

    /// Indica si el temporizador ha alcanzado cero (bit ISTATUS = bit 2 de CNTP_CTL_EL0).
    #[allow(dead_code)]
    pub fn is_expired(&self) -> bool {
        let ctl: u64;
        unsafe {
            core::arch::asm!(
                "mrs {ctl}, cntp_ctl_el0",
                ctl = out(reg) ctl,
                options(nomem, nostack, preserves_flags)
            );
        }
        (ctl & (1 << 2)) != 0
    }

    #[allow(dead_code)]
    pub fn disable(&self) {
        unsafe {
            core::arch::asm!(
                "msr cntp_ctl_el0, xzr",
                "isb",
                options(nostack, preserves_flags)
            );
        }
    }
}
