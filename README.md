# C# Message Type to IDL Converter

INF_SS3.Core.Messages의 C# 메시지 정의 파일(.cs)을 파싱하여 DDS IDL 형식으로 변환하는 Rust CLI 도구.

## 빌드

```bash
cargo build --release
```

## 실행

```bash
cargo run
```

실행하면 `output/messages.idl` 파일이 생성됩니다.

## 입력

`src/main.rs`에 하드코딩된 경로의 C# 파일들을 읽습니다:

```
C:\Users\suble\Desktop\int2\project\nex1-kafka\0402\Downloads\
  INF_SS3_Decompile\INF_SS3.Core\Messages\
```

대상 파일:
- `{N}MsgDefine.cs` (1~47) - 메시지 struct 및 enum 정의
- `MsgDefine.cs` - Header struct 정의

## 출력

`output/messages.idl` - 단일 IDL 파일에 아래 순서로 출력:

1. **Enum** - RecordAction, RecordGroup, CUSR, UACR 등
2. **LargeHeader / SmallHeader** - 공통 헤더 struct
3. **Sub-struct** - Header, PayloadFA01/02, USVData, RCSData, WayPointRec 등
4. **Composite MSG** - `Header header` + `sequence<SubType>` 형태
5. **Large/Small MSG** - `LargeHeader/SmallHeader header` + payload 필드

## C# -> IDL 타입 매핑

| C# Type | MarshalAs | IDL Type |
|---------|-----------|----------|
| uint | U4 | unsigned long |
| int | I4 | long |
| ushort | U2 | unsigned short |
| short | I2 | short |
| byte | U1 | octet |
| double | R8 | double |
| float | R4 | float |
| string | LPTStr | string<256> |
| string | ByValTStr(N) | string\<N> |
| byte[] | ByValArray(N) | octet field[N] |
| SubStruct | - | SubStruct (참조) |
| SubStruct[] | - | sequence\<SubStruct> |

## 프로젝트 구조

```
src/
  main.rs      - 진입점, 파일 탐색 및 오케스트레이션
  types.rs     - 데이터 모델 (CSharpStruct, CSharpEnum 등)
  parser.rs    - C# 파일 regex 기반 파서
  mapper.rs    - C# 타입 -> IDL 타입 매핑
  codegen.rs   - IDL 코드 생성
```
