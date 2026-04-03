use crate::types::*;

/// IDL 필드 정보
pub struct IdlField {
    pub idl_type: String,
    pub name: String,
    pub array_suffix: String, // e.g., "[256]" for fixed arrays
    pub is_private: bool,
}

/// C# 필드를 IDL 필드로 변환
pub fn map_field(field: &CSharpField) -> IdlField {
    let (idl_type, array_suffix) = map_type(&field.csharp_type, &field.marshal_hint);

    IdlField {
        idl_type,
        name: field.name.clone(),
        array_suffix,
        is_private: field.is_private,
    }
}

/// C# 타입 + MarshalHint → (IDL 타입, 배열 접미사)
fn map_type(csharp_type: &str, marshal_hint: &Option<MarshalHint>) -> (String, String) {
    // byte[] with ByValArray → fixed octet array
    if csharp_type == "byte[]" {
        if let Some(MarshalHint::ByValArray(size)) = marshal_hint {
            return ("octet".to_string(), format!("[{}]", size));
        }
        // byte[] without size → sequence<octet>
        return ("sequence<octet>".to_string(), String::new());
    }

    // SomeType[] (sub-struct array) → sequence<SomeType>
    if csharp_type.ends_with("[]") {
        let element_type = &csharp_type[..csharp_type.len() - 2];
        return (format!("sequence<{}>", element_type), String::new());
    }

    // string types
    if csharp_type == "string" {
        return match marshal_hint {
            Some(MarshalHint::ByValTStr(size)) => (format!("string<{}>", size), String::new()),
            _ => ("string<256>".to_string(), String::new()),
        };
    }

    // Primitive types based on MarshalAs hint
    let idl_type = match marshal_hint {
        Some(MarshalHint::U1) => "octet",
        Some(MarshalHint::U2) => "unsigned short",
        Some(MarshalHint::U4) => "unsigned long",
        Some(MarshalHint::U8) => "unsigned long long",
        Some(MarshalHint::I1) => "int8",
        Some(MarshalHint::I2) => "short",
        Some(MarshalHint::I4) => "long",
        Some(MarshalHint::I8) => "long long",
        Some(MarshalHint::R4) => "float",
        Some(MarshalHint::R8) => "double",
        None => {
            // No MarshalAs → sub-struct reference or fallback by C# type name
            return map_by_csharp_type(csharp_type);
        }
        _ => {
            eprintln!("  [WARN] Unmapped type: {} with {:?}", csharp_type, marshal_hint);
            "/* UNMAPPED */"
        }
    };

    (idl_type.to_string(), String::new())
}

/// MarshalAs 없을 때 C# 타입 이름으로 매핑 (sub-struct 참조)
fn map_by_csharp_type(csharp_type: &str) -> (String, String) {
    match csharp_type {
        "uint" => ("unsigned long".to_string(), String::new()),
        "int" => ("long".to_string(), String::new()),
        "ushort" => ("unsigned short".to_string(), String::new()),
        "short" => ("short".to_string(), String::new()),
        "byte" => ("octet".to_string(), String::new()),
        "double" => ("double".to_string(), String::new()),
        "float" => ("float".to_string(), String::new()),
        "ulong" => ("unsigned long long".to_string(), String::new()),
        "long" => ("long long".to_string(), String::new()),
        // sub-struct reference (Header, PayloadFA01, etc.)
        _ => (csharp_type.to_string(), String::new()),
    }
}
