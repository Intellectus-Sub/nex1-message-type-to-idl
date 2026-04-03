/// C# MarshalAs UnmanagedType 힌트
#[derive(Debug, Clone)]
pub enum MarshalHint {
    U1,
    U2,
    U4,
    U8,
    I1,
    I2,
    I4,
    I8,
    R4,
    R8,
    LPTStr,
    ByValArray(usize),
    ByValTStr(usize),
}

/// C# struct 필드
#[derive(Debug, Clone)]
pub struct CSharpField {
    pub name: String,
    pub csharp_type: String,
    pub marshal_hint: Option<MarshalHint>,
    pub is_private: bool,
}

/// C# struct 헤더 타입 분류
#[derive(Debug, Clone, PartialEq)]
pub enum HeaderType {
    Large,
    Small,
    Composite,
    SubStruct,
}

/// C# struct 정의
#[derive(Debug, Clone)]
pub struct CSharpStruct {
    pub name: String,
    pub fields: Vec<CSharpField>,
    pub header_type: HeaderType,
}

/// C# enum variant
#[derive(Debug, Clone)]
pub struct EnumVariant {
    pub name: String,
    pub value: Option<u64>,
}

/// C# enum 정의
#[derive(Debug, Clone)]
pub struct CSharpEnum {
    pub name: String,
    pub variants: Vec<EnumVariant>,
}

/// 파싱된 타입 (struct 또는 enum)
#[derive(Debug, Clone)]
pub enum ParsedType {
    Struct(CSharpStruct),
    Enum(CSharpEnum),
}
