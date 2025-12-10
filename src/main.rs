use serde::Deserialize;
use std::{fs, vec};

use crate::engine::{
    parser::{
        BinaryOperator, DataType, Expression, Function, GlobalQualifier, GlobalVariable,
        LiteralValue, Shader, Statement,
    },
    shader_lang::{CodeGenerator, glsl::GlslGenerator},
};
mod engine;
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
 * Project EntryShaderLanguage (ENSL)
 * by Naekkori
 */
fn main() {
    let toml_content =
        fs::read_to_string("Cargo.toml").expect("Something went wrong reading the file");
    let config: Config = toml::from_str(&toml_content).expect("Failed to parse TOML");
    println!(
        "{} - {}v {}",
        config.package.name, config.package.version, config.package.description
    );
    println!("by {}", config.package.authors.join(", "));
    println!("RustEdition: {}", config.package.edition);
    println!("EntryShaderLanguage Translation Engine");

    /* 테스트 */
    println!("Test");
    let shader_ast = Shader {
        globals: vec![
            GlobalVariable {
                qualifier: GlobalQualifier::Uniform,
                data_type: DataType::Vec4,
                name: "u_color".to_string(),
            },
            GlobalVariable {
                qualifier: GlobalQualifier::Attribute,
                data_type: DataType::Vec3,
                name: "a_position".to_string(),
            },
            GlobalVariable {
                qualifier: GlobalQualifier::Uniform,
                data_type: DataType::Float,
                name: "u_time".to_string(),
            },
        ],
        functions: vec![
            Function {
                name: "main".to_string(),
                return_type: DataType::Void,
                parameters: vec![],
                body: vec![
                    Statement::VariableDeclaration {
                        data_type: DataType::Float,
                        name: "temp".to_string(),
                        initializer: Some(Expression::Literal(LiteralValue::Float(1.0))),
                    },
                    Statement::Assignment {
                        target: "temp".to_string(),
                        expression: Expression::BinaryOperation {
                            op: BinaryOperator::Multiply,
                            left: Box::new(Expression::Variable("u_time".to_string())),
                            right: Box::new(Expression::Literal(LiteralValue::Float(0.5))),
                        },
                    },
                    Statement::IfStatement {
                        condition: Expression::BinaryOperation {
                            op: BinaryOperator::Add,
                            left: Box::new(Expression::Variable("temp".to_string())),
                            right: Box::new(Expression::Literal(LiteralValue::Float(0.5))),
                        },
                        if_body: vec![Statement::Assignment {
                            target: "u_color".to_string(),
                            expression: Expression::Literal(LiteralValue::Vec4(1.0, 0.0, 0.0, 1.0)),
                        }],
                        else_body: Some(vec![Statement::Assignment {
                            target: "u_color".to_string(),
                            expression: Expression::Literal(LiteralValue::Vec4(0.0, 1.0, 0.0, 1.0)),
                        }]),
                    },
                    Statement::Return(Expression::Literal(LiteralValue::Float(0.0))),
                ],
            },
            Function {
                name: "caculate_light".to_string(),
                return_type: DataType::Float,
                parameters: vec![
                    (DataType::Vec3, "normal".to_string()),
                    (DataType::Vec3, "light_dir".to_string()),
                ],
                body: vec![],
            },
        ],
    };

    let generated_glsl = GlslGenerator::generate(&shader_ast);
    println!("{}", generated_glsl);
    print!("======== 코드생성 완료 ========")
}
