param([string]$OutputDir)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/../..").Path
if (!$OutputDir) {
    if ($env:OS -eq 'Windows_NT') { $OutputDir = 'C:\Dev\output\rust-samples' }
    else { $OutputDir = Join-Path $root 'artifacts/rust/samples' }
}
$revision = git -C $root rev-parse HEAD
if ($LASTEXITCODE) { throw 'git rev-parse failed' }
docker compose --project-directory $root -f "$root/compose.yaml" build rust
if ($LASTEXITCODE) { throw 'Docker build failed' }
$archive = Join-Path ([IO.Path]::GetTempPath()) ("sdk-" + [guid]::NewGuid() + ".tar")
$id = $null
try {
    git -C $root -c core.autocrlf=false archive --format=tar --output="$archive" $revision
    if ($LASTEXITCODE) { throw 'git archive failed' }
    $id = docker create ps5-rust-test:local bash /tools/samples.sh $revision
    if ($LASTEXITCODE) { throw 'docker create failed' }
    docker cp $archive "${id}:/tmp/sdk.tar"
    if ($LASTEXITCODE) { throw 'SDK copy failed' }
    docker start -a $id
    if ($LASTEXITCODE) { throw 'Sample tests or build failed' }
    New-Item -ItemType Directory -Path $OutputDir -Force | Out-Null
    docker cp "${id}:/out/." $OutputDir
    if ($LASTEXITCODE) { throw 'Artifact copy failed' }
    foreach ($line in Get-Content -LiteralPath (Join-Path $OutputDir 'SHA256SUMS')) {
        if ($line -notmatch '^([a-f0-9]{64})  ([a-zA-Z0-9_]+\.(elf|so))$') { throw 'Invalid checksum file' }
        $file = Join-Path $OutputDir $Matches[2]
        if ((Get-FileHash -LiteralPath $file).Hash -ne $Matches[1]) { throw "Checksum mismatch for $file" }
    }
    Write-Host "Rust samples: $OutputDir"
} finally {
    if ($id) { docker rm -f $id | Out-Null }
    if (Test-Path -LiteralPath $archive) { Remove-Item -LiteralPath $archive }
}
