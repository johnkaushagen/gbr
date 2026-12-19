use crate::Bus;

mod registers;
use registers::RegisterFile;

#[derive(Debug)]
pub struct Cpu {
    rf: RegisterFile,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            rf: RegisterFile::new(),
        }
    }

    pub fn skip_bootrom(&mut self) {
        self.rf.pc = 0x200;
    }

    pub fn cycle_instruction<B: Bus>(&mut self, bus: &mut B) -> Result<usize, String> {
        let addr = self.rf.pc;
        let opcode = self.fetch_byte(bus);
        match opcode {
            0x00 => Ok(4),

            // 8-bit reg,imm loads
            0x06 | 0x0e | 0x16 | 0x1e | 0x26 | 0x2e | 0x36 | 0x3e => {
                let n8 = self.fetch_byte(bus);
                let dst = (opcode >> 3) & 0b111;
                self.write8(bus, dst, n8);
                Ok(if dst == 6 { 12 } else { 8 })
            }

            // 16-bit reg,imm loads
            0x01 => {
                let bc = self.fetch_word(bus);
                self.rf.set_bc(bc);
                Ok(12)
            }
            0x11 => {
                let de = self.fetch_word(bus);
                self.rf.set_de(de);
                Ok(12)
            }
            0x21 => {
                let hl = self.fetch_word(bus);
                self.rf.set_hl(hl);
                Ok(12)
            }
            0x31 => {
                self.rf.sp = self.fetch_word(bus);
                Ok(12)
            }

            // 8-bit register-register loads
            0x40..=0x75 | 0x77..0x80 => {
                let src = opcode & 0b111;
                let dst = (opcode >> 3) & 0b111;
                let val = self.read8(bus, src);
                self.write8(bus, dst, val);
                Ok(if dst == 0x06 || src == 0x06 { 8 } else { 4 })
            }
            _ => todo!("opcode {opcode:#04x}; ({addr:#06x})"),
        }
    }

    pub fn read8<B: Bus>(&mut self, bus: &mut B, idx: u8) -> u8 {
        match idx {
            0 => self.rf.b,
            1 => self.rf.c,
            2 => self.rf.d,
            3 => self.rf.e,
            4 => self.rf.h,
            5 => self.rf.l,
            6 => bus.read(self.rf.hl()),
            7 => self.rf.a,
            _ => panic!("invalid register index {idx} in 'cpu.read8'"),
        }
    }
    pub fn write8<B: Bus>(&mut self, bus: &mut B, idx: u8, val: u8) {
        match idx {
            0 => self.rf.b = val,
            1 => self.rf.c = val,
            2 => self.rf.d = val,
            3 => self.rf.e = val,
            4 => self.rf.h = val,
            5 => self.rf.l = val,
            6 => bus.write(self.rf.hl(), val),
            7 => self.rf.a = val,
            _ => panic!("invalid register index {idx} in 'cpu.write8'"),
        }
    }

    pub fn fetch_byte<B: Bus>(&mut self, bus: &mut B) -> u8 {
        let addr = self.rf.pc;
        self.rf.pc = self.rf.pc.wrapping_add(1);
        bus.read(addr)
    }

    pub fn fetch_word<B: Bus>(&mut self, bus: &mut B) -> u16 {
        let word_lo = self.fetch_byte(bus);
        let word_hi = self.fetch_byte(bus);
        u16::from_le_bytes([word_lo, word_hi])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_8bit_reg_imm_loads() {
        let mut cpu = Cpu::new();
        let mut test_bus = [0u8; 0x10000];
        cpu.rf.set_hl(0xffff);
        test_bus[..0x0010].copy_from_slice(&[
            0x06, 0xab, 0x0e, 0xab, 0x16, 0xab, 0x1e, 0xab, 0x26, 0xab, 0x2e, 0xab, 0x36, 0xab,
            0x3e, 0xab,
        ]);

        let tstates = match cpu.cycle_instruction(&mut test_bus) {
            Ok(n) => n,
            Err(e) => panic!("{e}"),
        };
        assert_eq!(cpu.rf.b, 0xab);
        assert_eq!(tstates, 8);
        let tstates = match cpu.cycle_instruction(&mut test_bus) {
            Ok(n) => n,
            Err(e) => panic!("{e}"),
        };
        assert_eq!(cpu.rf.c, 0xab);
        assert_eq!(tstates, 8);
        let tstates = match cpu.cycle_instruction(&mut test_bus) {
            Ok(n) => n,
            Err(e) => panic!("{e}"),
        };
        assert_eq!(cpu.rf.d, 0xab);
        assert_eq!(tstates, 8);
        let tstates = match cpu.cycle_instruction(&mut test_bus) {
            Ok(n) => n,
            Err(e) => panic!("{e}"),
        };
        assert_eq!(cpu.rf.e, 0xab);
        assert_eq!(tstates, 8);
        let tstates = match cpu.cycle_instruction(&mut test_bus) {
            Ok(n) => n,
            Err(e) => panic!("{e}"),
        };
        assert_eq!(cpu.rf.h, 0xab);
        assert_eq!(tstates, 8);
        let tstates = match cpu.cycle_instruction(&mut test_bus) {
            Ok(n) => n,
            Err(e) => panic!("{e}"),
        };
        assert_eq!(cpu.rf.l, 0xab);
        assert_eq!(tstates, 8);
        cpu.rf.set_hl(0xffff);
        let tstates = match cpu.cycle_instruction(&mut test_bus) {
            Ok(n) => n,
            Err(e) => panic!("{e}"),
        };
        assert_eq!(test_bus[0xffff], 0xab);
        assert_eq!(tstates, 12);
        let tstates = match cpu.cycle_instruction(&mut test_bus) {
            Ok(n) => n,
            Err(e) => panic!("{e}"),
        };
        assert_eq!(cpu.rf.a, 0xab);
        assert_eq!(tstates, 8);
    }
    #[test]
    fn test_16bit_register_loads() {
        let mut cpu = Cpu::new();
        let mut test_bus = [0u8; 0x10000];
        test_bus[..12].copy_from_slice(&[
            0x01, 0xcd, 0xab, 0x11, 0xef, 0x01, 0x21, 0x45, 0x23, 0x31, 0x89, 0x67,
        ]);
        test_bus[0] = 0x01;
        test_bus[1] = 0xcd;
        test_bus[2] = 0xab;
        let tstates = match cpu.cycle_instruction(&mut test_bus) {
            Ok(n) => n,
            Err(e) => panic!("{e}"),
        };
        assert_eq!(cpu.rf.bc(), 0xabcd);
        assert_eq!(tstates, 12);
        assert_eq!(cpu.rf.pc, 0x03);

        let tstates = match cpu.cycle_instruction(&mut test_bus) {
            Ok(n) => n,
            Err(e) => panic!("{e}"),
        };
        assert_eq!(cpu.rf.de(), 0x01ef);
        assert_eq!(tstates, 12);
        assert_eq!(cpu.rf.pc, 0x06);

        let tstates = match cpu.cycle_instruction(&mut test_bus) {
            Ok(n) => n,
            Err(e) => panic!("{e}"),
        };
        assert_eq!(cpu.rf.hl(), 0x2345);
        assert_eq!(tstates, 12);
        assert_eq!(cpu.rf.pc, 0x09);

        let tstates = match cpu.cycle_instruction(&mut test_bus) {
            Ok(n) => n,
            Err(e) => panic!("{e}"),
        };
        assert_eq!(cpu.rf.sp, 0x6789);
        assert_eq!(tstates, 12);
        assert_eq!(cpu.rf.pc, 0x0c);
    }
    #[test]
    fn test_fetch_byte() {
        let mut cpu = Cpu::new();
        let mut test_bus = [0u8; 0x10000];
        test_bus[0] = 0xab;
        assert_eq!(cpu.rf.pc, 0);
        let byte = cpu.fetch_byte(&mut test_bus);
        assert_eq!(byte, 0xab);
        assert_eq!(cpu.rf.pc, 0x01);
    }

    #[test]
    fn test_fetch_word() {
        let mut cpu = Cpu::new();
        let mut test_bus = [0u8; 0x10000];
        test_bus[0] = 0xab;
        test_bus[1] = 0x4f;
        assert_eq!(cpu.rf.pc, 0);
        let word = cpu.fetch_word(&mut test_bus);
        assert_eq!(word, 0x4fab);
        assert_eq!(cpu.rf.pc, 0x02);
    }
}
