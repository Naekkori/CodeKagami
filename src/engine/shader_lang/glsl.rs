use crate::engine::{
    engine_info::get_version,
    parser::{
        BinaryOperator, BuiltInFunction, DataType, Expression, Function, GlobalQualifier,
        GlobalVariable, InterpolationQualifier, LiteralValue, Precision, Shader, ShaderProfile,
        ShaderType, Statement, StructDef, UnaryOperator,
    },
    shader_lang::CodeGenerator,
};
#[allow(unused_imports)]
use std::{
    fmt::{self, Write as FmtWrite},
    io::Write,
};

pub struct GlslGenerator;

impl CodeGenerator for GlslGenerator {
    fn generate(shader: &Shader) -> Result<String, String> {
        let mut buffer = Vec::new();
        //생성로직
        let version_str = get_version();
        writeln!(&mut buffer, "#version {}\n", shader.program_version)
            .map_err(|e| e.to_string())?;
        writeln!(&mut buffer, "//Generator:EntryShaderLanguage (ENSL)")
            .map_err(|e| e.to_string())?;
        writeln!(&mut buffer, "//Version:{}", version_str).map_err(|e| e.to_string())?;

        if shader.profile == ShaderProfile::GLES {
            writeln!(&mut buffer, "precision mediump float;").map_err(|e| e.to_string())?;
            writeln!(&mut buffer, "precision mediump int;\n").map_err(|e| e.to_string())?;
        }
        if !shader.globals.iter().any(|g| g.name == "u_time") {
            writeln!(&mut buffer, "uniform float u_time;").map_err(|e| e.to_string())?;
        }
        if !shader.globals.iter().any(|g| g.name == "u_resolution") {
            writeln!(&mut buffer, "uniform vec2 u_resolution;\n").map_err(|e| e.to_string())?;
        }
        for struct_def in &shader.structs {
            write!(&mut buffer, "{}", &generate_struct_def(struct_def))
                .map_err(|e| e.to_string())?;
            writeln!(&mut buffer, "\n").map_err(|e| e.to_string())?;
        }

        for global in &shader.globals {
            writeln!(&mut buffer, "{};", &generate_global_variable(global))
                .map_err(|e| e.to_string())?;
        }
        writeln!(&mut buffer).map_err(|e| e.to_string())?;

        if shader.shader_type == ShaderType::Fragment {
            writeln!(&mut buffer, "\n// Auto-generated output for ES 3.0")
                .map_err(|e| e.to_string())?;
            writeln!(&mut buffer, "layout(location = 0) out vec4 _k_out_color;")
                .map_err(|e| e.to_string())?;
        }

        for function in &shader.functions {
            writeln!(buffer, "{}\n", &generate_function(function)).map_err(|e| e.to_string())?;
        }
        String::from_utf8(buffer).map_err(|e| e.to_string())
    }
}

fn generate_data_type(data_type: &DataType) -> String {
    match data_type {
        DataType::Array(base_type, _) => generate_data_type(base_type),
        DataType::Void => "void".to_string(),
        DataType::Int => "int".to_string(),
        DataType::Float => "float".to_string(),
        DataType::Vec2 => "vec2".to_string(),
        DataType::Vec3 => "vec3".to_string(),
        DataType::Vec4 => "vec4".to_string(),
        DataType::Mat4 => "mat4".to_string(),
        DataType::Mat3 => "mat3".to_string(),
        DataType::Mat2 => "mat2".to_string(),
        DataType::Uint => "uint".to_string(),
        DataType::Bool => "bool".to_string(),
        DataType::IVec2 => "ivec2".to_string(),
        DataType::IVec3 => "ivec3".to_string(),
        DataType::IVec4 => "ivec4".to_string(),
        DataType::UVec2 => "uvec2".to_string(),
        DataType::UVec3 => "uvec3".to_string(),
        DataType::UVec4 => "uvec4".to_string(),
        DataType::BVec2 => "bvec2".to_string(),
        DataType::BVec3 => "bvec3".to_string(),
        DataType::BVec4 => "bvec4".to_string(),
        DataType::Sampler3D => "sampler3D".to_string(),
        DataType::SamplerCube => "samplerCube".to_string(),
        DataType::Sampler2D => "sampler2D".to_string(),
        DataType::Struct(name) => name.clone(),
    }
}
fn generate_array_specifier(data_type: &DataType) -> String {
    if let DataType::Array(_, size) = data_type {
        format!("[{}]", size)
    } else {
        String::new()
    }
}
fn generate_qualifier(qualifier: &GlobalQualifier) -> Result<String, String> {
    match qualifier {
        GlobalQualifier::Uniform => Ok("uniform".to_string()),
        GlobalQualifier::In => Ok("in".to_string()),
        GlobalQualifier::Out => Ok("out".to_string()),
        GlobalQualifier::Const => Ok("const".to_string()),
    }
}

fn generate_global_variable(variable: &GlobalVariable) -> String {
    let mut layout_str = String::new();

    // [추가] Layout 처리
    if let Some(loc) = variable.layout_location {
        layout_str = format!("layout(location = {}) ", loc);
    }

    // [추가] Flat interpolation (Int형 Varying은 필수)
    if let Some(InterpolationQualifier::Flat) = variable.interpolation {
        layout_str.push_str("flat ");
    }

    format!(
        "{}{} {}{} {}{}",
        layout_str, // 맨 앞에 추가
        generate_qualifier(&variable.qualifier).unwrap(),
        generate_precision(&variable.precision),
        generate_data_type(&variable.data_type),
        variable.name,
        generate_array_specifier(&variable.data_type)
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

    let body_str = function
        .body
        .iter()
        .map(|stmt| {
            // generate_statement가 반환한 코드의 각 줄에 들여쓰기 추가
            generate_statement(stmt)
                .lines()
                .map(|line| format!("    {}", line))
                .collect::<Vec<String>>()
                .join("\n")
        })
        .collect::<Vec<String>>()
        .join("\n");

    format!(
        "{} {}({}) {{\n{}\n}}",
        return_type, function.name, params, body_str
    )
}

fn generate_statement(statement: &Statement) -> String {
    match statement {
        Statement::VariableDeclaration {
            data_type,
            name,
            initializer,
        } => {
            let mut s = format!(
                "{} {}{}",
                generate_data_type(data_type),
                name,
                generate_array_specifier(data_type)
            );
            if let Some(expr) = initializer {
                s.push_str(&format!(" = {}", generate_expression(expr, None)));
            }
            format!("{};", s)
        }
        Statement::Assignment { target, expression } => {
            let target_str = generate_expression(target, None);
            let expr_str = generate_expression(expression, None);

            format!("{} = {};", target_str, expr_str)
        }
        Statement::IfStatement {
            condition,
            if_body,
            else_body,
        } => {
            // if 블록 내부의 문장들은 여기서 들여쓰기
            let if_body_code = if_body
                .iter()
                .map(|stmt| format!("    {}", generate_statement(stmt)))
                .collect::<Vec<String>>()
                .join("\n");

            let mut result = format!(
                "if ({}) {{\n{}\n}}",
                generate_expression(condition, None),
                if_body_code
            );

            if let Some(else_body_vec) = else_body {
                let else_body_code = else_body_vec
                    .iter()
                    .map(|stmt| format!("    {}", generate_statement(stmt)))
                    .collect::<Vec<String>>()
                    .join("\n");
                result.push_str(&format!(" else {{\n{}\n}}", else_body_code));
            }
            result
        }
        Statement::ForLoop {
            initializer,
            condition,
            update,
            body,
        } => {
            let init_str = generate_statement(&initializer)
                .trim_end_matches(';')
                .to_string();
            let cond_str = generate_expression(condition, None);
            let update_str = generate_expression(update, None);

            let body_code = body
                .iter()
                .map(|stmt| {
                    generate_statement(stmt)
                        .lines()
                        .map(|line| format!("    {}", line))
                        .collect::<Vec<String>>()
                        .join("\n")
                })
                .collect::<Vec<String>>()
                .join("\n");

            format!(
                "for ({}; {}; {};) {{\n{}\n}}",
                init_str, cond_str, update_str, body_code
            )
        }
        Statement::WhileLoop { condition, body } => {
            let condition = generate_expression(condition, None);
            let body_code = body
                .iter()
                .map(|stmt| {
                    generate_statement(stmt)
                        .lines()
                        .map(|line| format!("    {}", line))
                        .collect::<Vec<String>>()
                        .join("\n")
                })
                .collect::<Vec<String>>()
                .join("\n");
            format!("while ({}) {{\n{}\n}}", condition, body_code)
        }
        Statement::DoLoop { body, condition } => {
            let condition = generate_expression(condition, None);
            let body_code = body
                .iter()
                .map(|stmt| {
                    generate_statement(stmt)
                        .lines()
                        .map(|line| format!("    {}", line))
                        .collect::<Vec<String>>()
                        .join("\n")
                })
                .collect::<Vec<String>>()
                .join("\n");
            format!("do{{\n{}\n}}while({});", body_code, condition)
        }
        Statement::SwitchStatement {
            control_expr,
            cases,
            default_case,
        } => {
            let control_str = generate_expression(control_expr, None);

            let cases_str = cases
                .iter()
                .map(|case| {
                    let value_str = generate_expression(&case.value, None);
                    let body_str = case
                        .body
                        .iter()
                        .map(|stmt| generate_statement(stmt))
                        .collect::<Vec<_>>()
                        .join("\n");

                    let indented_body = body_str
                        .lines()
                        .map(|line| format!("   {}", line))
                        .collect::<Vec<_>>()
                        .join("\n");

                    format!("case {}:\n{}", value_str, indented_body)
                })
                .collect::<Vec<_>>()
                .join("\n");

            let default_str = if let Some(body) = default_case {
                let body_str = body
                    .iter()
                    .map(|stmt| generate_statement(stmt))
                    .collect::<Vec<_>>()
                    .join("\n");

                let indented_body = body_str
                    .lines()
                    .map(|line| format!("   {}", line))
                    .collect::<Vec<_>>()
                    .join("\n");
                format!("default:\n{}", indented_body)
            } else {
                String::new()
            };

            let final_body = if default_str.is_empty() {
                cases_str
            } else {
                format!("{}\n{}", cases_str, default_str)
            };

            let indented_final_body = final_body
                .lines()
                .map(|line| format!("     {}", line))
                .collect::<Vec<_>>()
                .join("\n");

            format!("switch ({}) {{\n{}\n}}", control_str, indented_final_body)
        }
        Statement::Return { value } => {
            format!("return {};", generate_expression(value, None))
        }
        Statement::Break => "break;".to_string(),
        Statement::Continue => "continue;".to_string(),
        Statement::Discard => "discard;".to_string(),
    }
}

//Expression
fn generate_expression(expr: &Expression, parent_precedence: Option<u8>) -> String {
    match expr {
        Expression::Literal(literal) => generate_literal(&literal),
        Expression::Variable { name } => {
            name.clone()
        }
        Expression::BinaryOperation { op, left, right } => {
            let current_precedence = op.precedence();
            let op_str = match op {
                BinaryOperator::Add => "+",
                BinaryOperator::Subtract => "-",
                BinaryOperator::Multiply => "*",
                BinaryOperator::Divide => "/",
                BinaryOperator::GreaterThan => ">",
                BinaryOperator::LessThan => "<",
                BinaryOperator::GreaterThanOrEqual => ">=",
                BinaryOperator::LessThanOrEqual => "<=",
                BinaryOperator::Equal => "==",
                BinaryOperator::NotEqual => "!=",
                BinaryOperator::LogicalAnd => "&&",
                BinaryOperator::LogicalOr => "||",
                BinaryOperator::Modulus => "%",
                BinaryOperator::BitwiseAnd => "&",
                BinaryOperator::BitwiseOr => "|",
                BinaryOperator::BitwiseXor => "^",
                BinaryOperator::LeftShift => "<<",
                BinaryOperator::RightShift => ">>",
            };
            let mut left_str = generate_expression(left, Some(current_precedence));
            let mut right_str = generate_expression(right, Some(current_precedence));

            // [Auto-fix] GLSL ES 3.0 strict type mixing check
            if is_arithmetic_op(op) {
                let l_type = infer_type(left);
                let r_type = infer_type(right);
                if is_float_kind(&l_type) && is_int_scalar(&r_type) {
                    right_str = format!("float({})", right_str);
                } else if is_int_scalar(&l_type) && is_float_kind(&r_type) {
                    left_str = format!("float({})", left_str);
                }
            }

            let result = format!("{} {} {}", left_str, op_str, right_str);
            let parent_precedence_val = parent_precedence.unwrap_or(0);
            if current_precedence < parent_precedence_val {
                format!("({})", result)
            } else {
                result
            }
        }
        Expression::FunctionCall {
            function_name,
            arguments,
        } => {
            let args_str = arguments
                .iter()
                .map(|args| generate_expression(args, None))
                .collect::<Vec<String>>()
                .join(", ");
            format!("{}({})", function_name, args_str)
        }
        Expression::BuiltInCall {
            function,
            arguments,
        } => {
            let func_name = match function {
                BuiltInFunction::Dot => "dot",
                BuiltInFunction::Normalize => "normalize",
                BuiltInFunction::Length => "length",
                BuiltInFunction::Mix => "mix",
                BuiltInFunction::Clamp => "clamp",
                BuiltInFunction::Texture => {
                    if arguments.len() < 2 {
                        panic!(
                            "Gen Error: 'texture' function requires at least 2 arguments (sampler, coord)."
                        );
                    }
                    "texture"
                }
                BuiltInFunction::Sin => "sin",
                BuiltInFunction::Cos => "cos",
                BuiltInFunction::Tan => "tan",
                BuiltInFunction::Pow => "pow",
                BuiltInFunction::Exp => "exp",
                BuiltInFunction::Log => "log",
                BuiltInFunction::Log2 => "log2",
                BuiltInFunction::Sqrt => "sqrt",
                BuiltInFunction::Inversesqrt => "inversesqrt",
                BuiltInFunction::Step => "step",
                BuiltInFunction::Smoothstep => "smoothstep",
                BuiltInFunction::Min => "min",
                BuiltInFunction::Max => "max",
                BuiltInFunction::Abs => "abs",
                BuiltInFunction::Sign => "sign",
                BuiltInFunction::Floor => "floor",
                BuiltInFunction::Cross => "cross",
                BuiltInFunction::Ceil => "ceil",
                BuiltInFunction::Fract => "fract",
                BuiltInFunction::Distance => "distance",
                BuiltInFunction::Mod => "mod",
                BuiltInFunction::LessThan => "lessThan",
                BuiltInFunction::Asin => "asin",
                BuiltInFunction::Acos => "acos",
                BuiltInFunction::Atan => "atan",
                BuiltInFunction::Inverse => "inverse",
                BuiltInFunction::Transpose => "transpose",
                BuiltInFunction::Determinant => "determinant",
                BuiltInFunction::TextureLod => "textureLod",
                BuiltInFunction::TextureProj => "textureProj",
                BuiltInFunction::EqualVector => "equal",
                BuiltInFunction::GreaterThan => "greaterThan",
            };

            let args_str = arguments
                .iter()
                .map(|arg| generate_expression(arg, None))
                .collect::<Vec<String>>()
                .join(", ");
            format!("{}({})", func_name, args_str)
        }
        Expression::MemberAccess { object, field } => {
            format!("{}.{}", generate_expression(object, Some(255)), field)
        }
        Expression::UnaryOperation { op, operand } => {
            let op_str = match op {
                UnaryOperator::Not => "!",
                UnaryOperator::Negate => "-",
            };
            // Unary prefix operators have high precedence.
            let operand_str = generate_expression(operand, Some(100)); // Using a high precedence value for the parent.
            format!("{}{}", op_str, operand_str)
        }
        Expression::IndexAccess { object, index } => {
            let object_str = generate_expression(&object, Some(255));
            let index_str = generate_expression(index, None);
            format!("{}[{}]", object_str, index_str)
        }
        Expression::Ternary {
            condition,
            if_true,
            if_false,
        } => {
            let condition_str = generate_expression(&condition, None);
            let if_true_str = generate_expression(if_true, None);
            let if_false_str = generate_expression(&if_false, None);

            let result = format!("{} ? {} : {}", condition_str, if_true_str, if_false_str);

            let current_op_precedence = 0;
            let parent_op_precedence = parent_precedence.unwrap_or(0);

            if current_op_precedence < parent_op_precedence {
                format!("({})", result)
            } else {
                result
            }
        }
        Expression::StructConst {
            struct_name,
            arguments,
        } => {
            let args_str = arguments
                .iter()
                .map(|args| generate_expression(args, None))
                .collect::<Vec<String>>()
                .join(", ");
            format!("{}({})", struct_name, args_str)
        }
    }
}

fn is_arithmetic_op(op: &BinaryOperator) -> bool {
    matches!(
        op,
        BinaryOperator::Add
            | BinaryOperator::Subtract
            | BinaryOperator::Multiply
            | BinaryOperator::Divide
    )
}

fn is_float_kind(t: &Option<DataType>) -> bool {
    if let Some(dt) = t {
        matches!(
            dt,
            DataType::Float
                | DataType::Vec2
                | DataType::Vec3
                | DataType::Vec4
                | DataType::Mat2
                | DataType::Mat3
                | DataType::Mat4
        )
    } else {
        false
    }
}

fn is_int_scalar(t: &Option<DataType>) -> bool {
    if let Some(dt) = t {
        matches!(dt, DataType::Int)
    } else {
        false
    }
}

fn infer_type(expr: &Expression) -> Option<DataType> {
    match expr {
        Expression::Literal(lit) => match lit {
            LiteralValue::Float(_) => Some(DataType::Float),
            LiteralValue::Int(_) => Some(DataType::Int),
            // [추가] 파서에 Uint/Bool 리터럴이 있다면 주석 해제
            LiteralValue::Uint(_) => Some(DataType::Uint),
            LiteralValue::Bool(_) => Some(DataType::Bool),
            LiteralValue::Vec2(..) => Some(DataType::Vec2),
            LiteralValue::Vec3(..) => Some(DataType::Vec3),
            LiteralValue::Vec4(..) => Some(DataType::Vec4),
            LiteralValue::Mat4(_) => Some(DataType::Mat4),
            _ => None,
        },
        Expression::Variable { name } => match name.as_str() {
            // [내장 변수]
            "u_time" => Some(DataType::Float),
            "u_resolution" => Some(DataType::Vec2),
            "gl_FragCoord" => Some(DataType::Vec4),
            "gl_Position" => Some(DataType::Vec4), 
            "_k_out_color" => Some(DataType::Vec4),
            _ => None, // 실제로는 심볼 테이블 조회가 필요함
        },
        Expression::BuiltInCall { function, arguments } => match function {
            // 1. [항상 Float 반환] (내적, 거리, 길이)
            BuiltInFunction::Dot | BuiltInFunction::Length | BuiltInFunction::Distance => Some(DataType::Float),
            
            // 2. [항상 Vec4 반환] (텍스처)
            BuiltInFunction::Texture | BuiltInFunction::TextureLod | BuiltInFunction::TextureProj => Some(DataType::Vec4),

            // 3. [항상 Vec3 반환] (외적)
            BuiltInFunction::Cross => Some(DataType::Vec3),
            
            // 4. [입력 타입 유지 (Component-wise)]
            // 첫 번째 인자의 타입을 그대로 따라감 (예: sin(vec3) -> vec3)
            BuiltInFunction::Sin | BuiltInFunction::Cos | BuiltInFunction::Tan |
            BuiltInFunction::Asin | BuiltInFunction::Acos | BuiltInFunction::Atan |
            BuiltInFunction::Pow | BuiltInFunction::Exp | BuiltInFunction::Log |
            BuiltInFunction::Log2 | BuiltInFunction::Sqrt | BuiltInFunction::Inversesqrt |
            BuiltInFunction::Mix | BuiltInFunction::Clamp | BuiltInFunction::Step |
            BuiltInFunction::Smoothstep | BuiltInFunction::Normalize |
            BuiltInFunction::Floor | BuiltInFunction::Ceil | BuiltInFunction::Fract |
            BuiltInFunction::Mod | BuiltInFunction::Min | BuiltInFunction::Max | 
            BuiltInFunction::Abs | BuiltInFunction::Sign => {
                if let Some(arg) = arguments.get(0) {
                    infer_type(arg)
                } else {
                    None
                }
            },
            
            // 5. [비교 함수 (Bool 반환)]
            // 엄밀히는 bvec일 수 있지만, 논리 연산을 위해 Bool 계열로 처리
            BuiltInFunction::LessThan | BuiltInFunction::GreaterThan | BuiltInFunction::EqualVector => Some(DataType::Bool),
             
            _ => None,
        },
        Expression::FunctionCall { function_name, .. } => match function_name.as_str() {
            // 생성자 타입 추론
            "vec2" => Some(DataType::Vec2),
            "vec3" => Some(DataType::Vec3),
            "vec4" => Some(DataType::Vec4),
            "mat2" => Some(DataType::Mat2),
            "mat3" => Some(DataType::Mat3),
            "mat4" => Some(DataType::Mat4),
            "int" => Some(DataType::Int),
            "float" => Some(DataType::Float),
            "uint" => Some(DataType::Uint),
            "bool" => Some(DataType::Bool),
            _ => None,
        },
        Expression::BinaryOperation { op, left, right } => {
            // 1. 논리/비교 연산 -> Bool 반환
            match op {
                BinaryOperator::Equal | BinaryOperator::NotEqual |
                BinaryOperator::LessThan | BinaryOperator::GreaterThan |
                BinaryOperator::LessThanOrEqual | BinaryOperator::GreaterThanOrEqual |
                BinaryOperator::LogicalAnd | BinaryOperator::LogicalOr => return Some(DataType::Bool),
                _ => {}
            }

            // 2. 산술 연산 -> 타입 전파 (벡터 우선)
            let l = infer_type(left);
            let r = infer_type(right);
            
            match (l, r) {
                (Some(t1), Some(t2)) => {
                    if t1 == t2 { Some(t1) } // 타입 같음 (Vec + Vec)
                    else if t1 == DataType::Float { Some(t2) } // Float * Vec
                    else if t2 == DataType::Float { Some(t1) } // Vec * Float
                    else if t1 == DataType::Mat4 && t2 == DataType::Vec4 { Some(DataType::Vec4) } // Mat * Vec
                    else { None }
                },
                _ => None
            }
        },
        Expression::MemberAccess { field, .. } => {
            // [중요] Swizzling 길이로 타입 추론 (.x -> Float, .xy -> Vec2)
            match field.len() {
                1 => Some(DataType::Float),
                2 => Some(DataType::Vec2),
                3 => Some(DataType::Vec3),
                4 => Some(DataType::Vec4),
                _ => None
            }
        },
        // 구조체 생성자 등
        Expression::StructConst { struct_name, .. } => Some(DataType::Struct(struct_name.clone())),
        _ => None,
    }
}
fn generate_struct_def(struct_def: &StructDef) -> String {
    let fields_str = struct_def
        .fields
        .iter()
        .map(|field| {
            format!(
                "   {}{} {};",
                generate_precision(&field.precision),
                generate_data_type(&field.data_type),
                field.name
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!("struct {} {{\n{}\n}};", struct_def.name, fields_str)
}
fn generate_precision(precision: &Precision) -> String {
    match precision {
        Precision::High => "highp ".to_string(),
        Precision::Medium => "mediump ".to_string(),
        Precision::Low => "lowp ".to_string(),
        Precision::Default => "".to_string(),
    }
}
fn generate_literal(literal: &LiteralValue) -> String {
    match literal {
        LiteralValue::Float(f) => {
            let s = f.to_string();
            if s.contains('.') {
                s
            } else {
                format!("{}.0", s)
            }
        }
        LiteralValue::Vec2(x, y) => format!(
            "vec2({}, {})",
            generate_literal(&LiteralValue::Float(*x)),
            generate_literal(&LiteralValue::Float(*y))
        ),
        LiteralValue::Vec3(x, y, z) => format!(
            "vec3({}, {}, {})",
            generate_literal(&LiteralValue::Float(*x)),
            generate_literal(&LiteralValue::Float(*y)),
            generate_literal(&LiteralValue::Float(*z))
        ),
        LiteralValue::Vec4(x, y, z, w) => format!(
            "vec4({}, {}, {}, {})",
            generate_literal(&LiteralValue::Float(*x)),
            generate_literal(&LiteralValue::Float(*y)),
            generate_literal(&LiteralValue::Float(*z)),
            generate_literal(&LiteralValue::Float(*w))
        ),
        LiteralValue::Int(i) => format!("{}", i),
        LiteralValue::Comment(s) => format!("//{}", s),
        LiteralValue::Uint(u) => format!("{}u", u), // Uint는 뒤에 u를 붙임
        LiteralValue::Bool(b) => format!("{}", b),  // true/false
        LiteralValue::Mat4(m) => {
            let rows = m
                .chunks(4)
                .map(|row_slice| {
                    let row_values = row_slice
                        .iter()
                        .map(|v| generate_literal(&LiteralValue::Float(*v)))
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("   {}", row_values)
                })
                .collect::<Vec<_>>()
                .join(",\n");
            format!("mat4(\n{}\n)", rows)
        }
    }
}
