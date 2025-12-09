use super::parser::Shader;

pub mod glsl;

pub trait CodeGenerator {
    fn generate(shader: &Shader)->String;
}