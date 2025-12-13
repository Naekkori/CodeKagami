use crate::engine::{
    engine_info::print_info,
    parser::{
        BinaryOperator, BuiltInFunction, DataType, Expression, Function, GlobalQualifier,
        GlobalVariable, LiteralValue, Precision, Shader, ShaderProfile, Statement, StructDef, StructField,
        SwitchCase, UnaryOperator,
    },
    shader_lang::{CodeGenerator, glsl::GlslGenerator},
};
use std::{
    time::{Duration, Instant},
    vec,
};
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

    let shader_ast = Shader {
        profile: ShaderProfile::GLES,
        program_version: "300 es".to_string(),
        structs: vec![StructDef {
            name: "Light".to_string(),
            fields: vec![
                StructField {
                    precision: Precision::Default,
                    data_type: DataType::Vec3,
                    name: "position".to_string(),
                },
                StructField {
                    precision: Precision::Default,
                    data_type: DataType::Vec3,
                    name: "color".to_string(),
                },
                StructField {
                    precision: Precision::High,
                    data_type: DataType::Float,
                    name: "intensity".to_string(),
                },
            ],
        }],
        globals: vec![
            GlobalVariable {
                qualifier: GlobalQualifier::Uniform,
                precision: Precision::Default,
                data_type: DataType::Vec4,
                name: "u_color".to_string(),
            },
            GlobalVariable {
                qualifier: GlobalQualifier::Attribute,
                precision: Precision::Default,
                data_type: DataType::Vec3,
                name: "a_position".to_string(),
            },
            GlobalVariable {
                qualifier: GlobalQualifier::Uniform,
                precision: Precision::Medium,
                data_type: DataType::Float,
                name: "u_time".to_string(),
            },
            GlobalVariable {
                qualifier: GlobalQualifier::Varying,
                precision: Precision::Default,
                data_type: DataType::Vec3,
                name: "v_normal".to_string(),
            },
            GlobalVariable {
                qualifier: GlobalQualifier::Uniform,
                precision: Precision::Default,
                data_type: DataType::Array(Box::new(DataType::Float), 5),
                name: "my_float_array".to_string(),
            },
            GlobalVariable {
                qualifier: GlobalQualifier::Uniform,
                precision: Precision::Default,
                data_type: DataType::Mat4,
                name: "u_projectionMatrix".to_string(),
            },
            GlobalVariable {
                qualifier: GlobalQualifier::Uniform,
                precision: Precision::Default,
                data_type: DataType::Sampler2D,
                name: "u_sampler".to_string(),
            },
            GlobalVariable {
                qualifier: GlobalQualifier::Uniform,
                precision: Precision::Default,
                data_type: DataType::Struct("Light".to_string()),
                name: "u_light".to_string(),
            },
            GlobalVariable{
                qualifier: GlobalQualifier::In,
                precision: Precision::Default,
                data_type: DataType::Vec4,
                name: "v_color_in".to_string()
            },
            GlobalVariable{
                qualifier: GlobalQualifier::Out,
                precision: Precision::Default,
                data_type: DataType::Vec4,
                name: "fragColor".to_string()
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
                        target: Expression::Variable("temp".to_string()),
                        expression: Expression::BinaryOperation {
                            op: BinaryOperator::Multiply,
                            left: Box::new(Expression::Variable("u_time".to_string())),
                            right: Box::new(Expression::Literal(LiteralValue::Float(0.5))),
                        },
                    },
                    Statement::IfStatement {
                        condition: Expression::BinaryOperation {
                            op: BinaryOperator::LogicalAnd,
                            left: Box::new(Expression::BinaryOperation {
                                op: BinaryOperator::GreaterThan,
                                left: Box::new(Expression::Variable("temp".to_string())),
                                right: Box::new(Expression::Literal(LiteralValue::Float(0.5))),
                            }),
                            right: Box::new(Expression::BinaryOperation {
                                op: BinaryOperator::LessThanOrEqual,
                                left: Box::new(Expression::Variable("u_time".to_string())),
                                right: Box::new(Expression::Literal(LiteralValue::Float(10.0))),
                            }),
                        },
                        if_body: vec![Statement::Assignment {
                            target: Expression::Variable("u_color".to_string()),
                            expression: Expression::Literal(LiteralValue::Vec4(1.0, 0.0, 0.0, 1.0)),
                        }],
                        else_body: Some(vec![Statement::Assignment {
                            target: Expression::Variable("u_color".to_string()),
                            expression: Expression::Literal(LiteralValue::Vec4(0.0, 1.0, 0.0, 1.0)),
                        }]),
                    },
                    Statement::VariableDeclaration {
                        data_type: DataType::Vec3,
                        name: "normalized_pos".to_string(),
                        initializer: Some(Expression::BuiltInCall {
                            function: BuiltInFunction::Normalize,
                            argments: vec![Expression::Variable("a_position".to_string())],
                        }),
                    },
                    Statement::VariableDeclaration {
                        data_type: DataType::Float,
                        name: "red_channel".to_string(),
                        initializer: Some(Expression::MemberAccess {
                            object: Box::new(Expression::Variable("u_color".to_string())),
                            field: "r".to_string(),
                        }),
                    },
                    Statement::VariableDeclaration {
                        data_type: DataType::Float,
                        name: "negated_time".to_string(),
                        initializer: Some(Expression::UnaryOperation {
                            op: UnaryOperator::Negate,
                            operand: Box::new(Expression::Variable("u_time".to_string())),
                        }),
                    },
                    Statement::IfStatement {
                        condition: Expression::UnaryOperation {
                            op: UnaryOperator::Not,
                            operand: Box::new(Expression::BinaryOperation {
                                op: BinaryOperator::GreaterThan,
                                left: Box::new(Expression::Variable("temp".to_string())),
                                right: Box::new(Expression::Literal(LiteralValue::Float(0.5))),
                            }),
                        },
                        if_body: vec![Statement::Assignment {
                            target: Expression::Variable("u_color".to_string()),
                            expression: Expression::Literal(LiteralValue::Vec4(0.0, 0.0, 1.0, 1.0)),
                        }],
                        else_body: None,
                    },
                    Statement::VariableDeclaration {
                        data_type: DataType::Float,
                        name: "array_element".to_string(),
                        initializer: Some(Expression::IndexAccess {
                            object: Box::new(Expression::Variable("my_float_array".to_string())),
                            index: Box::new(Expression::Literal(LiteralValue::Int(2))),
                        }),
                    },
                    Statement::VariableDeclaration {
                        data_type: DataType::Mat4,
                        name: "test_matrix".to_string(),
                        initializer: Some(Expression::Literal(LiteralValue::Mat4([
                            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0,
                            0.0, 1.0,
                        ]))),
                    },
                    Statement::Assignment {
                        target: Expression::Variable("gl_Position".to_string()),
                        expression: Expression::BinaryOperation {
                            op: BinaryOperator::Multiply,
                            left: Box::new(Expression::Variable("u_projectionMatrix".to_string())),
                            right: Box::new(Expression::FunctionCall {
                                function_name: "vec4".to_string(),
                                arguments: vec![
                                    Expression::Variable("a_position".to_string()),
                                    Expression::Literal(LiteralValue::Float(1.0)),
                                ],
                            }),
                        },
                    },
                    Statement::VariableDeclaration {
                        data_type: DataType::Int,
                        name: "my_int_value".to_string(),
                        initializer: Some(Expression::Literal(LiteralValue::Int(1))),
                    },
                    Statement::SwitchStatement {
                        control_expr: Expression::Variable("my_int_value".to_string()),
                        cases: vec![
                            SwitchCase {
                                value: Expression::Literal(LiteralValue::Int(0)),
                                body: vec![
                                    Statement::Assignment {
                                        target: Expression::Variable("u_color".to_string()),
                                        expression: Expression::Literal(LiteralValue::Vec4(
                                            1.0, 0.0, 0.0, 1.0,
                                        )),
                                    },
                                    Statement::Break,
                                ],
                            },
                            SwitchCase {
                                value: Expression::Literal(LiteralValue::Int(1)),
                                body: vec![
                                    Statement::Assignment {
                                        target: Expression::Variable("u_color".to_string()),
                                        expression: Expression::Literal(LiteralValue::Vec4(
                                            0.0, 1.0, 0.0, 1.0,
                                        )),
                                    },
                                    Statement::Break,
                                ],
                            },
                            SwitchCase {
                                value: Expression::Literal(LiteralValue::Int(2)),
                                body: vec![
                                    Statement::Assignment {
                                        target: Expression::Variable("u_color".to_string()),
                                        expression: Expression::Literal(LiteralValue::Vec4(
                                            0.0, 0.0, 1.0, 1.0,
                                        )),
                                    },
                                    Statement::Break,
                                ],
                            },
                        ],
                        default_case: Some(vec![
                            Statement::Assignment {
                                target: Expression::Variable("u_color".to_string()),
                                expression: Expression::Literal(LiteralValue::Vec4(
                                    0.0, 0.0, 1.0, 1.0,
                                )),
                            },
                            Statement::Break,
                        ]),
                    },
                    Statement::VariableDeclaration {
                        data_type: DataType::Float,
                        name: "ternary_test_var".to_string(),
                        initializer: Some(Expression::Ternary {
                            condition: Box::new(Expression::BinaryOperation {
                                op: BinaryOperator::GreaterThan,
                                left: Box::new(Expression::Variable("temp".to_string())),
                                right: Box::new(Expression::Literal(LiteralValue::Float(0.5))),
                            }),
                            if_true: Box::new(Expression::Literal(LiteralValue::Float(1.0))),
                            if_false: Box::new(Expression::Literal(LiteralValue::Float(0.0))),
                        }),
                    },
                    Statement::VariableDeclaration {
                        data_type: DataType::Vec2,
                        name: "v_texCoord".to_string(),
                        initializer: Some(Expression::Literal(LiteralValue::Vec2(0.5, 0.5))),
                    },
                    Statement::Assignment {
                        target: Expression::Variable("u_color".to_string()),
                        expression: Expression::BuiltInCall {
                            function: BuiltInFunction::Texture,
                            argments: vec![
                                Expression::Variable("u_sampler".to_string()),
                                Expression::Variable("v_texCoord".to_string()),
                            ],
                        },
                    },
                    Statement::VariableDeclaration {
                        data_type: DataType::Float,
                        name: "light_intensity".to_string(),
                        initializer: Some(Expression::MemberAccess {
                            object: Box::new(Expression::Variable("u_light".to_string())),
                            field: "intensity".to_string(),
                        }),
                    },
                    Statement::VariableDeclaration {
                        data_type: DataType::Struct("Light".to_string()),
                        name: "my_light_instance".to_string(),
                        initializer: Some(Expression::StructConst {
                            struct_name: "Light".to_string(),
                            arguments: vec![
                                Expression::Literal(LiteralValue::Vec3(0.0, 0.0, 0.0)),
                                Expression::Literal(LiteralValue::Vec3(1.0, 0.0, 0.0)),
                                Expression::Literal(LiteralValue::Float(0.8)),
                            ],
                        }),
                    },
                    Statement::VariableDeclaration {
                        data_type: DataType::Int,
                        name: "some".to_string(),
                        initializer: Some(Expression::BinaryOperation {
                            op: BinaryOperator::Add,
                            left: Box::new(Expression::Literal(LiteralValue::Int(1))),
                            right: Box::new(Expression::Literal(LiteralValue::Int(1))),
                        }),
                    },
                    Statement::VariableDeclaration {
                        data_type: DataType::Float,
                        name: "sine".to_string(),
                        initializer: Some(Expression::BuiltInCall {
                            function: BuiltInFunction::Sin,
                            argments: vec![Expression::Variable("u_time".to_string())],
                        }),
                    },
                    Statement::VariableDeclaration {
                        data_type: DataType::Float,
                        name: "cosine".to_string(),
                        initializer: Some(Expression::BuiltInCall {
                            function: BuiltInFunction::Cos,
                            argments: vec![Expression::Variable("u_time".to_string())],
                        }),
                    },
                    Statement::VariableDeclaration {
                        data_type: DataType::Float,
                        name: "tangent".to_string(),
                        initializer: Some(Expression::BuiltInCall {
                            function: BuiltInFunction::Tan,
                            argments: vec![Expression::Variable("u_time".to_string())],
                        }),
                    },
                    Statement::VariableDeclaration {
                        data_type: DataType::Float,
                        name: "power".to_string(),
                        initializer: Some(Expression::BuiltInCall {
                            function: BuiltInFunction::Pow,
                            argments: vec![
                                Expression::Literal(LiteralValue::Float(1.0)),
                                Expression::Literal(LiteralValue::Float(2.0)),
                            ],
                        }),
                    },
                    Statement::Assignment {
                        target: Expression::Variable("fragColor".to_string()),
                        expression: Expression::Variable("v_color_in".to_string())
                    },
                    Statement::Assignment {
                        target: Expression::MemberAccess{
                            object: Box::new(Expression::Variable("u_color".to_string())),
                            field: "rgb".to_string(),
                        },
                        expression: Expression::Literal(LiteralValue::Vec3(1.0,1.0,1.0)),
                    }
                ],
            },
            Function {
                name: "caculate_light".to_string(),
                return_type: DataType::Float,
                parameters: vec![
                    (DataType::Vec3, "normal".to_string()),
                    (DataType::Vec3, "light_dir".to_string()),
                ],
                body: vec![Statement::Return(Expression::BuiltInCall {
                    function: BuiltInFunction::Dot,
                    argments: vec![
                        Expression::Variable("normal".to_string()),
                        Expression::Variable("light_dir".to_string()),
                    ],
                })],
            },
        ],
    };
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