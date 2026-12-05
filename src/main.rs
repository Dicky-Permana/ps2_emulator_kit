use std::path::PathBuf;
use clap::{Parser, Subcommand};

mod bios;
mod renderer;
mod shader_analysis;
mod utils;
mod elf_parser;

use bios::BiosReader;
use renderer::WgpuRenderer;
use shader_analysis::{ShaderAnalyzer, ShaderFormat};
use elf_parser::ElfParser;

#[derive(Parser)]
#[command(name = "ps2_emulator_kit")]
#[command(about = "PS2 Emulator Kit - BIOS reader, wgpu renderer, and shader analyzer", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Read and analyze PS2 BIOS files
    Bios {
        #[arg(short, long)]
        path: PathBuf,
        #[arg(short, long, default_value = "info")]
        mode: BiosMode,
    },
    /// Parse and analyze PS2 ELF executables
    Elf {
        #[arg(short, long)]
        path: PathBuf,
        #[arg(short, long, default_value = "info")]
        mode: ElfMode,
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Run wgpu renderer demo
    Render {
        #[arg(short, long)]
        shader: Option<PathBuf>,
        #[arg(short, long, default_value = "triangle")]
        demo: RenderDemo,
    },
    /// Analyze shader files (SPIR-V, DXBC, WGSL, HLSL)
    Shader {
        #[arg(short, long)]
        path: PathBuf,
        #[arg(short, long)]
        format: Option<ShaderFormat>,
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Full pipeline: load BIOS, analyze shaders, render demo
    FullPipeline {
        #[arg(short, long)]
        bios_path: PathBuf,
        #[arg(short, long)]
        shader_dir: Option<PathBuf>,
    },
}

#[derive(clap::ValueEnum, Clone, Debug)]
enum BiosMode {
    Info,
    Hexdump,
    Verify,
    Extract,
}

#[derive(clap::ValueEnum, Clone, Debug)]
enum ElfMode {
    Info,
    Headers,
    Symbols,
    Sections,
    Dynamic,
    Mips,
    All,
}

#[derive(clap::ValueEnum, Clone, Debug)]
enum RenderDemo {
    Triangle,
    Quad,
    Compute,
    BiosVisualization,
}

fn main() -> anyhow::Result<()> {
    env_logger::init();
    let cli = Cli::parse();

    match cli.command {
        Commands::Bios { path, mode } => {
            let reader = BiosReader::new(path)?;
            match mode {
                BiosMode::Info => reader.print_info()?,
                BiosMode::Hexdump => reader.hexdump(256)?,
                BiosMode::Verify => reader.verify()?,
                BiosMode::Extract => reader.extract_sections()?,
            }
        }
        Commands::Elf { path, mode, output } => {
            let parser = ElfParser::new();
            let info = parser.parse(&path)?;
            
            let output_data = match mode {
                ElfMode::Info => serde_json::to_string_pretty(&info)?,
                ElfMode::Headers => serde_json::to_string_pretty(&info.program_headers)?,
                ElfMode::Symbols => serde_json::to_string_pretty(&info.symbols)?,
                ElfMode::Sections => serde_json::to_string_pretty(&info.section_headers)?,
                ElfMode::Dynamic => serde_json::to_string_pretty(&info.dynamic_entries)?,
                ElfMode::Mips => serde_json::to_string_pretty(&info.mips_specific)?,
                ElfMode::All => serde_json::to_string_pretty(&info)?,
            };
            
            if let Some(out) = output {
                std::fs::write(&out, &output_data)?;
                println!("ELF analysis saved to: {:?}", out);
            } else {
                println!("{}", output_data);
            }
        }
        Commands::Render { shader, demo } => {
            let mut renderer = WgpuRenderer::new()?;
            renderer.run_demo(demo, shader)?;
        }
        Commands::Shader { path, format, output } => {
            let analyzer = ShaderAnalyzer::new();
            let result = analyzer.analyze(&path, format)?;
            if let Some(out) = output {
                std::fs::write(&out, serde_json::to_string_pretty(&result)?)?;
                println!("Analysis saved to: {:?}", out);
            } else {
                println!("{}", serde_json::to_string_pretty(&result)?);
            }
        }
        Commands::FullPipeline { bios_path, shader_dir } => {
            println!("🚀 Starting full pipeline...");
            
            // 1. Load BIOS
            let bios = BiosReader::new(&bios_path)?;
            bios.print_info()?;
            
            // 2. Analyze shaders if directory provided
            if let Some(shader_dir) = shader_dir {
                let analyzer = ShaderAnalyzer::new();
                let shaders = analyzer.analyze_directory(&shader_dir)?;
                println!("Analyzed {} shader files", shaders.len());
            }
            
            // 3. Run renderer with BIOS visualization
            let mut renderer = WgpuRenderer::new()?;
            renderer.run_demo(RenderDemo::BiosVisualization, None)?;
        }
    }
    
    Ok(())
}