pub const PAGE_SIZE: usize = 4096;
const BITS_PER_WORD: usize = 64;

pub const fn align_up(addr: usize, align: usize) -> usize {
    if align == 0 {
        return addr;
    }
    let rem = addr % align;
    if rem == 0 {
        addr
    } else {
        addr.saturating_add(align - rem)
    }
}

pub const fn pages_for_bytes(bytes: usize) -> usize {
    if bytes == 0 {
        return 0;
    }
    let aligned = align_up(bytes, PAGE_SIZE);
    aligned / PAGE_SIZE
}

pub struct EarlyAllocator {
    next_addr: usize,
    end_addr: usize,
}

impl EarlyAllocator {
    pub const fn new(start_addr: usize, end_addr: usize) -> Self {
        Self {
            next_addr: align_up(start_addr, PAGE_SIZE),
            end_addr,
        }
    }

    pub fn alloc_pages(&mut self, count: usize) -> Option<usize> {
        if count == 0 {
            return None;
        }
        let bytes = count.checked_mul(PAGE_SIZE)?;
        let aligned_start = align_up(self.next_addr, PAGE_SIZE);
        let new_next = aligned_start.checked_add(bytes)?;
        if new_next > self.end_addr {
            return None;
        }
        self.next_addr = new_next;
        Some(aligned_start)
    }
}

pub struct BitmapPageAllocator {
    pool_start: usize,
    pool_end: usize,
    bitmap_ptr: *mut u64,
    bitmap_words: usize,
    total_pages: usize,
    free_pages: usize,
}

impl BitmapPageAllocator {
    /// Inicializa un asignador de páginas basado en bitmap dentro de `[pool_start, pool_end)`.
    /// El propio bitmap se aloja al inicio del pool y se marca como ocupado.
    pub unsafe fn new(pool_start: usize, pool_end: usize) -> Option<Self> {
        let start = align_up(pool_start, PAGE_SIZE);
        let end = pool_end & !(PAGE_SIZE - 1);
        if end <= start {
            return None;
        }

        let total_span = end - start;
        let max_pages = total_span / PAGE_SIZE;
        if max_pages < 2 {
            return None;
        }

        let words = max_pages.div_ceil(BITS_PER_WORD);
        let bitmap_bytes = words.checked_mul(8)?;
        let bitmap_pages = pages_for_bytes(bitmap_bytes);
        if bitmap_pages == 0 || bitmap_pages >= max_pages {
            return None;
        }

        let usable_start = start.checked_add(bitmap_pages.checked_mul(PAGE_SIZE)?)?;
        if usable_start >= end {
            return None;
        }

        let usable_pages = (end - usable_start) / PAGE_SIZE;
        if usable_pages == 0 {
            return None;
        }

        let bitmap_ptr = start as *mut u64;
        for w in 0..words {
            core::ptr::write_volatile(bitmap_ptr.add(w), 0u64);
        }

        let mut alloc = Self {
            pool_start: usable_start,
            pool_end: end,
            bitmap_ptr,
            bitmap_words: words,
            total_pages: usable_pages,
            free_pages: usable_pages,
        };

        let meta_pages = pages_for_bytes(usable_start - start);
        let _ = alloc.mark_range(0, meta_pages, true);
        Some(alloc)
    }

    pub const fn total_pages(&self) -> usize {
        self.total_pages
    }

    pub const fn free_pages_count(&self) -> usize {
        self.free_pages
    }

    pub const fn used_pages_count(&self) -> usize {
        self.total_pages.saturating_sub(self.free_pages)
    }

    unsafe fn get_bit(&self, page_idx: usize) -> bool {
        if page_idx >= self.total_pages {
            return true;
        }
        let word_idx = page_idx / BITS_PER_WORD;
        let bit_idx = page_idx % BITS_PER_WORD;
        if word_idx >= self.bitmap_words {
            return true;
        }
        let word = core::ptr::read_volatile(self.bitmap_ptr.add(word_idx));
        ((word >> bit_idx) & 1) != 0
    }

    unsafe fn set_bit(&mut self, page_idx: usize, used: bool) {
        if page_idx >= self.total_pages {
            return;
        }
        let word_idx = page_idx / BITS_PER_WORD;
        let bit_idx = page_idx % BITS_PER_WORD;
        if word_idx >= self.bitmap_words {
            return;
        }
        let ptr = self.bitmap_ptr.add(word_idx);
        let mut word = core::ptr::read_volatile(ptr);
        let mask = 1u64 << bit_idx;
        let prev_used = (word & mask) != 0;
        if used {
            word |= mask;
            if !prev_used {
                self.free_pages = self.free_pages.saturating_sub(1);
            }
        } else {
            word &= !mask;
            if prev_used {
                self.free_pages = self.free_pages.saturating_add(1);
            }
        }
        core::ptr::write_volatile(ptr, word);
    }

    unsafe fn mark_range(&mut self, start_idx: usize, count: usize, used: bool) -> bool {
        let end_idx = match start_idx.checked_add(count) {
            Some(v) => v,
            None => return false,
        };
        if end_idx > self.total_pages {
            return false;
        }
        let mut i = start_idx;
        while i < end_idx {
            self.set_bit(i, used);
            i += 1;
        }
        true
    }

    pub fn alloc_pages(&mut self, count: usize) -> Option<usize> {
        if count == 0 || count > self.free_pages || count > self.total_pages {
            return None;
        }

        let mut run_start = 0usize;
        let mut run_len = 0usize;
        let mut idx = 0usize;

        while idx < self.total_pages {
            let is_used = unsafe { self.get_bit(idx) };
            if !is_used {
                if run_len == 0 {
                    run_start = idx;
                }
                run_len += 1;
                if run_len == count {
                    let ok = unsafe { self.mark_range(run_start, count, true) };
                    if !ok {
                        return None;
                    }
                    let addr = self.pool_start.checked_add(run_start.checked_mul(PAGE_SIZE)?)?;
                    if addr >= self.pool_end {
                        return None;
                    }
                    return Some(addr);
                }
            } else {
                run_len = 0;
            }
            idx += 1;
        }

        None
    }

    pub fn free_pages(&mut self, addr: usize, count: usize) -> bool {
        if count == 0 || addr < self.pool_start || addr >= self.pool_end {
            return false;
        }
        if (addr - self.pool_start) % PAGE_SIZE != 0 {
            return false;
        }
        let start_idx = (addr - self.pool_start) / PAGE_SIZE;
        let end_idx = match start_idx.checked_add(count) {
            Some(v) => v,
            None => return false,
        };
        if end_idx > self.total_pages {
            return false;
        }

        let mut i = start_idx;
        while i < end_idx {
            if !unsafe { self.get_bit(i) } {
                return false;
            }
            i += 1;
        }

        unsafe { self.mark_range(start_idx, count, false) }
    }
}

pub struct KernelHeap {
    slab_start: usize,
    slab_end: usize,
    cursor: usize,
    allocated_pages: usize,
    used_bytes: usize,
}

impl KernelHeap {
    pub const fn new() -> Self {
        Self {
            slab_start: 0,
            slab_end: 0,
            cursor: 0,
            allocated_pages: 0,
            used_bytes: 0,
        }
    }

    pub const fn used_bytes(&self) -> usize {
        self.used_bytes
    }

    pub const fn allocated_pages_count(&self) -> usize {
        self.allocated_pages
    }

    fn grow(
        &mut self,
        page_alloc: &mut BitmapPageAllocator,
        min_bytes: usize,
    ) -> bool {
        let req_pages = pages_for_bytes(min_bytes).max(1);
        let Some(addr) = page_alloc.alloc_pages(req_pages) else {
            return false;
        };
        let Some(span) = req_pages.checked_mul(PAGE_SIZE) else {
            return false;
        };
        let Some(end) = addr.checked_add(span) else {
            return false;
        };

        if self.slab_start == 0 {
            self.slab_start = addr;
            self.cursor = addr;
        } else if addr == self.slab_end {
            // Continuo con el slab anterior
        } else {
            // Nuevo bloque no contiguo: reinicia cursor en este nuevo slab
            self.slab_start = addr;
            self.cursor = addr;
        }

        self.slab_end = end;
        self.allocated_pages = self.allocated_pages.saturating_add(req_pages);
        true
    }

    pub fn alloc_bytes(
        &mut self,
        page_alloc: &mut BitmapPageAllocator,
        size: usize,
        align: usize,
    ) -> Option<*mut u8> {
        if size == 0 || align == 0 || !align.is_power_of_two() || align > PAGE_SIZE {
            return None;
        }

        let mut aligned = align_up(self.cursor, align);
        let mut next = aligned.checked_add(size)?;

        if self.slab_start == 0 || next > self.slab_end {
            if !self.grow(page_alloc, size.saturating_add(align)) {
                return None;
            }
            aligned = align_up(self.cursor, align);
            next = aligned.checked_add(size)?;
            if next > self.slab_end {
                return None;
            }
        }

        self.cursor = next;
        self.used_bytes = self.used_bytes.saturating_add(size);
        Some(aligned as *mut u8)
    }

    pub fn reset(&mut self, page_alloc: &mut BitmapPageAllocator) {
        if self.slab_start != 0 && self.allocated_pages > 0 {
            let _ = page_alloc.free_pages(self.slab_start, self.allocated_pages);
        }
        self.slab_start = 0;
        self.slab_end = 0;
        self.cursor = 0;
        self.allocated_pages = 0;
        self.used_bytes = 0;
    }
}
