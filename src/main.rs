mod codegen;
mod mapper;
mod parser;
mod types;

use std::fs;
use std::path::Path;
use types::*;

fn main() {
    let input_dir = r"C:\Users\suble\Desktop\int2\project\nex1-kafka\0402\Downloads\INF_SS3_Decompile\INF_SS3.Core\Messages";
    let output_file = "output/messages.idl";

    println!("=== C# Message Type to IDL Converter ===");
    println!("Input:  {}", input_dir);
    println!("Output: {}", output_file);
    println!();

    // 1. .cs 파일 탐색
    let cs_files = discover_cs_files(input_dir);
    println!("[1/4] Discovered {} .cs files", cs_files.len());

    // 2. 파싱
    let mut enums: Vec<CSharpEnum> = Vec::new();
    let mut structs: Vec<CSharpStruct> = Vec::new();
    let mut warnings = 0;

    for path in &cs_files {
        let filename = Path::new(path)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string();

        let content = match fs::read_to_string(path) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("  [ERR] Failed to read {}: {}", filename, e);
                warnings += 1;
                continue;
            }
        };

        match parser::parse_cs_file(&content) {
            Some(ParsedType::Enum(e)) => {
                println!("  [ENUM]   {} ({} variants)", e.name, e.variants.len());
                enums.push(e);
            }
            Some(ParsedType::Struct(s)) => {
                println!(
                    "  [STRUCT] {} ({} fields, {:?})",
                    s.name,
                    s.fields.len(),
                    s.header_type
                );
                structs.push(s);
            }
            None => {
                // 지원 파일 (FieldDescriptor.cs 등) - 무시
            }
        }
    }

    println!();
    println!(
        "[2/4] Parsed: {} enums, {} structs",
        enums.len(),
        structs.len()
    );

    // 3. IDL 생성
    let idl = codegen::generate_idl(&enums, &structs);
    println!("[3/4] Generated IDL ({} bytes)", idl.len());

    // 4. 파일 출력
    let output_path = Path::new(output_file);
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).ok();
    }

    match fs::write(output_path, &idl) {
        Ok(_) => println!("[4/4] Written to {}", output_file),
        Err(e) => eprintln!("[ERR] Failed to write output: {}", e),
    }

    println!();
    println!("=== Summary ===");
    println!("  Enums:    {}", enums.len());
    println!("  Structs:  {}", structs.len());
    println!("  Warnings: {}", warnings);
    println!("  Output:   {}", output_file);
}

/// 입력 디렉토리에서 모든 .cs 파일 탐색
fn discover_cs_files(dir: &str) -> Vec<String> {
    let mut files: Vec<String> = Vec::new();

    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("[ERR] Cannot read directory {}: {}", dir, e);
            return files;
        }
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if let Some(ext) = path.extension() {
            if ext == "cs" {
                files.push(path.to_string_lossy().to_string());
            }
        }
    }

    // 자연 정렬: 1MsgDefine.cs < 2MsgDefine.cs < ... < 10MsgDefine.cs
    files.sort_by(|a, b| {
        let fa = Path::new(a).file_name().unwrap().to_string_lossy();
        let fb = Path::new(b).file_name().unwrap().to_string_lossy();
        natural_sort_key(&fa).cmp(&natural_sort_key(&fb))
    });

    files
}

/// 자연 정렬 키 생성 (숫자 부분을 0-패딩)
fn natural_sort_key(filename: &str) -> String {
    let mut result = String::new();
    let mut num_buf = String::new();

    for ch in filename.chars() {
        if ch.is_ascii_digit() {
            num_buf.push(ch);
        } else {
            if !num_buf.is_empty() {
                result.push_str(&format!("{:010}", num_buf.parse::<u64>().unwrap_or(0)));
                num_buf.clear();
            }
            result.push(ch);
        }
    }
    if !num_buf.is_empty() {
        result.push_str(&format!("{:010}", num_buf.parse::<u64>().unwrap_or(0)));
    }

    result
}
