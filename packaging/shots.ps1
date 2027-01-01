<#
.SYNOPSIS
  Draws the interface into files, without touching the screen: every skin, the pictures for the Store, and some languages.
.DESCRIPTION
  Everything in them is made up by crates/shell/src/render.rs. What does not fit is listed in notes.txt.
  The pictures for the Store are 3840x2160, the largest it takes, of a screen of 1600x900.
#>
param([Parameter(Mandatory)][string]$Exe, [Parameter(Mandatory)][string]$Out, [string]$Walls = "")
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
if (-not $Walls) { $Walls = Join-Path $root "brands/wallpapers" }
$skins = [regex]::Matches((Get-Content "$root/crates/shapes/src/skin.rs" -Raw), 'skin\("(\w+)", "') | ForEach-Object { $_.Groups[1].Value }
New-Item -ItemType Directory -Force "$Out/skins", "$Out/store", "$Out/languages" | Out-Null
$notes = [Collections.Generic.List[string]]::new()

function Draw([string]$file, [string[]]$words) {
    $err = New-TemporaryFile
    $p = Start-Process $Exe -ArgumentList (@('--render', $words[0], "`"$file`"") + ($words | Select-Object -Skip 1)) -PassThru -NoNewWindow -RedirectStandardError $err
    if (-not $p.WaitForExit(60000)) { $p.Kill(); throw "Drawing $file takes too long" }
    $said = Get-Content $err -Raw; Remove-Item $err
    if (-not (Test-Path $file)) { throw "No picture $file ($($words -join ' ')): $said" }
    if ($said -match "no such setting|unknown view") { throw "$(Split-Path -Leaf $file): $($said.Trim())" }
    if ($said) { $notes.Add("$(Split-Path -Leaf $file): $($said.Trim())") }
}

foreach ($s in $skins) {
    foreach ($mode in 'dark', 'light') {
        $more = if ($mode -eq 'light') { @('light') } else { @() }
        Draw "$Out/skins/$s-$mode.png" (@('bar', 'open=home', "set=look.skin=$s", "wall=`"$Walls/$s-$mode.png`"") + $more)
    }
}
# name, view, skin, mode
$store = @(
    @('1-home', 'home', 'lilac', 'dark'), @('2-start', 'start', 'orchard', 'light'), @('3-search', 'search', 'royal', 'dark'),
    @('4-skins', 'settings-look', 'harbor', 'light'), @('5-quick', 'quick', 'mint', 'dark'), @('6-calendar', 'calendar', 'peach', 'light'),
    @('7-weather', 'weather', 'frost', 'light'), @('8-switcher', 'switcher', 'cab', 'dark'))
foreach ($x in $store) {
    $more = if ($x[3] -eq 'light') { @('light') } else { @() }
    Draw "$Out/store/$($x[0]).png" (@('bar', 'whole', 'screen=1600x900', 'scale=2.4', "open=$($x[1])", "set=look.skin=$($x[2])", "wall=`"$Walls/$($x[2])-$($x[3]).png`"") + $more)
}
foreach ($l in 'vi', 'de', 'ja', 'ar', 'hi') { Draw "$Out/languages/$l.png" @('settings-look', $l, 'set=look.skin=sage') }
foreach ($m in 'light', 'dark') { Draw "$Out/languages/contrast-$m.png" (@('settings-look', 'contrast', 'set=look.skin=sage') + $(if ($m -eq 'light') { @('light') } else { @() })) }
$notes | Set-Content "$Out/notes.txt" -Encoding utf8
Write-Host "$($skins.Count * 2 + $store.Count + 7) pictures, $($notes.Count) notes"
$notes | ForEach-Object { Write-Host "  $_" }
