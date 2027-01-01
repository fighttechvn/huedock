<#
.SYNOPSIS
  Draws the interface into files, without touching the screen: every skin, the pictures for the Store, and some languages.
.DESCRIPTION
  Which pictures the Store gets, and in which skin, is in brands/<Brand>/store/pictures.txt.
  Everything in them is made up by crates/shell/src/render.rs. What does not fit is listed in notes.txt.
  The pictures for the Store are 3840x2160, the largest it takes, of a screen of 1600x900.
#>
param([Parameter(Mandatory)][string]$Brand, [Parameter(Mandatory)][string]$Exe, [Parameter(Mandatory)][string]$Out, [string]$Walls = "")
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
if (-not $Walls) { $Walls = Join-Path $root "brands/wallpapers" }
$skins = [regex]::Matches((Get-Content "$root/crates/shapes/src/skin.rs" -Raw), 'skin\("(\w+)", "') | ForEach-Object { $_.Groups[1].Value }
New-Item -ItemType Directory -Force "$Out/skins", "$Out/store", "$Out/languages", "$Out/pro", "$Out/home" | Out-Null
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

# With floating panels, as they then open above the whole bar and keep clear of it.
foreach ($s in $skins) {
    foreach ($mode in 'dark', 'light') {
        $more = if ($mode -eq 'light') { @('light') } else { @() }
        Draw "$Out/skins/$s-$mode.png" (@('bar', 'open=home', "set=look.skin=$s", "set=bar.floating_panels=true", "wall=`"$Walls/$s-$mode.png`"") + $more)
    }
}
$store = @(Get-Content "$root/brands/$Brand/store/pictures.txt" -Encoding utf8 | Where-Object { $_ -and $_ -notmatch '^#' } | ForEach-Object { , (-split $_) })
foreach ($x in $store) {
    $more = if ($x[3] -eq 'light') { @('light') } else { @() }
    Draw "$Out/store/$($x[0]).png" (@('bar', 'whole', 'screen=1600x900', 'scale=2.4', "open=$($x[1])", "set=look.skin=$($x[2])", "set=bar.floating_panels=true", "wall=`"$Walls/$($x[2])-$($x[3]).png`"") + $more)
}
foreach ($l in 'vi', 'de', 'ja', 'ar', 'hi') { Draw "$Out/languages/$l.png" @('settings-look', $l, 'set=look.skin=sage') }
foreach ($m in 'light', 'dark') { Draw "$Out/languages/contrast-$m.png" (@('settings-look', 'contrast', 'set=look.skin=sage') + $(if ($m -eq 'light') { @('light') } else { @() })) }
foreach ($l in 'en', 'vi', 'de', 'ar') { foreach ($v in 'settings-pro', 'pro') { Draw "$Out/pro/$v-$l.png" @($v, $l) } }
Draw "$Out/pro/light.png" @('settings-pro', 'light')
# The home panel where it has little room, turned around, and with plain colours.
foreach ($x in @('home', 'screen=1920x1080'), @('notes-many', 'screen=1920x1080'), @('home', 'screen=1366x768'), @('home', 'screen=1280x617'), @('month', 'screen=1366x768'), @('home', 'screen=800x1280'),
    @('newer', 'screen=1920x1080', 'light'), @('home', 'ar', 'light'), @('home', 'vi'), @('home', 'de', '12h'), @('home', 'contrast')) {
    Draw "$Out/home/$(($x -join '-') -replace 'screen=', '').png" $x
}
$notes | Set-Content "$Out/notes.txt" -Encoding utf8
Write-Host "$($skins.Count * 2 + $store.Count + 27) pictures, $($notes.Count) notes"
$notes | ForEach-Object { Write-Host "  $_" }
