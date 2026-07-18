#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    // R-type
    Add { rd: u8, rs1: u8, rs2: u8 },
    Sub { rd: u8, rs1: u8, rs2: u8 },
    Sll { rd: u8, rs1: u8, rs2: u8 },
    Slt { rd: u8, rs1: u8, rs2: u8 },
    Sltu { rd: u8, rs1: u8, rs2: u8 },
    Xor { rd: u8, rs1: u8, rs2: u8 },
    Srl { rd: u8, rs1: u8, rs2: u8 },
    Sra { rd: u8, rs1: u8, rs2: u8 },
    Or { rd: u8, rs1: u8, rs2: u8 },
    And { rd: u8, rs1: u8, rs2: u8 },

    // I-type (ALU)
    Addi { rd: u8, rs1: u8, imm: i32 },
    Slti { rd: u8, rs1: u8, imm: i32 },
    Sltiu { rd: u8, rs1: u8, imm: i32 },
    Xori { rd: u8, rs1: u8, imm: i32 },
    Ori { rd: u8, rs1: u8, imm: i32 },
    Andi { rd: u8, rs1: u8, imm: i32 },
    Slli { rd: u8, rs1: u8, shamt: u8 },
    Srli { rd: u8, rs1: u8, shamt: u8 },
    Srai { rd: u8, rs1: u8, shamt: u8 },

    // I-type (loads)
    Lb { rd: u8, rs1: u8, imm: i32 },
    Lh { rd: u8, rs1: u8, imm: i32 },
    Lw { rd: u8, rs1: u8, imm: i32 },
    Lbu { rd: u8, rs1: u8, imm: i32 },
    Lhu { rd: u8, rs1: u8, imm: i32 },

    // I-type (jump/misc)
    Jalr { rd: u8, rs1: u8, imm: i32 },

    // S-type
    Sb { rs1: u8, rs2: u8, imm: i32 },
    Sh { rs1: u8, rs2: u8, imm: i32 },
    Sw { rs1: u8, rs2: u8, imm: i32 },

    // B-type
    Beq { rs1: u8, rs2: u8, imm: i32 },
    Bne { rs1: u8, rs2: u8, imm: i32 },
    Blt { rs1: u8, rs2: u8, imm: i32 },
    Bge { rs1: u8, rs2: u8, imm: i32 },
    Bltu { rs1: u8, rs2: u8, imm: i32 },
    Bgeu { rs1: u8, rs2: u8, imm: i32 },

    // U-type
    Lui { rd: u8, imm: i32 },
    Auipc { rd: u8, imm: i32 },

    // J-type
    Jal { rd: u8, imm: i32 },

    // System
    Ecall,
    Ebreak,

    Illegal { raw: u32 },
}

fn r_fields(raw: u32) -> (u8, u8, u8, u32, u32) {
    let rd = ((raw >> 7) & 0x1f) as u8;
    let rs1 = ((raw >> 15) & 0x1f) as u8;
    let rs2 = ((raw >> 20) & 0x1f) as u8;
    let func3 = (raw >> 12) & 0x7;
    let func7 = (raw >> 25) & 0x7f;
    (rd, rs1, rs2, func3, func7)
}

fn i_fields(raw: u32) -> (u8, u8, u32, i32) {
    let rd = ((raw >> 7) & 0x1f) as u8;
    let rs1 = ((raw >> 15) & 0x1f) as u8;
    let func3 = (raw >> 12) & 0x7;
    let imm = (raw as i32) >> 20;
    (rd, rs1, func3, imm)
}

fn s_fields(raw: u32) -> (u8, u8, u32, i32) {
    let rs1 = ((raw >> 15) & 0x1f) as u8;
    let rs2 = ((raw >> 20) & 0x1f) as u8;
    let func3 = (raw >> 12) & 0x7;
    let imm_lo = (raw >> 7) & 0x1f;
    let imm_hi = (raw >> 25) & 0x7f;
    let imm = (((imm_hi << 5) | imm_lo) as i32) << 20 >> 20;
    (rs1, rs2, func3, imm)
}

fn b_fields(raw: u32) -> (u8, u8, u32, i32) {
    let rs1 = ((raw >> 15) & 0x1f) as u8;
    let rs2 = ((raw >> 20) & 0x1f) as u8;
    let func3 = (raw >> 12) & 0x7;

    let bit11 = (raw >> 7) & 0x1;
    let bit4_1 = (raw >> 8) & 0xf;
    let bit10_5 = (raw >> 25) & 0x3f;
    let bit12 = (raw >> 31) & 0x1;

    let imm = ((bit12 << 12) | (bit11 << 11) | (bit10_5 << 5) | (bit4_1 << 1)) as i32;
   
    let imm = (imm << 19) >> 19;
    (rs1, rs2, func3, imm)
}

fn u_fields(raw: u32) -> (u8, i32) {
    let rd = ((raw >> 7) & 0x1f) as u8;
    let imm = (raw & 0xfffff000) as i32;
    (rd, imm)
}

fn j_fields(raw: u32) -> (u8, i32) {
    let rd = ((raw >> 7) & 0x1f) as u8;

    let bit19_12 = (raw >> 12) & 0xff;
    let bit11 = (raw >> 20) & 0x1;
    let bit10_1 = (raw >> 21) & 0x3ff;
    let bit20 = (raw >> 31) & 0x1;

    let imm = ((bit20 << 20) | (bit19_12 << 12) | (bit11 << 11) | (bit10_1 << 1)) as i32;
    let imm = (imm << 11) >> 11;
    (rd, imm)
}

pub fn decode(raw: u32) -> Instruction {
    let opcode = raw & 0x7f;

    match opcode {
        // R-type: OP
        0b0110011 => {
            let (rd, rs1, rs2, func3, func7) = r_fields(raw);
            match (func3, func7) {
                (0x0, 0x00) => Instruction::Add { rd, rs1, rs2 },
                (0x0, 0x20) => Instruction::Sub { rd, rs1, rs2 },
                (0x1, 0x00) => Instruction::Sll { rd, rs1, rs2 },
                (0x2, 0x00) => Instruction::Slt { rd, rs1, rs2 },
                (0x3, 0x00) => Instruction::Sltu { rd, rs1, rs2 },
                (0x4, 0x00) => Instruction::Xor { rd, rs1, rs2 },
                (0x5, 0x00) => Instruction::Srl { rd, rs1, rs2 },
                (0x5, 0x20) => Instruction::Sra { rd, rs1, rs2 },
                (0x6, 0x00) => Instruction::Or { rd, rs1, rs2 },
                (0x7, 0x00) => Instruction::And { rd, rs1, rs2 },
                _ => Instruction::Illegal { raw },
            }
        }

        // I-type: OP-IMM
        0b0010011 => {
            let (rd, rs1, func3, imm) = i_fields(raw);
            match func3 {
                0x0 => Instruction::Addi { rd, rs1, imm },
                0x2 => Instruction::Slti { rd, rs1, imm },
                0x3 => Instruction::Sltiu { rd, rs1, imm },
                0x4 => Instruction::Xori { rd, rs1, imm },
                0x6 => Instruction::Ori { rd, rs1, imm },
                0x7 => Instruction::Andi { rd, rs1, imm },
                0x1 => {
                    let shamt = ((raw >> 20) & 0x1f) as u8;
                    Instruction::Slli { rd, rs1, shamt }
                }
                0x5 => {
                    let shamt = ((raw >> 20) & 0x1f) as u8;
                    let func7 = (raw >> 25) & 0x7f;
                    if func7 == 0x20 {
                        Instruction::Srai { rd, rs1, shamt }
                    } else {
                        Instruction::Srli { rd, rs1, shamt }
                    }
                }
                _ => Instruction::Illegal { raw },
            }
        }

        // I-type: LOAD
        0b0000011 => {
            let (rd, rs1, func3, imm) = i_fields(raw);
            match func3 {
                0x0 => Instruction::Lb { rd, rs1, imm },
                0x1 => Instruction::Lh { rd, rs1, imm },
                0x2 => Instruction::Lw { rd, rs1, imm },
                0x4 => Instruction::Lbu { rd, rs1, imm },
                0x5 => Instruction::Lhu { rd, rs1, imm },
                _ => Instruction::Illegal { raw },
            }
        }

        // I-type: JALR
        0b1100111 => {
            let (rd, rs1, func3, imm) = i_fields(raw);
            match func3 {
                0x0 => Instruction::Jalr { rd, rs1, imm },
                _ => Instruction::Illegal { raw },
            }
        }

        // S-type: STORE
        0b0100011 => {
            let (rs1, rs2, func3, imm) = s_fields(raw);
            match func3 {
                0x0 => Instruction::Sb { rs1, rs2, imm },
                0x1 => Instruction::Sh { rs1, rs2, imm },
                0x2 => Instruction::Sw { rs1, rs2, imm },
                _ => Instruction::Illegal { raw },
            }
        }

        // B-type: BRANCH
        0b1100011 => {
            let (rs1, rs2, func3, imm) = b_fields(raw);
            match func3 {
                0x0 => Instruction::Beq { rs1, rs2, imm },
                0x1 => Instruction::Bne { rs1, rs2, imm },
                0x4 => Instruction::Blt { rs1, rs2, imm },
                0x5 => Instruction::Bge { rs1, rs2, imm },
                0x6 => Instruction::Bltu { rs1, rs2, imm },
                0x7 => Instruction::Bgeu { rs1, rs2, imm },
                _ => Instruction::Illegal { raw },
            }
        }

        // U-type: LUI
        0b0110111 => {
            let (rd, imm) = u_fields(raw);
            Instruction::Lui { rd, imm }
        }

        // U-type: AUIPC
        0b0010111 => {
            let (rd, imm) = u_fields(raw);
            Instruction::Auipc { rd, imm }
        }

        // J-type: JAL
        0b1101111 => {
            let (rd, imm) = j_fields(raw);
            Instruction::Jal { rd, imm }
        }

        // SYSTEM: ECALL / EBREAK
        0b1110011 => {
            let imm = (raw as i32) >> 20;
            match imm {
                0x0 => Instruction::Ecall,
                0x1 => Instruction::Ebreak,
                _ => Instruction::Illegal { raw },
            }
        }

        _ => Instruction::Illegal { raw },
    }
}
