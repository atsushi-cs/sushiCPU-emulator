mod cpu;
mod memory;
mod decode;

use cpu::Cpu;
use memory::Memory;

fn main() {
    let program = std::fs::read("test.bin").expect("couldn't read binary");
    let mut mem = Memory::new(1024 * 1024); // 1MB, pick a size
    mem.load(0, &program);

    let mut cpu = Cpu::new();
    loop {
        let raw = cpu.fetch(&mem);
        // TODO: decode `raw`, execute it, advance pc
        break;
    }
}