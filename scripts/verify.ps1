[CmdletBinding(PositionalBinding = $false)]
param()

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$originalLocation = Get-Location
$originalOffline = $env:CARGO_NET_OFFLINE
$stage = 'verify'
$nativeExitCode = $null

try {
    $root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
    Set-Location -LiteralPath $root
    $env:CARGO_NET_OFFLINE = 'true'

    $steps = @(
        @{ Stage = 'workspace'; Program = 'powershell.exe'; Arguments = @('-NoProfile', '-NonInteractive', '-File', (Join-Path $root 'scripts/check-workspace.ps1')) }
        @{ Stage = 'fmt'; Program = 'cargo'; Arguments = @('fmt', '--all', '--', '--check') }
        @{ Stage = 'check'; Program = 'cargo'; Arguments = @('check', '--workspace', '--locked') }
        @{ Stage = 'clippy'; Program = 'cargo'; Arguments = @('clippy', '--workspace', '--all-targets', '--locked', '--', '-D', 'warnings') }
        @{ Stage = 'test'; Program = 'cargo'; Arguments = @('test', '--workspace', '--locked') }
        @{ Stage = 'release'; Program = 'cargo'; Arguments = @('build', '--workspace', '--release', '--locked') }
        @{ Stage = 'duplicates'; Program = 'cargo'; Arguments = @('tree', '--workspace', '--duplicates', '--locked') }
    )
    foreach ($step in $steps) {
        $stage = $step.Stage
        $nativeExitCode = $null
        [ordered]@{ event = 'start'; stage = $stage; message = "START $stage" } | ConvertTo-Json -Compress

        $program = Get-Command $step.Program -CommandType Application | Select-Object -First 1
        $arguments = $step.Arguments
        # Keep stdout parseable while forwarding native diagnostics from both child streams.
        & $program.Source @arguments | ForEach-Object { [Console]::Error.WriteLine($_) }
        $nativeExitCode = $LASTEXITCODE
        if ($nativeExitCode -ne 0) {
            throw "$($step.Program) exited with code $nativeExitCode."
        }
    }

    [ordered]@{ event = 'pass'; stage = 'verify'; message = 'PASS verify' } | ConvertTo-Json -Compress
    exit 0
} catch {
    $failure = [ordered]@{
        event = 'fail'
        stage = $stage
        message = "FAIL $stage"
        exit_code = $nativeExitCode
        detail = $_.Exception.Message
    } | ConvertTo-Json -Compress
    [Console]::Error.WriteLine($failure)
    exit 1
} finally {
    $env:CARGO_NET_OFFLINE = $originalOffline
    Set-Location -LiteralPath $originalLocation.Path
}
