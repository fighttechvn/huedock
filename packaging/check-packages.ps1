<#
.SYNOPSIS
  Opens the finished MSIX of a brand and checks it, and that nothing in it names another brand.
#>
param([Parameter(Mandatory)][string]$Msix, [string]$Brand = "Huedock")
$ErrorActionPreference = "Stop"
. (Join-Path $PSScriptRoot "tools.ps1")
$root = Split-Path -Parent $PSScriptRoot
$b = Get-Brand $Brand
function Need([bool]$ok, [string]$what) { if (-not $ok) { throw "Failed: $what" }; Write-Host "ok  $what" }
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [IO.Compression.ZipFile]::OpenRead((Resolve-Path $Msix).Path)
function Read-Entry([string]$name) {
    $m = [IO.MemoryStream]::new(); $s = $zip.GetEntry($name).Open(); $s.CopyTo($m); $s.Dispose(); , $m.ToArray()
}
try {
    $names = $zip.Entries.FullName
    foreach ($f in "$($b.exe).exe", "resources.pri", "LICENSE.txt", "NOTICE.txt", "Assets/StoreLogo.png", "Assets/Square44x44Logo.targetsize-16_altform-unplated.png") {
        Need ($names -contains $f) "the package contains $f"
    }
    Need (-not ($names -like "*.pdb")) "no debug files"
    [xml]$m = [Text.Encoding]::UTF8.GetString((Read-Entry "AppxManifest.xml"))
    $exe = Read-Entry "$($b.exe).exe"
}
finally { $zip.Dispose() }
Need ($m.Package.Identity.Version -match '\.0$') "the version $($m.Package.Identity.Version) ends in 0"
Need (@($m.Package.Resources.Resource).Count -eq @(Get-Languages).Count) "it names all $(@(Get-Languages).Count) languages"
$caps = @($m.Package.Capabilities.ChildNodes | Where-Object { $_.NodeType -eq 'Element' } | ForEach-Object { $_.GetAttribute('Name') })
$want = "internetClient,globalMediaControl,runFullTrust,userNotificationListener,location,radios"
Need (($caps -join ",") -eq $want) "the capabilities are exactly $want"

$bytes = [Text.Encoding]::Latin1.GetString($exe)
$wide = { param($s) [Text.Encoding]::Latin1.GetString([Text.Encoding]::Unicode.GetBytes($s)) }
Need ($bytes.IndexOf('vcruntime140', [StringComparison]::OrdinalIgnoreCase) -lt 0) "it starts without the Visual C++ runtime"
Need ($bytes.Contains($b.name)) "the program is $($b.name)"
foreach ($other in Get-Brands | Where-Object { $_ -ne $Brand }) {
    $o = Get-Brand $other
    foreach ($word in @($o.name, $o.prefix, "$($o.exe).exe") | Select-Object -Unique) {
        Need (-not $bytes.Contains($word) -and -not $bytes.Contains((& $wide $word))) "nothing names $word"
    }
}
