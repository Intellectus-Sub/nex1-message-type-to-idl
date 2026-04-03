use crate::mapper;
use crate::types::*;

/// Large Header 필드 이름 목록 (이 필드들은 LargeHeader struct로 분리)
const LARGE_HEADER_FIELDS: &[&str] = &[
    "LUSV",
    "AuthenticationA",
    "AuthenticationB",
    "AuthenticationC",
    "DstGWIP",
    "SrcGWIP",
    "DstHostIP",
    "SrcHostIP",
    "EventTime",
    "PayloadLen",
    "TotalNo",
    "CurNo",
    "MsgID",
    "Property",
    "Hreserved1",
    "Hreserved2",
    "Hreserved3",
    "Hreserved4",
];

/// Small Header 필드 이름 목록
const SMALL_HEADER_FIELDS: &[&str] = &[
    "EventTime",
    "DstID",
    "SrcID",
    "MsgID",
    "PayloadLen",
    "TotalNo",
    "CurNo",
    "Property",
    "RecordNo",
];

/// 한국어 enum variant → ASCII 변환 맵
fn korean_to_ascii(name: &str) -> &str {
    match name {
        "레코드개수전송" => "SEND_RECORD_COUNT",
        "특정레코드삭제" => "DELETE_SPECIFIC_RECORD",
        "해당레코드추가작업진행" => "ADD_RECORD_PROCEED",
        "해당레코드그룹전체삭제" => "DELETE_RECORD_GROUP_ALL",
        _ => name,
    }
}

/// 전체 IDL 문자열 생성
pub fn generate_idl(enums: &[CSharpEnum], structs: &[CSharpStruct]) -> String {
    let mut output = String::new();

    output.push_str("// Auto-generated from INF_SS3.Core.Messages\n");
    output.push_str("// C# Message Type to IDL Converter\n\n");

    // 1. Enum 출력
    for e in enums {
        output.push_str(&generate_enum(e));
        output.push('\n');
    }

    // 2. Header struct 생성 (LargeHeader, SmallHeader)
    output.push_str(&generate_large_header(structs));
    output.push('\n');
    output.push_str(&generate_small_header(structs));
    output.push('\n');

    // 3. Sub-struct 출력 (Header 제외 - LargeHeader/SmallHeader로 대체됨)
    let sub_structs: Vec<&CSharpStruct> = structs
        .iter()
        .filter(|s| s.header_type == HeaderType::SubStruct && s.name != "Header")
        .collect();

    for s in &sub_structs {
        output.push_str(&generate_struct(s));
        output.push('\n');
    }

    // 4. Composite 메시지 출력
    let composites: Vec<&CSharpStruct> = structs
        .iter()
        .filter(|s| s.header_type == HeaderType::Composite)
        .collect();

    for s in &composites {
        output.push_str(&generate_composite_struct(s));
        output.push('\n');
    }

    // 5. Large/Small Header 메시지 출력 (MsgID hex 순)
    let mut messages: Vec<&CSharpStruct> = structs
        .iter()
        .filter(|s| s.header_type == HeaderType::Large || s.header_type == HeaderType::Small)
        .collect();
    messages.sort_by(|a, b| a.name.cmp(&b.name));

    for s in &messages {
        output.push_str(&generate_message_struct(s));
        output.push('\n');
    }

    output
}

/// Enum IDL 생성
fn generate_enum(e: &CSharpEnum) -> String {
    let mut out = String::new();
    out.push_str(&format!("enum {} {{\n", e.name));

    for (i, v) in e.variants.iter().enumerate() {
        let name = korean_to_ascii(&v.name);
        let comma = if i < e.variants.len() - 1 { "," } else { "" };
        if let Some(val) = v.value {
            out.push_str(&format!("    @value({}) {}{}\n", val, name, comma));
        } else {
            out.push_str(&format!("    {}{}\n", name, comma));
        }
    }

    out.push_str("};\n");
    out
}

/// LargeHeader struct 생성 (첫 번째 Large 메시지의 헤더 필드 기반)
fn generate_large_header(structs: &[CSharpStruct]) -> String {
    let large_msg = structs
        .iter()
        .find(|s| s.header_type == HeaderType::Large);

    let Some(msg) = large_msg else {
        return String::new();
    };

    let mut out = String::new();
    out.push_str("@extensibility(APPENDABLE)\nstruct LargeHeader {\n");

    for field in &msg.fields {
        if !LARGE_HEADER_FIELDS.contains(&field.name.as_str()) {
            break;
        }
        let idl = mapper::map_field(field);
        let key = if field.name == "MsgID" { "@key " } else { "" };
        let private_comment = if field.is_private { "    // private" } else { "" };
        out.push_str(&format!(
            "    {}{} {}{};{}\n",
            key, idl.idl_type, idl.name, idl.array_suffix, private_comment
        ));
    }

    out.push_str("};\n");
    out
}

/// SmallHeader struct 생성
fn generate_small_header(structs: &[CSharpStruct]) -> String {
    let small_msg = structs
        .iter()
        .find(|s| s.header_type == HeaderType::Small);

    let Some(msg) = small_msg else {
        return String::new();
    };

    let mut out = String::new();
    out.push_str("@extensibility(APPENDABLE)\nstruct SmallHeader {\n");

    for field in &msg.fields {
        if !SMALL_HEADER_FIELDS.contains(&field.name.as_str()) {
            break;
        }
        let idl = mapper::map_field(field);
        let key = if field.name == "MsgID" { "@key " } else { "" };
        out.push_str(&format!(
            "    {}{} {}{};{}\n",
            key,
            idl.idl_type,
            idl.name,
            idl.array_suffix,
            if field.is_private {
                "    // private"
            } else {
                ""
            }
        ));
    }

    out.push_str("};\n");
    out
}

/// Sub-struct IDL 생성 (PayloadFA01, USVData 등)
fn generate_struct(s: &CSharpStruct) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "@extensibility(APPENDABLE)\nstruct {} {{\n",
        s.name
    ));

    for field in &s.fields {
        let idl = mapper::map_field(field);
        let private_comment = if field.is_private { "    // private" } else { "" };
        out.push_str(&format!(
            "    {} {}{};{}\n",
            idl.idl_type, idl.name, idl.array_suffix, private_comment
        ));
    }

    out.push_str("};\n");
    out
}

/// Composite 메시지 IDL 생성 (Header + sequence<SubType>)
fn generate_composite_struct(s: &CSharpStruct) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "@extensibility(APPENDABLE)\nstruct {} {{\n",
        s.name
    ));

    for field in &s.fields {
        let idl = mapper::map_field(field);
        // Header 참조는 그대로 유지
        out.push_str(&format!(
            "    {} {}{};{}\n",
            idl.idl_type,
            idl.name,
            idl.array_suffix,
            if field.is_private {
                "    // private"
            } else {
                ""
            }
        ));
    }

    out.push_str("};\n");
    out
}

/// Large/Small Header 메시지 IDL 생성
fn generate_message_struct(s: &CSharpStruct) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "@extensibility(APPENDABLE)\nstruct {} {{\n",
        s.name
    ));

    // 헤더 참조 추가
    match s.header_type {
        HeaderType::Large => {
            out.push_str("    LargeHeader header;\n");
        }
        HeaderType::Small => {
            out.push_str("    SmallHeader header;\n");
        }
        _ => {}
    }

    // 헤더 필드 건너뛰고 payload 필드만 출력
    let header_fields: &[&str] = match s.header_type {
        HeaderType::Large => LARGE_HEADER_FIELDS,
        HeaderType::Small => SMALL_HEADER_FIELDS,
        _ => &[],
    };

    for field in &s.fields {
        if header_fields.contains(&field.name.as_str()) {
            continue;
        }
        let idl = mapper::map_field(field);
        let private_comment = if field.is_private { "    // private" } else { "" };
        out.push_str(&format!(
            "    {} {}{};{}\n",
            idl.idl_type, idl.name, idl.array_suffix, private_comment
        ));
    }

    out.push_str("};\n");
    out
}
