//! # Display
//!
//! The main implementation for the display struct.
//! Allows for creating new displays and R/W operations on
//! display buffers.

use minifb::{Key, Scale, ScaleMode, Window, WindowOptions};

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
            )
            .unwrap_or_else(|e| panic!("{}", e)),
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

    /// Grabs the pressed key on the current display instance.
    /// Returns a char that is the current key.
    /// Returns '-' by default
    pub fn get_current_key_on_window(&mut self) -> char {
        const KEY_MAP: &[(Key, char)] = &[
            (Key::Key1, '1'), (Key::Key2, '2'), (Key::Key3, '3'), (Key::Key4, '4'),
            (Key::Q, 'Q'), (Key::W, 'W'), (Key::E, 'E'), (Key::R, 'R'),
            (Key::A, 'A'), (Key::S, 'S'), (Key::D, 'D'), (Key::F, 'F'),
            (Key::Z, 'Z'), (Key::X, 'X'), (Key::C, 'C'), (Key::V, 'V'),
        ];

        for &(key, ch) in KEY_MAP {
            if self.window.is_key_down(key) {
                return ch;
            }
        }

        '-'
    }

    // original interpeters updated the display at 60fps, but we can get away with only redrawing the screen when the buffer is updated.
    pub fn update(&mut self) {
        // write the buffer to the display window
        self.update_display_buffer();
        let _ = self
            .window
            .update_with_buffer(
                &self.display_buffer,
                self.size_x as usize,
                self.size_y as usize,
            )
            .unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_buffer() {

    }

    #[test]
    fn test_write_buffer() {

    }

    #[test]
    fn test_clear_buffer() {
        let mut display = Display::new(64, 32);
        display.write_buffer(1, 1, true);
        assert_eq!(display.read_buffer(1, 1), true);
        display.clear_buffer();
        assert_eq!(display.read_buffer(1, 1), false);
    }
}