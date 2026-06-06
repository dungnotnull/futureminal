# Futureminal Dev Setup Script (PowerShell)

Write-Host "Setting up Futureminal dev environment..."

# Rust
if (!(Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "Rust/Cargo not found. Install from https://rustup.rs"
    exit 1
}

# Install cargo tools
$tools = @("cargo-watch", "cargo-nextest", "cargo-deny", "cargo-audit")
foreach ($tool in $tools) {
    cargo install $tool 2>$null
}

# Node
if (!(Get-Command node -ErrorAction SilentlyContinue)) {
    Write-Error "Node.js not found. Install Node >= 20"
    exit 1
}

# pnpm
if (!(Get-Command pnpm -ErrorAction SilentlyContinue)) {
    npm install -g pnpm
}

Write-Host "Dev environment ready."
Write-Host "Build: cargo build --workspace"
Write-Host "Test:  cargo nextest run"
