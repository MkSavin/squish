[CmdletBinding()]
param(
    [string]$ExePath,
    [switch]$Uninstall
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$key = 'HKCU:\Software\Classes\SystemFileAssociations\video\shell\Squish'

if ($Uninstall) {
    Remove-Item -Path $key -Recurse -Force -ErrorAction SilentlyContinue
    Write-Host 'Removed Squish from the video context menu.'
    exit 0
}

if (-not $ExePath) {
    $ExePath = (Get-Command 'squish.exe' -ErrorAction Stop).Source
}
$exe = (Resolve-Path -LiteralPath $ExePath).Path
if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) {
    throw "Squish executable not found: $exe"
}

New-Item -Path "$key\command" -Force | Out-Null
Set-ItemProperty -Path $key -Name 'MUIVerb' -Value 'Squish video'
Set-ItemProperty -Path $key -Name 'Icon' -Value "`"$exe`""
Set-ItemProperty -Path $key -Name 'MultiSelectModel' -Value 'Single'
Set-Item -Path "$key\command" -Value ('"{0}" -- "%1"' -f $exe)

Write-Host 'Added Squish to the video context menu for the current user.'
Write-Host 'On Windows 11 it may appear under Show more options.'
Write-Host 'Successfully encoded originals will be moved to the Recycle Bin.'
