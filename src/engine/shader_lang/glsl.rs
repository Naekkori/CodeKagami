use crate::engine::shader_lang::CodeGenerator;

pub struct GlslGenerator;

impl CodeGenerator for GlslGenerator {
    fn generate(shader: &crate::engine::parser::Shader)->String {
        let mut glsl_code = String::new();
        //생성로직
        glsl_code.push_str("//Generator: EntryShaderLanguage (ENSL)");
        glsl_code
    }
}