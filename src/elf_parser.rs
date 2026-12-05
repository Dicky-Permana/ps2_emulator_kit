use std::path::Path;
use anyhow::{Result, Context};
use goblin::elf::Elf;
use serde::{Serialize, Deserialize};
use scroll::{Pread, LE};

#[derive(Debug, Serialize, Deserialize)]
pub struct ElfInfo {
    pub path: String,
    pub class: String,          // ELF32/ELF64
    pub endian: String,         // Little/Big
    pub machine: String,        // MIPS, etc.
    pub entry_point: u64,
    pub program_headers: Vec<ProgramHeaderInfo>,
    pub section_headers: Vec<SectionInfo>,
    pub symbols: Vec<SymbolInfo>,
    pub dynamic_entries: Vec<DynamicInfo>,
    pub mips_specific: Option<MipsInfo>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProgramHeaderInfo {
    pub p_type: String,
    pub p_offset: u64,
    pub p_vaddr: u64,
    pub p_paddr: u64,
    pub p_filesz: u64,
    pub p_memsz: u64,
    pub p_flags: String,
    pub p_align: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SectionInfo {
    pub index: usize,
    pub name: String,
    pub sh_type: String,
    pub sh_flags: String,
    pub sh_addr: u64,
    pub sh_offset: u64,
    pub sh_size: u64,
    pub sh_link: u32,
    pub sh_info: u32,
    pub sh_addralign: u64,
    pub sh_entsize: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SymbolInfo {
    pub name: String,
    pub value: u64,
    pub size: u64,
    pub bind: String,
    pub typ: String,
    pub visibility: String,
    pub shndx: u16,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DynamicInfo {
    pub tag: String,
    pub value: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MipsInfo {
    pub reginfo: Option<MipsRegInfo>,
    pub options: Option<MipsOptions>,
    pub abiflags: Option<MipsAbiFlags>,
    pub gnu_attributes: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MipsRegInfo {
    pub gp_value: u32,
    pub general_mask: u32,
    pub cpr1_mask: u32,
    pub cpr2_mask: u32,
    pub gp_reg: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MipsOptions {
    pub od_version: u16,
    pub od_ABI: u8,
    pub od_ISA: u8,
    pub od_rev: u8,
    pub od_flags: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MipsAbiFlags {
    pub version: u16,
    pub isa_level: u8,
    pub isa_rev: u8,
    pub gpr_size: u8,
    pub cpr1_size: u8,
    pub cpr2_size: u8,
    pub fp_abi: u8,
    pub isa_ext: u32,
    pub ases: u32,
    pub flags1: u32,
    pub flags2: u32,
}

pub struct ElfParser;

impl ElfParser {
    pub fn new() -> Self {
        Self
    }

    pub fn parse<P: AsRef<Path>>(&self, path: P) -> Result<ElfInfo> {
        let path = path.as_ref();
        let data = std::fs::read(path)
            .with_context(|| format!("Failed to read ELF file: {:?}", path))?;

        let elf = Elf::parse(&data)
            .with_context(|| format!("Failed to parse ELF: {:?}", path))?;

        let class = match elf.header.e_ident[goblin::elf::header::EI_CLASS] {
            goblin::elf::header::ELFCLASS32 => "ELF32",
            goblin::elf::header::ELFCLASS64 => "ELF64",
            _ => "Unknown",
        };

        let endian = match elf.header.e_ident[goblin::elf::header::EI_DATA] {
            goblin::elf::header::ELFDATA2LSB => "Little",
            goblin::elf::header::ELFDATA2MSB => "Big",
            _ => "Unknown",
        };

        let machine = Self::machine_to_string(elf.header.e_machine);

        Ok(ElfInfo {
            path: path.display().to_string(),
            class: class.to_string(),
            endian: endian.to_string(),
            machine,
            entry_point: elf.header.e_entry,
            program_headers: Self::parse_program_headers(&elf),
            section_headers: Self::parse_section_headers(&elf),
            symbols: Self::parse_symbols(&elf),
            dynamic_entries: Self::parse_dynamic(&elf),
            mips_specific: if elf.header.e_machine == goblin::elf::header::EM_MIPS {
                Some(Self::parse_mips_specific(&elf, &data)?)
            } else {
                None
            },
        })
    }

    fn machine_to_string(machine: u16) -> String {
        match machine {
            goblin::elf::header::EM_MIPS => "MIPS (PS2 Emotion Engine)".to_string(),
            goblin::elf::header::EM_386 => "x86".to_string(),
            goblin::elf::header::EM_X86_64 => "x86_64".to_string(),
            goblin::elf::header::EM_ARM => "ARM".to_string(),
            goblin::elf::header::EM_AARCH64 => "AArch64".to_string(),
            goblin::elf::header::EM_PPC => "PowerPC".to_string(),
            goblin::elf::header::EM_PPC64 => "PowerPC64".to_string(),
            _ => format!("Unknown (0x{:04x})", machine),
        }
    }

    fn parse_program_headers(elf: &Elf) -> Vec<ProgramHeaderInfo> {
        elf.program_headers.iter().map(|ph| {
            let p_type = match ph.p_type {
                goblin::elf::program_header::PT_NULL => "PT_NULL",
                goblin::elf::program_header::PT_LOAD => "PT_LOAD",
                goblin::elf::program_header::PT_DYNAMIC => "PT_DYNAMIC",
                goblin::elf::program_header::PT_INTERP => "PT_INTERP",
                goblin::elf::program_header::PT_NOTE => "PT_NOTE",
                goblin::elf::program_header::PT_SHLIB => "PT_SHLIB",
                goblin::elf::program_header::PT_PHDR => "PT_PHDR",
                goblin::elf::program_header::PT_TLS => "PT_TLS",
                goblin::elf::program_header::PT_GNU_EH_FRAME => "PT_GNU_EH_FRAME",
                goblin::elf::program_header::PT_GNU_STACK => "PT_GNU_STACK",
                goblin::elf::program_header::PT_GNU_RELRO => "PT_GNU_RELRO",
                _ => "PT_UNKNOWN",
            };

            let mut flags = Vec::new();
            if ph.p_flags & goblin::elf::program_header::PF_R != 0 { flags.push("R"); }
            if ph.p_flags & goblin::elf::program_header::PF_W != 0 { flags.push("W"); }
            if ph.p_flags & goblin::elf::program_header::PF_X != 0 { flags.push("X"); }

            ProgramHeaderInfo {
                p_type: p_type.to_string(),
                p_offset: ph.p_offset,
                p_vaddr: ph.p_vaddr,
                p_paddr: ph.p_paddr,
                p_filesz: ph.p_filesz,
                p_memsz: ph.p_memsz,
                p_flags: flags.join(""),
                p_align: ph.p_align,
            }
        }).collect()
    }

    fn parse_section_headers(elf: &Elf) -> Vec<SectionInfo> {
        let shdr_strtab = &elf.shdr_strtab;
        elf.section_headers.iter().enumerate().map(|(idx, sh)| {
            let name = shdr_strtab.get_at(sh.sh_name).unwrap_or("").to_string();
            let sh_type = match sh.sh_type {
                goblin::elf::section_header::SHT_NULL => "SHT_NULL",
                goblin::elf::section_header::SHT_PROGBITS => "SHT_PROGBITS",
                goblin::elf::section_header::SHT_SYMTAB => "SHT_SYMTAB",
                goblin::elf::section_header::SHT_STRTAB => "SHT_STRTAB",
                goblin::elf::section_header::SHT_RELA => "SHT_RELA",
                goblin::elf::section_header::SHT_HASH => "SHT_HASH",
                goblin::elf::section_header::SHT_DYNAMIC => "SHT_DYNAMIC",
                goblin::elf::section_header::SHT_NOTE => "SHT_NOTE",
                goblin::elf::section_header::SHT_NOBITS => "SHT_NOBITS",
                goblin::elf::section_header::SHT_REL => "SHT_REL",
                goblin::elf::section_header::SHT_SHLIB => "SHT_SHLIB",
                goblin::elf::section_header::SHT_DYNSYM => "SHT_DYNSYM",
                goblin::elf::section_header::SHT_INIT_ARRAY => "SHT_INIT_ARRAY",
                goblin::elf::section_header::SHT_FINI_ARRAY => "SHT_FINI_ARRAY",
                goblin::elf::section_header::SHT_PREINIT_ARRAY => "SHT_PREINIT_ARRAY",
                goblin::elf::section_header::SHT_GROUP => "SHT_GROUP",
                goblin::elf::section_header::SHT_SYMTAB_SHNDX => "SHT_SYMTAB_SHNDX",
                _ => "SHT_UNKNOWN",
            };

            let sh_flags = sh.sh_flags as u32;
            let mut flags = Vec::new();
            if sh_flags & goblin::elf::section_header::SHF_WRITE != 0 { flags.push("W"); }
            if sh_flags & goblin::elf::section_header::SHF_ALLOC != 0 { flags.push("A"); }
            if sh_flags & goblin::elf::section_header::SHF_EXECINSTR != 0 { flags.push("X"); }
            if sh_flags & goblin::elf::section_header::SHF_MERGE != 0 { flags.push("M"); }
            if sh_flags & goblin::elf::section_header::SHF_STRINGS != 0 { flags.push("S"); }
            if sh_flags & goblin::elf::section_header::SHF_INFO_LINK != 0 { flags.push("I"); }
            if sh_flags & goblin::elf::section_header::SHF_LINK_ORDER != 0 { flags.push("L"); }
            if sh_flags & goblin::elf::section_header::SHF_OS_NONCONFORMING != 0 { flags.push("O"); }
            if sh_flags & goblin::elf::section_header::SHF_GROUP != 0 { flags.push("G"); }
            if sh_flags & goblin::elf::section_header::SHF_TLS != 0 { flags.push("T"); }

            SectionInfo {
                index: idx,
                name,
                sh_type: sh_type.to_string(),
                sh_flags: flags.join(""),
                sh_addr: sh.sh_addr,
                sh_offset: sh.sh_offset,
                sh_size: sh.sh_size,
                sh_link: sh.sh_link,
                sh_info: sh.sh_info,
                sh_addralign: sh.sh_addralign,
                sh_entsize: sh.sh_entsize,
            }
        }).collect()
    }

    fn parse_symbols(elf: &Elf) -> Vec<SymbolInfo> {
        let strtab = &elf.strtab;
        elf.syms.iter().filter_map(|sym| {
            let name = strtab.get_at(sym.st_name).unwrap_or("").to_string();
            if name.is_empty() { return None; }

            let bind = match sym.st_bind() {
                goblin::elf::sym::STB_LOCAL => "LOCAL",
                goblin::elf::sym::STB_GLOBAL => "GLOBAL",
                goblin::elf::sym::STB_WEAK => "WEAK",
                _ => "UNKNOWN",
            };

            let typ = match sym.st_type() {
                goblin::elf::sym::STT_NOTYPE => "NOTYPE",
                goblin::elf::sym::STT_OBJECT => "OBJECT",
                goblin::elf::sym::STT_FUNC => "FUNC",
                goblin::elf::sym::STT_SECTION => "SECTION",
                goblin::elf::sym::STT_FILE => "FILE",
                goblin::elf::sym::STT_COMMON => "COMMON",
                goblin::elf::sym::STT_TLS => "TLS",
                _ => "UNKNOWN",
            };

            let visibility = match sym.st_visibility() {
                goblin::elf::sym::STV_DEFAULT => "DEFAULT",
                goblin::elf::sym::STV_INTERNAL => "INTERNAL",
                goblin::elf::sym::STV_HIDDEN => "HIDDEN",
                goblin::elf::sym::STV_PROTECTED => "PROTECTED",
                _ => "UNKNOWN",
            };

            Some(SymbolInfo {
                name,
                value: sym.st_value,
                size: sym.st_size,
                bind: bind.to_string(),
                typ: typ.to_string(),
                visibility: visibility.to_string(),
                shndx: sym.st_shndx as u16,
            })
        }).collect()
    }

    fn parse_dynamic(elf: &Elf) -> Vec<DynamicInfo> {
        if let Some(dynamic) = &elf.dynamic {
            dynamic.dyns.iter().map(|dyn_entry| {
            let tag = match dyn_entry.d_tag {
                goblin::elf::dynamic::DT_NULL => "DT_NULL",
                goblin::elf::dynamic::DT_NEEDED => "DT_NEEDED",
                goblin::elf::dynamic::DT_PLTRELSZ => "DT_PLTRELSZ",
                goblin::elf::dynamic::DT_PLTGOT => "DT_PLTGOT",
                goblin::elf::dynamic::DT_HASH => "DT_HASH",
                goblin::elf::dynamic::DT_STRTAB => "DT_STRTAB",
                goblin::elf::dynamic::DT_SYMTAB => "DT_SYMTAB",
                goblin::elf::dynamic::DT_RELA => "DT_RELA",
                goblin::elf::dynamic::DT_RELASZ => "DT_RELASZ",
                goblin::elf::dynamic::DT_RELAENT => "DT_RELAENT",
                goblin::elf::dynamic::DT_STRSZ => "DT_STRSZ",
                goblin::elf::dynamic::DT_SYMENT => "DT_SYMENT",
                goblin::elf::dynamic::DT_INIT => "DT_INIT",
                goblin::elf::dynamic::DT_FINI => "DT_FINI",
                goblin::elf::dynamic::DT_SONAME => "DT_SONAME",
                goblin::elf::dynamic::DT_RPATH => "DT_RPATH",
                goblin::elf::dynamic::DT_SYMBOLIC => "DT_SYMBOLIC",
                goblin::elf::dynamic::DT_REL => "DT_REL",
                goblin::elf::dynamic::DT_RELSZ => "DT_RELSZ",
                goblin::elf::dynamic::DT_RELENT => "DT_RELENT",
                goblin::elf::dynamic::DT_PLTREL => "DT_PLTREL",
                goblin::elf::dynamic::DT_DEBUG => "DT_DEBUG",
                goblin::elf::dynamic::DT_TEXTREL => "DT_TEXTREL",
                goblin::elf::dynamic::DT_JMPREL => "DT_JMPREL",
                goblin::elf::dynamic::DT_BIND_NOW => "DT_BIND_NOW",
                goblin::elf::dynamic::DT_INIT_ARRAY => "DT_INIT_ARRAY",
                goblin::elf::dynamic::DT_FINI_ARRAY => "DT_FINI_ARRAY",
                goblin::elf::dynamic::DT_INIT_ARRAYSZ => "DT_INIT_ARRAYSZ",
                goblin::elf::dynamic::DT_FINI_ARRAYSZ => "DT_FINI_ARRAYSZ",
                goblin::elf::dynamic::DT_RUNPATH => "DT_RUNPATH",
                goblin::elf::dynamic::DT_FLAGS => "DT_FLAGS",
                goblin::elf::dynamic::DT_ENCODING => "DT_ENCODING",
                goblin::elf::dynamic::DT_PREINIT_ARRAY => "DT_PREINIT_ARRAY",
                goblin::elf::dynamic::DT_PREINIT_ARRAYSZ => "DT_PREINIT_ARRAYSZ",
                _ => "DT_UNKNOWN",
            };

            DynamicInfo {
                tag: tag.to_string(),
                value: dyn_entry.d_val,
            }
        }).collect()
        } else {
            Vec::new()
        }
    }

    fn parse_mips_specific(elf: &Elf, data: &[u8]) -> Result<MipsInfo> {
        let mut reginfo = None;
        let mut options = None;
        let mut abiflags = None;
        let mut gnu_attributes = Vec::new();

        // Parse .MIPS.reginfo section
        for sh in &elf.section_headers {
            let name = elf.shdr_strtab.get_at(sh.sh_name).unwrap_or("");
            if name == ".MIPS.reginfo" && sh.sh_size >= 20 {
                let offset = sh.sh_offset as usize;
                if offset + 20 <= data.len() {
                    let gp_value = data.pread_with::<u32>(offset, LE)?;
                    let general_mask = data.pread_with::<u32>(offset + 4, LE)?;
                    let cpr1_mask = data.pread_with::<u32>(offset + 8, LE)?;
                    let cpr2_mask = data.pread_with::<u32>(offset + 12, LE)?;
                    let gp_reg = data.pread_with::<u32>(offset + 16, LE)?;
                    reginfo = Some(MipsRegInfo {
                        gp_value,
                        general_mask,
                        cpr1_mask,
                        cpr2_mask,
                        gp_reg,
                    });
                }
            } else if name == ".MIPS.options" && sh.sh_size >= 16 {
                let offset = sh.sh_offset as usize;
                if offset + 16 <= data.len() {
                    let od_version = data.pread_with::<u16>(offset, LE)?;
                    let od_ABI = data.pread_with::<u8>(offset + 2, LE)?;
                    let od_ISA = data.pread_with::<u8>(offset + 3, LE)?;
                    let od_rev = data.pread_with::<u8>(offset + 4, LE)?;
                    let od_flags = data.pread_with::<u32>(offset + 8, LE)?;
                    options = Some(MipsOptions {
                        od_version,
                        od_ABI,
                        od_ISA,
                        od_rev,
                        od_flags,
                    });
                }
            } else if name == ".MIPS.abiflags" && sh.sh_size >= 24 {
                let offset = sh.sh_offset as usize;
                if offset + 24 <= data.len() {
                    let version = data.pread_with::<u16>(offset, LE)?;
                    let isa_level = data.pread_with::<u8>(offset + 2, LE)?;
                    let isa_rev = data.pread_with::<u8>(offset + 3, LE)?;
                    let gpr_size = data.pread_with::<u8>(offset + 4, LE)?;
                    let cpr1_size = data.pread_with::<u8>(offset + 5, LE)?;
                    let cpr2_size = data.pread_with::<u8>(offset + 6, LE)?;
                    let fp_abi = data.pread_with::<u8>(offset + 7, LE)?;
                    let isa_ext = data.pread_with::<u32>(offset + 8, LE)?;
                    let ases = data.pread_with::<u32>(offset + 12, LE)?;
                    let flags1 = data.pread_with::<u32>(offset + 16, LE)?;
                    let flags2 = data.pread_with::<u32>(offset + 20, LE)?;
                    abiflags = Some(MipsAbiFlags {
                        version,
                        isa_level,
                        isa_rev,
                        gpr_size,
                        cpr1_size,
                        cpr2_size,
                        fp_abi,
                        isa_ext,
                        ases,
                        flags1,
                        flags2,
                    });
                }
            } else if name == ".gnu.attributes" {
                // Parse GNU attributes for MIPS
                gnu_attributes.push(format!("Section: {} (size: {})", name, sh.sh_size));
            }
        }

        Ok(MipsInfo {
            reginfo,
            options,
            abiflags,
            gnu_attributes,
        })
    }
}