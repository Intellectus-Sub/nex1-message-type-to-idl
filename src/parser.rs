use regex::Regex;

use crate::types::*;

/// C# 파일 하나를 파싱하여 ParsedType 반환
pub fn parse_cs_file(content: &str) -> Option<ParsedType> {
    // enum인지 struct인지 판별
    if is_enum(content) {
        parse_enum(content).map(ParsedType::Enum)
    } else if is_struct(content) {
        parse_struct(content).map(ParsedType::Struct)
    } else {
        None
    }
}

fn is_enum(content: &str) -> bool {
    content.contains("public enum ")
}

fn is_struct(content: &str) -> bool {
    content.contains("public struct ")
}

fn parse_enum(content: &str) -> Option<CSharpEnum> {
    // enum 이름 추출: public enum RecordAction : uint
    let name_re = Regex::new(r"public\s+enum\s+(\w+)").unwrap();
    let name = name_re.captures(content)?.get(1)?.as_str().to_string();

    // 메시지와 관련 없는 인프라 enum은 건너뛰기
    const SKIP_ENUMS: &[&str] = &["FieldCategory", "HeaderType"];
    if SKIP_ENUMS.contains(&name.as_str()) {
        return None;
    }

    // variant 추출: Name = 123, 또는 Name = 123, // 0x... 또는 Name,
    let variant_re = Regex::new(r"(?m)^\s+(\S+)\s*=\s*(\d+)").unwrap();
    let mut variants = Vec::new();

    for cap in variant_re.captures_iter(content) {
        let var_name = cap[1].to_string();
        let value: u64 = cap[2].parse().ok()?;
        variants.push(EnumVariant {
            name: var_name,
            value: Some(value),
        });
    }

    Some(CSharpEnum { name, variants })
}

fn parse_struct(content: &str) -> Option<CSharpStruct> {
    // struct 이름 추출
    let name_re = Regex::new(r"public\s+struct\s+(\w+)").unwrap();
    let name = name_re.captures(content)?.get(1)?.as_str().to_string();

    let lines: Vec<&str> = content.lines().collect();
    let mut fields = Vec::new();
    let mut pending_marshal: Option<MarshalHint> = None;

    for line in &lines {
        let trimmed = line.trim();

        // 메서드 시작 시 파싱 중단
        if is_method_start(trimmed) {
            break;
        }

        // MarshalAs 어트리뷰트 파싱
        if let Some(hint) = parse_marshal_as(trimmed) {
            pending_marshal = Some(hint);
            continue;
        }

        // 필드 선언 파싱
        if let Some(field) = parse_field_line(trimmed, pending_marshal.take()) {
            fields.push(field);
        }
    }

    let header_type = classify_header_type(&name, &fields);

    Some(CSharpStruct {
        name,
        fields,
        header_type,
    })
}

fn is_method_start(line: &str) -> bool {
    // public void ...(  또는 public byte[] ...(  또는 public override ...
    // 또는 public uint IpStringToUint(
    let method_patterns = [
        "public void ",
        "public byte[] ",
        "public override ",
        "public uint IpStringToUint",
        "public static ",
    ];
    method_patterns.iter().any(|p| line.starts_with(p))
}

fn parse_marshal_as(line: &str) -> Option<MarshalHint> {
    if !line.starts_with("[MarshalAs(") {
        return None;
    }

    // ByValArray with SizeConst
    let byval_array_re =
        Regex::new(r"\[MarshalAs\(UnmanagedType\.ByValArray,\s*SizeConst\s*=\s*(\d+)").unwrap();
    if let Some(cap) = byval_array_re.captures(line) {
        let size: usize = cap[1].parse().ok()?;
        return Some(MarshalHint::ByValArray(size));
    }

    // ByValTStr with SizeConst
    let byval_tstr_re =
        Regex::new(r"\[MarshalAs\(UnmanagedType\.ByValTStr,\s*SizeConst\s*=\s*(\d+)").unwrap();
    if let Some(cap) = byval_tstr_re.captures(line) {
        let size: usize = cap[1].parse().ok()?;
        return Some(MarshalHint::ByValTStr(size));
    }

    // Simple UnmanagedType
    let simple_re = Regex::new(r"\[MarshalAs\(UnmanagedType\.(\w+)\)\]").unwrap();
    if let Some(cap) = simple_re.captures(line) {
        let hint = match &cap[1] {
            "U1" => MarshalHint::U1,
            "U2" => MarshalHint::U2,
            "U4" => MarshalHint::U4,
            "U8" => MarshalHint::U8,
            "I1" => MarshalHint::I1,
            "I2" => MarshalHint::I2,
            "I4" => MarshalHint::I4,
            "I8" => MarshalHint::I8,
            "R4" => MarshalHint::R4,
            "R8" => MarshalHint::R8,
            "LPTStr" => MarshalHint::LPTStr,
            other => {
                eprintln!("  [WARN] Unknown MarshalAs type: {}", other);
                return None;
            }
        };
        return Some(hint);
    }

    None
}

fn parse_field_line(line: &str, marshal_hint: Option<MarshalHint>) -> Option<CSharpField> {
    // 필드 패턴: (public|private) type name;
    let field_re = Regex::new(r"^(public|private)\s+([\w\[\]]+)\s+(\w+)\s*;").unwrap();
    let cap = field_re.captures(line)?;

    let is_private = &cap[1] == "private";
    let csharp_type = cap[2].to_string();
    let name = cap[3].to_string();

    Some(CSharpField {
        name,
        csharp_type,
        marshal_hint,
        is_private,
    })
}

/// 헤더 타입 분류
fn classify_header_type(name: &str, fields: &[CSharpField]) -> HeaderType {
    // Composite 메시지 목록
    const COMPOSITE_MSGS: &[&str] = &[
        "MSG0xFA01",
        "MSG0xFA02",
        "MSG0xAC11",
        "MSG0xAC12",
        "MSG0x1A30",
    ];
    if COMPOSITE_MSGS.contains(&name) {
        return HeaderType::Composite;
    }

    // MSG0x로 시작하지 않으면 sub-struct
    if !name.starts_with("MSG0x") {
        return HeaderType::SubStruct;
    }

    // 첫 번째 필드로 Large/Small 분류
    if let Some(first) = fields.first() {
        if first.name == "LUSV" {
            return HeaderType::Large;
        }
        if first.name == "EventTime" {
            if let Some(second) = fields.get(1) {
                if second.name == "DstID" {
                    return HeaderType::Small;
                }
            }
        }
    }

    HeaderType::SubStruct
}
