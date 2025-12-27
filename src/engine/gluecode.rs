use crate::engine::{
    parser::Shader,
    shader_lang::{glsl::GlslGenerator, CodeGenerator},
    shader_info::{extract_metadata, ShaderMetadata}, // [중요] 새로 만든 모듈 가져오기
};
use wasm_bindgen::prelude::*;
use serde::Serialize;

// JS로 보낼 최종 결과물 구조체
// 이 구조체가 JSON 객체로 변환되어 프론트엔드로 전달됩니다.
#[derive(Serialize)]
pub struct CompilationResult {
    pub glsl_code: String,        // 변환된 셰이더 코드
    pub metadata: ShaderMetadata, // 변수 목록 (슬라이더/UI 생성용)
}


#[wasm_bindgen]
pub fn generate_shader_from_json(json_ast_str: &str) -> Result<JsValue, JsValue> {
    let parse_json: Shader =
        serde_json::from_str(json_ast_str).map_err(|e| JsValue::from_str(&e.to_string()))?;
    
    // generate가 Result를 반환하므로, 에러를 JsValue로 매핑합니다.
    let glsl_code = GlslGenerator::generate(&parse_json).map_err(|e| JsValue::from_str(&e));
    let meta_data = extract_metadata(&parse_json);

    let result = CompilationResult {
        glsl_code: glsl_code?,
        metadata: meta_data,
    };

    Ok(serde_wasm_bindgen::to_value(&result).unwrap())
}
#[wasm_bindgen]
pub fn output_info(){
let logo = "
 ██████╗ ██████╗ ██████╗ ███████╗██╗  ██╗ █████╗  ██████╗  █████╗ ███╗   ███╗██╗
██╔════╝██╔═══██╗██╔══██╗██╔════╝██║ ██╔╝██╔══██╗██╔════╝ ██╔══██╗████╗ ████║██║
██║     ██║   ██║██║  ██║█████╗  █████╔╝ ███████║██║  ███╗███████║██╔████╔██║██║
██║     ██║   ██║██║  ██║██╔══╝  ██╔═██╗ ██╔══██║██║   ██║██╔══██║██║╚██╔╝██║██║
╚██████╗╚██████╔╝██████╔╝███████╗██║  ██╗██║  ██║╚██████╔╝██║  ██║██║ ╚═╝ ██║██║
 ╚═════╝ ╚═════╝ ╚═════╝ ╚══════╝╚═╝  ╚═╝╚═╝  ╚═╝ ╚═════╝ ╚═╝  ╚═╝╚═╝     ╚═╝╚═╝                                                                                                                         
";
    web_sys::console::log_1(&format!("{}", logo.trim_start()).into());
    // WASM 환경에서는 println! 대신 web_sys::console::log_1 을 사용합니다.
    web_sys::console::log_1(&"CodeKagami Engine".into());
    web_sys::console::log_1(&format!("Version: {}", crate::engine::engine_info::get_version()).into());
}