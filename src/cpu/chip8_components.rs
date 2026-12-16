/// A struct containing components for the operation of a 
/// Chip8-compatible machine.
#[derive(Debug, Clone)]
pub struct Chip8Components {
    // timers and frequencies
    pub delay_timer: u8, // delay timer, 
    pub sound_timer: u8, // sound timer, beeps if not zero

    // registers and stack
    /// pointer to the current instruction
    pub program_counter: u16, 
    /// pointer for pointing at locations in memory
    pub index_register: u16, 
    /// stack for calling and returning form subroutines
    pub stack: Vec<u16>, 
    /// registers, VF is commonly used as a flag register.
    pub registers: [u8; 16],
}

/// Default generation for the Chip8Components struct.
impl Default for Chip8Components {
    fn default() -> Self {
        Self {
            delay_timer: 0,
            sound_timer: 0,
            program_counter: 0,
            index_register: 0,
            stack: vec![0; 16],
            registers: [0; 16],
        }
    }
}