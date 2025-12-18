use serde::{Serialize, Deserialize};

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
    Fragment
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum  ShaderProfile{
    GL,
    GLES,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum BuiltInFunction {
    Dot,
    Normalize,
    Length,
    Mix,
    Clamp,
    Texture,
    Sin,
    Cos,
    Tan,
    Pow,
}
#[derive(Serialize, Deserialize)]
pub struct GlobalVariable {
    pub qualifier: GlobalQualifier,
    pub precision: Precision,
    pub data_type: DataType,
    pub name: String,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum GlobalQualifier {
    Uniform,
    In,
    Out,
    Const
}

#[derive(Serialize, Deserialize)]
pub struct Function {
    pub name: String,
    pub return_type: DataType,
    pub parameters: Vec<(DataType, String)>,
    pub body: Vec<Statement>,
}
#[derive(Serialize, Deserialize)]
pub struct StructField{
    pub precision: Precision,
    pub data_type: DataType,
    pub name: String,
}
#[derive(Serialize, Deserialize)]
pub struct StructDef{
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
    SwitchStatement{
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
    Return{
        value: Expression
    },
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[allow(dead_code)]
pub enum Expression {
    Literal(LiteralValue),
    Variable { 
        name: String 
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
        argments: Vec<Expression>,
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
    Ternary{
        condition: Box<Expression>,
        if_true: Box<Expression>,
        if_false: Box<Expression>,
    },
    StructConst{
        struct_name: String,
        arguments: Vec<Expression>,
    }
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    GreaterThan,
    LessThan,
    GreaterThanOrEqual,
    LessThanOrEqual,
    Equal,
    NotEqual,
    //논리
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
    Comment(String),
    Mat4([f32; 16]),
    //more...
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum DataType {
    Void,
    Int,
    Float,
    Vec2,
    Vec3,
    Vec4,
    Mat4,
    Mat3,
    Uint,
    SamplerCube,
    Array(Box<DataType>, usize),
    Struct(String),
    Sampler2D,
}
