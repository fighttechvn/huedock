<#
.SYNOPSIS
  Sends the MSIX to the Microsoft Store through the submission API and submits it for certification.
.DESCRIPTION
  A new submission is a copy of the live one with the package replaced and "What's new" taken from brands/<Brand>/store/listing.<language>.json.
  The API can only update an app that already has one published submission made by hand in Partner Center.
  Needs env STORE_APP_ID, STORE_TENANT_ID, STORE_CLIENT_ID and STORE_CLIENT_SECRET (an Entra app with the Manager role).
  -Draft leaves the submission open in Partner Center instead of submitting it.
#>
param([Parameter(Mandatory)][string]$Msix, [Parameter(Mandatory)][string]$Brand, [switch]$Draft, [switch]$ReplacePending)
$ErrorActionPreference = 'Stop'
if (-not $env:STORE_APP_ID) {
    throw @'
Not submitted: the variable STORE_APP_ID is not set in the environment store-<Brand> of the repository.
The Store API only updates an app that exists. By hand, once: reserve the name in Partner Center, make the first
submission with the MSIX from the draft release, and wait until it is published. Then set the Store ID (12 characters,
Partner Center > Product identity):  gh variable set STORE_APP_ID --env store-<Brand> -b <Store ID>
'@
}
if ($env:STORE_APP_ID -notmatch '^[A-Za-z0-9]{12}$') { throw 'STORE_APP_ID must be the 12-character Store ID.' }
foreach ($v in 'STORE_TENANT_ID', 'STORE_CLIENT_ID', 'STORE_CLIENT_SECRET') {
    if (-not [Environment]::GetEnvironmentVariable($v)) { throw "The Actions secret for $v is not set." }
}
$file = Get-Item $Msix
$appId = $env:STORE_APP_ID
$api = "https://manage.devcenter.microsoft.com/v1.0/my/applications/$appId"

function Get-Token {
    (Invoke-RestMethod -Method Post -Uri "https://login.microsoftonline.com/$env:STORE_TENANT_ID/oauth2/token" -Body @{
        grant_type = 'client_credentials'; client_id = $env:STORE_CLIENT_ID; client_secret = $env:STORE_CLIENT_SECRET
        resource = 'https://manage.devcenter.microsoft.com' }).access_token
}
$script:token = Get-Token
function Invoke-Store([string]$Method, [string]$Uri, $Body) {
    $req = @{ Method = $Method; Uri = $Uri; Headers = @{ Authorization = "Bearer $script:token" }; ContentType = 'application/json; charset=utf-8' }
    if ($null -ne $Body) { $req.Body = [Text.Encoding]::UTF8.GetBytes(($Body | ConvertTo-Json -Depth 50)) }
    Invoke-RestMethod @req
}
function Say([string]$text) { Write-Host $text; if ($env:GITHUB_STEP_SUMMARY) { $text | Add-Content $env:GITHUB_STEP_SUMMARY } }

$app = Invoke-Store GET $api
Write-Host "App: $($app.primaryName)"
if (-not $app.lastPublishedApplicationSubmission) {
    throw 'Not submitted: this app has no published submission yet. The first one has to be made by hand in Partner Center.'
}
$name = ([xml](& { Add-Type -AssemblyName System.IO.Compression.FileSystem
    $z = [IO.Compression.ZipFile]::OpenRead($file.FullName)
    try { $r = [IO.StreamReader]::new($z.GetEntry('AppxManifest.xml').Open()); $r.ReadToEnd(); $r.Dispose() } finally { $z.Dispose() } })).Package.Identity.Name
if ($app.packageIdentityName -and $app.packageIdentityName -ne $name) {
    throw "The package is for $name, but this app is $($app.packageIdentityName). Set store_identity in brands/$Brand/brand.toml."
}
if ($app.pendingApplicationSubmission) {
    $open = $app.pendingApplicationSubmission.id
    if (-not $ReplacePending) { throw "Submission $open is already open in Partner Center. Finish or delete it there, then run this again." }
    Invoke-Store DELETE "$api/submissions/$open" | Out-Null
}

$sub = Invoke-Store POST "$api/submissions"
$id = $sub.id
$link = "https://partner.microsoft.com/dashboard/products/$appId/submissions/$id"
Write-Host "Submission $id"
foreach ($p in $sub.applicationPackages) { $p.fileStatus = 'PendingDelete' }
$sub.applicationPackages = @($sub.applicationPackages) + [pscustomobject]@{
    fileName = $file.Name; fileStatus = 'PendingUpload'; minimumDirectXVersion = 'None'; minimumSystemRam = 'None' }
$texts = Join-Path (Split-Path -Parent $PSScriptRoot) "brands/$Brand/store"
foreach ($lang in $sub.listings.PSObject.Properties.Name) {
    $from = $lang.ToLowerInvariant(), $lang.Split('-')[0].ToLowerInvariant(), 'en' | ForEach-Object { Join-Path $texts "listing.$_.json" } | Where-Object { Test-Path $_ } | Select-Object -First 1
    $sub.listings.$lang.baseListing.releaseNotes = (Get-Content $from -Raw -Encoding utf8 | ConvertFrom-Json).releaseNotes
}
$sub = Invoke-Store PUT "$api/submissions/$id" $sub

$zip = Join-Path ([IO.Path]::GetTempPath()) "store-upload-$id.zip"
Compress-Archive -Path $file.FullName -DestinationPath $zip -CompressionLevel NoCompression -Force
try {
    Invoke-WebRequest -Method Put -Uri $sub.fileUploadUrl -InFile $zip -ContentType 'application/octet-stream' `
        -Headers @{ 'x-ms-blob-type' = 'BlockBlob'; 'x-ms-version' = '2019-12-12' } -TimeoutSec 3600 | Out-Null
}
finally { Remove-Item $zip -ErrorAction SilentlyContinue }
if ($Draft) { Say "Draft $id is ready, not submitted: $link"; return }

$script:token = Get-Token
Invoke-Store POST "$api/submissions/$id/commit" | Out-Null
$until = (Get-Date).AddMinutes(30)
do {
    Start-Sleep 30
    $st = Invoke-Store GET "$api/submissions/$id/status"
    Write-Host "status: $($st.status)"
} while ($st.status -eq 'CommitStarted' -and (Get-Date) -lt $until)
$st.statusDetails.warnings | Where-Object { $_ } | ForEach-Object { Write-Warning "$($_.code): $($_.details)" }
if ($st.status -like '*Failed' -or $st.status -eq 'Canceled') {
    $st.statusDetails.errors | ForEach-Object { Write-Host "ERROR $($_.code): $($_.details)" }
    throw "The Store refused submission $id ($($st.status)). $link"
}
if ($st.status -eq 'CommitStarted') { throw "The Store has not finished taking in submission $id after 30 minutes. Look at $link" }
Say "Submitted $($file.Name) for certification ($($st.status)): $link"
