<#
.SYNOPSIS
  Builds a brand and its Microsoft Store package. The package is not signed: the Store signs it.
.DESCRIPTION
  -Brand is a folder in brands/; the result lands in publish/<Brand>/msix.
  The identity is the brand's own (store_* in brand.toml) unless given. The last part of -Version must be 0, the Store keeps it for itself.
.EXAMPLE
  ./packaging/build-msix.ps1 -Version 1.0.1.0
#>
param(
    [string]$Brand = "Huedock",
    [string]$Identity = "",
    [string]$Publisher = "",
    [string]$PublisherName = "",
    [string]$DisplayName = "",
    [ValidatePattern('^[1-9]\d*\.\d+\.\d+\.0$')][string]$Version = "1.0.0.0"
)
$ErrorActionPreference = "Stop"
. (Join-Path $PSScriptRoot "tools.ps1")
$root = Split-Path -Parent $PSScriptRoot
$b = Get-Brand $Brand
function First { foreach ($a in $args) { if ($a) { return $a } } }
# Before the name is reserved the package is only good for looking at.
$Identity = First $Identity $b.store_identity "NotReserved.$($b.prefix)"
$Publisher = First $Publisher $b.store_publisher "CN=NotReserved"
$PublisherName = First $PublisherName $b.store_publisher_name $b.company
$DisplayName = First $DisplayName $b.store_name $b.name

$out = Join-Path $root "publish/$Brand/msix"
$layout = Join-Path $out "layout"
if (Test-Path $out) { Remove-Item -Recurse -Force $out }
New-Item -ItemType Directory -Force "$layout/Assets" | Out-Null

[xml](Get-Content (Join-Path $PSScriptRoot "Package.appxmanifest") -Raw -Encoding utf8) | Out-Null # before the long build

$env:BRAND = $Brand
Push-Location $root
try { cargo build --release --locked -p smooth-shell; if ($LASTEXITCODE) { throw "cargo build failed" } }
finally { Pop-Location; Remove-Item Env:BRAND }
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root "target" }
Copy-Item "$target/release/dock.exe" "$layout/$($b.exe).exe"
Copy-Item "$root/brands/$Brand/Package/*" "$layout/Assets"
Copy-Item "$root/LICENSE" "$layout/LICENSE.txt"
Copy-Item "$root/NOTICE.md" "$layout/NOTICE.txt"

function Escape([string]$s) { [System.Security.SecurityElement]::Escape($s) }
$manifest = Get-Content (Join-Path $PSScriptRoot "Package.appxmanifest") -Raw -Encoding utf8
$languages = (Get-Languages | ForEach-Object { "    <Resource Language=`"$_`" />" }) -join "`n"
$manifest = $manifest.Replace('$LANGUAGES$', $languages).Replace('$IDENTITY$', (Escape $Identity)).Replace('$PUBLISHER$', (Escape $Publisher)).
    Replace('$PUBLISHER_NAME$', (Escape $PublisherName)).Replace('$DISPLAY_NAME$', (Escape $DisplayName)).Replace('$VERSION$', $Version).
    Replace('$EXE$', (Escape $b.exe)).Replace('$APP_NAME$', (Escape $b.name)).
    Replace('$DESCRIPTION$', (Escape "$($b.name): dock, Start menu and quick settings in many colours"))
if ($manifest -match '\$[A-Z_]+\$') { throw "The manifest still has $($Matches[0])" }
[xml]$manifest | Out-Null
[IO.File]::WriteAllText("$layout/AppxManifest.xml", $manifest, [Text.UTF8Encoding]::new($false))

# The index of the pictures. Without it Windows takes only those without a scale or a size in their name.
$config = Join-Path $out "priconfig.xml"
$makepri = Get-KitTool makepri.exe
& $makepri createconfig /cf $config /dq en-us /o | Out-Null
if ($LASTEXITCODE) { throw "makepri createconfig failed" }
[xml]$x = Get-Content $config
$packaging = $x.resources.SelectSingleNode('packaging') # one index for everything, not one for each scale
if ($packaging) { $x.resources.RemoveChild($packaging) | Out-Null }
$x.Save($config)
& $makepri new /pr $layout /cf $config /mn "$layout/AppxManifest.xml" /of "$layout/resources.pri" /o | Select-Object -Last 3
if ($LASTEXITCODE) { throw "makepri new failed" }

$msix = Join-Path $out "$($b.exe)-$Version.msix"
& (Get-KitTool makeappx.exe) pack /o /d $layout /p $msix | Select-Object -Last 3
if ($LASTEXITCODE) { throw "makeappx failed" }
Write-Host "Package: $msix"
