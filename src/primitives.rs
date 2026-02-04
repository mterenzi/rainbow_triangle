#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    position: [f32; 3], // [x, y, z]
    color: [f32; 3],    // [r, g, b]
}
pub const TRIANGLE_VERTICES: &[Vertex] = &[
    Vertex {
        // Top (Red)
        position: [0.0, 2.0 / 3.0, 0.0],
        color: [1.0, 0.0, 0.0],
    },
    Vertex {
        // Bottom Left (Green)
        position: [-0.5, -1.0 / 3.0, 0.0],
        color: [0.0, 1.0, 0.0],
    },
    Vertex {
        // Bottom Right (Blue)
        position: [0.5, -1.0 / 3.0, 0.0],
        color: [0.0, 0.0, 1.0],
    },
];

impl Vertex {
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            // (Should be 24 bytes: 3 floats + 3 floats)
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,

            step_mode: wgpu::VertexStepMode::Vertex,

            attributes: &[
                // Attribute 0: Position
                wgpu::VertexAttribute {
                    offset: 0,                             // Start at byte 0
                    shader_location: 0,                    // Send to @location(0) in shader
                    format: wgpu::VertexFormat::Float32x3, // It's 3 floats (x, y, z)
                },
                // Attribute 1: Color
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress, // Start after the Position bytes
                    shader_location: 1, // Send to @location(1) in shader
                    format: wgpu::VertexFormat::Float32x3, // It's 3 floats (r, g, b)
                },
            ],
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Uniforms {
    pub transform: [[f32; 4]; 4], // 4x4 Matrix
    pub time: [f32; 4],           // Padding to align to 16 bytes
}

impl Uniforms {
    pub fn new() -> Self {
        use glam::Mat4;

        Self {
            transform: Mat4::IDENTITY.to_cols_array_2d(),
            time: [0.0; 4],
        }
    }
}
