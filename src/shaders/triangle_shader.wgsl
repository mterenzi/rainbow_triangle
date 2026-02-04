struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec3<f32>,
};

struct Uniforms {
    transform: mat4x4<f32>,
    time: vec4<f32>, // 16-byte aligned time vector
};

// @group(0) matches set_bind_group(0, ...) in Rust
// @binding(0) matches the layout we created
@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

@vertex
fn vs_main(
    model: VertexInput,
) -> VertexOutput {
    var out: VertexOutput;

    let t = uniforms.time.x;
    var pos = model.position;

    if (t != 0.0) {
        // --- CHAOS WOBBLE ---
        // Wave 1: Big, slow wave (The base motion)
        let w1 = sin(t * 1.0 + pos.y);
        // Wave 2: Faster, smaller wave (The detail)
        let w2 = sin(t * 2.3 + pos.x * 5.0);
        // Wave 3: Very fast, tiny jitter
        let w3 = sin(t * 4.7 + pos.y * 3.0);
        // Result = 50% Wave1 + 25% Wave2 + 10% Wave3
        let chaos = (w1 * 0.5) + (w2 * 0.25) + (w3 * 0.1);
        // Apply Wobble (Deformation)
        pos.x += chaos * 0.4;
        pos.y += chaos * 0.4;
    }
    
    out.clip_position = uniforms.transform * vec4<f32>(pos, 1.0);
    
    out.color = model.color;

    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Return the color we calculated in the vertex shader.
    return vec4<f32>(in.color, 1.0);
}