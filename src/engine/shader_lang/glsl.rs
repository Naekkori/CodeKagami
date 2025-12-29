// glsl.rs
use crate::engine::{
    engine_info::get_version,
    parser::{
        BinaryOperator, BuiltInFunction, DataType, Expression, Function, GlobalQualifier,
        GlobalVariable, InterpolationQualifier, LiteralValue, MemoryLayout, Precision, Shader,
        ShaderProfile, ShaderType, Statement, StructDef, UnaryOperator, UniformBlock,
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
        let version_str = get_version();
        let noise_usage = find_noise_function_usage(shader);

        // 1. 헤더 및 버전 명시
        writeln!(&mut buffer, "#version {}\n", shader.program_version)
            .map_err(|e| e.to_string())?;
        writeln!(&mut buffer, "// Generator: EntryShaderLanguage (ENSL)")
            .map_err(|e| e.to_string())?;
        writeln!(&mut buffer, "// Engine Version: {}", version_str).map_err(|e| e.to_string())?;

        // 1.1 확장
        for ext in &shader.extensions {
            writeln!(&mut buffer, "#extension {} : enable\n", ext).map_err(|e| e.to_string())?;
        }
        // 1.2 전처리기
        for define in &shader.defines {
            match &define.value {
                Some(v) => writeln!(&mut buffer, "#define {} {}\n", define.name, v)
                    .map_err(|e| e.to_string())?,
                None => {
                    writeln!(&mut buffer, "#define {}\n", define.name).map_err(|e| e.to_string())?
                }
            }
        }
        writeln!(&mut buffer).map_err(|e| e.to_string())?;
        // 2. 기본 정밀도 (GLES 필수)
        if shader.profile == ShaderProfile::GLES {
            //가변 정밀도
            if shader.default_precisions.is_empty() {
                writeln!(&mut buffer, "precision mediump float;").map_err(|e| e.to_string())?;
                writeln!(&mut buffer, "precision mediump int;\n").map_err(|e| e.to_string())?;
            } else {
                for (data, precision) in &shader.default_precisions {
                    let prec_temp = generate_precision(precision);
                    let prec_str = prec_temp.trim();
                    let data_str = generate_data_type(data);
                    if !prec_str.is_empty() {
                        writeln!(&mut buffer, "precision {} {};\n", prec_str, data_str)
                            .map_err(|e| e.to_string())?;
                    }
                }
                writeln!(&mut buffer).map_err(|e| e.to_string())?;
            }
        }

        // 3. 기본 유니폼 (u_time, u_resolution 등)
        // (사용자가 직접 선언하지 않았을 때만 자동 추가하는 로직)
        if !shader.globals.iter().any(|g| g.name == "u_time") {
            writeln!(&mut buffer, "uniform float u_time;").map_err(|e| e.to_string())?;
        }
        if !shader.globals.iter().any(|g| g.name == "u_resolution") {
            writeln!(&mut buffer, "uniform vec2 u_resolution;\n").map_err(|e| e.to_string())?;
        }
        // 3-1 마우스
        if !shader.globals.iter().any(|g| g.name == "u_mouse") {
            writeln!(&mut buffer, "uniform vec2 u_mouse;\n").map_err(|e| e.to_string())?;
        }

        // 3-2 프레임간 시간차이
        if !shader.globals.iter().any(|g| g.name == "u_delta_time") {
            writeln!(&mut buffer, "uniform float u_delta_time;\n").map_err(|e| e.to_string())?;
        }
        // 3-3 프레임 번호
        if !shader.globals.iter().any(|g| g.name == "u_frame") {
            writeln!(&mut buffer, "uniform int u_frame;\n").map_err(|e| e.to_string())?;
        }

        // 4. 구조체 정의 (Structs)
        for struct_def in &shader.structs {
            write!(&mut buffer, "{}", &generate_struct_def(struct_def))
                .map_err(|e| e.to_string())?;
            writeln!(&mut buffer, "\n").map_err(|e| e.to_string())?;
        }

        // 5. [추가] 유니폼 블록 정의 (UBOs)
        for ubo in &shader.uniform_blocks {
            writeln!(&mut buffer, "{}", &generate_uniform_block(ubo, shader))
                .map_err(|e| e.to_string())?;
            writeln!(&mut buffer).map_err(|e| e.to_string())?;
        }

        // 6. 전역 변수 정의 (Globals)
        for global in &shader.globals {
            writeln!(&mut buffer, "{};", &generate_global_variable(global))
                .map_err(|e| e.to_string())?;
        }
        writeln!(&mut buffer).map_err(|e| e.to_string())?;

        // 7. Fragment Shader 기본 출력 (ES 3.0)
        if shader.shader_type == ShaderType::Fragment {
            // 이미 globals에 _k_out_color가 있다면 중복 선언 방지
            if !shader.globals.iter().any(|g| g.name == "_k_out_color") {
                writeln!(&mut buffer, "\n// Auto-generated output for ES 3.0")
                    .map_err(|e| e.to_string())?;
                writeln!(&mut buffer, "layout(location = 0) out vec4 _k_out_color;")
                    .map_err(|e| e.to_string())?;
            }
        }
        // 7-1 함수 전방 선언
        writeln!(&mut buffer, "\n// Forward Declarations").map_err(|e| e.to_string())?;
        for function in &shader.functions {
            // main 함수는 전방 선언 필요 없음
            if function.name != "main" {
                // 함수 헤더만 따오기 (예: "float drawBeam(vec2 uv, ...)")
                let signature = generate_function_signature(function);
                writeln!(&mut buffer, "{};", signature).map_err(|e| e.to_string())?;
            }
        }
        writeln!(&mut buffer).map_err(|e| e.to_string())?;
        // --- Injected Noise Functions (if used) ---
        if noise_usage.uses_random {
            let random_noise_fn = r#"
// Random Noise
float randomNoise(vec2 co) {
    return fract(sin(dot(co.xy, vec2(12.9898, 78.233))) * 43758.5453);
}
"#;
            writeln!(&mut buffer, "{}", random_noise_fn).map_err(|e| e.to_string())?;
        }

        if noise_usage.uses_perlin || noise_usage.uses_simplex {
            let noise_common_utils = r#"
// Common noise utilities
vec4 mod289(vec4 x) { return x - floor(x * (1.0 / 289.0)) * 289.0; }
vec3 mod289(vec3 x) { return x - floor(x * (1.0 / 289.0)) * 289.0; }
vec2 mod289(vec2 x) { return x - floor(x * (1.0 / 289.0)) * 289.0; }
vec4 permute(vec4 x) { return mod289(((x*34.0)+1.0)*x); }
vec3 permute(vec3 x) { return mod289(((x*34.0)+1.0)*x); }
vec4 taylorInvSqrt(vec4 r) { return 1.79284291400159 - 0.85373472095314 * r; }
"#;
            writeln!(&mut buffer, "{}", noise_common_utils).map_err(|e| e.to_string())?;
        }

        if noise_usage.uses_perlin {
            let perlin_noise_fn = r#"
// 2D Perlin Noise
float perlinNoise(vec2 v) {
    vec2 i = floor(v);
    vec2 f = fract(v);
    vec2 u = f*f*(3.0-2.0*f);
    float n = i.x + i.y*57.0;
    return mix(mix( dot( permute(n+vec3(0.0, 57.0, 1.0)).xy, f-vec2(0.0, 1.0) ),
                    dot( permute(n+vec3(1.0, 57.0, 1.0)).xy, f-vec2(1.0, 1.0) ), u.x),
               mix( dot( permute(n+vec3(0.0, 0.0, 1.0)).xy, f-vec2(0.0, 0.0) ),
                    dot( permute(n+vec3(1.0, 0.0, 1.0)).xy, f-vec2(1.0, 0.0) ), u.x), u.y);
}
"#;
            writeln!(&mut buffer, "{}", perlin_noise_fn).map_err(|e| e.to_string())?;
        }

        if noise_usage.uses_simplex {
            let simplex_noise_fn = r#"
// 2D Simplex Noise
float simplexNoise(vec2 v) {
    const vec2 C = vec2(0.211324865405187, 0.366025403784439);
    vec2 i  = floor(v + dot(v, C.yy));
    vec2 x0 = v - i + dot(i, C.xx);
    vec2 i1 = (x0.x > x0.y) ? vec2(1.0, 0.0) : vec2(0.0, 1.0);
    vec2 x1 = x0.xy + C.xx - i1;
    vec2 x2 = x0.xy + C.yy;
    i = mod289(i);
    vec3 p = permute( permute( i.y + vec3(0.0, i1.y, 1.0)) + i.x + vec3(0.0, i1.x, 1.0));
    vec3 m = max(0.5 - vec3(dot(x0,x0), dot(x1,x1), dot(x2,x2)), 0.0);
    m = m*m;
    m = m*m;
    vec3 x = 2.0 * fract(p * C.www) - 1.0;
    vec3 h = abs(x) - 0.5;
    vec3 ox = floor(x + 0.5);
    vec3 a0 = x - ox;
    m *= taylorInvSqrt(a0*a0 + h*h);
    vec3 g;
    g.x  = a0.x  * x0.x  + h.x  * x0.y;
    g.yz = a0.yz * vec2(x1.x,x2.x) + h.yz * vec2(x1.y,x2.y);
    return 130.0 * dot(m, g);
}
"#;
            writeln!(&mut buffer, "{}", simplex_noise_fn).map_err(|e| e.to_string())?;
        }

        if noise_usage.uses_fbm {
            let fbm_fn = r#"
// Fractional Brownian Motion
float fbm(vec2 uv) {
    float value = 0.0;
    float amplitude = 0.5;
    // lacunarity = 2.0, gain = 0.5
    for (int i = 0; i < 3; i++) {
        value += amplitude * perlinNoise(uv);
        uv *= 2.5;
        amplitude *= 0.35;
    }
    return value;
}
"#;
            writeln!(&mut buffer, "{}", fbm_fn).map_err(|e| e.to_string())?;
        }

        // 8. 함수 정의 (Functions)
        for function in &shader.functions {
            writeln!(buffer, "{}\n", &generate_function(function)).map_err(|e| e.to_string())?;
        }

        String::from_utf8(buffer).map_err(|e| e.to_string())
    }
}

// --- Helper Functions ---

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
        // 추가된 텍스처 타입 대응
        DataType::ISampler2D => "isampler2D".to_string(),
        DataType::USampler2D => "usampler2D".to_string(),
        DataType::Sampler2DArray => "sampler2DArray".to_string(),
        DataType::Sampler2DShadow => "sampler2DShadow".to_string(),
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
    let mut parts = Vec::new();

    // Layout 처리 (location)
    if let Some(loc) = variable.layout_location {
        parts.push(format!("location = {}", loc));
    }

    let layout_str = if parts.is_empty() {
        String::new()
    } else {
        format!("layout({})", parts.join(", "))
    };

    let mut final_parts = Vec::new();
    if !layout_str.is_empty() {
        final_parts.push(layout_str);
    }

    // Interpolation (Flat 등)
    if let Some(InterpolationQualifier::Flat) = variable.interpolation {
        final_parts.push("flat".to_string());
    }

    final_parts.push(generate_qualifier(&variable.qualifier).unwrap());

    let precision_str = generate_precision(&variable.precision);
    if !precision_str.is_empty() {
        final_parts.push(precision_str.trim().to_string());
    }

    final_parts.push(generate_data_type(&variable.data_type));

    let name_part = format!(
        "{}{}",
        variable.name,
        generate_array_specifier(&variable.data_type)
    );
    final_parts.push(name_part);

    final_parts.join(" ")
}
// 함수 서명 생성 (이름과 매개변수만 반환)
fn generate_function_signature(function: &Function) -> String {
    let return_type = generate_data_type(&function.return_type);
    let params = function
        .parameters
        .iter()
        .map(|(p_type, p_name)| format!("{} {}", generate_data_type(p_type), p_name))
        .collect::<Vec<String>>()
        .join(", ");
    
    format!("{} {}({})", return_type, function.name, params)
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
            let if_body_code = if_body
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

            let mut result = format!(
                "if ({}) {{\n{}\n}}",
                generate_expression(condition, None),
                if_body_code
            );

            if let Some(else_body_vec) = else_body {
                let else_body_code = else_body_vec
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
                "for ({}; {}; {}) {{\n{}\n}}",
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
            format!("do {{\n{}\n}} while({});", body_code, condition)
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

            let final_body = format!("{}\n{}", cases_str, default_str);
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
        Statement::ExpressionStatement { expression } => {
            let expr_str = generate_expression(expression, None);
            format!("{};", expr_str)
        }
    }
}

// --- Expression ---
fn generate_expression(expr: &Expression, parent_precedence: Option<u8>) -> String {
    match expr {
        Expression::Literal(literal) => generate_literal(&literal),
        Expression::Variable { name } => name.clone(),
        Expression::BinaryOperation { op, left, right } => {
            let current_precedence = op.precedence();
            let op_str = match op {
                BinaryOperator::Add => "+",
                BinaryOperator::Subtract => "-",
                BinaryOperator::Multiply => "*",
                BinaryOperator::Divide => "/",
                BinaryOperator::Modulus => "%",
                BinaryOperator::GreaterThan => ">",
                BinaryOperator::LessThan => "<",
                BinaryOperator::GreaterThanOrEqual => ">=",
                BinaryOperator::LessThanOrEqual => "<=",
                BinaryOperator::Equal => "==",
                BinaryOperator::NotEqual => "!=",
                BinaryOperator::LogicalAnd => "&&",
                BinaryOperator::LogicalOr => "||",
                BinaryOperator::BitwiseAnd => "&",
                BinaryOperator::BitwiseOr => "|",
                BinaryOperator::BitwiseXor => "^",
                BinaryOperator::LeftShift => "<<",
                BinaryOperator::RightShift => ">>",
            };

            // 1. 기본적으로 좌우 변환
            let mut left_str = generate_expression(left, Some(current_precedence));
            let mut right_str = generate_expression(right, Some(current_precedence));

            // 2. 비트 연산자라면 자동 형변환을 절대 수행하지 않음 (Int/Uint 유지)
            if is_bitwise_operator(op) {
                // 비트 연산은 우선순위가 복잡하므로 괄호로 감싸는 것이 안전할 수 있음
                // 하지만 precedence 로직이 있으므로 그대로 둠
            } else if is_arithmetic_op(op) {
                // 3. 산술 연산자일 때만 Float 자동 형변환 (Int + Float 방지)
                let l_type = infer_type(left);
                let r_type = infer_type(right);

                // 왼쪽이 실수인데 오른쪽이 정수면 오른쪽을 float로
                if is_float_kind(&l_type) && is_int_scalar(&r_type) {
                    right_str = format!("float({})", right_str);
                }
                // 왼쪽이 정수인데 오른쪽이 실수면 왼쪽을 float로
                else if is_int_scalar(&l_type) && is_float_kind(&r_type) {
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
                BuiltInFunction::Texture => "texture",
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
                BuiltInFunction::Ceil => "ceil",
                BuiltInFunction::Fract => "fract",
                BuiltInFunction::Distance => "distance",
                BuiltInFunction::Mod => "mod",
                BuiltInFunction::Cross => "cross",
                BuiltInFunction::LessThan => "lessThan",
                BuiltInFunction::GreaterThan => "greaterThan",
                BuiltInFunction::EqualVector => "equal",
                BuiltInFunction::Asin => "asin",
                BuiltInFunction::Acos => "acos",
                BuiltInFunction::Atan => "atan",
                BuiltInFunction::Inverse => "inverse",
                BuiltInFunction::Transpose => "transpose",
                BuiltInFunction::Determinant => "determinant",
                BuiltInFunction::TextureLod => "textureLod",
                BuiltInFunction::TextureProj => "textureProj",
                BuiltInFunction::TexelFetch => "texelFetch",
                BuiltInFunction::TextureSize => "textureSize",
                BuiltInFunction::PerlinNoise => "perlinNoise",
                BuiltInFunction::SimplexNoise => "simplexNoise",
                BuiltInFunction::RandomNoise => "randomNoise",
                BuiltInFunction::FbmNoise => "fbm",
                BuiltInFunction::Reflect => "reflect",
                BuiltInFunction::Refract => "refract",
                BuiltInFunction::FaceForward => "faceforward",
                BuiltInFunction::Dfdx => "dFdx",
                BuiltInFunction::Dfdy => "dFdy",
            };

            let args_str = arguments
                .iter()
                .map(|arg| generate_expression(arg, None))
                .collect::<Vec<String>>()
                .join(", ");
            format!("{}({})", func_name, args_str)
        }
        Expression::MemberAccess { object, field } => {
            // 멤버 접근(.x, .rgb 등)은 우선순위가 매우 높음 (255)
            format!("{}.{}", generate_expression(object, Some(255)), field)
        }
        Expression::UnaryOperation { op, operand } => {
            let op_str = match op {
                UnaryOperator::Not => "!",
                UnaryOperator::Negate => "-",
                // [추가] 비트 반전
                UnaryOperator::BitwiseNot => "~",
                UnaryOperator::PreIncrement => "++",
                UnaryOperator::PreDecrement => "--",
            };
            let operand_str = generate_expression(operand, Some(100));
            format!("{}{}", op_str, operand_str)
        }
        Expression::IndexAccess { object, index } => {
            let object_str = generate_expression(&object, None);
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

            // 삼항연산자는 우선순위가 낮음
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
        // [중요] 명시적 캐스팅 처리 (타입 방어)
        Expression::TypeCast { target_type, expr } => {
            let expr_str = generate_expression(expr, None);
            format!("{}({})", generate_data_type(target_type), expr_str)
        }
        Expression::ArrayConst {
            element_type,
            elements,
        } => {
            // float[](1.0, 2.0)
            let elems_str = elements
                .iter()
                .map(|e| generate_expression(e, None))
                .collect::<Vec<_>>()
                .join(", ");
            format!("{}[]({})", generate_data_type(element_type), elems_str)
        }
    }
}

// --- Utils ---

fn is_arithmetic_op(op: &BinaryOperator) -> bool {
    matches!(
        op,
        BinaryOperator::Add
            | BinaryOperator::Subtract
            | BinaryOperator::Multiply
            | BinaryOperator::Divide
    )
}

// [추가] 비트 연산자인지 확인
fn is_bitwise_operator(op: &BinaryOperator) -> bool {
    matches!(
        op,
        BinaryOperator::BitwiseAnd
            | BinaryOperator::BitwiseOr
            | BinaryOperator::BitwiseXor
            | BinaryOperator::LeftShift
            | BinaryOperator::RightShift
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
            LiteralValue::Uint(_) => Some(DataType::Uint),
            LiteralValue::Bool(_) => Some(DataType::Bool),
            LiteralValue::Vec2(..) => Some(DataType::Vec2),
            LiteralValue::Vec3(..) => Some(DataType::Vec3),
            LiteralValue::Vec4(..) => Some(DataType::Vec4),
            LiteralValue::Mat4(_) => Some(DataType::Mat4),
            _ => None,
        },
        Expression::Variable { name } => match name.as_str() {
            "u_time" => Some(DataType::Float),
            "u_resolution" => Some(DataType::Vec2),
            "gl_FragCoord" => Some(DataType::Vec4),
            "_k_out_color" => Some(DataType::Vec4),
            _ => None,
        },
        Expression::BuiltInCall {
            function,
            arguments,
        } => match function {
            BuiltInFunction::Dot | BuiltInFunction::Length | BuiltInFunction::Distance => {
                Some(DataType::Float)
            }
            BuiltInFunction::Texture
            | BuiltInFunction::TextureLod
            | BuiltInFunction::TextureProj => Some(DataType::Vec4),
            BuiltInFunction::TexelFetch => Some(DataType::Vec4),
            BuiltInFunction::TextureSize => Some(DataType::IVec2),
            BuiltInFunction::Cross => Some(DataType::Vec3),
            BuiltInFunction::LessThan
            | BuiltInFunction::GreaterThan
            | BuiltInFunction::EqualVector => Some(DataType::Bool),

            // 입력 타입 유지 그룹
            BuiltInFunction::Sin
            | BuiltInFunction::Cos
            | BuiltInFunction::Tan
            | BuiltInFunction::Pow
            | BuiltInFunction::Exp
            | BuiltInFunction::Mix
            | BuiltInFunction::Clamp
            | BuiltInFunction::Min
            | BuiltInFunction::Max
            | BuiltInFunction::Abs
            | BuiltInFunction::Sign
            | BuiltInFunction::Floor
            | BuiltInFunction::Ceil
            | BuiltInFunction::Fract
            | BuiltInFunction::Mod
            | BuiltInFunction::Normalize => arguments.get(0).and_then(|arg| infer_type(arg)),
            _ => None,
        },
        Expression::BinaryOperation { op, left, right } => {
            // 비교/논리 연산은 Bool
            match op {
                BinaryOperator::Equal
                | BinaryOperator::NotEqual
                | BinaryOperator::LessThan
                | BinaryOperator::GreaterThan
                | BinaryOperator::LessThanOrEqual
                | BinaryOperator::GreaterThanOrEqual
                | BinaryOperator::LogicalAnd
                | BinaryOperator::LogicalOr => return Some(DataType::Bool),
                _ => {}
            }

            // 산술 연산 전파
            let l = infer_type(left);
            let r = infer_type(right);
            match (l, r) {
                (Some(t1), Some(t2)) => {
                    if t1 == t2 {
                        Some(t1)
                    } else if t1 == DataType::Float {
                        Some(t2)
                    } else if t2 == DataType::Float {
                        Some(t1)
                    } else {
                        None
                    }
                }
                _ => None,
            }
        }
        Expression::MemberAccess { field, .. } => match field.len() {
            1 => Some(DataType::Float),
            2 => Some(DataType::Vec2),
            3 => Some(DataType::Vec3),
            4 => Some(DataType::Vec4),
            _ => None,
        },
        _ => None,
    }
}

// --- Noise Function AST Traversal ---

#[derive(Default)]
struct NoiseFunctionUsage {
    uses_perlin: bool,
    uses_simplex: bool,
    uses_random: bool,
    uses_fbm: bool,
}

fn find_noise_function_usage(shader: &Shader) -> NoiseFunctionUsage {
    let mut usage = NoiseFunctionUsage::default();

    for function in &shader.functions {
        for stmt in &function.body {
            check_statement_for_noise(stmt, &mut usage);
        }
    }
    usage
}

fn check_statement_for_noise(stmt: &Statement, usage: &mut NoiseFunctionUsage) {
    match stmt {
        Statement::VariableDeclaration { initializer, .. } => {
            if let Some(expr) = initializer {
                check_expression_for_noise(expr, usage);
            }
        }
        Statement::Assignment { target, expression } => {
            check_expression_for_noise(target, usage);
            check_expression_for_noise(expression, usage);
        }
        Statement::IfStatement {
            condition,
            if_body,
            else_body,
        } => {
            check_expression_for_noise(condition, usage);
            for s in if_body {
                check_statement_for_noise(s, usage);
            }
            if let Some(body) = else_body {
                for s in body {
                    check_statement_for_noise(s, usage);
                }
            }
        }
        Statement::SwitchStatement {
            control_expr,
            cases,
            default_case,
        } => {
            check_expression_for_noise(control_expr, usage);
            for case in cases {
                check_expression_for_noise(&case.value, usage);
                for s in &case.body {
                    check_statement_for_noise(s, usage);
                }
            }
            if let Some(body) = default_case {
                for s in body {
                    check_statement_for_noise(s, usage);
                }
            }
        }
        Statement::ExpressionStatement { expression } => {
            check_expression_for_noise(expression, usage);
        }
        Statement::ForLoop {
            initializer,
            condition,
            update,
            body,
        } => {
            check_statement_for_noise(initializer, usage);
            check_expression_for_noise(condition, usage);
            check_expression_for_noise(update, usage);
            for s in body {
                check_statement_for_noise(s, usage);
            }
        }
        Statement::WhileLoop { condition, body } | Statement::DoLoop { condition, body } => {
            check_expression_for_noise(condition, usage);
            for s in body {
                check_statement_for_noise(s, usage);
            }
        }
        Statement::Return { value } => {
            check_expression_for_noise(value, usage);
        }
        Statement::Break | Statement::Continue | Statement::Discard => {}
    }
}

fn check_expression_for_noise(expr: &Expression, usage: &mut NoiseFunctionUsage) {
    match expr {
        Expression::BinaryOperation { left, right, .. } => {
            check_expression_for_noise(left, usage);
            check_expression_for_noise(right, usage);
        }
        Expression::FunctionCall { arguments, .. } => {
            for arg in arguments {
                check_expression_for_noise(arg, usage);
            }
        }
        Expression::BuiltInCall {
            function,
            arguments,
        } => {
            match function {
                BuiltInFunction::PerlinNoise => usage.uses_perlin = true,
                BuiltInFunction::SimplexNoise => usage.uses_simplex = true,
                BuiltInFunction::RandomNoise => usage.uses_random = true,
                BuiltInFunction::FbmNoise => {
                    usage.uses_fbm = true;
                    usage.uses_perlin = true; // FBM depends on Perlin
                }
                _ => {}
            }
            for arg in arguments {
                check_expression_for_noise(arg, usage);
            }
        }
        Expression::MemberAccess { object, .. } => {
            check_expression_for_noise(object, usage);
        }
        Expression::UnaryOperation { operand, .. } => {
            check_expression_for_noise(operand, usage);
        }
        Expression::IndexAccess { object, index } => {
            check_expression_for_noise(object, usage);
            check_expression_for_noise(index, usage);
        }
        Expression::Ternary {
            condition,
            if_true,
            if_false,
        } => {
            check_expression_for_noise(condition, usage);
            check_expression_for_noise(if_true, usage);
            check_expression_for_noise(if_false, usage);
        }
        Expression::StructConst { arguments, .. } => {
            for arg in arguments {
                check_expression_for_noise(arg, usage);
            }
        }
        Expression::TypeCast { expr, .. } => {
            check_expression_for_noise(expr, usage);
        }
        Expression::ArrayConst { elements, .. } => {
            for el in elements {
                check_expression_for_noise(el, usage);
            }
        }
        Expression::Literal(_) | Expression::Variable { .. } => {
            // These don't contain other expressions
        }
    }
}

fn generate_struct_def(struct_def: &StructDef) -> String {
    let fields_str = struct_def
        .fields
        .iter()
        .map(|field| {
            format!(
                "    {}{} {};",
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
        LiteralValue::Uint(u) => format!("{}u", u),
        LiteralValue::Bool(b) => format!("{}", b),
        LiteralValue::Comment(s) => format!("//{}", s),
        LiteralValue::Mat4(m) => {
            // ... 행렬 포맷팅 (생략 가능, 위 코드 참조) ...
            let rows = m
                .chunks(4)
                .map(|row| {
                    row.iter()
                        .map(|v| format!("{:.1}", v))
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .collect::<Vec<_>>()
                .join(",\n");
            format!("mat4({})", rows)
        }
    }
}

// [추가] Uniform Block 생성 함수
pub fn generate_uniform_block(ubo: &UniformBlock, shader: &Shader) -> String {
    let mut parts = Vec::new();

    // [수정] ES 3.0 (WebGL 2.0) 환경에서는 셰이더 내 binding 명시 불가
    // 따라서 프로필이 GLES이고 버전이 "300 es"가 아닐 때만 binding을 출력하거나,
    // 명시적으로 ES 3.0인지 체크해서 제외해야 함.
    let is_es300 =
        shader.profile == ShaderProfile::GLES && shader.program_version.contains("300 es");

    if !is_es300 {
        if let Some(binding) = ubo.layout.binding {
            parts.push(format!("binding = {}", binding));
        }
    }
    match ubo.layout.memory {
        MemoryLayout::Std140 => parts.push("std140".to_string()),
        MemoryLayout::Shared => parts.push("shared".to_string()),
        MemoryLayout::Packed => parts.push("packed".to_string()),
    }
    // Matrix align이 있다면 추가
    // if let Some(align) = ubo.layout.matrix_align { ... }

    let layout_str = if parts.is_empty() {
        String::new()
    } else {
        format!("layout({}) ", parts.join(", "))
    };

    // 2. Body 생성 (StructField 재사용)
    let mut body = String::new();
    for field in &ubo.fields {
        body.push_str(&format!(
            "    {} {} {};\n",
            generate_precision(&field.precision), // 함수명 수정됨
            generate_data_type(&field.data_type), // 함수명 수정됨
            field.name
        ));
    }

    // 3. Instance Name 처리
    let instance_str = match &ubo.instance_name {
        Some(name) => format!(" {}", name),
        None => String::new(),
    };

    // 4. 최종 조합
    format!(
        "{}uniform {} {{\n{}}}{};",
        layout_str, ubo.block_name, body, instance_str
    )
}
