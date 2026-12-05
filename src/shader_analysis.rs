use std::path::Path;
use std::fs;
use anyhow::{Result, Context};
use serde::{Serialize, Deserialize};
use sha2::{Sha256, Digest};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum ShaderFormat {
    SpirV,
    Dxbc,
    Dxil,
    Wgsl,
    Hlsl,
    Glsl,
    Msl,
    Unknown,
}

impl std::str::FromStr for ShaderFormat {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self> {
        Ok(match s.to_lowercase().as_str() {
            "spv" | "spirv" | "spir-v" => ShaderFormat::SpirV,
            "dxbc" => ShaderFormat::Dxbc,
            "dxil" => ShaderFormat::Dxil,
            "wgsl" => ShaderFormat::Wgsl,
            "hlsl" => ShaderFormat::Hlsl,
            "glsl" | "vert" | "frag" => ShaderFormat::Glsl,
            "msl" | "metal" => ShaderFormat::Msl,
            _ => ShaderFormat::Unknown,
        })
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ShaderAnalysis {
    pub path: String,
    pub format: ShaderFormat,
    pub size: u64,
    pub sha256: String,
    pub spirv_info: Option<SpirvInfo>,
    pub dxbc_info: Option<DxbcInfo>,
    pub text_preview: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SpirvInfo {
    pub version: String,
    pub generator: String,
    pub bound: u32,
    pub instruction_count: usize,
    pub capabilities: Vec<String>,
    pub extensions: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DxbcInfo {
    pub version: String,
    pub shader_type: String,
    pub chunk_count: usize,
    pub chunks: Vec<DxbcChunk>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DxbcChunk {
    pub tag: String,
    pub size: u32,
}

pub struct ShaderAnalyzer;

impl ShaderAnalyzer {
    pub fn new() -> Self {
        Self
    }

    pub fn analyze(&self, path: &Path, format_hint: Option<ShaderFormat>) -> Result<ShaderAnalysis> {
        let data = fs::read(path)
            .with_context(|| format!("Failed to read shader file: {:?}", path))?;
        
        let size = data.len() as u64;
        let sha256 = format!("{:x}", Sha256::digest(&data));
        
        let format = format_hint.unwrap_or_else(|| self.detect_format(&data, path));
        
        let spirv_info = if matches!(format, ShaderFormat::SpirV) {
            self.analyze_spirv_basic(&data)?
        } else {
            None
        };
        
        let dxbc_info = if matches!(format, ShaderFormat::Dxbc) {
            self.analyze_dxbc(&data)?
        } else {
            None
        };
        
        let text_preview = if matches!(format, ShaderFormat::Wgsl | ShaderFormat::Hlsl | ShaderFormat::Glsl | ShaderFormat::Msl) {
            std::str::from_utf8(&data).ok().map(|s| s.chars().take(500).collect())
        } else {
            None
        };

        Ok(ShaderAnalysis {
            path: path.display().to_string(),
            format,
            size,
            sha256,
            spirv_info,
            dxbc_info,
            text_preview,
        })
    }

    pub fn analyze_directory(&self, dir: &Path) -> Result<Vec<ShaderAnalysis>> {
        let mut results = Vec::new();
        for entry in walkdir::WalkDir::new(dir) {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                if let Some(ext) = path.extension() {
                    let ext_str = ext.to_string_lossy().to_lowercase();
                    if matches!(ext_str.as_str(), "spv" | "dxbc" | "dxil" | "wgsl" | "hlsl" | "vert" | "frag" | "glsl" | "msl") {
                        if let Ok(analysis) = self.analyze(path, None) {
                            results.push(analysis);
                        }
                    }
                }
            }
        }
        Ok(results)
    }

    fn detect_format(&self, data: &[u8], path: &Path) -> ShaderFormat {
        if data.len() >= 4 {
            let magic = &data[0..4];
            if magic == [0x03, 0x02, 0x23, 0x07] || magic == [0x07, 0x23, 0x02, 0x03] {
                return ShaderFormat::SpirV;
            }
            if magic == b"DXBC" {
                return ShaderFormat::Dxbc;
            }
            if magic == b"DXIL" {
                return ShaderFormat::Dxil;
            }
        }
        
        if let Some(ext) = path.extension() {
            match ext.to_string_lossy().to_lowercase().as_str() {
                "spv" => return ShaderFormat::SpirV,
                "dxbc" => return ShaderFormat::Dxbc,
                "dxil" => return ShaderFormat::Dxil,
                "wgsl" => return ShaderFormat::Wgsl,
                "hlsl" => return ShaderFormat::Hlsl,
                "vert" | "frag" | "glsl" => return ShaderFormat::Glsl,
                "msl" => return ShaderFormat::Msl,
                _ => {}
            }
        }
        
        if let Ok(text) = std::str::from_utf8(data) {
            if text.contains("@vertex") || text.contains("@fragment") || text.contains("@compute") {
                return ShaderFormat::Wgsl;
            }
            if text.contains("#version") && (text.contains("layout") || text.contains("in ") || text.contains("out ")) {
                return ShaderFormat::Glsl;
            }
            if text.contains("cbuffer") || text.contains("Texture2D") || text.contains("SamplerState") {
                return ShaderFormat::Hlsl;
            }
        }
        
        ShaderFormat::Unknown
    }

    fn analyze_spirv_basic(&self, data: &[u8]) -> Result<Option<SpirvInfo>> {
        if data.len() < 20 {
            return Ok(None);
        }
        
        let magic = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
        if magic != 0x07230203 {
            return Ok(None);
        }
        
        let version = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
        let generator = u32::from_le_bytes([data[8], data[9], data[10], data[11]]);
        let bound = u32::from_le_bytes([data[12], data[13], data[14], data[15]]);
        
        let mut capabilities = Vec::new();
        let mut extensions = Vec::new();
        
        for i in (20..data.len()).step_by(4) {
            if i + 3 >= data.len() { break; }
            let word = u32::from_le_bytes([data[i], data[i+1], data[i+2], data[i+3]]);
            let opcode = word & 0xFFFF;
            if opcode == 0x0017 {
                let capability = (word >> 16) & 0xFFFF;
                capabilities.push(format!("Capability({})", capability));
            } else if opcode == 0x0018 {
                extensions.push("Extension".to_string());
            }
        }
        
        Ok(Some(SpirvInfo {
            version: format!("{}.{}", (version >> 16) & 0xFFFF, version & 0xFFFF),
            generator: format!("0x{:08x}", generator),
            bound,
            instruction_count: data.len() / 4,
            capabilities,
            extensions,
        }))
    }

    fn analyze_dxbc(&self, data: &[u8]) -> Result<Option<DxbcInfo>> {
        if data.len() < 30 || &data[0..4] != b"DXBC" {
            return Ok(None);
        }
        
        let version = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
        let chunk_count = u32::from_le_bytes([data[24], data[25], data[26], data[27]]) as usize;
        
        let mut chunks = Vec::new();
        let mut offset = 30;
        
        for _ in 0..chunk_count {
            if offset + 8 <= data.len() {
                let tag = String::from_utf8_lossy(&data[offset..offset+4]).to_string();
                let size = u32::from_le_bytes([
                    data[offset+4], data[offset+5], data[offset+6], data[offset+7]
                ]);
                chunks.push(DxbcChunk { tag, size });
                offset += 8;
            }
        }
        
        let shader_type = chunks.first().map(|c| c.tag.clone()).unwrap_or_else(|| "Unknown".to_string());
        
        Ok(Some(DxbcInfo {
            version: format!("{}.{}", version >> 16, version & 0xFFFF),
            shader_type,
            chunk_count,
            chunks,
        }))
    }
}