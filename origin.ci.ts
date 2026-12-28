import { origin, type JobSpec } from "@origin/ci";

const buildInputs = [
  "Cargo.toml",
  "Cargo.lock",
  "Cross.toml",
  "src/**",
  "shaders/**",
  "scripts/**",
  "system/**",
  "origin.ci.ts",
];

const jobs: Record<string, JobSpec> = {
  "build-aarch64": {
    name: "Build phone tarball (aarch64)",
    inputs: buildInputs,
    timeout: "45m",
    image: "docker:27.4.0-dind",
    platform: { capabilities: ["docker"] },
    egress: {
      allow: [
        "static.crates.io",
        "index.crates.io",
        "crates.io",
        "ghcr.io",
        "registry-1.docker.io",
        "auth.docker.io",
        "production.cloudflare.docker.com",
        "dl-cdn.alpinelinux.org",
        "apk.cgr.dev",
      ],
    },
    outputs: { dist: ["dist/bitchord-shell-aarch64.tar.gz"] },
    steps: [
      "docker info",
      "apk add --no-cache curl bash gcc musl-dev perl make",
      "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable",
      'export PATH="$HOME/.cargo/bin:$PATH"',
      "rustup target add aarch64-unknown-linux-gnu",
      "cargo install cross --locked",
      "cross build --release --target aarch64-unknown-linux-gnu --locked",
      "mkdir -p dist",
      "strip target/aarch64-unknown-linux-gnu/release/bitchord-shell || true",
      "install -Dm755 target/aarch64-unknown-linux-gnu/release/bitchord-shell dist/bitchord-shell",
      "cp -a scripts system dist/",
      "tar -czf dist/bitchord-shell-aarch64.tar.gz -C dist bitchord-shell scripts system",
      "ls -la dist/bitchord-shell-aarch64.tar.gz",
    ],
  },
};

origin({
  on: { pull_request: true, push: { branches: ["main"] } },
  jobs,
});