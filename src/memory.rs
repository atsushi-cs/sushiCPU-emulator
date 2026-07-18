pub struct Memory {
    data: Vec<u8>,
}

impl Memory {
    pub fn new(size: usize) -> Self {
        Memory { data: vec![0; size] }
    }

    pub fn load(&mut self, addr: u32, bytes: &[u8]) {
        let start = addr as usize;
        self.data[start..start + bytes.len()].copy_from_slice(bytes);
    }

    pub fn read_word(&self, addr: u32) -> u32 {

        let addr = addr as usize;

        let first = self.data[addr] as u32;
        let mut second = self.data[addr + 1] as u32;
        let mut third = self.data[addr + 2] as u32;
        let mut fourth = self.data[addr + 3] as u32;

        second = second << 8;
        third = third << 16;
        fourth = fourth << 24;

        return first | second | third | fourth;
    }

    pub fn read_byte(&self, addr: u32) -> u8 {
        let addr: usize = addr as usize;

        return self.data[addr];
    }

    pub fn read_half(&self, addr: u32) -> u16 {
        let addr: usize = addr as usize;
        let mut first = self.data[addr] as u16;
        let mut second =self.data[addr + 1] as u16;

        second = second << 8;

        return first | second;
    }

    pub fn write_word(&mut self, addr: u32, value: u32) {
        let addr: usize = addr as usize;
        let value = value.to_le_bytes();

        self.data[addr] = value[0];
        self.data[addr + 1] = value[1];
        self.data[addr + 2] = value[2];
        self.data[addr + 3] = value[3];

    }

    pub fn write_byte(&mut self, addr: u32, value: u8) {
        let addr = addr as usize;
        self.data[addr] = value

    }

    pub fn write_half(&mut self, addr: u32, value: u16) {
        let addr = addr as usize;
        let value = value.to_le_bytes();
        self.data[addr] = value[0];
        self.data[addr + 1] = value[1];
        
    }

} 
