param([string]$OutputDir, [switch]$Quick, [ValidateRange(1, 500)][int]$Runs = 10,
      [ValidateSet('Detailed','Grouped','Silent')][string]$Mode = 'Detailed')

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/../..").Path
if (!$OutputDir) {
    if ($env:OS -eq 'Windows_NT') { $OutputDir = 'C:\Dev\output' }
    else { $OutputDir = Join-Path $root 'artifacts/rust/output' }
}
$revision = git -C $root rev-parse HEAD
if ($LASTEXITCODE) { throw 'git rev-parse failed' }
docker compose --project-directory $root -f "$root/compose.yaml" build rust
if ($LASTEXITCODE) { throw 'docker compose build failed' }
$out = Join-Path "$root/artifacts/rust" ([guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $out -Force | Out-Null
$archive = Join-Path $out 'sdk.tar'
git -C $root -c core.autocrlf=false archive --format=tar --output="$archive" $revision
if ($LASTEXITCODE) { throw 'git archive failed' }
$quickFlag = [int]$Quick.IsPresent
$presentation = @{ Detailed = 0; Grouped = 1; Silent = 2 }[$Mode]
$id = docker create ps5-rust-test:local bash /tools/build.sh $revision $quickFlag $Runs $presentation
if ($LASTEXITCODE) { throw 'docker create failed' }
try {
    docker cp $archive "${id}:/tmp/sdk.tar"
    if ($LASTEXITCODE) { throw 'docker cp failed' }
    docker start -a $id
    if ($LASTEXITCODE) { throw 'Docker test failed' }
    docker cp "${id}:/out/." $out
    if ($LASTEXITCODE) { throw 'Artifact copy failed' }
    $elfs = @(Get-ChildItem -LiteralPath $out -Filter '*.elf' -File)
    if ($elfs.Count -ne 1 -or $elfs[0].Name -ne 'suite.elf') { throw 'Expected only suite.elf' }
    $checksums = Get-Content -LiteralPath (Join-Path $out 'SHA256SUMS')
    foreach ($name in 'suite.elf','rust-api.tar.gz','rust-samples.tar.gz') {
        $hash = (Get-FileHash -LiteralPath (Join-Path $out $name) -Algorithm SHA256).Hash
        if ($checksums -notcontains "$hash  $name") {
            throw "Checksum mismatch for $name"
        }
    }
    [IO.Directory]::CreateDirectory($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDir)) | Out-Null
    foreach ($elf in $elfs) {
        Copy-Item -LiteralPath $elf.FullName -Destination $OutputDir
    }
    Write-Host "ELF: $OutputDir"
    Write-Host "Build archive: $out"
    Get-Content -LiteralPath (Join-Path $out 'stability.txt')
} finally {
    docker rm -f $id | Out-Null
    Remove-Item -LiteralPath $archive
}
