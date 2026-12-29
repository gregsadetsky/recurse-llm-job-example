# recurse-llm-job-example

a tiny gpu job for the recurse sparks. push to a repo set up like this one and github actions
builds the job, a spark (an nvidia gb10) runs it, and the result shows up as a check on the commit,
with whatever the job printed.

the job here (`src/main.rs`) sends a million numbers through a compute shader and checks them all.

## use it in your own repo

1. on the recurse llm site, open "GPU Jobs" and connect github for your repo.
2. copy `.github/workflows/spark-job.yml` and `job-container/`, and change the build step so it
   builds your program.
3. push. a check named "Spark GPU: <the workflow's name>" appears on the commit.

## what a job is

- the workflow uploads an artifact named `spark-job`. at its top is an executable named `run`.
  anything else it needs sits next to it (200 mb zipped at most).
- `run` is started with no arguments on arm64 linux (ubuntu 24.04), as an unprivileged user.
  exit code 0 is a pass. what it prints is the report.
- it gets the gpu through vulkan, and nothing else: no network, no disk to write to except a small
  `/tmp`. there is no python in the container, so bring what you need in the bundle.
- limits: 5 minutes, 2 gb of memory, 2 gb of gpu memory. jobs run one at a time for everyone.
- only builds of the repo's own branches run, not pull requests from forks.

## try it before the spark does

the workflow runs the bundle once on github, in the same container the spark uses, on a software
gpu. if that step fails, the job would fail on the spark too. the same thing on a laptop with
docker (an arm64 one, or build inside the container):

```
cargo build --release --locked
mkdir -p bundle && cp target/release/gpu-job-example bundle/run
docker build -t spark-job job-container
docker build -t spark-job-dry-run -f job-container/Dockerfile.dry-run job-container
docker run --rm --network none --read-only --cap-drop ALL --user 65534:65534 \
  --memory 2g --tmpfs /tmp:size=64m -e HOME=/tmp -e XDG_RUNTIME_DIR=/tmp \
  -v "$PWD/bundle:/job:ro" -w /tmp spark-job-dry-run /job/run
```

on the spark the output starts with `gpu: NVIDIA GB10 (Vulkan, IntegratedGpu)`. in the dry run it
says `llvmpipe`, the software one.
