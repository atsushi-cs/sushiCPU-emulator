use crate::memory::Memory;

pub struct Cpu {
    pub regs: [u32; 32],
    pub pc: u32,
}

impl Cpu {
    pub fn new() -> Self {
        Cpu { regs: [0; 32], pc: 0 }
    }

    pub fn fetch(&self, mem: &Memory) -> u32 {
        mem.read_word(self.pc)
    }

    // TODO: decode(raw) -> Instruction
    // TODO: execute(instr, mem)
}