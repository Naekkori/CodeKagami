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

    let json_input_str = r#"{
        "profile": "GLES",
        "program_version": "300 es",
        "structs": [],
        "globals": [
            {
            "qualifier": "Uniform",
            "precision": "High",
            "data_type": "Mat4",
            "name": "u_MVPMatrix"
            }
        ],
        "functions": [
            {
            "name": "main",
            "return_type": "Void",
            "parameters": [],
            "body": [
                {
                "type": "VariableDeclaration",
                "data_type": "Float",
                "name": "myFloat",
                "initializer": { "type": "Literal", "Float": 123.45 }
                },
                {
                "type": "Assignment",
                "target": { "type": "Variable", "name": "v_TexCoord" },
                "expression": { "type": "Variable", "name": "a_TexCoord" }
                }
            ]
            }
        ]
        }"#;

    let shader_ast: Shader =serde_json::from_str(json_input_str).expect("Failed to parse shader AST from JSON");

    let start_time = Instant::now();
    let generated_glsl = GlslGenerator::generate(&shader_ast);
    let end_time = Instant::now();
    let elaps_time = end_time.duration_since(start_time);
    println!("{}", generated_glsl);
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
