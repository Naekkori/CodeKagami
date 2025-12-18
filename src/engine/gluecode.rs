use crate::engine::{
    parser::Shader,
    shader_lang::{glsl::GlslGenerator, CodeGenerator},
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn generate_shader_from_json(json_ast_str: &str) -> Result<String, JsValue> {
    let parse_json: Shader =
        serde_json::from_str(json_ast_str).map_err(|e| JsValue::from_str(&e.to_string()))?;

    // generate가 Result를 반환하므로, 에러를 JsValue로 매핑합니다.
    GlslGenerator::generate(&parse_json).map_err(|e| JsValue::from_str(&e))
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