set windows-shell := ["pwsh.exe", "-NoLogo", "-NoProfile", "-Command"]

# List available recipes
[private]
default:
    @just --list

# Install the primary variant (colemakp-capslock-unmapped) from local build
[group('install')]
install:
    pwsh -NoLogo -NoProfile -File scripts/install.ps1 -Variant colemakp-capslock-unmapped

# Install the primary variant and opt in to replacing LayerDriver KOR (global Win+* hotkeys + password fields)
[group('install')]
install-with-base-layout:
    pwsh -NoLogo -NoProfile -File scripts/install.ps1 -Variant colemakp-capslock-unmapped -InstallBaseLayout

# Download and install the primary variant from GitHub Releases (no build)
[group('install')]
install-remote-bin *args:
    pwsh -NoLogo -NoProfile -File scripts/install-release.ps1 -Variant colemakp-capslock-unmapped {{args}}

# Download and install the primary variant with optional LayerDriver KOR base layout replacement
[group('install')]
install-remote-with-base-layout *args:
    pwsh -NoLogo -NoProfile -File scripts/install-release.ps1 -Variant colemakp-capslock-unmapped -InstallBaseLayout {{args}}

# Download and install colemakp_capslock_unmapped.dll from GitHub Releases
[group('install')]
install-remote-colemakp_capslock_unmapped *args:
    pwsh -NoLogo -NoProfile -File scripts/install-release.ps1 -Variant colemakp-capslock-unmapped {{args}}

# Download and install colemak_capslock_unmapped.dll from GitHub Releases
[group('install')]
install-remote-colemak_capslock_unmapped *args:
    pwsh -NoLogo -NoProfile -File scripts/install-release.ps1 -Variant colemak-capslock-unmapped {{args}}

# Download and install colemakp_capslock_to_backspace.dll from GitHub Releases
[group('install')]
install-remote-colemakp_capslock_to_backspace *args:
    pwsh -NoLogo -NoProfile -File scripts/install-release.ps1 -Variant colemakp-capslock-to-backspace {{args}}

# Download and install colemak_capslock_to_backspace.dll from GitHub Releases
[group('install')]
install-remote-colemak_capslock_to_backspace *args:
    pwsh -NoLogo -NoProfile -File scripts/install-release.ps1 -Variant colemak-capslock-to-backspace {{args}}

# Uninstall the primary variant (colemakp-capslock-unmapped)
[group('install')]
uninstall:
    pwsh -NoLogo -NoProfile -File scripts/uninstall.ps1 -Variant colemakp-capslock-unmapped

# Uninstall all four Colemak Hangul Win variants
[group('install')]
uninstall-all:
    pwsh -NoLogo -NoProfile -File scripts/uninstall.ps1 -All

# Remove all other Windows input methods and keep only Colemak Hangul Win
[group('install')]
ime-prune:
    pwsh -NoLogo -NoProfile -File scripts/ime-prune.ps1

# Install ime-prune helper script to ~/.local/bin and User PATH
[group('install')]
install-ime-prune:
    pwsh -NoLogo -NoProfile -File scripts/ime-prune.ps1 -InstallToPath

# Install colemakp_capslock_unmapped.dll (Colemakp Hangul)
[group('install')]
install-colemakp_capslock_unmapped:
    pwsh -NoLogo -NoProfile -File scripts/install.ps1 -Variant colemakp-capslock-unmapped

# Install colemak_capslock_unmapped.dll (Colemak Hangul)
[group('install')]
install-colemak_capslock_unmapped:
    pwsh -NoLogo -NoProfile -File scripts/install.ps1 -Variant colemak-capslock-unmapped

# Install colemakp_capslock_to_backspace.dll (Colemakp Hangul, Caps->Bksp)
[group('install')]
install-colemakp_capslock_to_backspace:
    pwsh -NoLogo -NoProfile -File scripts/install.ps1 -Variant colemakp-capslock-to-backspace

# Install colemak_capslock_to_backspace.dll (Colemak Hangul, Caps->Bksp)
[group('install')]
install-colemak_capslock_to_backspace:
    pwsh -NoLogo -NoProfile -File scripts/install.ps1 -Variant colemak-capslock-to-backspace

# Uninstall colemakp_capslock_unmapped.dll
[group('install')]
uninstall-colemakp_capslock_unmapped:
    pwsh -NoLogo -NoProfile -File scripts/uninstall.ps1 -Variant colemakp-capslock-unmapped

# Uninstall colemak_capslock_unmapped.dll
[group('install')]
uninstall-colemak_capslock_unmapped:
    pwsh -NoLogo -NoProfile -File scripts/uninstall.ps1 -Variant colemak-capslock-unmapped

# Uninstall colemakp_capslock_to_backspace.dll
[group('install')]
uninstall-colemakp_capslock_to_backspace:
    pwsh -NoLogo -NoProfile -File scripts/uninstall.ps1 -Variant colemakp-capslock-to-backspace

# Uninstall colemak_capslock_to_backspace.dll
[group('install')]
uninstall-colemak_capslock_to_backspace:
    pwsh -NoLogo -NoProfile -File scripts/uninstall.ps1 -Variant colemak-capslock-to-backspace

# Run workspace tests and clippy lints
[group('dev')]
check:
    cargo test --workspace
    cargo clippy --workspace --all-targets -- -D warnings

# Run workspace unit tests
[group('dev')]
test:
    cargo test --workspace

# Run clippy lints with warnings denied
[group('dev')]
lint:
    cargo clippy --workspace --all-targets -- -D warnings

# Format all Rust crates
[group('dev')]
fmt:
    cargo fmt --all

# Build debug artifacts for all crates and variant DLLs
[group('dev')]
build:
    cargo build --workspace

# Build release artifacts for all crates and variant DLLs
[group('dev')]
build-release:
    cargo build --workspace --release

# Simulate Korean + Right Alt + colemakp typing in the terminal
[group('dev')]
simulate:
    cargo run -q -p colemak-hangul-win-cli -- simulate --profile colemakp --mode ko KeyG KeyK KeyS KeyR KeyM KeyF AltRight Digit1 BracketLeft KeyE KeyK

# Print the colemakp 47-key mapping table
[group('dev')]
keymap:
    cargo run -q -p colemak-hangul-win-cli -- keymap --profile colemakp

# Regenerate light and dark README demo GIFs from spec/colemakp.json and the CLI simulator
[group('dev')]
demo-gif:
    node scripts/generate-demo-gif.mjs

# Remove Cargo build artifacts
[group('dev')]
clean:
    cargo clean

# Validate, tag vX.Y.Z, and push to trigger GitHub Actions release
[group('release')]
gh-release *args:
    pwsh -NoLogo -NoProfile -File scripts/release.ps1 {{args}}

# Build locally and publish GitHub Release directly via gh CLI
[group('release')]
gh-release-local *args:
    pwsh -NoLogo -NoProfile -File scripts/release.ps1 -Local {{args}}

# Preview next GitHub Release version, tag, and assets without pushing
[group('release')]
gh-release-dry-run *args:
    pwsh -NoLogo -NoProfile -File scripts/release.ps1 -DryRun {{args}}
