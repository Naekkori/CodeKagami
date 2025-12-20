use serde::{Deserialize, Serialize};

/**
 * Kagami Shader Parser
 * Blockly to Shader
 */

#[derive(Serialize, Deserialize)]
pub struct Shader {
    pub profile: ShaderProfile,
    pub program_version: String,
    pub shader_type: ShaderType,
    pub structs: Vec<StructDef>,
    pub globals: Vec<GlobalVariable>,
    pub functions: Vec<Function>,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum ShaderType {
    Vertex,
    Fragment,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum ShaderProfile {
    GL,
    GLES,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum BuiltInFunction {
    // [벡터/수학]
    Dot,
    Cross, // Cross Product 누락됨
    Normalize,
    Length,
    Distance,
    Mix,
    Clamp,
    Step,
    Smoothstep, // Step류 함수 필수
    Min,
    Max,
    Abs,
    Sign,
    Floor,
    Ceil,
    Fract,
    Mod, // 기본 수학
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Pow,
    Exp,
    Log,
    Log2,
    Sqrt,
    Inversesqrt,

    // [행렬]
    Inverse,
    Transpose,
    Determinant, // 3.0 필수

    // [텍스처]
    Texture,
    TextureLod,
    TextureProj,

    // [벡터 관계 - if문 대신 사용]
    LessThan,
    GreaterThan,
    EqualVector, // equal()은 예약어 충돌 주의
}

#[derive(Serialize, Deserialize)]
pub struct GlobalVariable {
    pub layout_location: Option<i32>,
    pub qualifier: GlobalQualifier,
    pub interpolation: Option<InterpolationQualifier>,
    pub precision: Precision,
    pub data_type: DataType,
    pub name: String,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum InterpolationQualifier {
    Flat,
    Smooth,
    Centroid,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum GlobalQualifier {
    Uniform,
    In,
    Out,
    Const,
}

#[derive(Serialize, Deserialize)]
pub struct Function {
    pub name: String,
    pub return_type: DataType,
    pub parameters: Vec<(DataType, String)>,
    pub body: Vec<Statement>,
}
#[derive(Serialize, Deserialize)]
pub struct StructField {
    pub precision: Precision,
    pub data_type: DataType,
    pub name: String,
}
#[derive(Serialize, Deserialize)]
pub struct StructDef {
    pub name: String,
    pub fields: Vec<StructField>,
}
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct SwitchCase {
    pub value: Expression,
    pub body: Vec<Statement>,
}
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[allow(dead_code)]
pub enum Statement {
    VariableDeclaration {
        data_type: DataType,
        name: String,
        initializer: Option<Expression>,
    },
    Assignment {
        target: Expression,
        expression: Expression,
    },
    IfStatement {
        condition: Expression,
        if_body: Vec<Statement>,
        else_body: Option<Vec<Statement>>,
    },
    SwitchStatement {
        control_expr: Expression,
        cases: Vec<SwitchCase>,
        default_case: Option<Vec<Statement>>,
    },
    ForLoop {
        initializer: Box<Statement>,
        condition: Expression,
        update: Expression,
        body: Vec<Statement>,
    },
    WhileLoop {
        condition: Expression,
        body: Vec<Statement>,
    },
    DoLoop {
        body: Vec<Statement>,
        condition: Expression,
    },
    Break,
    Continue,
    Discard,
    Return {
        value: Expression,
    },
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[allow(dead_code)]
pub enum Expression {
    Literal(LiteralValue),
    Variable {
        name: String,
    },
    BinaryOperation {
        op: BinaryOperator,
        left: Box<Expression>,
        right: Box<Expression>,
    },
    FunctionCall {
        function_name: String,
        arguments: Vec<Expression>,
    },
    BuiltInCall {
        function: BuiltInFunction,
        arguments: Vec<Expression>,
    },
    MemberAccess {
        object: Box<Expression>,
        field: String,
    },
    UnaryOperation {
        op: UnaryOperator,
        operand: Box<Expression>,
    },
    IndexAccess {
        object: Box<Expression>,
        index: Box<Expression>,
    },
    Ternary {
        condition: Box<Expression>,
        if_true: Box<Expression>,
        if_false: Box<Expression>,
    },
    StructConst {
        struct_name: String,
        arguments: Vec<Expression>,
    },
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum BinaryOperator {
    // 산술
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulus, // % (나머지 연산 필수)

    // 비트 연산 (ES 3.0 / Uint 필수)
    BitwiseAnd, // &
    BitwiseOr,  // |
    BitwiseXor, // ^
    LeftShift,  // <<
    RightShift, // >>

    // 비교
    GreaterThan,
    LessThan,
    GreaterThanOrEqual,
    LessThanOrEqual,
    Equal,
    NotEqual,

    // 논리
    LogicalAnd,
    LogicalOr,
}
impl BinaryOperator {
    pub fn precedence(&self) -> u8 {
        match self {
            BinaryOperator::Add | BinaryOperator::Subtract => 3,
            BinaryOperator::Multiply | BinaryOperator::Divide => 4,
            BinaryOperator::GreaterThan
            | BinaryOperator::LessThan
            | BinaryOperator::GreaterThanOrEqual
            | BinaryOperator::LessThanOrEqual
            | BinaryOperator::NotEqual
            | BinaryOperator::Equal => 2,
            //논리
            BinaryOperator::LogicalAnd => 1,
            BinaryOperator::LogicalOr => 0,
            BinaryOperator::Modulus => 5,
            BinaryOperator::BitwiseAnd => 6,
            BinaryOperator::BitwiseOr => 7,
            BinaryOperator::BitwiseXor => 8,
            BinaryOperator::LeftShift => 9,
            BinaryOperator::RightShift => 9,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum Precision {
    High,
    Medium,
    Low,
    Default,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum UnaryOperator {
    Not,    // !
    Negate, // -
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum LiteralValue {
    Float(f32),
    Vec2(f32, f32),
    Vec3(f32, f32, f32),
    Vec4(f32, f32, f32, f32),
    Int(i32),
    Uint(u32),
    Bool(bool),
    Comment(String),
    Mat4([f32; 16]),
    //more...
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum DataType {
    Void,
    // [기본형]
    Int,
    Float,
    Uint,
    Bool,
    // [벡터 - Float]
    Vec2,
    Vec3,
    Vec4,
    // [벡터 - Int]
    IVec2,
    IVec3,
    IVec4,
    // [벡터 - Uint]
    UVec2,
    UVec3,
    UVec4,
    // [벡터 - Bool]
    BVec2,
    BVec3,
    BVec4,

    // [행렬]
    Mat2,
    Mat3,
    Mat4,

    // [텍스처]
    Sampler2D,
    SamplerCube,
    Sampler3D,

    Array(Box<DataType>, usize),
    Struct(String),
}
