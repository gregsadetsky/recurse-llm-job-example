//! a small gpu job: a compute shader turns a million numbers x into 2x + 1, and the cpu checks
//! every one of them. it prints which gpu it ran on, and exits 0 only if all of them are right.

use wgpu::util::DeviceExt;

const N: u32 = 1_000_000;

const SHADER: &str = r#"
@group(0) @binding(0) var<storage, read_write> data: array<u32>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x < arrayLength(&data)) {
        data[id.x] = data[id.x] * 2u + 1u;
    }
}
"#;

fn main() {
    // vulkan on linux (metal on a mac, dx12 on windows), without the opengl fallback: on nvidia's
    // linux driver, opengl and vulkan in one process get in each other's way
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = wgpu::Backends::PRIMARY;
    let instance = wgpu::Instance::new(descriptor);

    let adapter = pollster::block_on(instance.request_adapter(&Default::default()))
        .expect("no gpu adapter found");
    let info = adapter.get_info();
    println!(
        "gpu: {} ({:?}, {:?}), driver {} {}",
        info.name, info.backend, info.device_type, info.driver, info.driver_info
    );
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))
        .expect("could not open the gpu");

    let input: Vec<u32> = (0..N).collect();
    let data = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("data"),
        contents: bytemuck::cast_slice(&input),
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
    });
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: data.size(),
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("double plus one"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("double plus one"),
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: data.as_entire_binding(),
        }],
    });

    let started = std::time::Instant::now();
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(N.div_ceil(64), 1, 1);
    }
    encoder.copy_buffer_to_buffer(&data, 0, &readback, 0, data.size());
    queue.submit([encoder.finish()]);

    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |result| {
        result.expect("could not read the result back")
    });
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("the gpu did not finish");
    let view = slice
        .get_mapped_range()
        .expect("could not read the result back");
    let output: Vec<u32> = bytemuck::cast_slice(&view).to_vec();

    let wrong = output
        .iter()
        .zip(&input)
        .filter(|(out, x)| **out != **x * 2 + 1)
        .count();
    println!(
        "{N} numbers through the shader and back in {:.1?}, {wrong} wrong",
        started.elapsed()
    );
    if wrong > 0 {
        std::process::exit(1);
    }
    println!("ok");
}
