<#
.SYNOPSIS
	Element/Rest/Test/Upstream/Build.ps1: Rest-owned opt-in build of the upstream
	VS Code test tree (Rest `TestStage` feature + `LandTestMode=1`).

.DESCRIPTION
	Builds the upstream test staging that Rest owns:

	  1. Compiles Rest and Maintain with the off-by-default `TestStage` Cargo
	     feature. A default binary never contains the test stage.
	  2. Runs `Maintain Build` for one debug profile with `LandTestMode=1` and
	     `LandTestRoots` set only for the child process. Maintain publishes the
	     normalized test axis (`LandTestMode`, `LandTestRoots`, `LandTestHarness`)
	     to the Rest producer and keys the Rest-tree marker, frontend
	     fingerprint and bundle-cache fingerprint on the test identity.
	  3. Rest's `Test::Stage` then compiles/stages the selected upstream VS Code
	     unit tests, the `vs/land-test` harness (Sky's TestHarness), fixtures and
	     test-only runtime packages, and writes `out/vs/land-test/manifest.json`
	     (schema 2) plus `test-runtime.json`.

	This script is the ONLY Rest-owned way to request that staging. It is never
	called by a package lifecycle hook, by `Maintain Build` on its own, or by
	any product/default build. Invoke it explicitly and only when builds are
	allowed (never while another agent holds a build lock or the build pause is
	active).

.PARAMETER Profile
	Maintain build profile. Debug/test profiles only; release/production
	profiles are refused. Default: `debug-bundled` (Tauri Full package).

.PARAMETER Roots
	Upstream test roots: `all`/`unit` for the full unit suite, or a
	comma-separated list such as `vs/base/test/common,vs/editor/test/common`.
	Default: `vs/base/test/common`.

.PARAMETER Features
	Mountain Cargo features passed to the Tauri build (`-- --features ...`).
	Default: `DebugREPL,RouteWindow,RouteIPC,RouteCocoon,DevLog` so the staged
	tree can be driven live through Mountain's DebugREPL. Ignored for Rest-kind
	server profiles (`debug-server-node`, `web-browser`, `debug-headless`).

.PARAMETER SkipBinaryBuild
	Skip the two `cargo build --features TestStage` commands when
	`Target\debug\Rest.exe` and `Target\debug\Maintain.exe` were already built
	with the feature.

.PARAMETER DryRun
	Print the commands and environment that would run without executing them.

.EXAMPLE
	pwsh -NoProfile -File Element/Rest/Test/Upstream/Build.ps1

.EXAMPLE
	pwsh -NoProfile -File Element/Rest/Test/Upstream/Build.ps1 -Roots all -Features 'DebugREPL,RouteWindow,RouteIPC,RouteCocoon,DevLog'

.NOTES
	After the build, run the staged suite with the Rest-owned runner:
	  node Element/Rest/Test/Upstream/Run.mjs --variant Full
	Packaging is owned by `Build::Package` (`Maintain Build Package Stage`); the
	typed package owner does not yet derive test-build evidence, so packages
	record `buildKind=product` and `test: null`. This script writes to
	`Target`/`Element/Rest/Target` and must not be run while builds are paused.
#>
[CmdletBinding()]
param(
	[string]$Profile = 'debug-bundled',

	[string]$Roots = 'vs/base/test/common',

	[string]$Features = 'DebugREPL,RouteWindow,RouteIPC,RouteCocoon,DevLog',

	[switch]$SkipBinaryBuild,

	[switch]$DryRun
)

$ErrorActionPreference = 'Stop'

# `Element/Rest/Test/Upstream` -> Land root (four levels up).
$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..\..\..')).Path

# Default-off guard: only debug/test profiles may stage tests. Maintain also
# refuses release/production, but fail fast before compiling anything.
if ($Profile -match '(?i)release|production') {
	throw "LandTestMode refused: profile '$Profile' is a release/production profile; upstream test staging is debug/test only."
}

if ($env:NODE_ENV -eq 'production') {
	throw "LandTestMode refused: NODE_ENV=production; upstream test staging is debug/test only."
}

if ([string]::IsNullOrWhiteSpace($Roots)) {
	throw 'LandTestRoots must not be empty (use `all`, `unit`, or a comma-separated list of vs/... test roots).'
}

$IsServerProfile = $Profile -match '(?i)server|web|headless'

$Maintain = Join-Path $RepoRoot 'Target\debug\Maintain.exe'
$Rest = Join-Path $RepoRoot 'Target\debug\Rest.exe'

$BuildCommands = @(
	@('cargo', @('build', '-p', 'Rest', '--features', 'TestStage')),
	@('cargo', @('build', '-p', 'Maintain', '--features', 'TestStage'))
)

$MaintainArgs = @('Build', '--Profile', $Profile)

if (-not $IsServerProfile) {
	$Tail = @('--no-bundle')
	if (-not [string]::IsNullOrWhiteSpace($Features)) {
		$Tail = @('--features', $Features) + $Tail
	}
	$MaintainArgs += @('--') + $Tail
}

if ($DryRun) {
	Write-Host '[dry-run] cwd:' $RepoRoot
	if (-not $SkipBinaryBuild) {
		foreach ($Command in $BuildCommands) {
			Write-Host "[dry-run] $($Command[0]) $($Command[1] -join ' ')"
		}
	}
	Write-Host "[dry-run] env LandTestMode=1 LandTestRoots=$Roots"
	Write-Host "[dry-run] $Maintain $($MaintainArgs -join ' ')"
	return
}

Push-Location $RepoRoot
try {
	if (-not $SkipBinaryBuild) {
		foreach ($Command in $BuildCommands) {
			Write-Host "[rest-test-build] $($Command[0]) $($Command[1] -join ' ')"
			& $Command[0] @($Command[1])
			if ($LASTEXITCODE -ne 0) {
				throw "rest-test-build: '$($Command[0]) $($Command[1] -join ' ')' exited $LASTEXITCODE"
			}
		}
	}

	if (-not (Test-Path -LiteralPath $Maintain)) {
		throw "rest-test-build: Maintain binary not found at $Maintain (run without -SkipBinaryBuild)."
	}

	if (-not (Test-Path -LiteralPath $Rest)) {
		throw "rest-test-build: Rest binary not found at $Rest (run without -SkipBinaryBuild)."
	}

	# The opt-in axis exists only in this child's environment; the caller's
	# environment is restored in `finally` so later default builds stay clean.
	$PreviousMode = $env:LandTestMode
	$PreviousRoots = $env:LandTestRoots
	try {
		$env:LandTestMode = '1'
		$env:LandTestRoots = $Roots

		Write-Host "[rest-test-build] LandTestMode=1 LandTestRoots=$Roots"
		Write-Host "[rest-test-build] $Maintain $($MaintainArgs -join ' ')"

		& $Maintain @MaintainArgs
		if ($LASTEXITCODE -ne 0) {
			throw "rest-test-build: Maintain Build exited $LASTEXITCODE"
		}
	} finally {
		if ($null -eq $PreviousMode) {
			Remove-Item Env:LandTestMode -ErrorAction SilentlyContinue
		} else {
			$env:LandTestMode = $PreviousMode
		}
		if ($null -eq $PreviousRoots) {
			Remove-Item Env:LandTestRoots -ErrorAction SilentlyContinue
		} else {
			$env:LandTestRoots = $PreviousRoots
		}
	}

	$Manifest = Join-Path $RepoRoot 'Element\Rest\Target\Microsoft\VSCode\out\vs\land-test\manifest.json'
	$Runtime = Join-Path $RepoRoot 'Element\Rest\Target\Microsoft\VSCode\test-runtime.json'

	if (Test-Path -LiteralPath $Manifest) {
		Write-Host "[rest-test-build] staged manifest: $Manifest"
	} else {
		Write-Warning "[rest-test-build] manifest not found at $Manifest (Rest-kind server profiles stage into the profile's own tree)."
	}

	if (Test-Path -LiteralPath $Runtime) {
		Write-Host "[rest-test-build] staged runtime: $Runtime"
	}

	Write-Host '[rest-test-build] done. Run: node Element/Rest/Test/Upstream/Run.mjs --variant Full'
} finally {
	Pop-Location
}
