/**
 * Kagami Shader Parser
 * Blockly to Shader
 */

pub struct Shader {
    pub globals: Vec<GlobalVariable>,
    pub functions: Vec<Function>,
}

pub struct GlobalVariable {
    pub qualifier: GlobalQualifier,
    pub data_type: DataType,
    pub name: String,
}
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

pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
}
impl BinaryOperator{
    pub fn precedence(&self) -> u8{
        match self {
            BinaryOperator::Add | BinaryOperator::Subtract => 1,
            BinaryOperator::Multiply | BinaryOperator::Divide => 2,
        }
    }
}
pub enum LiteralValue {
    Float(f32),
    Vec2(f32, f32),
    Vec3(f32, f32, f32),
    Vec4(f32, f32, f32, f32),
    //more...
}

#[derive(Clone,Copy)]
pub enum DataType{
    Void,
    Float,
    Vec2,
    Vec3,
    Vec4,
    Mat4,
}