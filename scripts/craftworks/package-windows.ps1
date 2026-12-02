<#
.SYNOPSIS
  Build the CraftWorks Windows installer (MSI), portable zip and plain .exe.

.DESCRIPTION
  Runs SolidCraft's packaging/windows/package.ps1 unchanged (it builds with a static C runtime,
  checks the binaries and runs WiX on assets/platforms/windows/solidcraft.wxs, which carries the
  CraftWorks name and its own UpgradeCode), then renames the outputs in dist\release from
  solidcraft-* to craftworks-*.

  Needs Rust (rustup, with `rustup component add llvm-tools`) and WiX v5:
    dotnet tool install --global wix --version 5.0.2
    wix extension add -g WixToolset.UI.wixext/5.0.2 WixToolset.Util.wixext/5.0.2

.EXAMPLE
  powershell -File scripts\craftworks\package-windows.ps1
  powershell -File scripts\craftworks\package-windows.ps1 -SkipBuild   # package what target\ already holds
#>
param(
  [ValidateSet('x64', 'x86', 'arm64')] [string] $Arch = 'x64',
  [switch] $SkipBuild
)
$ErrorActionPreference = 'Stop'
$Root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:USERPROFILE\.dotnet\tools;$env:Path"
# package.ps1 checks the CLI's DLL imports with llvm-objdump or Visual Studio's dumpbin. rustup's
# llvm-tools component (`rustup component add llvm-tools`) provides llvm-objdump; put it on PATH.
$sysroot = (& rustc --print sysroot 2>$null)
if ($sysroot) {
  $llvmBin = Join-Path $sysroot.Trim() 'lib\rustlib\x86_64-pc-windows-msvc\bin'
  if (Test-Path (Join-Path $llvmBin 'llvm-objdump.exe')) { $env:Path = "$llvmBin;$env:Path" }
}

$pkg = @{ Arch = $Arch }
if ($SkipBuild) { $pkg.SkipBuild = $true }
& (Join-Path $Root 'packaging\windows\package.ps1') @pkg
if ($LASTEXITCODE) { throw "package.ps1 failed with exit code $LASTEXITCODE" }

$Dist = if ($env:DIST) { $env:DIST } else { Join-Path $Root 'dist\release' }
Get-ChildItem $Dist -File | Where-Object { $_.Name -match '^(solidcraft|SolidCraft)-' } | ForEach-Object {
  $new = $_.Name -creplace '^solidcraft-', 'craftworks-' -creplace '^SolidCraft-', 'CraftWorks-'
  Move-Item -Force $_.FullName (Join-Path $Dist $new)
  Write-Output "$new"
}
