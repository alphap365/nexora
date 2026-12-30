# Build libnexora_core.so for Android (arm64-v8a + x86_64) and copy the
# libraries into apps/android/app/src/main/jniLibs/, ready for Gradle.
#
# Prereqs: ANDROID_HOME set with an NDK installed
# (`android sdk install "ndk;28.2.13676358"`), rustup targets added below.
# Run from anywhere:  pwsh -File crates/nexora-core/build-android.ps1
$ErrorActionPreference = 'Stop'

# Repo root is two levels up from this crate (crates/nexora-core/);
# cargo builds into the workspace target/ dir at the root.
$repoRoot = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent

$ndk = Get-ChildItem "$env:ANDROID_HOME\ndk" |
    Sort-Object Name -Descending | Select-Object -First 1
if (-not $ndk) { throw "No NDK found under $env:ANDROID_HOME\ndk" }
$bin = "$($ndk.FullName)\toolchains\llvm\prebuilt\windows-x86_64\bin"
Write-Output "NDK: $($ndk.FullName)"

rustup target add aarch64-linux-android x86_64-linux-android

$jobs = @(
    @{ Triple = 'aarch64-linux-android'; Clang = 'aarch64-linux-android26'; Abi = 'arm64-v8a' },
    @{ Triple = 'x86_64-linux-android';  Clang = 'x86_64-linux-android26';  Abi = 'x86_64' }
)

foreach ($job in $jobs) {
    $us = $job.Triple -replace '-', '_'
    $upper = $us.ToUpper()
    $clang = "$bin\$($job.Clang)-clang.cmd"
    $clangxx = "$bin\$($job.Clang)-clang++.cmd"

    Set-Item "Env:CARGO_TARGET_${upper}_LINKER" $clang
    Set-Item "Env:CARGO_TARGET_${upper}_AR" "$bin\llvm-ar.exe"
    Set-Item "Env:CC_${us}" $clang
    Set-Item "Env:CXX_${us}" $clangxx
    Set-Item "Env:AR_${us}" "$bin\llvm-ar.exe"
    Set-Item "Env:RANLIB_${us}" "$bin\llvm-ranlib.exe"
    Set-Item "Env:CFLAGS_${us}" "--target=$($job.Clang)"
    Set-Item "Env:CXXFLAGS_${us}" "--target=$($job.Clang)"

    Write-Output "Building $($job.Triple)..."
    cargo build --release --manifest-path "$PSScriptRoot\Cargo.toml" --target $job.Triple
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed for $($job.Triple)" }

    $destDir = Join-Path $repoRoot "apps\android\app\src\main\jniLibs\$($job.Abi)"
    New-Item -ItemType Directory -Force $destDir | Out-Null
    Copy-Item "$repoRoot\target\$($job.Triple)\release\libnexora_core.so" $destDir -Force
    Write-Output "Copied -> $destDir\libnexora_core.so"
}

Write-Output "Done. Rebuild the APK with: cd apps/android; .\gradlew.bat assembleDebug"
