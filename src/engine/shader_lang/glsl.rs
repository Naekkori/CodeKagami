use std::fmt::format;

use crate::engine::{
    parser::{
        BinaryOperator, DataType, Expression, Function, GlobalQualifier, GlobalVariable,
        LiteralValue, Statement,
    },
    shader_lang::CodeGenerator,
};

pub struct GlslGenerator;

impl CodeGenerator for GlslGenerator {
    fn generate(shader: &crate::engine::parser::Shader) -> String {
        let mut glsl_code = String::new();
        //생성로직
        glsl_code.push_str("//Generator: EntryShaderLanguage (ENSL)\n");

        for global in &shader.globals {
            glsl_code.push_str(&generate_global_variable(global));
            glsl_code.push_str(";\n");
        }
        glsl_code.push_str("\n");

        for function in &shader.functions {
            glsl_code.push_str(&generate_function(function));
            glsl_code.push_str("\n");
        }
        glsl_code
    }
}

fn generate_data_type(data_type: &DataType) -> String {
    match data_type {
        crate::engine::parser::DataType::Void => "void".to_string(),
        crate::engine::parser::DataType::Float => "float".to_string(),
        crate::engine::parser::DataType::Vec2 => "vec2".to_string(),
        crate::engine::parser::DataType::Vec3 => "vec3".to_string(),
        crate::engine::parser::DataType::Vec4 => "vec4".to_string(),
        crate::engine::parser::DataType::Mat4 => "mat4".to_string(),
    }
}

fn generate_qualifier(qualifier: &GlobalQualifier) -> String {
    match qualifier {
        GlobalQualifier::Uniform => "uniform".to_string(),
        GlobalQualifier::Varying => "varying".to_string(),
        GlobalQualifier::Attribute => "attribute".to_string(),
    }
}

fn generate_global_variable(variable: &GlobalVariable) -> String {
    format!(
        "{} {} {}",
        generate_qualifier(&variable.qualifier),
        generate_data_type(&variable.data_type),
        variable.name
    )
}

fn generate_function(function: &Function) -> String {
    let return_type = generate_data_type(&function.return_type);
    let params = function
        .parameters
        .iter()
        .map(|(p_type, p_name)| format!("{} {}", generate_data_type(p_type), p_name))
        .collect::<Vec<String>>()
        .join(", ");
    let mut body_str = String::new();
    for stmt in &function.body {
        //함수본문
        body_str.push_str(&format!("    {}\n", generate_statement(stmt)));
    }

    format!(
        "{} {}({}) {{\n{}}}",
        return_type,
        function.name,
        params,
        body_str.trim_end_matches("\n"),
    )
}

fn generate_statement(statement: &Statement) -> String {
    match statement {
        Statement::VariableDeclaration {
            data_type,
            name,
            initializer,
        } => {
            let mut s = format!("{} {}", generate_data_type(data_type), name);
            if let Some(expr) = initializer {
                s.push_str(&format!(" = {}", generate_expression(expr)));
            }
            format!("{};", s)
        }
        Statement::Assignment { target, expression } => {
            format!("{} = {};", target, generate_expression(expression))
        }
        Statement::IfStatement {
            condition,
            if_body,
            else_body,
        } => "//if-statement not implemented yet".to_string(),
        Statement::Return(_) => "//return not implemented yet".to_string(),
    }
}

//Expression
fn generate_expression(expr: &Expression) -> String {
    match expr {
        Expression::Literal(literal) => generate_literal(&literal),
        Expression::Variable(name) => name.clone(),
        Expression::BinaryOperation { op, left, right } => {
            let op_char = match op {
                BinaryOperator::Add => '+',
                BinaryOperator::Subtract => '-',
                BinaryOperator::Multiply => '*',
                BinaryOperator::Divide => '/',
            };
            format!(
                "({} {} {})",
                generate_expression(&left),
                op_char,
                generate_expression(&right)
            )
        }
        //TODO:Function Call
        _ => "".to_string(),
    }
}

fn generate_literal(literal: &LiteralValue) -> String {
    match literal {
        LiteralValue::Float(f) => format!("{:.1}", f),
        LiteralValue::Vec2(x, y) => format!("vec2({:.1}, {:.1})", x, y),
        LiteralValue::Vec3(x, y, z) => format!("vec3({:.1}, {:.1}, {:.1})", x, y, z),
        LiteralValue::Vec4(x, y, z, w) => format!("vec4({:.1}, {:.1}, {:.1},{:.1})", x, y, z, w),
    }
}
