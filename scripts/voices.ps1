# PowerShell 7 or Windows PowerShell 5.1. No runtime binaries are bundled.
param([string]$Archive)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$src = Join-Path $root 'sources'
$dist = Join-Path $root 'dist'
[void][IO.Directory]::CreateDirectory($src)
[void][IO.Directory]::CreateDirectory($dist)
$name = 'kokoro-int8-multi-lang-v1_0'
$url = "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/$name.tar.bz2"
$upstream = '986f8279096a8feeba7debbb229c9d878cb52caed46ad53279b2a0557bf121d7'
if (!$Archive) {
    $Archive = Join-Path $src "$name.tar.bz2"
    if (!(Test-Path -LiteralPath $Archive)) {
        Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $Archive
    }
}
if ((Get-FileHash -LiteralPath $Archive).Hash -ne $upstream) { throw 'Unexpected model archive' }
$files = @('LICENSE','README.md','model.int8.onnx','voices.bin','tokens.txt','lexicon-gb-en.txt','lexicon-us-en.txt','lexicon-zh.txt','date-zh.fst','number-zh.fst','phone-zh.fst')
$selected = $files | ForEach-Object { "$name/$_" }
tar -xf $Archive -C $src $selected
if ($LASTEXITCODE) { throw 'Cannot read upstream archive' }
Add-Type -AssemblyName System.IO.Compression
$file = 'light-dict-kokoro-v1.0-int8.zip'
$dest = Join-Path $dist $file
$stream = [IO.File]::Create($dest)
$zip = [IO.Compression.ZipArchive]::new($stream, [IO.Compression.ZipArchiveMode]::Create)
try {
    foreach ($entry in $files) {
        $z = $zip.CreateEntry($entry, [IO.Compression.CompressionLevel]::Optimal)
        $z.LastWriteTime = [DateTimeOffset]::Parse('2025-01-01T00:00:00Z')
        $out = $z.Open()
        $inputFile = [IO.File]::OpenRead((Join-Path $src "$name/$entry"))
        try { $inputFile.CopyTo($out) } finally { $inputFile.Dispose(); $out.Dispose() }
    }
} finally { $zip.Dispose(); $stream.Dispose() }
$manifest = [ordered]@{
    name = 'Kokoro 82M v1.0 INT8'
    tag = 'voices-v1.0'
    file = $file
    bytes = (Get-Item $dest).Length
    sha256 = (Get-FileHash $dest).Hash.ToLowerInvariant()
    source = $url
    sourceSha256 = $upstream
    license = 'Apache-2.0'
}
[IO.File]::WriteAllText((Join-Path $dist 'voices.json'), ($manifest | ConvertTo-Json) + [Environment]::NewLine, [Text.UTF8Encoding]::new($false))
$manifest