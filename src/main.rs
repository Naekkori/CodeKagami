use crate::engine::{
    engine_info::print_info, parser::{
        BinaryOperator, BuiltInFunction, DataType, Expression, Function, GlobalQualifier,
        GlobalVariable, LiteralValue, Shader, ShaderProfile, Statement, UnaryOperator,
    }, shader_lang::{CodeGenerator, glsl::GlslGenerator}
};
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
            GlobalVariable {
                qualifier: GlobalQualifier::Varying,
                data_type: DataType::Vec3,
                name: "v_normal".to_string(),
            },
            // Add array global
            GlobalVariable {
                qualifier: GlobalQualifier::Uniform,
                data_type: DataType::Array(Box::new(DataType::Float), 5),
                name: "my_float_array".to_string(),
            },
        ],
        functions: vec![
            Function {
                name: "main".to_string(),
                return_type: DataType::Void,
                parameters: vec![],
                body: vec![
                    // Keep existing tests, but remove the bad return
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
                        if_body: vec![
                            Statement::Assignment {
                                target: "u_color".to_string(),
                                expression: Expression::Literal(LiteralValue::Vec4(
                                    1.0, 0.0, 0.0, 1.0,
                                )),
                            },
                        ],
                        else_body: Some(vec![
                            Statement::Assignment {
                                target: "u_color".to_string(),
                                expression: Expression::Literal(LiteralValue::Vec4(
                                    0.0, 1.0, 0.0, 1.0,
                                )),
                            },
                        ]),
                    },
                    // RETURN STATEMENT REMOVED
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
                        if_body: vec![
                             Statement::Assignment {
                                target: "u_color".to_string(),
                                expression: Expression::Literal(LiteralValue::Vec4(
                                    0.0, 0.0, 1.0, 1.0,
                                )),
                            },
                        ],
                        else_body: None,
                    },
                    // Add new array test
                    Statement::VariableDeclaration {
                        data_type: DataType::Float,
                        name: "array_element".to_string(),
                        initializer: Some(Expression::IndexAccess {
                            object: Box::new(Expression::Variable("my_float_array".to_string())),
                            index: Box::new(Expression::Literal(LiteralValue::Int(2))),
                        }),
                    },
                ],
            },
            Function {
                name: "caculate_light".to_string(),
                return_type: DataType::Float,
                parameters: vec![
                    (DataType::Vec3, "normal".to_string()),
                    (DataType::Vec3, "light_dir".to_string()),
                ],
                body: vec![
                    Statement::Return(Expression::BuiltInCall {
                        function: BuiltInFunction::Dot,
                        argments: vec![
                            Expression::Variable("normal".to_string()),
                            Expression::Variable("light_dir".to_string()),
                        ],
                    }),
                ],
            },
        ],
    };

    let generated_glsl = GlslGenerator::generate(&shader_ast);
    println!("{}", generated_glsl);
    print!("======== 코드생성 완료 ========\n");
}