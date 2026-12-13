#[derive(Debug)]
pub struct RegisterFile {
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub h: u8,
    pub l: u8,
    pub a: u8,
    pub flags: Flags,
    pub pc: u16,
    pub sp: u16,
}

impl RegisterFile {
    pub fn new() -> Self {
        Self {
            b: 0,
            c: 0,
            d: 0,
            e: 0,
            h: 0,
            l: 0,
            a: 0,
            flags: Flags::from(0),
            pc: 0,
            sp: 0,
        }
    }
    pub fn bc(&self) -> u16 {
        u16::from_be_bytes([self.b, self.c])
    }
    pub fn set_bc(&mut self, val: u16) {
        [self.b, self.c] = val.to_be_bytes();
    }
    pub fn de(&self) -> u16 {
        u16::from_be_bytes([self.d, self.e])
    }
    pub fn set_de(&mut self, val: u16) {
        [self.d, self.e] = val.to_be_bytes();
    }
    pub fn hl(&self) -> u16 {
        u16::from_be_bytes([self.h, self.l])
    }
    pub fn set_hl(&mut self, hl: u16) {
        [self.h, self.l] = hl.to_be_bytes();
    }
    pub fn af(&self) -> u16 {
        u16::from_be_bytes([self.a, self.flags.as_u8()])
    }
    pub fn set_af(&mut self, val: u16) {
        let [a, f] = val.to_be_bytes();
        self.a = a;
        self.flags = f.into();
    }
}

#[derive(Debug)]
pub struct Flags {
    pub zero: bool,
    pub subtract: bool,
    pub half_carry: bool,
    pub carry: bool,
}

impl Flags {
    pub fn as_u8(&self) -> u8 {
        ((self.zero as u8) << 7)
            | ((self.subtract as u8) << 6)
            | ((self.half_carry as u8) << 5)
            | ((self.carry as u8) << 4)
    }
}

impl From<u8> for Flags {
    fn from(value: u8) -> Self {
        Self {
            zero: (value >> 7) & 1 != 0,
            subtract: (value >> 6) & 1 != 0,
            half_carry: (value >> 5) & 1 != 0,
            carry: (value >> 4) & 1 != 1,
        }
    }
}
