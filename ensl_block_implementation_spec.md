# EntryShaderLanguage (ENSL) 블록 구현 명세

이 문서는 ENSL(EntryShaderLanguage)을 위한 블록 기반 시스템의 구현 사양을 정의합니다. 각 섹션은 에디터에서 구현해야 할 개별 블록의 종류, 역할, 그리고 JSON 데이터 구조를 설명합니다.

## 1. 최상위 블록: `Shader`

이것은 모든 블록을 담는 최상위 컨테이너 역할을 하는 루트 블록입니다. 셰이더의 전반적인 설정을 포함하며, 다른 모든 블록(구조체, 전역 변수, 함수)은 이 블록 내부에 자식으로 포함됩니다.

-   **역할**: 셰이더 프로그램 전체를 정의합니다.
-   **필요 속성**:
    -   `profile`: 셰이더 프로파일 (`GL` 또는 `GLES`).
    -   `program_version`: GLSL 버전 (예: `"300 es"`).
    -   `structs`: `StructDef` 블록들의 목록(배열).
    -   `globals`: `GlobalVariable` 블록들의 목록(배열).
    -   `functions`: `Function` 블록들의 목록(배열).
-   **JSON 구조**:
    ```json
    {
      "block_type": "Shader",
      "profile": "GLES",
      "program_version": "300 es",
      "structs": [ /* ... StructDef 블록들 ... */ ],
      "globals": [ /* ... GlobalVariable 블록들 ... */ ],
      "functions": [ /* ... Function 블록들 ... */ ]
    }
    ```

## 2. 정의 블록

### 2.1. `StructDef` (구조체 정의)

사용자 정의 데이터 타입을 만드는 블록입니다. 여러 변수를 하나의 그룹으로 묶을 때 사용됩니다.

-   **역할**: 새로운 `struct` 타입을 선언합니다.
-   **필요 속성**:
    -   `name`: 구조체의 이름 (문자열).
    -   `fields`: 구조체에 포함될 멤버 변수들의 목록(배열). 각 멤버는 `precision`, `data_type`, `name`을 가집니다.
-   **JSON 구조**:
    ```json
    {
      "block_type": "StructDef",
      "name": "Light",
      "fields": [
        { "precision": "Default", "data_type": "Vec3", "name": "position" },
        { "precision": "High", "data_type": "Float", "name": "intensity" }
      ]
    }
    ```

### 2.2. `GlobalVariable` (전역 변수)

셰이더의 모든 위치에서 접근할 수 있는 전역 변수를 선언하는 블록입니다. `uniform`, `attribute` 등이 여기에 해당합니다.

-   **역할**: `uniform`, `attribute`, `varying`, `in`, `out` 한정자를 가진 전역 변수를 선언합니다.
-   **필요 속성**:
    -   `qualifier`: 한정자 (`Uniform`, `Attribute`, `Varying`, `In`, `Out`).
    -   `precision`: 정밀도 (`High`, `Medium`, `Low`, `Default`).
    -   `data_type`: 변수의 데이터 타입 (예: `Vec4`, `Sampler2D`, 배열, 구조체 등).
    -   `name`: 변수 이름 (문자열).
-   **JSON 구조**:
    ```json
    {
      "block_type": "GlobalVariable",
      "qualifier": "Uniform",
      "precision": "Medium",
      "data_type": "Float",
      "name": "u_time"
    }
    ```

### 2.3. `Function` (함수)

코드의 특정 로직을 수행하는 함수를 정의하는 블록입니다. 셰이더의 `main` 함수가 대표적인 예입니다.

-   **역할**: 재사용 가능한 코드 블록(함수)을 정의합니다.
-   **필요 속성**:
    -   `name`: 함수 이름 (문자열).
    -   `return_type`: 함수가 반환하는 값의 데이터 타입.
    -   `parameters`: 함수가 받는 인자들의 목록(배열). 각 인자는 `data_type`과 `name`을 가집니다.
    -   `body`: 함수가 실행할 구문(`Statement`) 블록들의 목록(배열).
-   **JSON 구조**:
    ```json
    {
      "block_type": "Function",
      "name": "caculate_light",
      "return_type": "Float",
      "parameters": [
        { "data_type": "Vec3", "name": "normal" }
      ],
      "body": [ /* ... Statement 블록들 ... */ ]
    }
    ```

## 3. 구문(Statement) 블록

코드를 실행하는 기본 단위입니다. 함수 내부에 위치하여 실제 동작을 정의합니다.

### 3.1. `VariableDeclaration` (변수 선언)

함수 내에서 사용할 지역 변수를 선언하는 블록입니다.

-   **JSON 구조**:
    ```json
    {
      "block_type": "VariableDeclaration",
      "data_type": "Float",
      "name": "temp",
      "initializer": { /* ... Expression 블록 ... */ }
    }
    ```

### 3.2. `Assignment` (할당)

이미 선언된 변수에 새로운 값을 할당하는 블록입니다.

-   **JSON 구조**:
    ```json
    {
      "block_type": "Assignment",
      "target": { "block_type": "Variable", "name": "temp" },
      "expression": { /* ... Expression 블록 ... */ }
    }
    ```

### 3.3. `IfStatement` (조건문)

특정 조건이 참일 때와 거짓일 때 각각 다른 코드를 실행하는 블록입니다.

-   **JSON 구조**:
    ```json
    {
      "block_type": "IfStatement",
      "condition": { /* ... 조건 Expression 블록 ... */ },
      "if_body": [ /* ... 참일 때 실행할 Statement 블록들 ... */ ],
      "else_body": [ /* ... 거짓일 때 실행할 Statement 블록들 (선택 사항) ... */ ]
    }
    ```

### 3.4. `Return` (반환)

함수의 실행을 종료하고 특정 값을 반환하는 블록입니다.

-   **JSON 구조**:
    ```json
    {
      "block_type": "Return",
      "value": { /* ... 반환할 값을 나타내는 Expression 블록 ... */ }
    }
    ```

### 3.5. `ForLoop` (for 반복문)

C-스타일의 `for` 반복문을 구현하는 블록입니다. 초기화 구문, 반복 조건, 그리고 매 반복 후 실행될 업데이트 구문으로 구성됩니다.

-   **JSON 구조**:
    ```json
    {
      "block_type": "ForLoop",
      "initializer": { "block_type": "VariableDeclaration", "name": "i", "..." },
      "condition": { "block_type": "BinaryOperation", "op": "LessThan", "..." },
      "update": { "block_type": "UnaryOperation", "op": "Increment", "..." },
      "body": [ /* ... 반복 실행할 Statement 블록들 ... */ ]
    }
    ```

### 3.6. `WhileLoop` (while 반복문)

주어진 조건이 참(`true`)인 동안 계속해서 내부의 코드를 반복 실행하는 블록입니다.

-   **JSON 구조**:
    ```json
    {
      "block_type": "WhileLoop",
      "condition": { /* ... 반복 조건을 나타내는 Expression 블록 ... */ },
      "body": [ /* ... 반복 실행할 Statement 블록들 ... */ ]
    }
    ```

### 3.7. `DoLoop` (do-while 반복문)

내부의 코드를 먼저 한 번 실행한 뒤, 주어진 조건이 참(`true`)인 동안 반복 실행하는 블록입니다.

-   **JSON 구조**:
    ```json
    {
      "block_type": "DoLoop",
      "body": [ /* ... 반복 실행할 Statement 블록들 ... */ ],
      "condition": { /* ... 반복 조건을 나타내는 Expression 블록 ... */ }
    }
    ```

### 3.8. `SwitchStatement` (switch-case 선택문)
하나의 표현식을 평가하고 그 값에 따라 여러 코드 블록 중 하나를 실행하는 블록입니다.

- **JSON 구조**:
    ```json
    {
      "block_type": "SwitchStatement",
      "control_expr": { /* ... 평가할 Expression 블록 ... */ },
      "cases": [
        {
          "value": { /* ... 비교할 case 값 Expression 블록 ... */ },
          "body": [ /* ... 일치할 때 실행할 Statement 블록들 ... */ ]
        }
      ],
      "default_case": [ /* ... 일치하는 case가 없을 때 실행할 Statement 블록들 (선택 사항) ... */ ]
    }
    ```

### 3.9. `Break` (반복문 탈출)
현재 실행 중인 반복문(`for`, `while`, `do-while`)이나 `switch` 문을 즉시 종료하는 블록입니다.

- **JSON 구조**:
    ```json
    {
      "block_type": "Break"
    }
    ```

### 3.10. `Continue` (반복 건너뛰기)
반복문 내에서 현재 반복을 중단하고 다음 반복으로 넘어가는 블록입니다.

- **JSON 구조**:
    ```json
    {
      "block_type": "Continue"
    }
    ```

### 3.11. `Discard` (프래그먼트 폐기)
프래그먼트 셰이더에서만 사용되며, 현재 픽셀(프래그먼트)의 렌더링을 폐기하는 블록입니다.

- **JSON 구조**:
    ```json
    {
      "block_type": "Discard"
    }
    ```

## 4. 표현식(Expression) 블록

구문 내부에 끼워져 '값'을 만들어내는 블록입니다. 변수에 할당되거나 함수의 인자로 사용됩니다.

### 4.1. `Literal` (상수)

코드에 직접 입력된 고정된 값(숫자, 벡터 등)을 나타내는 블록입니다.

-   **JSON 구조**:
    ```json
    {
      "block_type": "Literal",
      "value": { "type": "Float", "value": 1.0 }
    }
    // 또는
    {
      "block_type": "Literal",
      "value": { "type": "Vec4", "value": [1.0, 0.0, 0.0, 1.0] }
    }
    ```

### 4.2. `Variable` (변수 참조)

선언된 변수의 값을 가져오는 블록입니다.

-   **JSON 구조**:
    ```json
    {
      "block_type": "Variable",
      "name": "u_time"
    }
    ```

### 4.3. `BinaryOperation` (이항 연산)

두 개의 값을 이용해 연산(덧셈, 곱셈, 비교 등)을 수행하는 블록입니다.

-   **JSON 구조**:
    ```json
    {
      "block_type": "BinaryOperation",
      "op": "Multiply",
      "left": { "block_type": "Variable", "name": "u_time" },
      "right": { "block_type": "Literal", "value": { "type": "Float", "value": 0.5 } }
    }
    ```

### 4.4. `BuiltInCall` (내장 함수 호출)

`dot`, `normalize`, `texture` 등 GLSL에 내장된 함수를 호출하는 블록입니다.

-   **JSON 구조**:
    ```json
    {
      "block_type": "BuiltInCall",
      "function": "Normalize",
      "arguments": [ { "block_type": "Variable", "name": "a_position" } ]
    }
    ```

### 4.5. `UnaryOperation` (단항 연산)
하나의 값에 대해 연산(논리 부정 `!`, 부호 반전 `-`)을 수행하는 블록입니다.

- **JSON 구조**:
    ```json
    {
      "block_type": "UnaryOperation",
      "op": "Not",
      "operand": { /* ... 연산 대상 Expression 블록 ... */ }
    }
    ```

### 4.6. `FunctionCall` (함수 호출)
사용자가 `Function` 블록으로 정의한 함수를 호출하는 블록입니다.

- **JSON 구조**:
    ```json
    {
      "block_type": "FunctionCall",
      "function_name": "caculate_light",
      "arguments": [ /* ... 전달할 인자 Expression 블록들 ... */ ]
    }
    ```

### 4.7. `MemberAccess` (멤버 접근)
벡터(`vec`)나 구조체(`struct`)의 특정 멤버(필드)에 접근하는 블록입니다. (예: `my_vec.x`, `my_light.intensity`)

- **JSON 구조**:
    ```json
    {
      "block_type": "MemberAccess",
      "object": { "block_type": "Variable", "name": "u_light" },
      "field": "intensity"
    }
    ```

### 4.8. `IndexAccess` (인덱스 접근)
배열의 특정 위치에 있는 원소에 접근하는 블록입니다. (예: `my_array[2]`)

- **JSON 구조**:
    ```json
    {
      "block_type": "IndexAccess",
      "object": { "block_type": "Variable", "name": "my_float_array" },
      "index": { "block_type": "Literal", "value": { "type": "Int", "value": 2 } }
    }
    ```

### 4.9. `Ternary` (삼항 연산자)
`조건 ? 참일_때_값 : 거짓일_때_값` 형태의 연산을 수행하는 블록입니다.

- **JSON 구조**:
    ```json
    {
      "block_type": "Ternary",
      "condition": { /* ... 조건 Expression 블록 ... */ },
      "if_true": { /* ... 참일 때의 값 Expression 블록 ... */ },
      "if_false": { /* ... 거짓일 때의 값 Expression 블록 ... */ }
    }
    ```

### 4.10. `StructConst` (구조체 생성)
정의된 구조체 타입의 새로운 인스턴스(값)를 생성하는 블록입니다.

- **JSON 구조**:
    ```json
    {
      "block_type": "StructConst",
      "struct_name": "Light",
      "arguments": [
         { "block_type": "Literal", "value": { "type": "Vec3", "value": [0.0, 0.0, 0.0] } },
         { "block_type": "Literal", "value": { "type": "Vec3", "value": [1.0, 1.0, 1.0] } },
         { "block_type": "Literal", "value": { "type": "Float", "value": 1.0 } }
      ]
    }
    ```