pub fn get_bit(byte: u8, position: u8) -> bool {
    let mask = 1_u8 << position;
    (byte & mask) > 0
}

pub fn set_bit(byte: &mut u8, position: u8, value: bool) {
    let mask = 1_u8 << position;
    if value {
        *byte |= mask;
    } else {
        *byte &= !mask;
    }
}
