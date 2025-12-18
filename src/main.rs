use crate::engine::{
    engine_info::print_info,
    parser::Shader,
    shader_lang::{CodeGenerator, glsl::GlslGenerator},
};
use serde_json;
use std::time::{Duration, Instant};
const US_THRESHOLD: u128 = 1_000;
const MS_THRESHOLD: u128 = 1_000_000;
mod engine;
/**
 * Project EntryShaderLanguage (ENSL)
 * by Naekkori
 */
fn main() {
    print_info();
    println!("Shader Code Generation Test");
    /* 테스트 */
    let test_jsonfile = "src/test_ast.json";
    let json_input_str = std::fs::read_to_string(test_jsonfile).expect("Failed to read file");
    let shader_ast: Shader =serde_json::from_str(json_input_str.as_str()).expect("Failed to parse shader AST from JSON");

    let start_time = Instant::now();
    let generated_glsl = GlslGenerator::generate(&shader_ast).expect("Failed to generate GLSL");
    let end_time = Instant::now();
    let elaps_time = end_time.duration_since(start_time);
    println!("\n{}", generated_glsl);
    println!("Elapsed At {}", format_duration(elaps_time));
    print!("======== ShaderCode Generation Complete ========\n");
}
fn format_duration(d: Duration) -> String {
    let nanos = d.as_nanos();
    if nanos < US_THRESHOLD {
        format!("{} ns", nanos)
    } else if nanos < MS_THRESHOLD {
        let micros = nanos as f64 / 1_000.0;
        format!("{:.2} µs", micros)
    } else {
        format!("{:.6} s", d.as_secs_f64())
    }
}
