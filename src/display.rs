//! # Display
//! 
//! The main implementation for the display struct.
//! Allows for creating new displays and R/W operations on 
//! display buffers.

use minifb::{Window, WindowOptions, Scale, ScaleMode, Key};

/// The display struct. Contains a screen size and internal
/// buffer for displaying, and an external buffer that is 
/// used to write to the window.
#[derive(Debug)]
pub struct Display {
    size_x: u32,
    size_y: u32,
    internal_buffer: Vec<bool>, // use booleans for a monochromatic screen instead of bytes
    display_buffer: Vec<u32>,
    window: Window,
}

/// Display should have functionality for new winows, 
/// reading/writing to a buffer, and updating the screen.
impl Display {
    pub fn new(x: u32, y: u32) -> Self {
        let obj = Self {
            size_x: x,
            size_y: y,
            internal_buffer: vec![false; x as usize * y as usize],
            display_buffer: vec![0; x as usize * y as usize],
            window: Window::new(
                "Chip8",
                x as usize,
                y as usize,
                WindowOptions {
                    borderless: false,
                    title: true,
                    resize: true,
                    scale: Scale::X8,
                    scale_mode: ScaleMode::AspectRatioStretch,
                    topmost: false,
                    transparency: false,
                    none: false,
                },
            ).unwrap_or_else(|e| {
                panic!("{}", e)
            }),
        };
        obj
    }

    pub fn clear_buffer(&mut self) {
        self.internal_buffer = vec![false; self.size_x as usize * self.size_y as usize];
        self.display_buffer = vec![0x0; self.size_x as usize * self.size_y as usize];
    }

    pub fn read_buffer(&self, x: u32, y: u32) -> bool {
        self.internal_buffer[y as usize * self.size_x as usize + x as usize]
    }

    // write a value to the display buffer
    pub fn write_buffer(&mut self, x: u32, y: u32, value: bool) {
        // let value = if value > 0 { true } else { false };
        self.internal_buffer[y as usize * self.size_x as usize + x as usize] = value;
    }

    // update the display buffer based on the monochromatic internal buffer
    pub fn update_display_buffer(&mut self) {
        for (index, value) in self.internal_buffer.iter().enumerate() {
            let display_value = if *value == true { 0x00FFFFFF } else { 0x0 };
            self.display_buffer[index] = display_value;
        }
    }

    // pub fn get_current_key_on_window(&mut self) -> char {
    //     let keys = self.window.get_keys_pressed(minifb::KeyRepeat::Yes);
    //     println!("{keys:?}");
    //     match keys.first() {
    //         Some(key) => format!("{:?}", key).chars().nth(0).expect("Could not translate string to char"),
    //         None => '-'
    //     }
    // }

    /// Grabs the pressed key on the current display instance.
    /// Returns a char that is the current key.
    /// Returns '-' by default 
    pub fn get_current_key_on_window(&mut self) -> char {
        let key = '-';
        let key_to_char = [
            '1', '2', '3', '4', 
            'Q', 'W', 'E', 'R', 
            'A', 'S', 'D', 'F', 
            'Z', 'X', 'C', 'V'
        ];
        let valid_keys = [
            Key::Key1, Key::Key2, Key::Key3, Key::Key4, 
            Key::Q, Key::W, Key::E, Key::R, 
            Key::A, Key::S, Key::D, Key::F, 
            Key::Z, Key::X, Key::C, Key::V
        ];

        if self.window.is_key_down(Key::Key1) {
            return '1';
        } else if self.window.is_key_down(Key::Key2) {
            return '2';
        } else if self.window.is_key_down(Key::Key3) {
            return '3';
        } else if self.window.is_key_down(Key::Key4) {
            return '4';
        } else if self.window.is_key_down(Key::Q) {
            return 'Q';
        } else if self.window.is_key_down(Key::W) {
            return 'W';
        } else if self.window.is_key_down(Key::E) {
            return 'E';
        } else if self.window.is_key_down(Key::R) {
            return 'R';
        } else if self.window.is_key_down(Key::A) {
            return 'A';
        } else if self.window.is_key_down(Key::S) {
            return 'S';
        } else if self.window.is_key_down(Key::D) {
            return 'D';
        } else if self.window.is_key_down(Key::F) {
            return 'F';
        } else if self.window.is_key_down(Key::Z) {
            return 'Z';
        } else if self.window.is_key_down(Key::X) {
            return 'X';
        } else if self.window.is_key_down(Key::C) {
            return 'C';
        } else if self.window.is_key_down(Key::V) {
            return 'V'
        }

        key
    }

    // original interpeters updated the display at 60fps, but we can get away with only redrawing the screen when the buffer is updated.
    pub fn update(&mut self) {
        // write the buffer to the display window
        self.update_display_buffer();
        let _ = self.window.update_with_buffer(&self.display_buffer, self.size_x as usize, self.size_y as usize).unwrap();
        // for y in 0..self.size_y {
        //     for x in 0..self.size_x {
        //         // chip8 is monochromatic
        //         let pixel = if self.read_buffer(x, y) == 0 { 0x000000 } else { 0xFFFFFF };
        //         self.read_window.set_pixel(x as usize, y as usize, pixel);
        //     }
        // }
    }
}