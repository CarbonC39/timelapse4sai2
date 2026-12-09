use crate::{process::ProcessMemory, sai::builds::preview_2026_07_02b::SESSION_OFFSET};

pub(crate) const BASE: usize = 0x100;
pub(crate) const SENTINEL: usize = 0x1000;
pub(crate) const CANVAS: usize = 0x2000;
pub(crate) const SLOT: usize = 0x3000;
pub(crate) const MAP: usize = 0x4000;
pub(crate) const TREE: usize = 0x5000;
pub(crate) const ROW: usize = 0x6000;
pub(crate) const TILE0: usize = 0x7000;
pub(crate) const TILE1: usize = 0x47000;

pub(crate) struct FakeMemory(pub(crate) Vec<u8>);

impl FakeMemory {
    pub(crate) fn new() -> Self {
        Self(vec![0; 5 * 1024 * 1024])
    }

    pub(crate) fn put(&mut self, address: usize, bytes: &[u8]) {
        self.0[address..address + bytes.len()].copy_from_slice(bytes);
    }

    pub(crate) fn u32(&mut self, address: usize, value: u32) {
        self.put(address, &value.to_le_bytes());
    }

    pub(crate) fn ptr(&mut self, address: usize, value: usize) {
        self.put(address, &(value as u64).to_le_bytes());
    }

    pub(crate) fn utf16(&mut self, address: usize, value: &str) {
        for (i, unit) in value.encode_utf16().enumerate() {
            self.put(address + i * 2, &unit.to_le_bytes());
        }
    }
}

impl ProcessMemory for FakeMemory {
    fn read_into(&self, address: usize, dst: &mut [u8]) -> Result<(), String> {
        let end = address.checked_add(dst.len()).ok_or("address overflow")?;
        let src = self
            .0
            .get(address..end)
            .ok_or_else(|| format!("out of range read at {address:#x}"))?;
        dst.copy_from_slice(src);
        Ok(())
    }
}

pub(crate) fn fixture() -> FakeMemory {
    let mut mem = FakeMemory::new();
    // Session -> sentinel -> canvas -> null. The sentinel itself is omitted.
    mem.ptr(BASE + SESSION_OFFSET, SENTINEL);
    mem.ptr(SENTINEL, CANVAS);
    mem.ptr(CANVAS, 0);

    mem.u32(CANVAS + 0x20, 42);
    mem.ptr(CANVAS + 0x28, SLOT);
    mem.u32(CANVAS + 0x250, 257);
    mem.u32(CANVAS + 0x254, 1);
    mem.utf16(CANVAS + 0x2ac, "synthetic");
    mem.utf16(CANVAS + 0x4ac, "synthetic.sai");

    mem.ptr(SLOT, MAP);
    mem.ptr(MAP + 8, TREE);
    mem.u32(MAP + 0x10, 257);
    mem.u32(MAP + 0x14, 1);
    mem.u32(MAP + 0x18, 2);
    mem.u32(MAP + 0x1c, 1);
    mem.ptr(TREE, ROW);
    mem.ptr(ROW, TILE0);
    mem.ptr(ROW + 8, TILE1);

    // Distinct BGRA values at the left edge, tile boundary, and crop edge.
    mem.put(TILE0, &[30, 20, 10, 255]);
    mem.put(TILE0 + 255 * 4, &[60, 50, 40, 255]);
    mem.put(TILE1, &[90, 80, 70, 255]);
    mem
}

/// Isolated fixture for the 2026-10-19 layout. It deliberately writes no
/// legacy-preview session or canvas fields, so profile mixups fail closed.
pub(crate) fn renovated_fixture() -> FakeMemory {
    let mut mem = FakeMemory::new();
    mem.ptr(BASE + 0x47a380, SENTINEL);
    mem.ptr(SENTINEL, CANVAS);
    mem.ptr(CANVAS, 0);

    mem.u32(CANVAS + 0x28, 257);
    mem.u32(CANVAS + 0x2c, 1);
    mem.ptr(CANVAS + 0x48, SLOT);
    mem.u32(CANVAS + 0x180, 2);
    mem.u32(CANVAS + 0x184, 1);
    mem.utf16(CANVAS + 0x8f8, "renovated synthetic");
    mem.utf16(CANVAS + 0xb00, "renovated.sai");

    mem.ptr(SLOT, MAP);
    mem.ptr(MAP + 8, TREE);
    mem.u32(MAP + 0x10, 257);
    mem.u32(MAP + 0x14, 1);
    mem.u32(MAP + 0x18, 2);
    mem.u32(MAP + 0x1c, 1);
    mem.ptr(TREE, ROW);
    mem.ptr(ROW, TILE0);
    mem.ptr(ROW + 8, TILE1);
    mem.put(TILE0, &[30, 20, 10, 255]);
    mem.put(TILE0 + 255 * 4, &[60, 50, 40, 255]);
    mem.put(TILE1, &[90, 80, 70, 255]);

    mem
}
