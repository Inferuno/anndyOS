#[path = "src/palette.rs"]
mod palette;

use std::fs;

const PALETTES_PATH: &str = "../res/palettes.toml";
const PLACEMENT_PATH: &str = "../res/placement.toml";
const ASSETS_PATH: &str = "../assets/encoded/";
const FONT_PATH: &str = "../res/font/spleen-6x12.bdf";

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed={PALETTES_PATH}");
    println!("cargo::rerun-if-changed={PLACEMENT_PATH}");
    println!("cargo::rerun-if-changed={ASSETS_PATH}");

    // --------- palettes --------- //
    let palettes = std::fs::read_to_string(PALETTES_PATH).expect("couldn't read the file");

    let table: toml::Table = palettes.parse().expect("not valid TOML");

    let out_dir = std::env::var("OUT_DIR").expect("no OUT_DIR");
    let mut code = String::new();

    code.push_str(&format!(
        "/// a pallete: 40 RGB565's \npub type Palette = [ u16; 40];\n\n"
    ));

    for (name, value) in &table {
        let Some(colors) = value.as_array() else {
            panic!("{name} isn't a list")
        };

        code.push_str(&format!(
            "/// The {} theme's palette, in RGB565\npub const {}: Palette = [\n",
            name,
            name.to_uppercase()
        ));

        for color in colors {
            let Some(hex) = color.as_str() else {
                panic!("{name}: hex \"{color}\" isn't a string")
            };

            code.push_str(&format!(
                "{}, ",
                palette::Color::hex_to_rgb(hex).rgb_to_u16()
            ));
        }

        code.push_str("];\n\n");
    }

    std::fs::write(format!("{out_dir}/palettes.rs"), code).expect("couldn't write palettes.rs");

    // --------- aidx(s) --------- //
    let out_dir = std::env::var("OUT_DIR").expect("no OUT_DIR");
    let mut code = String::new();

    for entry in fs::read_dir(ASSETS_PATH).unwrap() {
        let path = entry.unwrap().path();

        if path.extension().is_some_and(|ext| ext == "aidx") {
            let text = fs::read_to_string(&path).unwrap();

            let mut lines = text.lines();

            if lines.next() != Some("AIDX 1") {
                panic!("not an AIDX file")
            }

            let mut size = lines
                .next()
                .expect("should have a size limit")
                .split_whitespace();

            let width = size.next().expect("invalid size");
            let height = size.next().expect("invalid size");

            if size.next() != None {
                panic!("invalid size")
            }
            code.push_str(&format!(
                "/// Pallete indexs for the asset {}\n pub const ASSET_{}: [[u8; {}]; {}] = [",
                path.file_stem().unwrap().to_str().unwrap(),
                path.file_stem().unwrap().to_str().unwrap().to_uppercase(),
                width,
                height
            ));

            for line in lines {
                code.push('[');

                for index in line.split_whitespace() {
                    code.push_str(&format!("{}, ", index));
                }

                code.push_str(&format!("],\n"));
            }

            code.push_str(&format!("];\n\n"));
        } else {
            for entry in fs::read_dir(&path).unwrap() {
                let sub_path = entry.unwrap().path();

                if sub_path.extension().is_some_and(|ext| ext == "aidx") {
                    let text = fs::read_to_string(&sub_path).unwrap();

                    let mut lines = text.lines();

                    if lines.next() != Some("AIDX 1") {
                        panic!("not an AIDX file")
                    }

                    let mut size = lines
                        .next()
                        .expect("should have a size limit")
                        .split_whitespace();

                    let width = size.next().expect("invalid size");
                    let height = size.next().expect("invalid size");

                    if size.next() != None {
                        panic!("invalid size")
                    }

                    code.push_str(&format!(
                "/// Pallete indexs for the asset {}/{}\n pub const ASSET_{}_{}: [[u8; {}]; {}] = [",
                path.file_name().unwrap().to_str().unwrap(),
                sub_path.file_stem().unwrap().to_str().unwrap(),
                path.file_stem().unwrap().to_str().unwrap().to_uppercase(),
                sub_path.file_stem().unwrap().to_str().unwrap().to_uppercase(),
                width,
                height
            ));

                    for line in lines {
                        code.push('[');

                        for index in line.split_whitespace() {
                            code.push_str(&format!("{}, ", index));
                        }

                        code.push_str(&format!("],\n"));
                    }

                    code.push_str(&format!("];\n\n"));
                } else {
                    panic!("no sub-folders of sub-folders")
                }
            }
        }
    }

    std::fs::write(format!("{out_dir}/assets.rs"), code).expect("couldn't write assets.rs");

    // --------- placement --------- //
    let placement = std::fs::read_to_string(PLACEMENT_PATH).expect("couldn't read the file");

    let table: toml::Table = placement.parse().expect("not valid TOML");

    let out_dir = std::env::var("OUT_DIR").expect("no OUT_DIR");
    let mut code = String::new();

    for (name, value) in &table {
        let Some(positions) = value.as_table() else {
            panic!("{name} isn't a table")
        };

        code.push_str(&format!(
            "/// position(s) for the asset {}\npub const {}: [[i16; 2]; {}] = [\n",
            name,
            name.to_uppercase(),
            positions.len()
        ));

        for (_, position) in positions {
            let [x, y] = position
                .as_array()
                .expect("position isn't an array")
                .as_slice()
            else {
                panic!("{name}: a position needs exactly 2 numbers")
            };
            code.push_str(&format!(
                "[ {}, {} ],\n",
                x.as_integer().expect("must be a whole number"),
                y.as_integer().expect("must be whole")
            ));
        }
        code.push_str(&format!("];\n\n"));
    }

    std::fs::write(format!("{out_dir}/placement.rs"), code).expect("couldn't write placement.rs");

    // --------- font --------- //
    let font = std::fs::read_to_string(FONT_PATH).expect("couldn't read the file");

    let out_dir = std::env::var("OUT_DIR").expect("no OUT_DIR");
    let mut code = String::new();

    let mut lines = font.lines();

    code.push_str("///all characters in the font\npub const FONT: [[u8; 12]; 97] = [");
    while let Some(line) = lines.next() {
        let Some(number) = line.strip_prefix("ENCODING ") else {
            continue;
        };

        let number: u32 = number.parse().expect("ENCODING should be a number");

        if !(32..=126).contains(&number) {
            continue;
        }

        lines
            .find(|&line| line == "BITMAP")
            .expect("a letter should have a BITMAP");

        code.push_str("[\n");
        for _ in 0..12 {
            let row = lines.next().expect("a letter should have 12 rows");

            code.push_str(&format!("0x{row}, "));
        }
        code.push_str("],\n");
    }

    code.push_str("[0x00, 0x00, 0x00, 0x00, 0x30, 0x48, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00],\n[0x00, 0x00, 0x00, 0x20, 0x30, 0x78, 0xB0, 0x20, 0x00, 0x00, 0x00, 0x00],\n];");

    std::fs::write(format!("{out_dir}/font.rs"), code).expect("couldn't write font.rs");
}
