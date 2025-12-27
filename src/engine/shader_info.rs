use serde::{Serialize, Deserialize};
use crate::engine::parser::{Shader, GlobalQualifier};

#[derive(Serialize, Deserialize, Debug)]
pub struct ShaderMetadata {
    pub uniforms: Vec<UniformInfo>,
    pub attributes: Vec<AttributeInfo>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct UniformInfo {
    pub name: String,
    pub data_type: String, // "float", "vec3" 등
    pub location: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct AttributeInfo {
    pub name: String,
    pub data_type: String,
    pub location: Option<i32>,
}

pub fn extract_metadata(shader: &Shader) -> ShaderMetadata {
    let mut uniforms = Vec::new();
    let mut attributes = Vec::new();

    // 1. 전역 변수 분석
    for global in &shader.globals {
        match global.qualifier {
            GlobalQualifier::Uniform => {
                // 내장 유니폼(u_time 등)은 제외할지 포함할지 정책 결정 필요
                uniforms.push(UniformInfo {
                    name: global.name.clone(),
                    data_type: format!("{:?}", global.data_type), // DataType Enum을 문자열로 변환 필요
                    location: global.layout_location,
                });
            }
            GlobalQualifier::In => {
                // Vertex Shader의 경우 In은 Attribute임
                attributes.push(AttributeInfo {
                    name: global.name.clone(),
                    data_type: format!("{:?}", global.data_type),
                    location: global.layout_location,
                });
            }
            _ => {}
        }
    }

    // 2. 자동 주입된 유니폼들도 메타데이터에 포함해야 엔진이 바인딩 가능
    // (u_time, u_mouse 등 하드코딩 된 것들 추가 로직 필요)
    let standard_uniforms = vec![
        ("u_time", "Float"),
        ("u_resolution", "Vec2"),
        ("u_mouse", "Vec4"),       // (x, y, click_x, click_y)
        ("u_deltaTime", "Float"),
        ("u_frame", "Int"),
        ("u_texture", "Sampler2D")
    ];
    for (std_name, std_type) in standard_uniforms {
        uniforms.push(UniformInfo {
            name: std_name.to_string(),
            data_type: std_type.to_string(),
            location: None,
        });
    }
        
    ShaderMetadata { uniforms, attributes }
}