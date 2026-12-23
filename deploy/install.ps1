param([switch]$Remove)

$repo = 'valb-mig/about'
$dst = Join-Path $env:LOCALAPPDATA 'Programs\about'

function Remove-About {
    $ErrorActionPreference = 'Stop'
    $uninstall = Join-Path $dst 'unins000.exe'
    if (-not (Test-Path $uninstall)) { throw 'about: não achei o about instalado.' }
    $run = Start-Process $uninstall -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES' -Wait -PassThru
    if ($run.ExitCode) { throw 'about: um agente está trabalhando. Feche o about e rode de novo.' }
    Write-Host "about removido. Suas conversas continuam em $env:LOCALAPPDATA\about."
}

function Install-About {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    if (-not [Environment]::Is64BitOperatingSystem) { throw 'about: só há versão para Windows de 64 bits.' }

    $setup = Join-Path ([IO.Path]::GetTempPath()) "about-setup-$([guid]::NewGuid()).exe"
    try {
        Write-Host 'Baixando o about...'
        Invoke-WebRequest "https://github.com/$repo/releases/latest/download/about-setup.exe" -OutFile $setup -UseBasicParsing
        $run = Start-Process $setup -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -Wait -PassThru
        if ($run.ExitCode) { throw 'about: não deu para instalar. Se um agente está trabalhando, feche o about e rode de novo.' }
    } finally {
        Remove-Item $setup -Force -ErrorAction SilentlyContinue
    }
    Write-Host 'about instalado. Abra pelo menu Iniciar ou digite about num terminal novo.'
}

if ($Remove) { Remove-About } else { Install-About }
