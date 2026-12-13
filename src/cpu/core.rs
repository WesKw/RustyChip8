#![allow(arithmetic_overflow)]

use core::time;
use std::fs;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH, Instant};
use std::thread::sleep;

use crate::display::Display;
use crate::cpu::chip8_components::Chip8Components;
use crate::memory::Memory;
use crate::launch_arguments::Args;
use crate::cpu::opcodes::{ArithmeticCode, NibbleCode, ManipCode};
use actually_beep::beep_with_hz_and_millis;
use rand::{Rng, RngExt};
use crossterm::event::{read, Event, KeyCode, KeyEventKind};

struct DecodeData {
    immediate_mem_address: u16,
    opcode: u8,
    first_byte: u8,
    second_byte: u8,
    register_x: u8,
    register_y: u8,
    constant: u8,
}

fn get_key_value(key: char) -> usize {
    match key {
        '1' => { 0x1 },
        '2' => { 0x2 },
        '3' => { 0x3 },
        '4' => { 0xC },

        'q' => { 0x4 },
        'w' => { 0x5 },
        'e' => { 0x6 },
        'r' => { 0xD },

        'a' => { 0x7 },
        's' => { 0x8 },
        'd' => { 0x9 },
        'f' => { 0xE },

        'z' => { 0xA },
        'x' => { 0x0 },
        'c' => { 0xB },
        'v' => { 0xF },
        _ => { 0x0 }
    }
}

// Clears the screen.
fn clear_screen(display: &mut Display) {
    // println!("Clearing screen");
    display.clear_buffer();
}

fn return_from_subroutine(components: &mut Chip8Components) {
    components.program_counter = components.stack.pop().unwrap();
}

// calls the subroutine at address
fn jump_to_subroutine(components: &mut Chip8Components, address: u16) {
    if components.stack.len() == 15 {
        panic!("Stack overflow!");
    }

    components.stack.push(components.program_counter);
    components.program_counter = address;
}

// Sets the program counter to an address.
fn jump(components: &mut Chip8Components, address: u16) {
    // println!("Jumping to {:x}", address);
    components.program_counter = address;
}

// skips one instruction if the value in vx is equal to nn.
fn branch_eq(components: &mut Chip8Components, x: u8, nn: u8) {
    let vx_value = components.registers[x as usize];
    if vx_value == nn {
        components.program_counter += 2;
    }
}

fn branch_ne(components: &mut Chip8Components, x: u8, nn: u8) {
    let vx_value: u8 = components.registers[x as usize];
    if vx_value != nn {
        components.program_counter += 2;
    }
}

fn branch_req(components: &mut Chip8Components, x: u8, y: u8) {
    let vx_value = components.registers[x as usize];
    let vy_value: u8 = components.registers[y as usize];
    if vx_value == vy_value {
        components.program_counter += 2;
    }
}

// Set the register X to NN.
 fn set_register(components: &mut Chip8Components, register: u8, value: u8) {
    // println!("Setting V{:x} to {:x}", register, value);
    components.registers[register as usize] = value;
}

// Add a value to register X. Does not set the carry flag if the result overflows.
fn add_register(components: &mut Chip8Components, register: u8, value: u8) {
    // println!("Adding {:x} to V{:x}", value, register);
    components.registers[register as usize] += value;
}

fn arith_set(components: &mut Chip8Components, x: u8, y: u8) {
    components.registers[x as usize] = components.registers[y as usize];
}

fn arith_or(components: &mut Chip8Components, x: u8, y: u8) {
    let x_value = components.registers[x as usize];
    let y_value: u8 = components.registers[y as usize];
    components.registers[x as usize] = x_value | y_value;
}

fn arith_and(components: &mut Chip8Components, x: u8, y: u8) {
    let x_value = components.registers[x as usize];
    let y_value: u8 = components.registers[y as usize];
    components.registers[x as usize] = x_value & y_value;
}

fn arith_xor(components: &mut Chip8Components, x: u8, y: u8) {
    let x_value = components.registers[x as usize];
    let y_value: u8 = components.registers[y as usize];
    components.registers[x as usize] = x_value ^ y_value;
}

fn arith_add(components: &mut Chip8Components, x: u8, y: u8) {
    let x_value: u8 = components.registers[x as usize];
    let y_value: u8 = components.registers[y as usize];
    components.registers[x as usize] = x_value + y_value;
    components.registers[0xF] = if x_value as u16 + y_value as u16 > 255 { 1 } else { 0 };
}

fn arith_subtract_xy(components: &mut Chip8Components, x: u8, y: u8) {
    let x_value: u8 = components.registers[x as usize];
    let y_value: u8 = components.registers[y as usize];
    components.registers[x as usize] = x_value - y_value;
    components.registers[0xF] = if x_value >= y_value { 1 } else { 0 };
}

fn arith_subtract_yx(components: &mut Chip8Components, x: u8, y: u8) {
    let x_value: u8 = components.registers[x as usize];
    let y_value: u8 = components.registers[y as usize];
    components.registers[x as usize] = y_value - x_value;
    components.registers[0xF] = if y_value >= x_value { 1 } else { 0 };
}

fn arith_shift_right(components: &mut Chip8Components, vx: u8, vy: u8) {
    // todo:: add flag for newer chip8 implementations
    let x: u8 = components.registers[vx as usize];
    let y: u8 = components.registers[vy as usize];
    let mut shifted_out: u8 = 0;

    // original behavior (vy moves into vx)
    if true {
        shifted_out = y & 0x1;
        components.registers[vx as usize] = y >> 1;
    }

    // todo:: new behavior (shift in-place and ignore vy)
    if false {
        shifted_out = x & 0x1;
        components.registers[vx as usize] = x >> 1;
    }
    
    // set flag register
    components.registers[0xF as usize] = shifted_out;
}

fn arith_shift_left(components: &mut Chip8Components, vx: u8, vy: u8) {
    // todo:: add flag for newer chip8 implementations
    // todo:: add flag for newer chip8 implementations
    let x: u8 = components.registers[vx as usize];
    let y: u8 = components.registers[vy as usize];
    let mut shifted_out: u8 = 0;

    // original behavior (vy moves into vx)
    if true {
        shifted_out = y & 0x40;
        components.registers[vx as usize] = y << 1;
    }

    // todo:: new behavior (shift in-place and ignore vy)
    if false {
        shifted_out = x & 0x40;
        components.registers[vx as usize] = x << 1;
    }
    
    // set flag register
    components.registers[0xF as usize] = shifted_out;
}

fn branch_rne(components: &mut Chip8Components, x: u8, y: u8) {
    let vx_value = components.registers[x as usize];
    let vy_value: u8 = components.registers[y as usize];
    if vx_value != vy_value {
        components.program_counter += 2;
    }
}

// Set the index register to an address.
fn set_index_register(components: &mut Chip8Components, address: u16) {
    // println!("Set index register to {:x}", address);
    components.index_register = address;
}

// jump to address plus value in register
fn jump_with_offset(components: &mut Chip8Components, vx: u8, address: u16) {
    // todo:: new behavior jumps to XNN with offset of VX, old uses V0
    let offset: u8 = if true { components.registers[0x0 as usize] } else { components.registers[vx as usize] };
    components.program_counter = address + offset as u16;
}

fn random(components: &mut Chip8Components, x: u8, nn: u8) {
    let mut rng = rand::rng();
    let value = rng.random::<u8>() & nn;
    components.registers[x as usize] = value;
}

// draw a sprite at x and y location from the memory location that the index register
// points to.
fn draw(components: &mut Chip8Components, memory: &mut Memory, display: &mut Display, x: u8, y: u8, rows: u8) {
    // get x and y coordinates
    let x_loc: u8 = components.registers[x as usize];
    let y_loc: u8 = components.registers[y as usize];

    // set register F to 0 (flag register)
    components.registers[0xF as usize] = 0;

    // for n rows (height of the sprite in bytes)
    for row in 0..rows {
        // get nth byte of sprite data starting from index register
        let sprite_byte: u8 = memory.read(components.index_register + row as u16);

        // for each of the 8 bits in the this sprite row
        for col in 0..8 {
            // not entirely sure what this is doing (we're checking each bit of the sprite byte)
            if (sprite_byte & (0x80 >> col)) != 0 {
                // set the x and y coordinates using modulo with the screen size
                let target_x_loc = (x_loc + col) % 64;
                let target_y_loc = (y_loc + row) % 32;
                let result = display.read_buffer(target_x_loc as u32, target_y_loc as u32) ^ true;

                // if current pixel in row is on and pixel at x,y is on, turn off pixel, set register F to 1
                if result == true {
                    components.registers[0xF as usize] = 1;
                }

                display.write_buffer(target_x_loc as u32, target_y_loc as u32, result);
            }

            // incrememnt X (not VX)
            // x_loc += 1;
        }
        // increment Y
        // y_loc += 1;
    }

    // display.write_buffer(x_loc as u32, y_loc as u32, value as u32);
}

fn skip_if_key(components: &mut Chip8Components, vx: u8) {
    let _ = crossterm::terminal::enable_raw_mode();
    if let Event::Key(event) = read().unwrap() {
        match event.kind {
            KeyEventKind::Repeat => {
                // usize key_value = get_key_value(event.code as char);
                match event.code {
                    // row 1 (1 2 3 C)
                    KeyCode::Char('1') => { 
                        if components.registers[vx as usize] == 0x1 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('2') => { 
                        if components.registers[vx as usize] == 0x2 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('3') => { 
                        if components.registers[vx as usize] == 0x3 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('4') => { 
                        if components.registers[vx as usize] == 0xC {
                            components.program_counter += 2;
                        }    
                    },

                    // row 2 (4 5 6 D)
                    KeyCode::Char('q') => { 
                        if components.registers[vx as usize] == 0x4 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('w') => { 
                        if components.registers[vx as usize] == 0x5 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('e') => { 
                        if components.registers[vx as usize] == 0x6 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('r') => { 
                        if components.registers[vx as usize] == 0xD {
                            components.program_counter += 2;
                        }    
                    },

                    // row 3 (7 8 9 E)
                    KeyCode::Char('a') => { 
                        if components.registers[vx as usize] == 0x7 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('s') => { 
                        if components.registers[vx as usize] == 0x8 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('d') => { 
                        if components.registers[vx as usize] == 0x9 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('f') => { 
                        if components.registers[vx as usize] == 0xE {
                            components.program_counter += 2;
                        }    
                    },

                    // row 3 (A 0 B F)
                    KeyCode::Char('z') => { 
                        if components.registers[vx as usize] == 0xA {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('x') => { 
                        if components.registers[vx as usize] == 0x0 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('c') => { 
                        if components.registers[vx as usize] == 0xB {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('v') => { 
                        if components.registers[vx as usize] == 0xF {
                            components.program_counter += 2;
                        }    
                    },
                    _ => { }, // wait for input
                }
            }
            _ => { }, // wait for input
        }
    }
    let __ = crossterm::terminal::disable_raw_mode();
}

fn skip_if_not_key(components: &mut Chip8Components, vx: u8) {
let _ = crossterm::terminal::enable_raw_mode();
    if let Event::Key(event) = read().unwrap() {
        match event.kind {
            KeyEventKind::Repeat => {
                match event.code {
                    // row 1 (1 2 3 C)
                    KeyCode::Char('1') => { 
                        if components.registers[vx as usize] != 0x1 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('2') => { 
                        if components.registers[vx as usize] != 0x2 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('3') => { 
                        if components.registers[vx as usize] != 0x3 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('4') => { 
                        if components.registers[vx as usize] != 0xC {
                            components.program_counter += 2;
                        }    
                    },

                    // row 2 (4 5 6 D)
                    KeyCode::Char('q') => { 
                        if components.registers[vx as usize] != 0x4 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('w') => { 
                        if components.registers[vx as usize] != 0x5 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('e') => { 
                        if components.registers[vx as usize] != 0x6 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('r') => { 
                        if components.registers[vx as usize] != 0xD {
                            components.program_counter += 2;
                        }    
                    },

                    // row 3 (7 8 9 E)
                    KeyCode::Char('a') => { 
                        if components.registers[vx as usize] != 0x7 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('s') => { 
                        if components.registers[vx as usize] != 0x8 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('d') => { 
                        if components.registers[vx as usize] != 0x9 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('f') => { 
                        if components.registers[vx as usize] != 0xE {
                            components.program_counter += 2;
                        }    
                    },

                    // row 3 (A 0 B F)
                    KeyCode::Char('z') => { 
                        if components.registers[vx as usize] != 0xA {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('x') => { 
                        if components.registers[vx as usize] != 0x0 {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('c') => { 
                        if components.registers[vx as usize] != 0xB {
                            components.program_counter += 2;
                        }    
                    },
                    KeyCode::Char('v') => { 
                        if components.registers[vx as usize] != 0xF {
                            components.program_counter += 2;
                        }    
                    },
                    _ => { }, // wait for input
                }
            }
            _ => { }, // wait for input
        }
    }
    let __ = crossterm::terminal::disable_raw_mode();
}

fn set_vx_to_delay(components: &mut Chip8Components, vx: u8) {
    components.registers[vx as usize] = components.delay_timer;
}

fn set_delay_to_vx(components: &mut Chip8Components, vx: u8) {
    components.delay_timer = components.registers[vx as usize];
}

fn set_sound_to_vx(components: &mut Chip8Components, vx: u8) {
    components.sound_timer = components.registers[vx as usize];
}

fn add_to_index(components: &mut Chip8Components, vx: u8) {
    //  Amiga interpreter relies on setting VF if overflow occurs
    let next_addr = components.index_register + components.registers[vx as usize] as u16;
    if next_addr >= 0x1000 {
        components.registers[0xF as usize] = 1;
    }
    components.index_register = next_addr;
}

fn get_key(components: &mut Chip8Components, vx: u8) {
    let _ = crossterm::terminal::enable_raw_mode();
    if let Event::Key(event) = read().unwrap() {
        match event.kind {
            KeyEventKind::Repeat => {
                match event.code {
                    // row 1 (1 2 3 C)
                    KeyCode::Char('1') => { println!("Pressing 1"); components.registers[vx as usize] = 0x1; },
                    KeyCode::Char('2') => { components.registers[vx as usize] = 0x2; },
                    KeyCode::Char('3') => { components.registers[vx as usize] = 0x3; },
                    KeyCode::Char('4') => { components.registers[vx as usize] = 0xC; },

                    // row 2 (4 5 6 D)
                    KeyCode::Char('q') => { components.registers[vx as usize] = 0x4; },
                    KeyCode::Char('w') => { components.registers[vx as usize] = 0x5; },
                    KeyCode::Char('e') => { components.registers[vx as usize] = 0x6; },
                    KeyCode::Char('r') => { components.registers[vx as usize] = 0xD; },

                    // row 3 (7 8 9 E)
                    KeyCode::Char('a') => { components.registers[vx as usize] = 0x7; },
                    KeyCode::Char('s') => { components.registers[vx as usize] = 0x8; },
                    KeyCode::Char('d') => { components.registers[vx as usize] = 0x9; },
                    KeyCode::Char('f') => { components.registers[vx as usize] = 0xE; },

                    // row 3 (A 0 B F)
                    KeyCode::Char('z') => { components.registers[vx as usize] = 0xA; },
                    KeyCode::Char('x') => { components.registers[vx as usize] = 0x0; },
                    KeyCode::Char('c') => { components.registers[vx as usize] = 0xB; },
                    KeyCode::Char('v') => { components.registers[vx as usize] = 0xF; },
                    _ => { components.program_counter -= 2; }, // wait for input
                }
            }
            _ => { components.program_counter -= 2; }, // wait for input
        }
    }
    let __ = crossterm::terminal::disable_raw_mode();
}

// pointer index register to address of the hex char in vx
fn set_index_to_font_char(components: &mut Chip8Components, vx: u8) {
    let location: u16 = 5 * components.registers[vx as usize] as u16;
    components.index_register = 0x050 + location;
}

// converts a one byte value to 3 decimal digits
fn binary_to_decimal(components: &mut Chip8Components, memory: &mut Memory, vx: u8) {
    let mut x = components.registers[vx as usize];    
    for i in 0..=2 {
        let remainder = x % 10;
        x = x / 10;
        memory.write(components.index_register + 2 - i, remainder);
    }
}

fn store_memory(components: &mut Chip8Components, memory: &mut Memory, vx: u8) {
    // uses newer implementation
    for i in 0..=vx {
        memory.write(components.index_register + i as u16, components.registers[i as usize]);
    }
}

fn load_memory(components: &mut Chip8Components, memory: &Memory, vx: u8) {
    // uses newer implementation
    for i in 0..=vx {
        components.registers[i as usize] = memory.read(components.index_register + i as u16);
    }
}

fn fetch(components: &mut Chip8Components, memory: &Memory) -> u16 {
    if components.program_counter as usize >= memory.mem_size() {
        println!("Hit end of program");
        return 0x0
    }

    // get the next instruction from memory
    // instruction is 2 bytes
    // println!("Reading instruction at PC: {:x}", components.program_counter);
    let byte1: u16 = (memory.read(components.program_counter) as u16) << 8; // shift over one byte
    let byte2: u16 = memory.read(components.program_counter + 1) as u16;
    let insn: u16 = byte1 | byte2;

    // update program counter
    components.program_counter += 2;

    // return the insn
    insn
}   

fn decode(bytes: u16) -> DecodeData {
    // println!("Got instruction {:x}", bytes);
    let first_byte: u8 = ((bytes & 0xFF00) >> 8).try_into().unwrap();
    let second_byte: u8 = ((bytes & 0x00FF) as u8).try_into().unwrap(); // contains 3rd and 4th nibbles, can be used as an immediate number
    let immediate_mem_address = bytes & 0x0FFF; // 2md, 3rd, 4th nibbles, may be used for a 12 bit memory address

    // split up nibbles
    let operation: u8 = ((bytes & 0xF000) >> 12).try_into().unwrap();
    let register_x: u8 = ((bytes & 0x0F00) >> 8).try_into().unwrap();
    let register_y: u8 = ((bytes & 0x00F0) >> 4).try_into().unwrap();
    let constant: u8 = (bytes & 0x000F).try_into().unwrap();

    DecodeData {
        immediate_mem_address: immediate_mem_address,
        opcode: operation,
        first_byte: first_byte,
        second_byte: second_byte,
        register_x: register_x,
        register_y: register_y,
        constant: constant,
    }
}

fn execute(data: &DecodeData, components: &mut Chip8Components, memory: &mut Memory, display: &mut Display) {

    match data.opcode {
        // 0x0
        val if val == NibbleCode::Misc as u8 => {
            if data.second_byte == 0xE0 {
                clear_screen(display);
            }

            if data.second_byte == 0xEE {
                return_from_subroutine(components);
            }
        },
        
        // 0x1
        val if val == NibbleCode::Jump as u8 => {
            jump(components, data.immediate_mem_address);
        },

        // 0x2
        val if val == NibbleCode::Subroutines as u8 => {
            jump_to_subroutine(components, data.immediate_mem_address);
        },

        // 0x3
        val if val == NibbleCode::BranchEqual as u8 => {
            branch_eq(components, data.register_x, data.second_byte);
        },

        // 0x4
        val if val == NibbleCode::BranchNotEqual as u8 => {
            branch_ne(components, data.register_x, data.second_byte);
        },

        // 0x5
        val if val == NibbleCode::BranchRegisterEqual as u8 => {
            branch_req(components, data.register_x, data.register_y);
        },

        // 0x6
        val if val == NibbleCode::SetRegister as u8 => {
            set_register(components, data.register_x, data.second_byte);
        },

        // 0x7
        val if val == NibbleCode::AddToRegister as u8 => {
            add_register(components, data.register_x, data.second_byte);
        },

        // 0x8
        val if val == NibbleCode::Arithmetic as u8 => {
            match data.constant {
                val if val == ArithmeticCode::Set as u8 => {
                    arith_set(components, data.register_x, data.register_y);
                },

                val if val == ArithmeticCode::Or as u8 => {
                    arith_or(components, data.register_x, data.register_y);
                },

                val if val == ArithmeticCode::And as u8 => {
                    arith_and(components, data.register_x, data.register_y);
                },

                val if val == ArithmeticCode::Xor as u8 => {
                    arith_xor(components, data.register_x, data.register_y);
                },

                val if val == ArithmeticCode::Add as u8 => {
                    arith_add(components, data.register_x, data.register_y);
                },

                val if val == ArithmeticCode::SubtractXy as u8 => {
                    arith_subtract_xy(components, data.register_x, data.register_y);
                },

                val if val == ArithmeticCode::SubtractYx as u8 => {
                    arith_subtract_yx(components, data.register_x, data.register_y);
                },

                val if val == ArithmeticCode::ShiftRight as u8 => {
                    arith_shift_right(components, data.register_x, data.register_y);
                },

                val if val == ArithmeticCode::ShiftLeft as u8 => {
                    arith_shift_left(components, data.register_x, data.register_y);
                },

                _ => { panic!("Unimplemented arithmetic instruction"); }
            }
        },

        // 0x9
        val if val == NibbleCode::BranchRegisterNotEqual as u8 => {
            branch_rne(components, data.register_x, data.register_y);
        },

        // 0xA
        val if val == NibbleCode::SetIndexRegister as u8 => {
            set_index_register(components, data.immediate_mem_address);
        },

        // 0xB
        val if val == NibbleCode::JumpWithOffset as u8 => {
            jump_with_offset(components, data.register_x, data.immediate_mem_address);
        },

        // 0xC
        val if val == NibbleCode::Random as u8 => {
            random(components, data.register_x, data.second_byte);
        }

        // 0xD
        val if val == NibbleCode::Draw as u8 => {
            draw(components, memory, display, data.register_x, data.register_y, data.constant);
        },

        // 0xE
        val if val == NibbleCode::SkipKey as u8 => {
            match data.second_byte {
                val if val == ManipCode::SkipIfKey as u8 => {
                    // skip_if_key(components, data.register_x);
                },

                val if val == ManipCode::SkipIfNotKey as u8 => {
                    // skip_if_not_key(components, data.register_x);
                },

                _ => { println!("Unknown SkipKey code"); }
            }
        },

        // 0xF
        val if val == NibbleCode::Timer as u8 => {
            match data.second_byte {
                val if val == ManipCode::SetVx as u8 => {
                    set_vx_to_delay(components, data.register_x);
                },

                val if val == ManipCode::SetDelay as u8 => {
                    set_delay_to_vx(components, data.register_x);
                },

                val if val == ManipCode::SetSound as u8 => {
                    set_sound_to_vx(components, data.register_x);
                },

                val if val == ManipCode::AddToIndex as u8 => {
                    add_to_index(components, data.register_x);
                },

                val if val == ManipCode::GetKey as u8 => {
                    // get_key(components, data.register_x);
                },

                val if val == ManipCode::FontCharacter as u8 => {
                    set_index_to_font_char(components, data.register_x);
                },

                val if val == ManipCode::BinaryDecimalConversion as u8 => {
                    binary_to_decimal(components, memory, data.register_x);
                },

                val if val == ManipCode::StoreMem as u8 => {
                    store_memory(components, memory, data.register_x);
                },

                val if val == ManipCode::LoadMem as u8 => {
                    load_memory(components, memory, data.register_x);
                },

                _ => { 
                    panic!("Unimplemented timer code"); 
                },
            }
        },
        
        _ => { 
            panic!("Unimplemented Opcode");
        },
    }
}

// run cpu instructions
fn cpu_step(components: &mut Chip8Components, memory: &mut Memory, display: &mut Display) {
    // fetch next instruction
    let instruction_bytes: u16 = fetch(components, memory);
    // decode the fetched instruction
    let instruction = decode(instruction_bytes);
    //execute instruction based on decode
    execute(&instruction, components, memory, display);
}

fn timer_update_step(components: &mut Chip8Components) {
    if components.delay_timer > 0 {
        components.delay_timer -= 1;
    }

    if components.sound_timer > 0 {
        components.sound_timer -= 1;
        // make a beeping noise when sound timer is above 0
        // beep_with_hz_and_millis(329, 660);
    }
}

// update the frame, including graphics, audio, etc
fn frame_update_step(components: &mut Chip8Components, display: &mut Display) {
    display.update();
}

// Initialize the CPU.
fn initialize(components: &mut Chip8Components, memory: &mut Memory, display: &mut Display, args: &Args) -> i32 {
    // load default components of Chip8
    println!("Initializing Chip8");

    // load program into memory
    let prog: Vec<u8> = fs::read(&args.program).expect("Failed to read program file");
    let start: u16 = 0x200; // typical start address for Chip8 programs
    println!("start {}", start);
    for (i, &byte) in prog.iter().enumerate() {
        memory.write(start + i as u16, byte);
    }

    // set PC to first instruction in memory
    components.program_counter = start;

    // generate window
    display.update(); // initialize the display

    0
}

// shutdown Chip8
fn finalize() -> i32 {
    println!("Shutdown");
    0
}

// Fetch/decode/execute loop
fn main_loop(components: &mut Chip8Components, memory: &mut Memory, display: &mut Display, fps: u32, ips: u32) -> i32 {
    let update_rate: f64 = 1.0 / fps as f64; // screen refresh rate;

    loop {
        let start = Instant::now();
        // run n instructions per frame
        for _i in 1..=ips {
            cpu_step(components, memory, display);
        }

        timer_update_step(components);
        frame_update_step(components, display);

        // then wait until we need to perform the next update
        let elapsed = Instant::now() - start;
        let sleep_time = time::Duration::from_secs_f64(update_rate).saturating_sub(elapsed);
        // println!("{:?}\n", sleep_time);
        sleep(sleep_time);
        // println!("Slept for {:?}", sleep_time);
    }
    0
}

pub fn start(args: &Args) -> i32 {
    let mut components = Chip8Components::default();
    let mut memory = Memory::new(args.memory_size);
    memory.setup_font_data();
    let mut display = Display::new(args.screen_size_x, args.screen_size_y);
    display.set_center();
    
    let mut rc = initialize(&mut components, &mut memory, &mut display, &args);
    if rc != 0 { return rc; }

    rc = main_loop(&mut components, &mut memory, &mut display, args.frames_per_second, args.instructions_per_frame);
    if rc != 0 { return rc; }

    rc = finalize();
    rc
}