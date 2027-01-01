$ErrorActionPreference = 'Stop'
$originalLocation = Get-Location

try {
    $root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
    Set-Location -LiteralPath $root

    $cargo = Get-Command cargo -CommandType Application -ErrorAction SilentlyContinue |
        Select-Object -First 1
    if (-not $cargo) {
        throw 'cargo_missing: cargo was not found in PATH.'
    }

    $json = & $cargo.Source metadata --format-version 1 --no-deps --locked --offline
    if ($LASTEXITCODE -ne 0) {
        throw "cargo_metadata: cargo metadata exited with code $LASTEXITCODE."
    }
    $metadata = ($json -join [Environment]::NewLine) | ConvertFrom-Json

    if ((Resolve-Path -LiteralPath $metadata.workspace_root).Path -ne $root) {
        throw 'workspace_root: Cargo resolved a different workspace root.'
    }
    $core = @($metadata.packages | Where-Object { $_.name -eq 'engine_core' })
    if ($core.Count -ne 1 -or $metadata.workspace_members -notcontains $core[0].id) {
        throw 'core_is_member: expected one engine_core workspace package.'
    }
    if ($core[0].edition -ne '2024') {
        throw 'edition: engine_core must use Rust Edition 2024.'
    }
    $libs = @($core[0].targets | Where-Object { $_.kind -contains 'lib' -and $_.name -eq 'engine_core' })
    if ($libs.Count -ne 1) {
        throw 'core_is_library: expected one engine_core library target.'
    }

    $coreManifest = (Resolve-Path -LiteralPath (Join-Path $root 'crates/engine_core/Cargo.toml')).Path
    if ((Resolve-Path -LiteralPath $core[0].manifest_path).Path -ne $coreManifest) {
        throw 'core_manifest: engine_core must use crates/engine_core/Cargo.toml.'
    }
    $coreSource = (Resolve-Path -LiteralPath (Join-Path $root 'crates/engine_core/src/lib.rs')).Path
    if ((Resolve-Path -LiteralPath $libs[0].src_path).Path -ne $coreSource) {
        throw 'core_source: engine_core must use crates/engine_core/src/lib.rs.'
    }

    $tree = & $cargo.Source tree --offline --locked -p engine_core --no-default-features -e normal --prefix none --format '{p}'
    if ($LASTEXITCODE -ne 0) {
        throw "cargo_tree: cargo tree exited with code $LASTEXITCODE."
    }
    $packageNames = $tree | ForEach-Object { ($_.Trim() -split '\s+', 2)[0] }
    if ($packageNames -notcontains 'engine_core') {
        throw 'core_tree: cargo tree did not list engine_core.'
    }
    $forbidden = @($packageNames | Where-Object { $_ -in 'wgpu', 'winit', 'egui', 'rmcp' })
    if ($forbidden.Count -gt 0) {
        throw "core_boundary: prohibited dependencies: $($forbidden -join ', ')."
    }

    Write-Output 'PASS check-workspace'
    exit 0
} catch {
    [Console]::Error.WriteLine("FAIL check-workspace: $($_.Exception.Message)")
    exit 1
} finally {
    Set-Location -LiteralPath $originalLocation.Path
}
