# CraftWorks: bring in SolidCraft's latest main and keep our changes on top.
#
#   powershell -File scripts\craftworks\sync.ps1            # merge, test, build
#   powershell -File scripts\craftworks\sync.ps1 -NoBuild   # merge and test only
#
# Our changes live on the branch `my-solidworks-tools`. SolidCraft's main is merged into it; git
# re-applies our work and stops only where both sides changed the same lines. `rerere` (turned on
# in this clone) remembers how each such conflict was resolved and resolves it the same way next
# time. The script never pushes and never touches SolidCraft's repository.
param([switch]$NoBuild)
$ErrorActionPreference = "Stop"
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
Set-Location (Resolve-Path "$PSScriptRoot\..\..")

$branch = git rev-parse --abbrev-ref HEAD
if ($branch -ne "my-solidworks-tools") { throw "switch to my-solidworks-tools first (now on $branch)" }
if (git status --porcelain --untracked-files=no) { throw "commit or stash your changes first" }
if (Get-Process solidcraft -ErrorAction SilentlyContinue) { throw "close CraftWorks first (the build replaces its exe)" }

git config rerere.enabled true
git config rerere.autoupdate true
git fetch origin main
$behind = git rev-list --count HEAD..origin/main
Write-Host "SolidCraft main is $behind commits ahead of us."
if ($behind -eq "0") { Write-Host "Nothing to merge." } else {
    git merge --no-edit origin/main
    if ($LASTEXITCODE -ne 0) {
        $left = git diff --name-only --diff-filter=U
        if ($left) {
            Write-Host "`nConflicts left for a person (rerere resolved the ones it has seen before):"
            $left | ForEach-Object { Write-Host "  $_" }
            Write-Host "`nResolve them, 'git add' each, 'git commit', then run this script again."
            exit 1
        }
        git commit --no-edit
    }
}

# Our own tests: the features CraftWorks adds and the wording overlay.
$filters = "pick_card drill smart_edit plane_mate ortho quick_constrain shortcut_bar occurrence_rotate occurrence_drag quick_measure"
Write-Host "`nTesting CraftWorks features..."
cargo test -p solidcraft-ui-text
if ($LASTEXITCODE -ne 0) { throw "ui-text tests failed" }
cmd /c "cargo test -p solidcraft-ui-egui --lib -- $filters"
if ($LASTEXITCODE -ne 0) { Write-Host "Some tests failed: read the list above (egui 'Dropped TexturesDelta' failures also happen on SolidCraft's own code)." }

if (-not $NoBuild) {
    Write-Host "`nBuilding the app..."
    cargo build --release -p solidcraft
    if ($LASTEXITCODE -ne 0) { throw "build failed" }
    Write-Host "Done: target\release\solidcraft.exe"
}
