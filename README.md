# recurse-llm-job-example

A tiny GPU job for the Recurse Sparks. Push to a repo set up like this one and GitHub Actions
builds the job, a Spark (an NVIDIA GB10) runs it, and the result shows up as a check on the commit,
with whatever the job printed.

The job here (`src/main.rs`) is written with [pleasant](https://github.com/friendlymatthew/pleasant),
a Rust library for GPU compute with iterator-style maps and reductions. It sends a million numbers
through a compute shader and checks them all:

```rust
let graph = numbers.iter().map(|x| x * 2).map(|x| x + 1).compile()?;
let output = graph.run()?.to_vec()?;
```

## Use it in your own repo

1. On the [Recurse LLM site](https://llm.recurse.com), open "GPU Jobs" and connect GitHub for your
   repo.
2. Copy `.github/workflows/spark-job.yml` and `job-container/`, and change the build step so it
   builds your program.
3. Push. A check named "Spark GPU: <the workflow's name>" appears on the commit.

## What a job is

- The workflow uploads an artifact named `spark-job`. At its top is an executable named `run`.
  Anything else it needs sits next to it (200 MB zipped at most).
- `run` is started with no arguments on ARM64 Linux (Ubuntu 24.04), as an unprivileged user.
  Exit code 0 is a pass. What it prints is the report.
- It gets the GPU through Vulkan, and nothing else: no network, no disk to write to except a small
  `/tmp`. There is no Python in the container, so bring what you need in the bundle.
- Limits: 20 minutes, 2 GB of memory, 2 GB of GPU memory. Jobs run one at a time for everyone.
- Only builds of the repo's own branches run, not pull requests from forks.

## Try it before the Spark does

The workflow runs the bundle once on GitHub, in the same container the Spark uses, on a software
GPU. If that step fails, the job would fail on the Spark too. The same thing on a laptop with
Docker (an ARM64 one, or build inside the container):

```
cargo build --release --locked
mkdir -p bundle && cp target/release/gpu-job-example bundle/run
docker build -t spark-job job-container
docker build -t spark-job-dry-run -f job-container/Dockerfile.dry-run job-container
docker run --rm --network none --read-only --cap-drop ALL --user 65534:65534 \
  --memory 2g --tmpfs /tmp:size=64m -e HOME=/tmp -e XDG_RUNTIME_DIR=/tmp \
  -v "$PWD/bundle:/job:ro" -w /tmp spark-job-dry-run /job/run
```

On the Spark the output starts with `gpu: NVIDIA GB10 (Vulkan, IntegratedGpu)`. In the dry run it
says `llvmpipe`, the software one.

## License

MIT
