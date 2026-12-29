import { origin, type JobSpec } from "@origin/ci";

const buildInputs = [
  "Cargo.toml",
  "Cargo.lock",
  "Cross.toml",
  "src/**",
  "shaders/**",
  "assets/**",
  "scripts/**",
  "system/**",
  "origin.ci.ts",
];

const jobs: Record<string, JobSpec> = {
  "build-aarch64": {
    name: "Build phone tarball (aarch64)",
    inputs: buildInputs,
    timeout: "45m",
    image: "rust:1.83-bookworm",
    egress: {
      allow: [
        "static.crates.io",
        "index.crates.io",
        "crates.io",
        "deb.debian.org",
        "security.debian.org",
        "registry-1.docker.io",
        "auth.docker.io",
        "production.cloudflare.docker.com",
        "ghcr.io",
      ],
    },
    outputs: { dist: ["dist/bitchord-shell-aarch64.tar.gz"] },
    steps: [
      "dpkg --add-architecture arm64",
      "apt-get update",
      "DEBIAN_FRONTEND=noninteractive apt-get install -y gcc-aarch64-linux-gnu pkg-config libsdl2-dev:arm64 libgles-dev:arm64",
      "rustup target add aarch64-unknown-linux-gnu",
      'export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc',
      'export PKG_CONFIG_ALLOW_CROSS=1',
      'export PKG_CONFIG_PATH=/usr/lib/aarch64-linux-gnu/pkgconfig',
      "cargo build --release --target aarch64-unknown-linux-gnu --locked",
      "mkdir -p dist",
      "strip target/aarch64-unknown-linux-gnu/release/bitchord-shell || true",
      "chmod +x scripts/package-aarch64-dist.sh",
      "./scripts/package-aarch64-dist.sh target/aarch64-unknown-linux-gnu/release/bitchord-shell",
      "ls -la dist/bitchord-shell-aarch64.tar.gz",
    ],
  },
};

origin({
  on: { pull_request: true, push: { branches: ["main"] } },
  jobs,
});