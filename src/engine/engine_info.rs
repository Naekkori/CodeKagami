use serde::Deserialize;
use std::fs;

#[derive(Deserialize, Debug)]
struct Package {
    name: String,
    version: String,
    edition: String,
    description: String,
    authors: Vec<String>,
}

#[derive(Deserialize, Debug)]
struct Config {
    package: Package,
}

/**
 * 엔진 정보를 Cargo.toml 에서 읽어와 출력합니다.
 */
pub fn print_info() {
    let logo = "
 ██████╗ ██████╗ ██████╗ ███████╗██╗  ██╗ █████╗  ██████╗  █████╗ ███╗   ███╗██╗
██╔════╝██╔═══██╗██╔══██╗██╔════╝██║ ██╔╝██╔══██╗██╔════╝ ██╔══██╗████╗ ████║██║
██║     ██║   ██║██║  ██║█████╗  █████╔╝ ███████║██║  ███╗███████║██╔████╔██║██║
██║     ██║   ██║██║  ██║██╔══╝  ██╔═██╗ ██╔══██║██║   ██║██╔══██║██║╚██╔╝██║██║
╚██████╗╚██████╔╝██████╔╝███████╗██║  ██╗██║  ██║╚██████╔╝██║  ██║██║ ╚═╝ ██║██║
 ╚═════╝ ╚═════╝ ╚═════╝ ╚══════╝╚═╝  ╚═╝╚═╝  ╚═╝ ╚═════╝ ╚═╝  ╚═╝╚═╝     ╚═╝╚═╝                                                                                                                         
    ";
    let toml_content =
        fs::read_to_string("Cargo.toml").expect("Something went wrong reading the file");
    let config: Config = toml::from_str(&toml_content).expect("Failed to parse TOML");
    for logo_art in logo.lines() {
        println!("{}", logo_art.trim_start());
    }
    println!(
        "{} - {}v {}",
        config.package.name, config.package.version, config.package.description
    );
    println!("by {}", config.package.authors.join(", "));
    println!("RustEdition: {}", config.package.edition);
    println!("EntryShaderLanguage Translation Engine");
}
pub fn get_version() ->String{
    let toml_content =
        fs::read_to_string("Cargo.toml").expect("Something went wrong reading the file");
    let config: Config = toml::from_str(&toml_content).expect("Failed to parse TOML");
    format!("{} {}",config.package.version,config.package.description)
}
