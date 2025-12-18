요청하신 **ENSL 버전 0.2.0 (WebGL 2.0 Native)** 명세서의 목차입니다. 문서 최상단에 붙여넣어 사용하시면 됩니다.

---

# Entry Shader Language (ENSL) v0.2.0 명세서 목차

1. [**개요 (Overview)**](#1-개요-overview)
2. [**데이터 타입 (Data Types)**](#2-데이터-타입-data-types)
    - 기본형, 벡터, 행렬, 텍스처, 기타
3. [**프로그램 구조 (Program Structure)**](#3-프로그램-구조-program-structure)
    - 3.1 [전역 변수 (Global Variable)](#31-전역-변수-global-variable)
4. [**구문 (Statements)**](#4-구문-statements)
    - 변수 선언, 할당, 조건문, 반복문, 스위치문, 제어문
5. [**표현식 (Expressions)**](#5-표현식-expressions)
    - 5.1 [이항 연산 (BinaryOperation)](#51-이항-연산-binaryoperation---확장됨)
    - 5.2 [내장 함수 호출 (BuiltInCall)](#52-내장-함수-호출-builtincall)
6. [**지원되는 내장 함수 (Built-in Functions)**](#6-지원되는-내장-함수-built-in-functions)
    - 수학, 기하, 행렬, 텍스처, 벡터 관계
7. [**주요 변경 및 마이그레이션 가이드 (Migration Guide)**](#7-주요-변경-및-마이그레이션-가이드-migration-guide)

---
# Entry Shader Language (ENSL) 명세서

**버전:** 0.1.1 (Revised)  
**작성자:** Naekkori  
**대상:** Kagami Shader Engine 개발자 및 블록 코딩(Blockly) 연동 개발자

---

## 1. 개요 (Overview)
**Entry Shader Language (ENSL)**는 블록 코딩 환경(예: Entry, Blockly)에서 셰이더 코드를 시각적으로 작성하고, 이를 표준 셰이더 언어(GLSL ES 3.0 등)로 변환하기 위해 설계된 **JSON 기반의 중간 표현 언어(Intermediate Representation, IR)**입니다.

Rust 기반의 `Code Kagami` 엔진을 통해 파싱 및 트랜스파일링 과정을 거쳐 실행 가능한 셰이더 코드를 생성합니다.

---

## 2. 데이터 타입 (Data Types)
ENSL은 GLSL ES 3.0 사양을 따르는 기본적인 데이터 타입을 지원합니다.

| 타입명 | 설명 | JSON 표기 예시 |
| :--- | :--- | :--- |
| `Void` | 반환값 없음 | `"Void"` |
| `Int` | 정수형 | `"Int"` |
| `Float` | 실수형 | `"Float"` |
| `Vec2` | 2차원 벡터 | `"Vec2"` |
| `Vec3` | 3차원 벡터 | `"Vec3"` |
| `Vec4` | 4차원 벡터 | `"Vec4"` |
| `Mat4` | 4x4 행렬 | `"Mat4"` |
| `Sampler2D` | 2D 텍스처 샘플러 | `"Sampler2D"` |
| `Array` | 배열 | `{"Array": ["Float", 5]}` (Float[5]) |
| `Struct` | 사용자 정의 구조체 | `{"Struct": "Light"}` |

---

## 3. 프로그램 구조 (Program Structure)
최상위 JSON 객체는 `Shader` 구조체로 정의됩니다.

```json
{
  "profile": "GLES",          // 프로파일: "GL" 또는 "GLES"
  "program_version": "300 es",// 버전 문자열
  "structs": [],              // 구조체 정의 목록
  "globals": [],              // 전역 변수 목록
  "functions": []             // 함수 정의 목록
}
```

### 3.1 전역 변수 (Global Variable)
전역 변수는 한정자(Qualifier), 정밀도(Precision), 타입, 이름을 가집니다.

*   **Qualifier:** `Uniform`, `Varying`, `Attribute`, `In`, `Out`
*   **Precision:** `High`, `Medium`, `Low`, `Default`

```json
{
  "qualifier": "Uniform",
  "precision": "Medium",
  "data_type": "Float",
  "name": "u_time"
}
```

### 3.2 구조체 정의 (Struct Definition)
사용자 정의 자료형을 선언합니다.

```json
{
  "name": "Light",
  "fields": [
    { "precision": "Default", "data_type": "Vec3", "name": "position" }
  ]
}
```

---

## 4. 구문 (Statements)
함수 본문(`body`)을 구성하는 실행 단위입니다. 모든 구문은 `type` 필드로 식별됩니다.

### 4.1 변수 선언 (VariableDeclaration)
```json
{
  "type": "VariableDeclaration",
  "data_type": "Float",
  "name": "temp",
  "initializer": { "type": "Literal", "Float": 1.0 } // 선택 사항 (Option)
}
```

### 4.2 할당 (Assignment)
```json
{
  "type": "Assignment",
  "target": { "type": "Variable", "name": "x" },
  "expression": { "type": "Literal", "Int": 10 }
}
```

### 4.3 조건문 (IfStatement)
`else_body`는 생략 가능(`null`)합니다.
```json
{
  "type": "IfStatement",
  "condition": { ... }, // Expression
  "if_body": [ ... ],   // List of Statements
  "else_body": [ ... ]
}
```

### 4.4 반복문 (Loops)

**While Loop**
```json
{
  "type": "WhileLoop",
  "condition": { ... },
  "body": [ ... ]
}
```

**For Loop**
```json
{
  "type": "ForLoop",
  "initializer": { "type": "VariableDeclaration", ... }, // Statement
  "condition": { ... },                                  // Expression
  "update": { ... },                                     // Expression
  "body": [ ... ]
}
```

### 4.5 스위치문 (SwitchStatement)
```json
{
  "type": "SwitchStatement",
  "control_expr": { "type": "Variable", "name": "mode" },
  "cases": [
    {
      "value": { "type": "Literal", "Int": 0 },
      "body": [ { "type": "Break" } ]
    }
  ],
  "default_case": [ ... ]
}
```

### 4.6 반환 (Return)
**주의:** `Return`은 값을 포함하는 구조체 형태입니다.
```json
{
  "type": "Return",
  "value": { "type": "Literal", "Float": 0.0 }
}
```

---

## 5. 표현식 (Expressions)
값을 계산하거나 반환하는 단위입니다.

### 5.1 리터럴 (Literal)
값의 타입에 따라 키가 달라집니다.
*   `Float`: `{"type": "Literal", "Float": 1.0}`
*   `Int`: `{"type": "Literal", "Int": 1}`
*   `Vec3`: `{"type": "Literal", "Vec3": [0.0, 1.0, 0.0]}`

### 5.2 변수 참조 (Variable)
**주의:** `name` 필드를 명시해야 합니다.
```json
{ "type": "Variable", "name": "u_time" }
```

### 5.3 이항 연산 (BinaryOperation)
*   **산술:** `Add`, `Subtract`, `Multiply`, `Divide`
*   **비교:** `GreaterThan`, `LessThan`, `GreaterThanOrEqual`, `LessThanOrEqual`, `Equal`, `NotEqual`
*   **논리:** `LogicalAnd` (`&&`), `LogicalOr` (`||`)

```json
{
  "type": "BinaryOperation",
  "op": "Add",
  "left": { ... },
  "right": { ... }
}
```

### 5.4 단항 연산 (UnaryOperation)
*   `Negate` (`-`), `Not` (`!`)

### 5.5 함수 호출 (Call)

**사용자 정의 함수**
```json
{
  "type": "FunctionCall",
  "function_name": "myFunc",
  "arguments": [ ... ]
}
```

**내장 함수 (BuiltInCall)**
`function` 필드에 Enum 문자열을 대문자로 시작(PascalCase)하여 명시합니다. (상세 목록은 7번 항목 참조)
```json
{
  "type": "BuiltInCall",
  "function": "Normalize",
  "argments": [ ... ] // *주의: 필드명은 'arguments'가 아니라 'argments' 입니다.
}
```

### 5.6 접근자 (Access)

**멤버 접근 (MemberAccess)**
구조체 필드나 벡터 성분(`x`, `y`, `r`, `g` 등) 접근.
```json
{
  "type": "MemberAccess",
  "object": { "type": "Variable", "name": "v_pos" },
  "field": "x"
}
```

**인덱스 접근 (IndexAccess)**
배열이나 벡터 인덱싱.
```json
{
  "type": "IndexAccess",
  "object": { "type": "Variable", "name": "my_array" },
  "index": { "type": "Literal", "Int": 0 }
}
```

### 5.7 삼항 연산자 (Ternary)
```json
{
  "type": "Ternary",
  "condition": { ... },
  "if_true": { ... },
  "if_false": { ... }
}
```

### 5.8 구조체 생성자 (StructConst)
```json
{
  "type": "StructConst",
  "struct_name": "Light",
  "arguments": [ ... ]
}
```

---

## 7. 지원되는 내장 함수 (Supported Built-in Functions)
`BuiltInCall` 표현식의 `function` 필드에 사용할 수 있는 값들입니다. GLSL 내장 함수와 1:1로 대응됩니다.

| Enum 값 | GLSL 대응 함수 | 설명 | 매개변수 예시 |
| :--- | :--- | :--- | :--- |
| `Dot` | `dot(x, y)` | 두 벡터의 내적을 계산합니다. | `Vec3`, `Vec3` |
| `Normalize` | `normalize(x)` | 벡터의 방향을 유지하며 길이를 1로 만듭니다. | `Vec3` |
| `Length` | `length(x)` | 벡터의 길이(크기)를 반환합니다. | `Vec3` |
| `Mix` | `mix(x, y, a)` | x와 y 사이를 a만큼 선형 보간합니다. | `float/vec`, `float/vec`, `float` |
| `Clamp` | `clamp(x, min, max)` | x의 값을 min과 max 사이로 제한합니다. | `float`, `float`, `float` |
| `Texture` | `texture(sampler, P)` | 텍스처에서 좌표 P 위치의 색상을 샘플링합니다. | `Sampler2D`, `Vec2` |
| `Sin` | `sin(angle)` | 사인 함수 (라디안) | `float` |
| `Cos` | `cos(angle)` | 코사인 함수 (라디안) | `float` |
| `Tan` | `tan(angle)` | 탄젠트 함수 (라디안) | `float` |
| `Pow` | `pow(x, y)` | x의 y 거듭제곱을 계산합니다. | `float`, `float` |

---

## 8. 구현 시 주의 사항 (Implementation Notes)

1.  **JSON 직렬화 규칙:** Rust의 `serde` 라이브러리를 사용하며, Enum의 태깅 방식은 `#[serde(tag = "type")]`을 따릅니다.
2.  **호환성 변경 사항:** 
    *   `Expression::Variable`은 `{ "name": "..." }` 형태의 객체여야 합니다 (단순 문자열 사용 불가).
    *   `Statement::Return`은 `{ "value": ... }` 형태여야 합니다.
3.  **필드명 오타:** `BuiltInCall`의 인자 리스트 필드명은 `arguments`가 아닌 **`argments`**입니다. (Rust 코드 정의 일치 필요)
4.  **식별자(Identifier):** GLSL 예약어(`gl_Position` 제외)를 피해서 변수명을 지어야 합니다.

---

# Entry Shader Language (ENSL) 명세서

**버전:** 0.2.0 (WebGL 2.0 Native)  
**작성자:** Naekkori  
**대상:** Kagami Shader Engine 개발자

---

## 1. 개요 (Overview)
**Entry Shader Language (ENSL)**는 **GLSL ES 3.0 (WebGL 2.0)** 표준을 타겟으로 하는 셰이더 중간 표현 언어(IR)입니다.
기존 버전과의 하위 호환성을 제거하고, 최신 그래픽스 기능(비트 연산, 정수형 텍스처, 레이아웃 지정 등)을 지원하도록 재설계되었습니다.

---

## 2. 데이터 타입 (Data Types)
ES 3.0 사양에 맞춰 정수형, 불리언, 다양한 행렬 및 샘플러 타입이 추가되었습니다.

| 대분류 | 타입명 | 설명 | JSON 표기 예시 |
| :--- | :--- | :--- | :--- |
| **기본형** | `Void` | 반환값 없음 | `"Void"` |
| | `Bool` | 논리형 (true/false) | `"Bool"` |
| | `Int` | 부호 있는 정수 | `"Int"` |
| | `Uint` | 부호 없는 정수 | `"Uint"` |
| | `Float` | 실수형 | `"Float"` |
| **벡터** | `Vec2` ~ `Vec4` | 실수형 벡터 | `"Vec3"` |
| | `IVec2` ~ `IVec4` | 정수형 벡터 | `"IVec2"` |
| | `UVec2` ~ `UVec4` | Unsigned 정수형 벡터 | `"UVec3"` |
| | `BVec2` ~ `BVec4` | 불리언 벡터 | `"BVec3"` |
| **행렬** | `Mat2`, `Mat3`, `Mat4` | 정사각 행렬 | `"Mat3"` |
| **텍스처** | `Sampler2D` | 2D 텍스처 | `"Sampler2D"` |
| | `SamplerCube` | 큐브맵 텍스처 | `"SamplerCube"` |
| **기타** | `Array` | 배열 | `{"Array": ["Float", 5]}` |
| | `Struct` | 사용자 정의 구조체 | `{"Struct": "Light"}` |

---

## 3. 프로그램 구조 (Program Structure)
최상위 JSON 객체는 `Shader` 구조체입니다. **`shader_type` 필드가 필수**입니다.

```json
{
  "profile": "GLES",          // 고정값
  "program_version": "300 es",// 고정값
  "shader_type": "Fragment",  // "Vertex" 또는 "Fragment" (필수)
  "structs": [],
  "globals": [],
  "functions": []
}
```

### 3.1 전역 변수 (Global Variable)
GLSL ES 3.0 문법에 맞춰 Qualifier가 변경되었으며, `layout` 속성이 추가되었습니다.

*   **Qualifier:** `Uniform`, `In`, `Out`, `Const` (`Attribute`, `Varying` 제거됨)
*   **Layout:** `layout_location` 필드로 `layout(location = N)` 지정 가능.

```json
{
  "qualifier": "In",
  "layout_location": 0,       // layout(location = 0) in ...
  "precision": "Medium",
  "data_type": "Vec3",
  "name": "a_position"
}
```

---

## 4. 구문 (Statements)
(기존 0.1.1 버전과 구조는 동일하나, 내부에서 사용 가능한 표현식의 범위가 확장되었습니다.)

*   `VariableDeclaration`
*   `Assignment`
*   `IfStatement`
*   `WhileLoop`, `ForLoop`, `DoLoop`
*   `SwitchStatement` (조건식은 반드시 `Int` 또는 `Uint`여야 함)
*   `Return`, `Break`, `Continue`, `Discard`

---

## 5. 표현식 (Expressions)
비트 연산자와 ES 3.0 전용 내장 함수 호출이 지원됩니다.

### 5.1 이항 연산 (BinaryOperation) - 확장됨
기존 산술/비교/논리 연산자에 **비트 연산**과 **나머지 연산**이 추가되었습니다.

*   **산술:** `Add`, `Subtract`, `Multiply`, `Divide`, `Modulus` (`%`)
*   **비트:** `BitwiseAnd`(`&`), `BitwiseOr`(`|`), `BitwiseXor`(`^`), `LeftShift`(`<<`), `RightShift`(`>>`)
*   **비교/논리:** `Equal`, `NotEqual`, `LogicalAnd`, `LogicalOr` 등 기존 동일

### 5.2 내장 함수 호출 (BuiltInCall)
함수명이 대폭 추가되었습니다. (아래 6번 항목 참조)
*   **주의:** 인자 리스트 필드명은 여전히 **`argments`** (오타 유지) 입니다.

```json
{
  "type": "BuiltInCall",
  "function": "Texture",
  "argments": [
    { "type": "Variable", "name": "u_texture" },
    { "type": "Variable", "name": "v_uv" }
  ]
}
```

---

## 6. 지원되는 내장 함수 (Built-in Functions)
GLSL ES 3.0 표준 함수들을 지원합니다.

| 카테고리 | Enum 값 (PascalCase) | GLSL 함수 | 설명 |
| :--- | :--- | :--- | :--- |
| **수학** | `Sin`, `Cos`, `Tan` | `sin`, `cos`, `tan` | 삼각함수 |
| | `Asin`, `Acos`, `Atan` | `asin`, `acos`, `atan` | 역삼각함수 |
| | `Pow`, `Exp`, `Log` | `pow`, `exp`, `log` | 지수/로그 |
| | `Sqrt`, `Inversesqrt` | `sqrt`, `inversesqrt` | 제곱근 |
| | `Abs`, `Sign` | `abs`, `sign` | 절댓값/부호 |
| | `Floor`, `Ceil`, `Fract` | `floor`, `ceil`, `fract` | 버림/올림/소수점 |
| | `Min`, `Max`, `Clamp` | `min`, `max`, `clamp` | 최소/최대/범위제한 |
| | `Mix`, `Step`, `Smoothstep` | `mix`, `step`, `smoothstep` | 보간 및 임계값 |
| | `Mod` | `mod` | 실수 나머지 연산 |
| **기하** | `Dot`, `Cross` | `dot`, `cross` | 내적/외적 |
| | `Length`, `Distance` | `length`, `distance` | 길이/거리 |
| | `Normalize` | `normalize` | 정규화 |
| **행렬** | `Inverse`, `Transpose` | `inverse`, `transpose` | 역행렬/전치행렬 |
| **텍스처** | `Texture` | `texture` | 통합 샘플링 함수 |
| **벡터 관계** | `LessThan`, `GreaterThan` | `lessThan`, `greaterThan` | 성분별 비교 (bvec 반환) |
| | `EqualVector` | `equal` | 성분별 일치 여부 |

---

## 7. 주요 변경 및 주의사항 (Migration Guide)

1.  **버전 고정:** 생성되는 모든 셰이더 코드는 `#version 300 es`로 고정됩니다.
2.  **프래그먼트 출력:**
    *   `gl_FragColor`는 더 이상 사용되지 않습니다.
    *   `parser` 레벨에서 사용자가 `gl_FragColor` 변수를 참조하면, 생성기(Generator)가 자동으로 `out vec4 _k_out_color`를 선언하고 이를 대체합니다.
3.  **Qualifier 변경:**
    *   `Attribute` → `In` (Vertex Shader)
    *   `Varying` → `Out` (Vertex) / `In` (Fragment)
    *   JSON 작성 시 `In` 또는 `Out`을 명확히 구분하여 입력해야 합니다.
4.  **텍스처 함수:** `texture2D`, `textureCube` 등은 모두 **`Texture`** (`texture()`) 하나로 통합되었습니다.