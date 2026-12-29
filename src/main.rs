//! A small GPU job, written with pleasant (https://github.com/friendlymatthew/pleasant): a million
//! numbers x become 2x + 1 on the GPU, and the CPU checks every one of them. It prints which GPU it
//! ran on, and exits 0 only if all of them are right.

use pleasant::{Buffer, Gpu};

const N: u32 = 1_000_000;

fn main() -> anyhow::Result<()> {
    let gpu = Gpu::new()?;
    let info = gpu.device().adapter_info();
    println!(
        "gpu: {} ({:?}, {:?}), driver {} {}",
        info.name, info.backend, info.device_type, info.driver, info.driver_info
    );

    let input: Vec<u32> = (0..N).collect();
    let numbers = Buffer::from_slice(&gpu, &input)?;

    // pleasant fuses the two maps into one compute shader
    let graph = numbers.iter().map(|x| x * 2).map(|x| x + 1).compile()?;

    let started = std::time::Instant::now();
    let output = graph.run()?.to_vec()?;
    let wrong = output
        .iter()
        .zip(&input)
        .filter(|(out, x)| **out != **x * 2 + 1)
        .count();
    println!(
        "{N} numbers through the shader and back in {:.1?}, {wrong} wrong",
        started.elapsed()
    );
    anyhow::ensure!(wrong == 0, "{wrong} numbers came back wrong");
    println!("ok");
    Ok(())
}
