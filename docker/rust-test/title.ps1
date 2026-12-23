param(
    [string]$VulkanRoot = "$PSScriptRoot/../../../PS5_Vulkan",
    [string]$OutputDir = 'C:\Dev\output\native',
    [string]$VulkanRevision = 'd54c747af2c644f237fed101b12f8bd3f2aa27c3'
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/../..").Path
$revision = git -C $root rev-parse HEAD
if ($LASTEXITCODE) { throw 'Missing SDK revision' }
$work = Join-Path $root ("artifacts/rust/title-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path "$work/context" | Out-Null
git -C $VulkanRoot -c core.autocrlf=false archive --output="$work/context/native.tar" --format=tar $VulkanRevision tooling/native tools/rebuild-libc.sh tools/setup-native-dependencies.sh runtime/libc.prx.sha256
if ($LASTEXITCODE) { throw 'Missing native tools in PS5_Vulkan' }
git -C $root -c core.autocrlf=false archive --output="$work/context/sdk.tar" --format=tar $revision
if ($LASTEXITCODE) { throw 'SDK archive failed' }
docker compose --project-directory $root -f "$root/compose.yaml" build rust
if ($LASTEXITCODE) { throw 'Rust image failed' }
docker build --file "$PSScriptRoot/Title.Dockerfile" --build-arg "REVISION=$revision" --output "type=local,dest=$work/dist" "$work/context"
if ($LASTEXITCODE) { throw 'Native build failed' }
$titles = 'PPSA99516','PPSA99518'
foreach ($id in $titles) {
    $app = "$work/dist/$id"
    $param = Get-Content -Raw "$app/sce_sys/param.json" | ConvertFrom-Json
    if ($param.titleId -ne $id) { throw "Unexpected title ID in $id" }
    $hashes = Get-Content "$work/dist/$id.sha256"
    foreach ($name in 'eboot.bin','sce_sys/param.json','sce_sys/icon0.png','sce_module/libc.prx') {
        $hash = (Get-FileHash -LiteralPath "$app/$name").Hash
        if ($hashes -notcontains "$hash  $name") { throw "Checksum mismatch for $id/$name" }
    }
}
$dest = Join-Path $OutputDir $revision
if (Test-Path -LiteralPath $dest) { throw "Output exists. Verified rebuild in $work/dist" }
New-Item -ItemType Directory -Path $dest -Force | Out-Null
foreach ($id in $titles) {
    Copy-Item -LiteralPath "$work/dist/$id" -Destination $dest -Recurse
    Copy-Item -LiteralPath "$work/dist/$id.sha256","$work/dist/$id.imports.txt" -Destination $dest
    Write-Host "Title $dest/$id"
}
