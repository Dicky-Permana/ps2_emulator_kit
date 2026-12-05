use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use anyhow::{Result, Context};
use sha2::{Sha256, Digest};
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct BiosInfo {
    pub path: String,
    pub size: u64,
    pub sha256: String,
    pub region: Option<String>,
    pub version: Option<String>,
    pub header_magic: Vec<u8>,
    pub possible_type: String,
}

pub struct BiosReader {
    path: PathBuf,
    data: Vec<u8>,
    info: BiosInfo,
}

impl BiosReader {
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let mut file = File::open(&path)
            .with_context(|| format!("Failed to open BIOS file: {:?}", path))?;
        
        let mut data = Vec::new();
        file.read_to_end(&mut data)
            .with_context(|| "Failed to read BIOS file")?;

        let info = Self::analyze_bios(&path, &data)?;
        Ok(Self { path, data, info })
    }

    fn analyze_bios(path: &Path, data: &[u8]) -> Result<BiosInfo> {
        let mut hasher = Sha256::new();
        hasher.update(data);
        let sha256 = format!("{:x}", hasher.finalize());

        let size = data.len() as u64;
        
        // PS2 BIOS files are typically 4MB (4,194,304 bytes)
        let region = Self::detect_region(path, data);
        let version = Self::detect_version(data);
        let header_magic = data[0..16.min(data.len())].to_vec();
        let possible_type = Self::guess_type(data);

        Ok(BiosInfo {
            path: path.display().to_string(),
            size,
            sha256,
            region,
            version,
            header_magic,
            possible_type,
        })
    }

    fn detect_region(path: &Path, data: &[u8]) -> Option<String> {
        let name = path.file_name()?.to_string_lossy().to_lowercase();
        
        // Common PS2 BIOS naming patterns
        if name.contains("jp") || name.contains("jpn") || name.contains("scph-10000") || name.contains("scph-15000") {
            Some("Japan (NTSC-J)".to_string())
        } else if name.contains("us") || name.contains("usa") || name.contains("scph-3000") || name.contains("scph-5000") {
            Some("USA (NTSC-U/C)".to_string())
        } else if name.contains("eu") || name.contains("pal") || name.contains("scph-7000") || name.contains("scph-7700") {
            Some("Europe (PAL)".to_string())
        } else if name.contains("cn") || name.contains("china") {
            Some("China (NTSC-C)".to_string())
        } else if name.contains("kr") || name.contains("korea") {
            Some("Korea (NTSC-K)".to_string())
        } else if name.contains("hk") || name.contains("hongkong") {
            Some("Hong Kong (NTSC-HK)".to_string())
        } else if name.contains("tw") || name.contains("taiwan") {
            Some("Taiwan (NTSC-TW)".to_string())
        } else {
            // Try to detect from data patterns
            Self::detect_region_from_data(data)
        }
    }

    fn detect_region_from_data(data: &[u8]) -> Option<String> {
        // Look for region strings in BIOS
        let data_str = String::from_utf8_lossy(data);
        if data_str.contains("SCEI") && data_str.contains("JAPAN") {
            Some("Japan (detected from data)".to_string())
        } else if data_str.contains("SCEA") || data_str.contains("AMERICA") {
            Some("USA (detected from data)".to_string())
        } else if data_str.contains("SCEE") || data_str.contains("EUROPE") {
            Some("Europe (detected from data)".to_string())
        } else {
            None
        }
    }

    fn detect_version(data: &[u8]) -> Option<String> {
        let data_str = String::from_utf8_lossy(data);
        // Look for version patterns
        for line in data_str.lines() {
            if line.contains("VER") || line.contains("Version") || line.contains("version") {
                if let Some(ver) = line.split_whitespace().nth(1) {
                    return Some(ver.to_string());
                }
            }
        }
        None
    }

    fn guess_type(data: &[u8]) -> String {
        // Check multiple common offsets for PS2 BIOS magic
        // PS2 BIOS can have magic at various offsets depending on version
        let magic_offsets = [
            0, 0x200, 0x1000, 0x4000,  // Standard offsets
            0x10, 0x20, 0x30, 0x40,    // Early header offsets
            0x100, 0x200, 0x400, 0x800, // Additional common offsets
        ];
        for &offset in &magic_offsets {
            if data.len() >= offset + 4 {
                let magic = &data[offset..offset+4];
                if magic == b"SCPS" || magic == b"SCPH" {
                    return "PlayStation 2 BIOS".to_string();
                } else if magic == b"PS2 " || magic == b"PS2\x00" {
                    return "PS2 Data".to_string();
                }
            }
        }
        
        // Fallback: check for known strings
        let data_str = String::from_utf8_lossy(data);
        if data_str.contains("Sony Computer Entertainment") || data_str.contains("PlayStation") {
            return "PlayStation 2 BIOS (string detected)".to_string();
        }
        "Unknown binary".to_string()
    }

    pub fn print_info(&self) -> Result<()> {
        println!("📋 BIOS Information");
        println!("═══════════════════");
        println!("📁 Path: {}", self.info.path);
        println!("📏 Size: {} bytes ({:.2} MB)", self.info.size, self.info.size as f64 / 1_048_576.0);
        println!("🔐 SHA256: {}", self.info.sha256);
        println!("🌍 Region: {}", self.info.region.as_deref().unwrap_or("Unknown"));
        println!("📝 Version: {}", self.info.version.as_deref().unwrap_or("Unknown"));
        println!("🔢 Type: {}", self.info.possible_type);
        print!("🔢 Header (16 bytes): ");
        for (i, byte) in self.info.header_magic.iter().enumerate() {
            if i > 0 { print!(" "); }
            print!("{:02x}", byte);
        }
        println!();
        Ok(())
    }

    pub fn hexdump(&self, length: usize) -> Result<()> {
        println!("📊 Hexdump (first {} bytes):", length.min(self.data.len()));
        println!("═══════════════════════════════");
        
        for (i, chunk) in self.data.chunks(16).take(length / 16 + 1).enumerate() {
            print!("{:08x}  ", i * 16);
            for byte in chunk {
                print!("{:02x} ", byte);
            }
            // Padding
            for _ in chunk.len()..16 {
                print!("   ");
            }
            print!(" |");
            for byte in chunk {
                let c = *byte as char;
                if c.is_ascii_graphic() { print!("{}", c); }
                else { print!("."); }
            }
            println!("|");
        }
        Ok(())
    }

    pub fn verify(&self) -> Result<()> {
        println!("✅ Verifying BIOS integrity...");
        println!("═══════════════════════════════");
        
        // Check size (PS2 BIOS should be exactly 4MB)
        if self.info.size == 4_194_304 {
            println!("✅ Size check: PASSED (4MB)");
        } else {
            println!("⚠️ Size check: UNEXPECTED ({} bytes, expected 4,194,304)", self.info.size);
        }
        
        // Check header magic at multiple offsets
        let magic_offsets = [
            0, 0x200, 0x1000, 0x4000,  // Standard offsets
            0x10, 0x20, 0x30, 0x40,    // Early header offsets
            0x100, 0x200, 0x400, 0x800, // Additional common offsets
        ];
        let mut magic_found = false;
        for &offset in &magic_offsets {
            if self.data.len() >= offset + 4 {
                let magic = &self.data[offset..offset+4];
                if magic == b"SCPS" || magic == b"SCPH" {
                    println!("✅ Magic header: PASSED (SCPS/SCPH at offset 0x{:X})", offset);
                    magic_found = true;
                    break;
                }
            }
        }
        if !magic_found {
            println!("⚠️ Magic header: UNEXPECTED (checked {} offsets)", magic_offsets.len());
        }
        
        // Check for known strings
        let data_str = String::from_utf8_lossy(&self.data);
        let checks = [
            ("SCEI", "Sony Computer Entertainment Inc"),
            ("PlayStation", "PlayStation branding"),
            ("BIOS", "BIOS marker"),
        ];
        
        for (needle, desc) in checks {
            if data_str.contains(needle) {
                println!("✅ String check: {} found", desc);
            } else {
                println!("⚠️ String check: {} NOT found", desc);
            }
        }
        
        Ok(())
    }

    pub fn extract_sections(&self) -> Result<()> {
        println!("📦 Extracting BIOS sections...");
        println!("═══════════════════════════════");
        
        // This is a simplified extraction - real BIOS parsing is complex
        // We'll just show known offsets for common PS2 BIOS sections
        let sections = [
            (0x000000, 0x000200, "Boot ROM Header"),
            (0x000200, 0x001000, "Boot Code"),
            (0x001000, 0x010000, "Main BIOS"),
            (0x010000, 0x030000, "Extended BIOS / Drivers"),
            (0x040000, 0x3C0000, "Font Data / Kanji ROM"),
            (0x400000, 0x000000, "End of BIOS (4MB)"),
        ];
        
        for (offset, size, name) in sections {
            if offset < self.data.len() {
                let end = (offset + size).min(self.data.len());
                let section_data = &self.data[offset..end];
                let hash = format!("{:x}", Sha256::digest(section_data));
                println!("  📄 {} @ 0x{:06X} (size: {} bytes) - SHA256: {}...", 
                    name, offset, section_data.len(), &hash[0..16]);
            }
        }
        
        Ok(())
    }

    pub fn get_data(&self) -> &[u8] {
        &self.data
    }

    pub fn get_info(&self) -> &BiosInfo {
        &self.info
    }
}