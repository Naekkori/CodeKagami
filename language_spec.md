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
