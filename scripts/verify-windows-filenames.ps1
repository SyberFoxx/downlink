# Verifica en Windows que un título larguísimo no rompe la descarga ni el
# límite de ruta: usa los mismos flags que la app (--windows-filenames y
# --trim-filenames 120) contra un yt-dlp real y un archivo local servido por
# HTTP, sin depender de YouTube.
$ErrorActionPreference = 'Stop'

$work = Join-Path $env:RUNNER_TEMP 'dlfn'
Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
$serve = Join-Path $work 'serve'
$out = Join-Path $work 'out'
New-Item -ItemType Directory -Force $serve, $out | Out-Null

$ytdlp = Join-Path $work 'yt-dlp.exe'
Invoke-WebRequest -UseBasicParsing `
  -Uri 'https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe' `
  -OutFile $ytdlp

$long = 'Titulo muy largo ' + ('abcdefghij' * 18)
$name = "$long.mp4"
$bytes = [byte[]](0, 0, 0, 0x18, 0x66, 0x74, 0x79, 0x70, 0x6d, 0x70, 0x34, 0x32) + (New-Object byte[] 1000)
[IO.File]::WriteAllBytes((Join-Path $serve $name), $bytes)

$server = Start-Process -FilePath 'python' `
  -ArgumentList '-m', 'http.server', '8126', '--bind', '127.0.0.1' `
  -WorkingDirectory $serve -PassThru -WindowStyle Hidden
try {
  Start-Sleep -Seconds 1
  $encoded = [Uri]::EscapeDataString($name)
  Push-Location $out
  try {
    & $ytdlp --ignore-config --no-warnings --windows-filenames --trim-filenames 120 `
      --output '%(title)s [%(id)s].%(ext)s' "http://127.0.0.1:8126/$encoded"
    if ($LASTEXITCODE -ne 0) { throw "yt-dlp terminó con $LASTEXITCODE" }
  } finally {
    Pop-Location
  }
  $file = Get-ChildItem $out -Filter '*.mp4' | Select-Object -First 1
  if (-not $file) { throw 'No se descargó ningún archivo' }
  if ($file.Name.Length -gt 130) { throw "Nombre demasiado largo: $($file.Name.Length) caracteres" }
  if ($file.FullName.Length -gt 250) { throw "Ruta demasiado larga: $($file.FullName.Length) caracteres" }
  Write-Host "OK: nombre de $($file.Name.Length) caracteres, ruta de $($file.FullName.Length)"
} finally {
  Stop-Process -Id $server.Id -Force -ErrorAction SilentlyContinue
}
