pub const PAGE_SIZE: usize = 4096;

pub const fn align_up(addr: usize, align: usize) -> usize {
    if align == 0 {
        return addr;
    }
    let rem = addr % align;
    if rem == 0 {
        addr
    } else {
        addr + (align - rem)
    }
}

pub const fn align_down(addr: usize, align: usize) -> usize {
    if align == 0 {
        return addr;
    }
    addr - (addr % align)
}

pub struct EarlyAllocator {
    next_addr: usize,
    end_addr: usize,
}

impl EarlyAllocator {
    pub const fn new(start_addr: usize, end_addr: usize) -> Self {
        Self {
            next_addr: start_addr,
            end_addr,
        }
    }

    pub fn alloc(&mut self, size: usize, align: usize) -> Option<usize> {
        let aligned = align_up(self.next_addr, align);
        let new_next = aligned.checked_add(size)?;
        if new_next > self.end_addr {
            return None;
        }
        self.next_addr = new_next;
        Some(aligned)
    }

    pub fn alloc_pages(&mut self, page_count: usize) -> Option<usize> {
        let total_size = page_count.checked_mul(PAGE_SIZE)?;
        self.alloc(total_size, PAGE_SIZE)
    }
}

pub struct BitmapPageAllocator {
    pool_start: usize,
    total_pages: usize,
    free_pages: usize,
    bitmap_ptr: *mut u8,
    bitmap_bytes: usize,
}

impl BitmapPageAllocator {
    /// Inicializa un asignador por bitmap sobre [start_addr, end_addr).
    /// Las páginas ocupadas por el propio bitmap quedan marcadas como usadas.
    pub unsafe fn new(start_addr: usize, end_addr: usize) -> Option<Self> {
        let aligned_start = align_up(start_addr, PAGE_SIZE);
        let aligned_end = align_down(end_addr, PAGE_SIZE);
        if aligned_end <= aligned_start {
            return None;
        }

        let raw_pages = (aligned_end - aligned_start) / PAGE_SIZE;
        if raw_pages == 0 {
            return None;
        }

        let bitmap_bytes = (raw_pages + 7) / 8;
        let reserved_for_bitmap = align_up(bitmap_bytes, PAGE_SIZE);
        let meta_pages = reserved_for_bitmap / PAGE_SIZE;

        if meta_pages >= raw_pages {
            return None;
        }

        let bitmap_ptr = aligned_start as *mut u8;
        let mut i = 0;
        while i < reserved_for_bitmap {
            *bitmap_ptr.add(i) = 0;
            i += 1;
        }

        let mut alloc = Self {
            pool_start: aligned_start,
            total_pages: raw_pages,
            free_pages: raw_pages,
            bitmap_ptr,
            bitmap_bytes,
        };

        let _ = alloc.mark_range_used(0, meta_pages);
        Some(alloc)
    }

    unsafe fn is_bit_set(&self, page_idx: usize) -> bool {
        let byte_idx = page_idx / 8;
        let bit_mask = 1u8 << (page_idx % 8);
        (*self.bitmap_ptr.add(byte_idx) & bit_mask) != 0
    }

    unsafe fn set_bit(&mut self, page_idx: usize) {
        let byte_idx = page_idx / 8;
        let bit_mask = 1u8 << (page_idx % 8);
        *self.bitmap_ptr.add(byte_idx) |= bit_mask;
    }

    unsafe fn clear_bit(&mut self, page_idx: usize) {
        let byte_idx = page_idx / 8;
        let bit_mask = 1u8 << (page_idx % 8);
        *self.bitmap_ptr.add(byte_idx) &= !bit_mask;
    }

    unsafe fn mark_range_used(&mut self, start_idx: usize, count: usize) -> Option<usize> {
        if count == 0 || start_idx.checked_add(count)? > self.total_pages {
            return None;
        }
        let mut i = 0;
        while i < count {
            self.set_bit(start_idx + i);
            i += 1;
        }
        self.free_pages = self.free_pages.saturating_sub(count);
        Some(self.pool_start + (start_idx * PAGE_SIZE))
    }

    pub fn alloc_pages(&mut self, count: usize) -> Option<usize> {
        if count == 0 || count > self.free_pages || count > self.total_pages {
            return None;
        }

        unsafe {
            let mut idx = 0;
            while idx + count <= self.total_pages {
                if !self.is_bit_set(idx) {
                    let mut run = 1;
                    while run < count && !self.is_bit_set(idx + run) {
                        run += 1;
                    }
                    if run == count {
                        return self.mark_range_used(idx, count);
                    }
                    idx += run;
                } else {
                    idx += 1;
                }
            }
        }

        None
    }

    pub fn free_pages(&mut self, addr: usize, count: usize) -> bool {
        if count == 0 || addr < self.pool_start || (addr % PAGE_SIZE) != 0 {
            return false;
        }

        let start_idx = (addr - self.pool_start) / PAGE_SIZE;
        let end_idx = match start_idx.checked_add(count) {
            Some(v) if v <= self.total_pages => v,
            _ => return false,
        };

        unsafe {
            let bitmap_pages = align_up(self.bitmap_bytes, PAGE_SIZE) / PAGE_SIZE;
            if start_idx < bitmap_pages {
                return false;
            }

            let mut i = start_idx;
            while i < end_idx {
                if self.is_bit_set(i) {
                    self.clear_bit(i);
                    self.free_pages += 1;
                }
                i += 1;
            }
        }

        true
    }

    pub fn total_pages(&self) -> usize {
        self.total_pages
    }

    pub fn free_pages_count(&self) -> usize {
        self.free_pages
    }

    pub fn used_pages_count(&self) -> usize {
        self.total_pages.saturating_sub(self.free_pages)
    }
}

pub struct KernelHeap {
    current_start: usize,
    current_ptr: usize,
    current_end: usize,
    allocated_pages: usize,
}

impl KernelHeap {
    pub const fn new() -> Self {
        Self {
            current_start: 0,
            current_ptr: 0,
            current_end: 0,
            allocated_pages: 0,
        }
    }

    pub fn alloc_bytes(
        &mut self,
        page_alloc: &mut BitmapPageAllocator,
        size: usize,
        align: usize,
    ) -> Option<usize> {
        if size == 0 {
            return None;
        }
        let effective_align = if align == 0 { 1 } else { align };
        let aligned_ptr = align_up(self.current_ptr, effective_align);
        let next_ptr = aligned_ptr.checked_add(size)?;

        if next_ptr <= self.current_end {
            self.current_ptr = next_ptr;
            return Some(aligned_ptr);
        }

        let needed_bytes = align_up(size, PAGE_SIZE);
        let pages_needed = (needed_bytes / PAGE_SIZE).max(1);
        let slab_addr = page_alloc.alloc_pages(pages_needed)?;

        self.current_start = slab_addr;
        self.current_ptr = slab_addr;
        self.current_end = slab_addr.checked_add(pages_needed.checked_mul(PAGE_SIZE)?)?;
        self.allocated_pages = self.allocated_pages.saturating_add(pages_needed);

        let first_aligned = align_up(self.current_ptr, effective_align);
        let after_alloc = first_aligned.checked_add(size)?;
        if after_alloc > self.current_end {
            return None;
        }

        self.current_ptr = after_alloc;
        Some(first_aligned)
    }

    pub fn reset(&mut self, page_alloc: &mut BitmapPageAllocator) {
        if self.current_start != 0 && self.allocated_pages > 0 {
            let _ = page_alloc.free_pages(self.current_start, self.allocated_pages);
        }
        self.current_start = 0;
        self.current_ptr = 0;
        self.current_end = 0;
        self.allocated_pages = 0;
    }

    pub fn used_bytes(&self) -> usize {
        if self.current_ptr > self.current_start {
            self.current_ptr - self.current_start
        } else {
            0
        }
    }

    pub fn allocated_pages_count(&self) -> usize {
        self.allocated_pages
    }
}
