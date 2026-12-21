#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum BoardId {
    Virt,
    Lavender,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FramebufferConfig {
    pub base: usize,
    pub width: usize,
    pub height: usize,
    pub stride_pixels: usize,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BoardConfig {
    pub id: BoardId,
    pub name: &'static str,
    pub uart_base: usize,
    pub memory_start: usize,
    pub memory_end: usize,
    pub mmio_start: usize,
    pub mmio_end: usize,
    pub framebuffer: Option<FramebufferConfig>,
}

#[allow(dead_code)]
pub const VIRT_BOARD: BoardConfig = BoardConfig {
    id: BoardId::Virt,
    name: "virt",
    uart_base: 0x0900_0000,
    memory_start: 0x4000_0000,
    memory_end: 0x6000_0000,
    mmio_start: 0x0800_0000,
    mmio_end: 0x0A00_0000,
    framebuffer: None,
};

#[allow(dead_code)]
pub const LAVENDER_BOARD_PROFILE: BoardConfig = BoardConfig {
    id: BoardId::Lavender,
    name: "lavender",
    uart_base: 0x0900_0000,
    memory_start: 0x4000_0000,
    memory_end: 0x6000_0000,
    mmio_start: 0x0800_0000,
    mmio_end: 0x0A00_0000,
    framebuffer: None,
};

#[cfg(feature = "board-lavender")]
pub const fn active_board() -> &'static BoardConfig {
    &LAVENDER_BOARD_PROFILE
}

#[cfg(not(feature = "board-lavender"))]
pub const fn active_board() -> &'static BoardConfig {
    &VIRT_BOARD
}
