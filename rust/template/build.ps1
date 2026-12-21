param(
    [Parameter(Mandatory)][string]$SdkRoot,
    [switch]$Alloc,
    [string]$OutputDir = (Join-Path $PSScriptRoot 'output')
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath $SdkRoot).Path
$revision = git -C $root rev-parse HEAD
if ($LASTEXITCODE) { throw 'SDK revision unavailable' }
docker compose --project-directory $root -f "$root/compose.yaml" build rust
if ($LASTEXITCODE) { throw 'Docker build failed' }
$archive = [IO.Path]::GetTempFileName()
$mode = if ($Alloc) { 'alloc' } else { 'stack' }
$id = $null
try {
    git -C $root -c core.autocrlf=false archive --format=tar --output="$archive" $revision
    if ($LASTEXITCODE) { throw 'SDK archive failed' }
    $id = docker create ps5-rust-test:local bash /tools/project.sh $revision /tmp $mode
    if ($LASTEXITCODE) { throw 'Container creation failed' }
    docker cp $archive "${id}:/tmp/sdk.tar"
    if ($LASTEXITCODE) { throw 'SDK copy failed' }
    foreach ($item in 'Cargo.toml','Cargo.lock','src') {
        docker cp (Join-Path $PSScriptRoot $item) "${id}:/tmp/"
        if ($LASTEXITCODE) { throw "Cannot copy $item" }
    }
    docker start -a $id
    if ($LASTEXITCODE) { throw 'Project build failed' }
    $dest = [IO.Directory]::CreateDirectory($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDir))
    docker cp "${id}:/tmp/app.elf" (Join-Path $dest.FullName 'app.elf')
    if ($LASTEXITCODE) { throw 'ELF copy failed' }
} finally {
    if ($id) { docker rm -f $id | Out-Null }
    Remove-Item -LiteralPath $archive
}
