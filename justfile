LOCAL_JETSON_CARGO_PATH := join(justfile_directory(), ".jetson-cargo")
LOCAL_JETSON_CARGO_GLOBAL_CACHE := join(LOCAL_JETSON_CARGO_PATH, ".global-cache")
LOCAL_JETSON_CARGO_PACKAGE_CACHE := join(LOCAL_JETSON_CARGO_PATH, ".package-cache")
LOCAL_JETSON_CARGO_PACKAGE_CACHE_MUT := join(LOCAL_JETSON_CARGO_PATH, ".package-cache-mutate")
LOCAL_JETSON_CARGO_REGISTRY := join(LOCAL_JETSON_CARGO_PATH, "registry")


JETSON_CARGO_PATH := "/root/.cargo"
JETSON_CARGO_GLOBAL_CACHE := join(JETSON_CARGO_PATH, ".global-cache")
JETSON_CARGO_PACKAGE_CACHE := join(JETSON_CARGO_PATH, ".package-cache")
JETSON_CARGO_PACKAGE_CACHE_MUT := join(JETSON_CARGO_PATH, ".package-cache-mutate")
JETSON_CARGO_REGISTRY := join(JETSON_CARGO_PATH, "registry")

build: init-jetson-cache
    docker run --platform linux/arm64 \
    -v "{{justfile_directory()}}:/project" \
    -v "{{LOCAL_JETSON_CARGO_GLOBAL_CACHE}}:{{JETSON_CARGO_GLOBAL_CACHE}}" \
    -v "{{LOCAL_JETSON_CARGO_PACKAGE_CACHE}}:{{JETSON_CARGO_PACKAGE_CACHE}}" \
    -v "{{LOCAL_JETSON_CARGO_PACKAGE_CACHE_MUT}}:{{JETSON_CARGO_PACKAGE_CACHE_MUT}}" \
    -v "{{LOCAL_JETSON_CARGO_REGISTRY}}:{{JETSON_CARGO_REGISTRY}}" \
    -w /project jetson-nano-base \
    cargo build --target=aarch64-unknown-linux-gnu --color=always

@init-jetson-cache:
    mkdir -p "{{LOCAL_JETSON_CARGO_PATH}}"
    mkdir -p "{{LOCAL_JETSON_CARGO_REGISTRY}}"
    touch "{{LOCAL_JETSON_CARGO_GLOBAL_CACHE}}"
    touch "{{LOCAL_JETSON_CARGO_PACKAGE_CACHE}}"
    touch "{{LOCAL_JETSON_CARGO_PACKAGE_CACHE_MUT}}"

scp:
    scp target/aarch64-unknown-linux-gnu/debug/robot brainlesscar:/home/brainless/app/robot
rsync:
    rsync target/aarch64-unknown-linux-gnu/debug/robot brainlesscar:/home/brainless/app/robot

jetson-base:
    docker build --platform linux/arm64 -t jetson-nano-base -f Dockerfile.jetson-nano-base .
