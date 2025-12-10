/**
 * Kagami Shader Parser
 * Blockly to Shader
 */

pub struct Shader {
    pub program_version: String,
    pub globals: Vec<GlobalVariable>,
    pub functions: Vec<Function>,
}

pub struct GlobalVariable {
    pub qualifier: GlobalQualifier,
    pub data_type: DataType,
    pub name: String,
}
#[allow(dead_code)]
pub enum GlobalQualifier {
    Uniform,
    Varying,
    Attribute,
}

pub struct Function {
    pub name: String,
    pub return_type: DataType,
    pub parameters: Vec<(DataType, String)>,
    pub body: Vec<Statement>,
}

pub enum Statement {
    VariableDeclaration {
        data_type: DataType,
        name: String,
        initializer: Option<Expression>,
    },
    Assignment {
        target: String,
        expression: Expression,
    },
    IfStatement {
        condition: Expression,
        if_body: Vec<Statement>,
        else_body: Option<Vec<Statement>>,
    },
    Return(Expression),
}

pub enum Expression {
    Literal(LiteralValue),
    Variable(String),
    BinaryOperation {
        op: BinaryOperator,
        left: Box<Expression>,
        right: Box<Expression>,
    },
}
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
impl BinaryOperator{
    pub fn precedence(&self) -> u8{
        match self {
            BinaryOperator::Add | BinaryOperator::Subtract => 3,
            BinaryOperator::Multiply | BinaryOperator::Divide => 4,
            BinaryOperator::GreaterThan
             | BinaryOperator::LessThan
             | BinaryOperator::GreaterThanOrEqual
             | BinaryOperator::LessThanOrEqual
             | BinaryOperator::NotEqual
             | BinaryOperator::Equal =>2,
            //논리
            BinaryOperator::LogicalAnd=>1,
            BinaryOperator::LogicalOr=>0,
        }
    }
}
#[allow(dead_code)]
pub enum LiteralValue {
    Float(f32),
    Vec2(f32, f32),
    Vec3(f32, f32, f32),
    Vec4(f32, f32, f32, f32),
    //more...
}
#[allow(dead_code)]
#[derive(Clone,Copy)]
pub enum DataType{
    Void,
    Float,
    Vec2,
    Vec3,
    Vec4,
    Mat4,
}