//! Reads a hex string and converts it to rbg and or RGB565

/// RBG format
#[derive(Debug, PartialEq)]
pub struct Color {
    /// R of RGB
    pub red: u8,
    /// G of RGB
    pub green: u8,
    /// B of RGB
    pub blue: u8,
}

impl Color {
    /// Converts a hex ("#FFFFFF") to rgb (Color { red: 255, green: 255, blue: 255 })
    pub fn hex_to_rgb(color_hex: &str) -> Self {
        let Some(hex) = color_hex.strip_prefix("#") else {
            panic!("bad hex: {color_hex}")
        };
        if hex.len() != 6 {
            panic!("bad hex: {color_hex}")
        }

        Self {
            red: u8::from_str_radix(&hex[0..2], 16).expect("bad hex"),
            green: u8::from_str_radix(&hex[2..4], 16).expect("bad hex"),
            blue: u8::from_str_radix(&hex[4..6], 16).expect("bad hex"),
        }
    }

    /// Converts an rgb (Color { red: 255, green: 255, blue: 255 }) to RGB565 (0xFFFF)
    pub fn rgb_to_u16(&self) -> u16 {
        let red = (self.red >> 3) as u16;
        let green = (self.green >> 2) as u16;
        let blue = (self.blue >> 3) as u16;

        red << 11 | green << 5 | blue
    }
}
