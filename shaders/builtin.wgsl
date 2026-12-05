// Built-in shaders for PS2 Emulator Kit demos

// Shared vertex output struct
struct VSOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec3<f32>,
}

// Triangle demo shader
@vertex
fn vs_main(
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
) -> VSOutput {
    return VSOutput(vec4<f32>(position, 1.0), color);
}

@fragment
fn fs_main(
    @location(0) color: vec3<f32>,
) -> @location(0) vec4<f32> {
    return vec4<f32>(color, 1.0);
}

// Quad demo with UV
@vertex
fn vs_quad(
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
) -> VSOutput {
    return VSOutput(vec4<f32>(position, 1.0), color);
}

@fragment
fn fs_quad(
    @location(0) color: vec3<f32>,
) -> @location(0) vec4<f32> {
    return vec4<f32>(color, 1.0);
}

// Bios Visualization Shader - visualizes BIOS data as animated patterns
struct BiosUniform {
    bios_data: vec4<f32>,
    time: f32,
}

struct BiosVSOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec3<f32>,
}

@group(0) @binding(0)
var<uniform> bios_uniform: BiosUniform;

@vertex
fn vs_bios_viz(
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
) -> BiosVSOutput {
    // Animate position based on bios data
    let animated_pos = position + vec3<f32>(
        bios_uniform.bios_data.x * 0.1 * sin(bios_uniform.time * 2.0),
        bios_uniform.bios_data.y * 0.1 * cos(bios_uniform.time * 1.5),
        0.0
    );
    return BiosVSOutput(vec4<f32>(animated_pos, 1.0), color);
}

@fragment
fn fs_bios_viz(
    @location(0) color: vec3<f32>,
) -> @location(0) vec4<f32> {
    // Create psychedelic pattern based on bios data
    let uv = (color + 1.0) * 0.5;
    let pattern = sin(uv.x * 10.0 + bios_uniform.time) * cos(uv.y * 10.0 + bios_uniform.time);
    let wave = sin(bios_uniform.bios_data.x * 20.0 + bios_uniform.time * 3.0) * 0.5 + 0.5;
    
    let final_color = vec3<f32>(
        color.r * (0.5 + pattern * 0.5),
        color.g * (0.5 + wave),
        color.b * (0.5 + pattern * 0.3)
    ) * (0.5 + bios_uniform.bios_data.z * 0.5);
    
    return vec4<f32>(final_color, 1.0);
}

// Compute shader example for BIOS data processing
@compute @workgroup_size(64)
fn cs_main(
    @builtin(global_invocation_id) global_id: vec3<u32>,
    @builtin(num_workgroups) num_workgroups: vec3<u32>,
) {
    // Example: process BIOS data in parallel
    let index = global_id.x;
    // This would process BIOS bytes and output to a storage buffer
    // For demo purposes, just do some math
    _ = f32(index) * 0.001;
}