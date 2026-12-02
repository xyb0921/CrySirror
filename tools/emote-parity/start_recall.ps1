# Launch the installed game's live recall controller from a local review checkpoint.
[CmdletBinding()]
param(
    [Parameter(Mandatory)] [string] $Player,
    [Parameter(Mandatory)] [string] $Game,
    [Parameter(Mandatory)] [string] $DataDir,
    [ValidateRange(1, 8)] [int] $Scene = 4,
    [ValidateRange(0, 2147483647)] [int] $Message = 0,
    [switch] $PrepareOnly
)
$ErrorActionPreference = 'Stop'
$exe = (Get-Item -LiteralPath $Player).FullName
$source = (Get-Item -LiteralPath $Game).FullName
$state = [IO.Path]::GetFullPath($DataDir, $PWD.ProviderPath)
$cache = Join-Path $state 'silky/local-installed/cache'
$marker = Join-Path $cache 'kimaten-local-review.json'
if ((Test-Path -LiteralPath $state) -and !(Test-Path -LiteralPath $marker -PathType Leaf) -and
    (Get-ChildItem -LiteralPath $state -Force | Select-Object -First 1)) {
    throw "Choose a new or previously initialized review data directory: $state"
}
[IO.Directory]::CreateDirectory($cache) | Out-Null
$request = [ordered]@{ scene = $Scene; message = $Message } | ConvertTo-Json -Compress
# Atomically replace only this tool's checkpoint when reusing a review directory.
$temp = Join-Path $cache ([Guid]::NewGuid().ToString('N') + '.tmp')
[IO.File]::WriteAllText($temp, $request)
[IO.File]::Move($temp, $marker, $true)
if (!$PrepareOnly) {
    & $exe play $source --data-dir $state
    exit $LASTEXITCODE
}
