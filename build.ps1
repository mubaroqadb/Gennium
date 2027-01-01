# Builds Gennium.exe, Gennium.msi, Gennium-Setup.exe, and Gennium-Portable.zip into dist\, and Gennium-32bit.msi and
# Gennium-Portable-32bit.zip for a 32-bit Windows.  Usage: .\build.ps1 [-Test]
param([switch]$Test)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "$PSScriptRoot\target" }
function Invoke-Cargo { cargo @args; if ($LASTEXITCODE) { throw "cargo $args failed" } }

# Stops the build when a program would also load libraries from its own folder; see build.rs.
function Assert-SystemLibraries($file) {
    $b = [IO.File]::ReadAllBytes((Resolve-Path $file))
    $pe = [BitConverter]::ToInt32($b, 0x3c)
    # The header has other places for a 32-bit program.
    $wide = [BitConverter]::ToUInt16($b, $pe + 24) -eq 0x20b
    $rva = [BitConverter]::ToUInt32($b, $pe + 24 + $(if ($wide) { 112 } else { 96 }) + 80)
    $table = $pe + 24 + [BitConverter]::ToUInt16($b, $pe + 20)
    foreach ($i in 0..([BitConverter]::ToUInt16($b, $pe + 6) - 1)) {
        $s = $table + 40 * $i
        $from = [BitConverter]::ToUInt32($b, $s + 12)
        if ($rva -ge $from -and $rva -lt $from + [BitConverter]::ToUInt32($b, $s + 16)) {
            $at = $rva - $from + [BitConverter]::ToUInt32($b, $s + 20)
            if ([BitConverter]::ToUInt16($b, $at + $(if ($wide) { 0x4e } else { 0x36 })) -eq 0x800) { return }
        }
    }
    throw "$file may load libraries from its own folder"
}

# Keep local folder names out of the released programs.
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$HOME\.cargo" }
# vcruntime140.dll is linked in because a clean Windows does not have it. The rest (ucrt) comes with Windows 10.
# The same source gives the same programs, to the last byte: without the time of the build and a number made up for it. So
# everybody can build them again and compare, and what an antivirus program has said about them stays true.
# Separated by a character that no folder has in its name.
$env:CARGO_ENCODED_RUSTFLAGS = @('-Clink-arg=/Brepro', '-Clink-arg=/DEBUG:NONE', '-Ctarget-feature=+crt-static', '-Clink-arg=/NODEFAULTLIB:libucrt.lib', '-Clink-arg=/DEFAULTLIB:ucrt.lib',
    "--remap-path-prefix=$cargoHome=cargo", "--remap-path-prefix=$PSScriptRoot=gennium") -join [char]0x1f
New-Item -ItemType Directory -Force dist | Out-Null
if ($Test) { Invoke-Cargo test --locked -p gennium }
Invoke-Cargo build --locked --release -p gennium
Copy-Item "$target\release\gennium.exe" dist\Gennium.exe -Force
# The installer embeds dist\Gennium.exe, so it is built second.
if ($Test) { Invoke-Cargo test --locked -p gennium-setup }
Invoke-Cargo build --locked --release -p gennium-setup
Copy-Item "$target\release\gennium-setup.exe" dist\Gennium-Setup.exe -Force
foreach ($f in 'Gennium.exe', 'Gennium-Setup.exe') { Assert-SystemLibraries "dist\$f" }
# Portable: Gennium keeps everything in a "data" folder when one sits next to Gennium.exe.
function New-Portable($exe, $zip) {
    $portable = "$target\portable\Gennium"
    if (Test-Path "$target\portable") { Remove-Item "$target\portable" -Recurse -Force }
    New-Item -ItemType Directory -Force "$portable\data" | Out-Null
    Copy-Item $exe "$portable\Gennium.exe"
    Copy-Item assets\blocker.zip "$portable\blocker.zip"
    Copy-Item assets\portable.txt "$portable\data\README.txt"
    Copy-Item LICENSE "$portable\LICENSE.txt"
    Copy-Item NOTICE "$portable\NOTICE.txt"
    Copy-Item THIRD-PARTY.md "$portable\THIRD-PARTY.txt"
    Compress-Archive -Path $portable -DestinationPath $zip -Force
}
New-Portable dist\Gennium.exe dist\Gennium-Portable.zip
# The installer. Gennium-Setup.exe is only for updates of older versions: portable ones up to 1.4.5, others up to 1.4.2.
$version = (Get-Content Cargo.toml | Select-String '^version = "(.*)"').Matches[0].Groups[1].Value
$wix = Get-Command wix -ErrorAction SilentlyContinue
if (-not $wix) { Write-Warning 'The MSI files were not built. They need WiX: dotnet tool install --global wix --version 5.0.2' }
function New-Installer($exe, $arch, $msi) {
    if (-not $wix) { return }
    wix build setup\gennium.wxs -arch $arch -d "Version=$version" -d "Exe=$exe" -pdbtype none -o $msi
    if ($LASTEXITCODE) { throw 'wix build failed' }
}
New-Installer dist\Gennium.exe x64 dist\Gennium.msi
# The same for a 32-bit Windows. Gennium-Setup.exe is not needed there: it has no older versions.
$small = 'i686-pc-windows-msvc'
if ((rustup target list --installed) -contains $small) {
    if ($Test) { Invoke-Cargo test --locked -p gennium --target $small }
    Invoke-Cargo build --locked --release -p gennium --target $small
    $exe = "$target\$small\release\gennium.exe"
    Assert-SystemLibraries $exe
    New-Portable $exe dist\Gennium-Portable-32bit.zip
    New-Installer $exe x86 dist\Gennium-32bit.msi
} else {
    Write-Warning "Nothing was built for a 32-bit Windows. That needs: rustup target add $small"
}
# The installer in one line, for this version.
[IO.File]::WriteAllText("$PSScriptRoot\dist\install.ps1", [IO.File]::ReadAllText("$PSScriptRoot\setup\install.ps1").Replace('@VERSION@', $version))
Get-ChildItem dist\*.msi, dist\*.exe, dist\*.zip | ForEach-Object { '{0,-20} {1,8:N0} KB  {2}' -f $_.Name, ($_.Length / 1KB), (Get-FileHash $_ -Algorithm SHA256).Hash }
