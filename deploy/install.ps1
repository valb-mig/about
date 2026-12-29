param([switch]$Remove)

$repo = 'valb-mig/about'
$dst = Join-Path $env:LOCALAPPDATA 'Programs\about'
$live = -not ([Console]::IsOutputRedirected -or $env:NO_COLOR)

function Show-Banner($text) {
    if ($live) {
        Write-Host @'

         _                 _
    __ _| |__   ___  _   _| |_
   / _` | '_ \ / _ \| | | | __|
  | (_| | |_) | (_) | |_| | |_
   \__,_|_.__/ \___/ \__,_|\__|

'@ -ForegroundColor Blue
    }
    Write-Host "  $text"
    if ($live) { Write-Host '' }
}

function Invoke-Step($label, $file, $list) {
    $run = Start-Process $file -ArgumentList $list -PassThru
    $null = $run.Handle
    if (-not $live) { Write-Host "  $label" }
    $turn = 0
    while (-not $run.WaitForExit(100)) {
        if ($live) { Write-Host "`r  $('|/-\'[$turn++ % 4])  $label" -NoNewline }
    }
    if ($live) {
        $mark, $color = if ($run.ExitCode) { 'x ', 'Red' } else { 'ok', 'Green' }
        Write-Host "`r  " -NoNewline
        Write-Host $mark -ForegroundColor $color -NoNewline
        Write-Host " $label"
    }
    $run.ExitCode
}

function Get-Latest {
    $page = curl.exe -fsSL -o NUL -w '%{url_effective}' "https://github.com/$repo/releases/latest"
    if ($LASTEXITCODE) { throw 'about: não deu para falar com o GitHub. Confira a internet e rode de novo.' }
    ($page -split '/')[-1]
}

function Remove-About {
    $ErrorActionPreference = 'Stop'
    $uninstall = Join-Path $dst 'unins000.exe'
    if (-not (Test-Path $uninstall)) { throw 'about: não achei o about instalado.' }
    Show-Banner 'Desinstalando o about'
    if (Invoke-Step 'Removendo' $uninstall @('/VERYSILENT', '/SUPPRESSMSGBOXES')) {
        throw 'about: um agente está trabalhando. Feche o about e rode de novo.'
    }
    Write-Host "`nabout removido. Suas conversas continuam em $env:LOCALAPPDATA\about"
}

function Install-About {
    $ErrorActionPreference = 'Stop'
    if (-not [Environment]::Is64BitOperatingSystem) { throw 'about: só há versão para Windows de 64 bits.' }

    $tag = Get-Latest
    Show-Banner "about $($tag.TrimStart('v'))"
    $setup = Join-Path ([IO.Path]::GetTempPath()) "about-setup-$([guid]::NewGuid()).exe"
    try {
        Write-Host '  Baixando'
        $bar = if ($live) { '--progress-bar' } else { '-sS' }
        curl.exe -fL $bar "https://github.com/$repo/releases/download/$tag/about-setup.exe" -o $setup
        if ($LASTEXITCODE) { throw 'about: não deu para baixar. Confira a internet e rode de novo.' }
        if (Invoke-Step 'Instalando' $setup @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART')) {
            throw 'about: não deu para instalar. Se um agente está trabalhando, feche o about e rode de novo.'
        }
    } finally {
        Remove-Item $setup -Force -ErrorAction SilentlyContinue
    }
    Write-Host "`nPronto. Abra o about pelo menu Iniciar ou digite about num terminal novo."

    $agents = "$env:USERPROFILE\.local\bin\claude.exe", "$env:USERPROFILE\.opencode\bin\opencode.exe"
    if (-not ((Get-Command claude, opencode -ErrorAction SilentlyContinue) -or (Test-Path $agents) -contains $true)) {
        Write-Host "`nFalta um agente para conversar. Instale um deles:"
        Write-Host '  Claude Code: https://code.claude.com/docs'
        Write-Host '  opencode:    https://opencode.ai/docs'
    }
}

if ($Remove) { Remove-About } else { Install-About }
