$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$stage = Join-Path $root 'windows-stage'
$out = Join-Path $root 'dist'
$target = Join-Path $root 'target-windows'
foreach ($p in @($stage,$out)) {
  if (Test-Path $p) { Remove-Item $p -Recurse -Force }
  New-Item -ItemType Directory -Path $p | Out-Null
}
# Static MSVC runtime: avoid requiring a separately installed VC redistributable.
$env:RUSTFLAGS = '-C target-feature=+crt-static'
cargo build --release --target x86_64-pc-windows-msvc --target-dir $target -p nemesis-client -p nemesis-server --bin nemesis-client --bin ice-server
if ($LASTEXITCODE -ne 0) { throw 'Windows Rust build failed' }
$bin = Join-Path $target 'x86_64-pc-windows-msvc\release'
Copy-Item (Join-Path $bin 'nemesis-client.exe') (Join-Path $stage 'Duche.exe')
Copy-Item (Join-Path $bin 'ice-server.exe') $stage
Copy-Item (Join-Path $root 'assets') $stage -Recurse
Copy-Item (Join-Path $root 'LICENSE') (Join-Path $stage 'LICENSE.txt')
Copy-Item (Join-Path $root 'packaging\windows\README.txt') $stage
$compiler = Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'
if (!(Test-Path $compiler)) {
  choco install innosetup --version=6.7.1 --yes --no-progress
  if ($LASTEXITCODE -ne 0) { throw 'Inno Setup installation failed' }
}
if (!(Test-Path $compiler)) { throw 'ISCC not found' }
& $compiler "/DStageDir=$stage" "/DOutDir=$out" (Join-Path $root 'packaging\windows\duche.iss')
if ($LASTEXITCODE -ne 0) { throw 'Installer compilation failed' }
$setup = Join-Path $out 'Duche-0.3.0-preview.2-Windows-x64-Setup.exe'
if (!(Test-Path $setup)) { throw 'Installer not generated' }
# Exercise the actual installer and installed binaries, not a staging-folder substitute.
$tmpRoot = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { $env:TEMP }
$testDir = Join-Path $tmpRoot ('Duche install smoke ' + $PID)
$install = Start-Process $setup -ArgumentList @('/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/SP-',('/DIR="' + $testDir + '"')) -Wait -PassThru
if ($install.ExitCode -ne 0) { throw "Install failed: $($install.ExitCode)" }
try {
  $client = Join-Path $testDir 'Duche.exe'
  $proc = Start-Process $client -ArgumentList '--verify-install' -Wait -PassThru -NoNewWindow
  if ($proc.ExitCode -ne 0) { throw 'Installed executable or asset verification failed' }
  $env:DUCHE_MCP_ENABLED = '0'
  $env:DUCHE_RANK_DB = Join-Path $testDir 'smoke-accounts.json'
  $stdout = Join-Path $out 'server-smoke.log'
  $server = Start-Process (Join-Path $testDir 'ice-server.exe') -ArgumentList '127.0.0.1:0' -WorkingDirectory $testDir -RedirectStandardOutput $stdout -PassThru -NoNewWindow
  try {
    $ready = $false
    for ($i=0; $i -lt 40; $i++) {
      if ($server.HasExited) { throw 'Installed server exited' }
      if ((Get-Content $stdout -Raw -ErrorAction SilentlyContinue) -match 'ICE_AUTHORITY_LISTEN 127\.0\.0\.1:(\d+)') {
        $tcp = [System.Net.Sockets.TcpClient]::new()
        try { $tcp.Connect('127.0.0.1',[int]$Matches[1]); $ready = $true } finally { $tcp.Dispose() }
        break
      }
      Start-Sleep -Milliseconds 250
    }
    if (!$ready) { throw 'Installed authority not listening' }
  } finally { if (!$server.HasExited) { Stop-Process -Id $server.Id -Force; $server.WaitForExit() } }
} finally {
  $uninstall = Start-Process (Join-Path $testDir 'unins000.exe') -ArgumentList '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART' -Wait -PassThru
  if ($uninstall.ExitCode -ne 0) { throw 'Uninstall failed' }
  if (Test-Path (Join-Path $testDir 'Duche.exe')) { throw 'Uninstall left executable' }
}
# Exact revision, build scripts and resolved Cargo lock for source availability.
$source = Join-Path $out 'Duche-0.3.0-preview.2-source.zip'
git archive --format=zip -o $source HEAD
if ($LASTEXITCODE -ne 0) { throw 'Source archive failed' }
Compress-Archive -Path (Join-Path $root 'Cargo.lock') -Update -DestinationPath $source
$lines = @($setup,$source) | ForEach-Object { (Get-FileHash $_ -Algorithm SHA256).Hash.ToLowerInvariant() + '  ' + [IO.Path]::GetFileName($_) }
$lines | Set-Content -Encoding ascii (Join-Path $out 'SHA256SUMS.txt')
Write-Host 'WINDOWS_INSTALL_UNINSTALL_SMOKE_OK'
