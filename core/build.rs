use std::collections::HashMap;

const HELP_PATH: &str = "../res/help.toml";
const CREDITS_PATH: &str = "../res/credits.toml";

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed={HELP_PATH}");
    println!("cargo::rerun-if-changed={CREDITS_PATH}");

    // --------- help.toml --------- //

    let helps = std::fs::read_to_string(HELP_PATH).expect("couldn't read the file");

    let table: toml::Table = helps.parse().expect("not valid TOML");

    let out_dir = std::env::var("OUT_DIR").expect("no OUT_DIR");
    let mut code = String::new();

    let Some(generic) = table["generic"].as_str() else {
        panic!("no generic");
    };

    code.push_str(&format!(
        "/// the `help` command generic information\npub const HELP_GENERIC: &str = {:?};\n\n",
        generic
    ));

    for (name, value) in &table {
        // Skip "generic"
        let Some(command) = value.as_table() else {
            continue;
        };

        code.push_str(&format!(
            "/// the help for the command `{}`\n pub const {}_HELP: [",
            name,
            name.to_uppercase()
        ));

        let mut flags: HashMap<&str, &str> = HashMap::new();

        for (name, text) in command {
            if let Some(table) = text.as_table() {
                for (name, text) in table {
                    let Some(text) = text.as_str() else {
                        panic!("{}: something is wrong with it's text ({})", name, text)
                    };

                    flags.insert(name, text);
                }

                continue;
            }

            let Some(text) = text.as_str() else {
                panic!("{}: something is wrong with it's text ({})", name, text)
            };

            flags.insert(name, text);
        }

        code.push_str(&format!("(&str, &str); {}] = [\n", flags.len()));

        for (key, text) in &flags {
            code.push_str(&format!("    ({:?}, {text:?}),\n\n", key));
        }

        code.push_str("];\n");
    }

    std::fs::write(format!("{out_dir}/help.rs"), code).expect("couldn't write help.rs");

    // --------- credits.toml --------- //

    let credits = std::fs::read_to_string(CREDITS_PATH).expect("couldn't read the file");

    let table: toml::Table = credits.parse().expect("not valid TOML");

    let out_dir = std::env::var("OUT_DIR").expect("no OUT_DIR");
    let mut code = String::new();

    let Some(generic) = table["generic"].as_str() else {
        panic!("no generic");
    };

    let Some(screenshot) = table["screenshot"].as_str() else {
        panic!("no screenshot");
    };

    code.push_str(&format!(
        "/// the generic credits\npub const CREDITS_GENERIC: &str = {:?};\n\n",
        generic
    ));

    code.push_str(&format!(
        "/// the screenshot credits\npub const CREDITS_SCREENSHOT: &str = {:?};\n",
        screenshot
    ));

    std::fs::write(format!("{out_dir}/credits.rs"), code).expect("couldn't write credits.rs");
}
