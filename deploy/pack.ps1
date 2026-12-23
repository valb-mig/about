$ErrorActionPreference = 'Stop'

$root = Split-Path $PSScriptRoot
$out = Join-Path $root 'release'
$app = Join-Path $out 'windows\about'
$built = Join-Path $root 'target\release\about.exe'
$version = (Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value

Remove-Item $app -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force (Join-Path $app 'bin') | Out-Null
Copy-Item $built (Join-Path $app 'bin\about.exe')

$bytes = [IO.File]::ReadAllBytes($built)
$subsystem = [BitConverter]::ToInt32($bytes, 0x3C) + 0x5C
if ($bytes[$subsystem] -ne 3) { throw 'about: o executável não é de console' }
$bytes[$subsystem] = 2
[IO.File]::WriteAllBytes((Join-Path $app 'about.exe'), $bytes)

$inno = Join-Path $env:RUNNER_TEMP 'inno'
if (-not (Test-Path "$inno\ISCC.exe")) {
    $setup = Join-Path $env:RUNNER_TEMP 'innosetup.exe'
    gh release download is-7_1_1 --repo jrsoftware/issrc --pattern 'innosetup-7.1.1-x64.exe' --output $setup
    if ($LASTEXITCODE) { throw 'about: não deu para baixar o Inno Setup' }
    Start-Process $setup -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-', '/CURRENTUSER', "/DIR=$inno" -Wait
}
& "$inno\ISCC.exe" /Q "/DVersion=$version" "/DApp=$app" "/DOut=$out" (Join-Path $PSScriptRoot 'about.iss')
if ($LASTEXITCODE) { throw 'about: o Inno Setup falhou' }

$zip = Join-Path $out 'about-windows-x86_64.zip'
Remove-Item $zip -Force -ErrorAction SilentlyContinue
Compress-Archive -Path $app -DestinationPath $zip
Copy-Item (Join-Path $PSScriptRoot 'install.ps1') $out
