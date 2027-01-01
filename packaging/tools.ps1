# Shared by the packaging scripts. Everything that names a brand comes from brands/<Brand>/brand.toml.
$script:Root = Split-Path -Parent $PSScriptRoot

function Get-Brand([string]$Name) {
    $file = Join-Path $script:Root "brands/$Name/brand.toml"
    if (-not (Test-Path $file)) { throw "No brand '$Name': $file is missing" }
    $values = @{}
    foreach ($line in Get-Content $file -Encoding utf8) {
        if ($line -match '^\s*([a-z_]+)\s*=\s*"(.*)"\s*$') { $values[$Matches[1]] = $Matches[2] }
    }
    foreach ($k in 'name', 'exe', 'prefix', 'company') { if (-not $values[$k]) { throw "brands/$Name/brand.toml: no $k" } }
    return $values
}

function Get-Brands { Get-ChildItem (Join-Path $script:Root 'brands') -Directory | Where-Object { Test-Path "$($_.FullName)/brand.toml" } | ForEach-Object Name }

# Every language of the interface, as the Store writes them. The first one is the default.
function Get-Languages {
    $tags = @{ ar = 'ar-sa'; bg = 'bg-bg'; bn = 'bn-bd'; ca = 'ca-es'; cs = 'cs-cz'; da = 'da-dk'; de = 'de-de'; el = 'el-gr'; en = 'en-us'; es = 'es-es'
        et = 'et-ee'; fa = 'fa-ir'; fi = 'fi-fi'; fr = 'fr-fr'; hi = 'hi-in'; hr = 'hr-hr'; hu = 'hu-hu'; id = 'id-id'; it = 'it-it'; ja = 'ja-jp'
        kk = 'kk-kz'; ko = 'ko-kr'; lt = 'lt-lt'; lv = 'lv-lv'; nb = 'nb-no'; nl = 'nl-nl'; pl = 'pl-pl'; pt = 'pt-br'; ro = 'ro-ro'; ru = 'ru-ru'
        sk = 'sk-sk'; sl = 'sl-si'; sr = 'sr-latn-rs'; sv = 'sv-se'; th = 'th-th'; tr = 'tr-tr'; uk = 'uk-ua'; vi = 'vi-vn'; 'zh-cn' = 'zh-cn'; 'zh-tw' = 'zh-tw' }
    $codes = Get-ChildItem (Join-Path $script:Root 'crates/core/src/lang/*.txt') | ForEach-Object BaseName | Sort-Object { $_ -ne 'en' }, { $_ }
    foreach ($c in $codes) { if (-not $tags[$c]) { throw "packaging/tools.ps1 does not know the language '$c'" }; $tags[$c] }
}

function Get-KitTool([string]$Name) {
    $found = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\$Name" -ErrorAction SilentlyContinue |
        Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
    if (-not $found) { throw "$Name not found: install the Windows 11 SDK." }
    $found.FullName
}
