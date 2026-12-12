$ErrorActionPreference = "Stop"
$client = [System.Net.Sockets.TcpClient]::new()
try {
  $client.Connect("127.0.0.1", 7411)
  $stream = $client.GetStream()
  $writer = [System.IO.StreamWriter]::new($stream)
  $writer.AutoFlush = $true
  $reader = [System.IO.StreamReader]::new($stream)
  $request = @{ Join = @{ version = 4; role = "Ares"; room = $null; resume = $null; account = $null; ranked = $false; ticket = $null } } | ConvertTo-Json -Compress -Depth 8
  $writer.WriteLine($request)
  $stream.ReadTimeout = 5000
  $line = $reader.ReadLine()
  if (-not $line -or $line -notmatch 'Joined') { throw "Unexpected game-server response: $line" }
  Write-Host "Rust game server accepted a local join request." -ForegroundColor Green
} finally { $client.Dispose() }