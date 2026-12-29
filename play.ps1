# Menyalakan game dan membukanya ke internet lewat Cloudflare Tunnel. Ctrl+C untuk berhenti.
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$cloudflared = "$root\tools\cloudflared.exe"
$log = "$root\tools\tunnel.log"
$serverPort = 3100
$webPort = 4173

if (Test-Path 'D:\Rust\cargo\bin') {
    $env:RUSTUP_HOME = 'D:\Rust\rustup'
    $env:CARGO_HOME = 'D:\Rust\cargo'
    $env:PATH = "D:\Rust\cargo\bin;$env:PATH"
}

if (-not (Test-Path $cloudflared)) {
    Write-Host 'Mengunduh cloudflared...'
    New-Item -ItemType Directory -Force "$root\tools" | Out-Null
    $release = Invoke-RestMethod 'https://api.github.com/repos/cloudflare/cloudflared/releases/latest'
    $asset = $release.assets | Where-Object name -eq 'cloudflared-windows-amd64.exe'
    Invoke-WebRequest $asset.browser_download_url -OutFile "$cloudflared.tmp"
    if ("sha256:$((Get-FileHash "$cloudflared.tmp").Hash)" -ne $asset.digest) { throw 'Checksum cloudflared tidak cocok.' }
    Move-Item "$cloudflared.tmp" $cloudflared
}

foreach ($port in $serverPort, $webPort) {
    if (Get-NetTCPConnection -State Listen -LocalPort $port -ErrorAction SilentlyContinue) {
        throw "Port $port sedang dipakai. Tutup play.ps1 yang lain dulu."
    }
}

Write-Host 'Menyiapkan game...'
Push-Location "$root\server"
try { cargo build --release --locked --quiet; if ($LASTEXITCODE) { throw 'Build server gagal.' } } finally { Pop-Location }
Push-Location "$root\web"
try {
    if (-not (Test-Path node_modules)) { npm install }
    $env:VITE_WS_URL = ''
    npm run build --silent *> "$root\tools\build.log"
    if ($LASTEXITCODE) { throw 'Build web gagal.' }
} finally { Pop-Location }

$jobs = @()
try {
    $env:PORT = $serverPort
    $env:SERVER_PORT = $serverPort
    $jobs += Start-Process "$root\server\target\release\sqlpvp-server.exe" -NoNewWindow -PassThru -RedirectStandardOutput "$root\tools\server.log"
    $jobs += Start-Process node 'node_modules/vite/bin/vite.js', 'preview', '--host', '127.0.0.1', '--port', $webPort, '--strictPort' `
        -WorkingDirectory "$root\web" -NoNewWindow -PassThru -RedirectStandardOutput "$root\tools\web.log"
    # HTTP/2, karena sebagian jaringan memblokir QUIC (UDP).
    $jobs += Start-Process $cloudflared 'tunnel', '--no-autoupdate', '--protocol', 'http2', '--url', "http://127.0.0.1:$webPort" `
        -NoNewWindow -PassThru -RedirectStandardError $log -RedirectStandardOutput "$root\tools\tunnel-out.log"

    $url = $null
    for ($i = 0; $i -lt 60 -and -not $url; $i++) {
        Start-Sleep 1
        if ($jobs.HasExited -contains $true) { throw "Ada proses yang berhenti. Cek log di $root\tools." }
        $text = Get-Content $log -Raw -ErrorAction SilentlyContinue
        if ($text -match 'Registered tunnel connection' -and $text -match 'https://(?!api\.)[a-z0-9-]+\.trycloudflare\.com') { $url = $Matches[0] }
    }
    if (-not $url) { throw "Tunnel tidak tersambung. Cek $log" }

    Write-Host "`n  Link game: $url`n" -ForegroundColor Green
    Write-Host '  Buka link ini, buat room, lalu kirim link undangannya ke temanmu.'
    Write-Host '  Biarkan jendela ini terbuka. Ctrl+C untuk berhenti.'
    while ($jobs.HasExited -notcontains $true) { Start-Sleep 2 }
    Write-Host "Ada proses yang berhenti. Cek log di $root\tools." -ForegroundColor Red
} finally {
    $jobs | Where-Object { -not $_.HasExited } | Stop-Process -Force
}
