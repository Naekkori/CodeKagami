use std::fs;
use serde::Deserialize;
mod engine;
#[derive(Deserialize, Debug)]
struct Package {
    name: String,
    version: String,
    edition: String,
    description: String,
    authors: Vec<String>
}
#[derive(Deserialize, Debug)]
struct Config {
    package: Package,
}
/**
 * Project EntryShaderLanguage (ENSL)
 * by Naekkori
 */
fn main() {
    let toml_content = fs::read_to_string("Cargo.toml").expect("Something went wrong reading the file");
    let config: Config = toml::from_str(&toml_content).expect("Failed to parse TOML");
    println!("{} - {}v {}",config.package.name,config.package.version,config.package.description);
    println!("by {}",config.package.authors.join(", "));
    println!("RustEdition: {}",config.package.edition);
    print!("EntryShaderLanguage Translation Engine");
}
