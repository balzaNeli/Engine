[CmdletBinding(PositionalBinding = $false)]
param([switch]$Candidate)

$ErrorActionPreference = 'Stop'
$originalLocation = Get-Location
$checkout = $null
$ownsCheckout = $false
$exitCode = 1

function Invoke-CheckoutVerifier {
    param([string]$Verifier)

    $start = New-Object System.Diagnostics.ProcessStartInfo
    $start.FileName = (Get-Command powershell.exe -CommandType Application | Select-Object -First 1).Source
    $start.Arguments = "-NoProfile -NonInteractive -File `"$Verifier`""
    $start.WorkingDirectory = $tempRoot
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardOutput = $true
    $start.RedirectStandardError = $true

    $process = [Diagnostics.Process]::Start($start)
    try {
        $stdout = $process.StandardOutput.ReadToEndAsync()
        $stderr = $process.StandardError.ReadToEndAsync()
        $process.WaitForExit()
        return [pscustomobject]@{
            ExitCode = $process.ExitCode
            Stdout = $stdout.GetAwaiter().GetResult().TrimEnd("`r", "`n") -split '\r?\n'
            Stderr = $stderr.GetAwaiter().GetResult().TrimEnd("`r", "`n") -split '\r?\n'
        }
    } finally {
        $process.Dispose()
    }
}

try {
    $root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
    Set-Location -LiteralPath $root
    $revision = & git rev-parse --verify HEAD
    if ($LASTEXITCODE -ne 0) {
        throw 'git_head: could not resolve HEAD.'
    }

    $tempRoot = (Resolve-Path -LiteralPath ([IO.Path]::GetTempPath())).Path
    $name = "engine m0 $([Guid]::NewGuid())"
    $checkout = [IO.Path]::GetFullPath((Join-Path $tempRoot $name))
    if ($checkout -eq $root -or
        [IO.Path]::GetDirectoryName($checkout).TrimEnd('\', '/') -ne $tempRoot.TrimEnd('\', '/')) {
        throw 'clone_destination: expected a distinct child of the temporary directory.'
    }
    New-Item -ItemType Directory -Path $checkout | Out-Null
    $ownsCheckout = $true

    & git clone --local --no-hardlinks --no-checkout -- $root $checkout
    if ($LASTEXITCODE -ne 0) {
        throw 'git_clone: could not clone the local repository.'
    }
    & git -C $checkout checkout --detach $revision
    if ($LASTEXITCODE -ne 0) {
        throw 'git_checkout: could not check out the captured HEAD.'
    }
    $cloneRoot = & git -C $checkout rev-parse --show-toplevel
    if ($LASTEXITCODE -ne 0) {
        throw 'git_clone_root: could not resolve the clone root.'
    }
    if ((Resolve-Path -LiteralPath $cloneRoot).Path -ne $checkout) {
        throw 'clone_root: Git resolved a different checkout root.'
    }
    Write-Output "PASS checkout $revision"

    $verifier = Join-Path $checkout 'scripts/verify.ps1'
    if ($Candidate) {
        $source = Join-Path $root 'scripts/verify.ps1'
        if (-not (Test-Path -LiteralPath $source -PathType Leaf)) {
            throw 'candidate_missing: scripts/verify.ps1 is absent from the working tree.'
        }
        Copy-Item -LiteralPath $source -Destination $verifier
        & git -C $checkout add -- scripts/verify.ps1
        if ($LASTEXITCODE -ne 0) {
            throw 'candidate_index: could not stage the candidate in the clone.'
        }
        $baselineTree = & git -C $checkout write-tree
        if ($LASTEXITCODE -ne 0) {
            throw 'candidate_index: could not record the candidate index tree.'
        }
    }
    if (-not (Test-Path -LiteralPath $verifier -PathType Leaf)) {
        throw 'verifier_missing: scripts/verify.ps1 is absent from the captured HEAD.'
    }

    $clean = Invoke-CheckoutVerifier -Verifier $verifier
    if ($clean.ExitCode -ne 0) {
        throw "clean_checkout: exit $($clean.ExitCode).`n$($clean.Stdout -join "`n")`n$($clean.Stderr -join "`n")"
    }
    $expected = @('START workspace', 'START fmt', 'START check', 'START clippy', 'START test',
        'START release', 'START duplicates', 'PASS verify')
    $cleanEvents = @($clean.Stdout | ForEach-Object { (ConvertFrom-Json -InputObject $_).message })
    if (($cleanEvents -join ',') -cne ($expected -join ',')) {
        throw "clean_events: unexpected event sequence: $($cleanEvents -join ', ')."
    }

    if ($Candidate) {
        & git -C $checkout diff --cached --exit-code $baselineTree --
        if ($LASTEXITCODE -ne 0) {
            throw 'tracked_files_changed: candidate index differs from its baseline tree or git diff failed.'
        }
        & git -C $checkout diff --exit-code --
        if ($LASTEXITCODE -ne 0) {
            throw 'tracked_files_changed: candidate checkout differs from its index or git diff failed.'
        }
    } else {
        $trackedChanges = & git -C $checkout status --porcelain --untracked-files=no
        if ($LASTEXITCODE -ne 0) {
            throw 'git_status: could not inspect the checkout.'
        }
        if ($trackedChanges) {
            throw "tracked_files_changed: $($trackedChanges -join ', ')."
        }
    }
    Write-Output "PASS clean_checkout exit=$($clean.ExitCode)"

    $probeDir = $checkout
    foreach ($part in @('crates', 'engine_core', 'src', 'bin')) {
        $probeDir = Join-Path $probeDir $part
        if (Test-Path -LiteralPath $probeDir) {
            $item = Get-Item -LiteralPath $probeDir -Force
            if (-not $item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
                throw 'format_probe_path: expected a normal directory inside the clone.'
            }
        }
    }
    $probe = [IO.Path]::GetFullPath((Join-Path $probeDir 'm0_format_probe.rs'))
    $clonePrefix = $checkout + [IO.Path]::DirectorySeparatorChar
    if (-not $probe.StartsWith($clonePrefix, [StringComparison]::OrdinalIgnoreCase) -or
        (Test-Path -LiteralPath $probe)) {
        throw 'format_probe_path: expected an unused path inside the clone.'
    }
    if (-not (Test-Path -LiteralPath $probeDir -PathType Container)) {
        New-Item -ItemType Directory -Path $probeDir | Out-Null
    }
    New-Item -ItemType File -Path $probe -Value 'fn main(){let _value=1;}' | Out-Null

    $bad = Invoke-CheckoutVerifier -Verifier $verifier
    $badEvents = @($bad.Stdout | ForEach-Object { (ConvertFrom-Json -InputObject $_).message })
    $badFailures = @($bad.Stderr | Where-Object { $_ -match '^\{' } | ForEach-Object { ConvertFrom-Json -InputObject $_ })
    if ($bad.ExitCode -ne 1 -or $badFailures.Count -ne 1 -or $badFailures[0].message -cne 'FAIL fmt' -or
        $badFailures[0].stage -cne 'fmt' -or $badFailures[0].exit_code -ne 1 -or
        ($bad.Stderr -join "`n") -notmatch 'm0_format_probe\.rs') {
        throw "format_failure_not_propagated: exit $($bad.ExitCode).`n$($bad.Stdout -join "`n")`n$($bad.Stderr -join "`n")"
    }
    if (($badEvents -join ',') -cne 'START workspace,START fmt') {
        throw "continued_after_failure: $($badEvents -join ', ')."
    }
    Write-Output "PASS format_failure exit=$($bad.ExitCode) $($badFailures[0].message)"
    $exitCode = 0
} catch {
    [Console]::Error.WriteLine("FAIL test-verify: $($_.Exception.Message)")
} finally {
    Set-Location -LiteralPath $originalLocation.Path
    if ($ownsCheckout) {
        try {
            $directory = Get-Item -LiteralPath $checkout -Force
            if ($directory.FullName -ne $checkout -or $directory.Name -ne $name -or
                $directory.Parent.FullName -ne [IO.Path]::GetDirectoryName($checkout) -or -not $directory.PSIsContainer -or
                ($directory.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
                throw 'cleanup_path: temporary checkout identity changed.'
            }
            Remove-Item -LiteralPath $checkout -Recurse -Force
        } catch {
            [Console]::Error.WriteLine("FAIL cleanup: temporary checkout remains at $checkout. $($_.Exception.Message)")
            $exitCode = 1
        }
    }
}
exit $exitCode
