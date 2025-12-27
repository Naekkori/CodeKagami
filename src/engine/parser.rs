// parser.rs
use serde::{Deserialize, Serialize};

/**
 * Kagami Shader Parser
 * Blockly to Shader
 */

#[derive(Serialize, Deserialize)]
pub struct Shader {
    pub profile: ShaderProfile,      // "GLES"
    pub program_version: String,     // "300 es"
    pub shader_type: ShaderType,     // "Vertex" or "Fragment"
    
    // [신규 필드들]
    pub extensions: Vec<String>,                         // 예: ["GL_OES_standard_derivatives"]
    pub defines: Vec<Define>,          // 예: [("MAX_LIGHTS", Some("4"))]
    pub default_precisions: Vec<(DataType, Precision)>,  // 예: [(Float, Medium)]
    pub uniform_blocks: Vec<UniformBlock>,               // UBO 리스트
    
    pub structs: Vec<StructDef>,
    pub globals: Vec<GlobalVariable>,
    pub functions: Vec<Function>,
}
#[derive(Serialize, Deserialize)]
pub struct Define {
    pub name: String,
    pub value: Option<String>,
}
// [추가] Uniform Block 구조체
#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct UniformBlock {
    pub layout: UniformBlockLayout,
    pub block_name: String,
    pub fields: Vec<StructField>,
    pub instance_name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct UniformBlockLayout {
    pub binding: Option<i32>,
    pub memory: MemoryLayout,
    pub matrix_align: Option<MatrixAlign>,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum MemoryLayout {
    Std140,
    Shared,
    Packed,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum MatrixAlign {
    RowMajor,
    ColumnMajor,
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
    Cross,
    Normalize,
    Length,
    Distance,
    Mix,
    Clamp,
    Step,
    Smoothstep,
    Min,
    Max,
    Abs,
    Sign,
    Floor,
    Ceil,
    Fract,
    Mod,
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
    Determinant,

    // [텍스처]
    Texture,
    TextureLod,
    TextureProj,
    // [텍스처 - ES 3.0 추가]
    TexelFetch,
    TextureSize,

    // [노이즈]
    PerlinNoise,
    SimplexNoise,
    RandomNoise,
    FbmNoise,

    // [벡터 관계]
    LessThan,
    GreaterThan,
    EqualVector,

    //[반사]
    Reflect,
    Refract,
    FaceForward,
    Dfdx,
    Dfdy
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

#[derive(Serialize, Deserialize, Debug, PartialEq)]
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
    ExpressionStatement {
        expression: Expression,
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
    // [추가] 명시적 형변환 (float(intVal))
    TypeCast {
        target_type: DataType,
        expr: Box<Expression>,
    },
    // [추가] 배열 생성자 (float[](1.0, 2.0))
    ArrayConst {
        element_type: DataType,
        elements: Vec<Expression>,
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
    Modulus,

    // 비트 연산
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
    // GLSL Operator Precedence (높을수록 먼저 계산)
    // 1.  ()
    // 2.  Unary (! ~ - +)
    // 3.  * / %
    // 4.  + -
    // 5.  << >>
    // 6.  < > <= >=
    // 7.  == !=
    // 8.  &
    // 9.  ^
    // 10. |
    // 11. &&
    // 12. ||
    pub fn precedence(&self) -> u8 {
        match self {
            BinaryOperator::Multiply | BinaryOperator::Divide | BinaryOperator::Modulus => 10,
            BinaryOperator::Add | BinaryOperator::Subtract => 9,
            BinaryOperator::LeftShift | BinaryOperator::RightShift => 8,
            BinaryOperator::GreaterThan
            | BinaryOperator::LessThan
            | BinaryOperator::GreaterThanOrEqual
            | BinaryOperator::LessThanOrEqual => 7,
            BinaryOperator::Equal | BinaryOperator::NotEqual => 6,
            BinaryOperator::BitwiseAnd => 5,
            BinaryOperator::BitwiseXor => 4,
            BinaryOperator::BitwiseOr => 3,
            BinaryOperator::LogicalAnd => 2,
            BinaryOperator::LogicalOr => 1,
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
    Not,        // !
    Negate,     // -
    BitwiseNot, // ~ (ES 3.0 추가)
    PreIncrement,
    PreDecrement,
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

    // [텍스처 - ES 3.0 추가]
    ISampler2D,      // integer texture
    USampler2D,      // unsigned integer texture
    Sampler2DArray,  // texture array
    Sampler2DShadow, // shadow map

    Array(Box<DataType>, usize),
    Struct(String),
}
