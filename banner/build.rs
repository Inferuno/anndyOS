#[path = "src/palette.rs"]
mod palette;

const PALETTES_PATH: &str = "../res/palettes.toml";

fn main() {
    let palettes = std::fs::read_to_string(PALETTES_PATH).expect("couldn't read the file");

    println!("cargo::rerun-if-changed={PALETTES_PATH}");
    println!("cargo::warning=read {} bytes", palettes.len());

    let table: toml::Table = palettes.parse().expect("not valid TOML");

    let out_dir = std::env::var("OUT_DIR").expect("no OUT_DIR");
    let mut code = String::new();

    for (name, value) in &table {
        let Some(colors) = value.as_array() else {
            panic!("{name} isn't a list")
        };

        code.push_str(&format!(
            "/// The {} theme's palette, in RGB565\npub const {}: [u16; 40] = [\n",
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
}
