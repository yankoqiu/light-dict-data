# Run after committing and pushing the reviewed manifest. Never overwrite a release.
$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath (Join-Path $PSScriptRoot '..')
$repo = 'yankoqiu/light-dict-data'
$manifest = Get-Content -Raw -Encoding UTF8 manifest.json | ConvertFrom-Json
$version = $manifest.version
if ($manifest.schema -ne 1 -or $version -notmatch '^\d{4}\.\d{2}\.\d{2}(\.\d+)?$') { throw 'Invalid manifest version' }
$commit = git rev-parse HEAD
if ($LASTEXITCODE -ne 0) { throw 'Cannot resolve HEAD' }
git diff --quiet HEAD -- manifest.json bilingual.json licenses src Cargo.toml Cargo.lock
if ($LASTEXITCODE -ne 0) { throw 'Commit the reviewed build first' }
$files = @()
$expected = @()
$notes = @("Offline dictionaries for LightDict", "")
foreach ($book in $manifest.books) {
    if ($book.id -notmatch '^[a-z0-9-]+$' -or $book.file -ne "$($book.id).sqlite.zip") { throw 'Invalid asset name' }
    $file = "dist/$($book.file)"
    if ($book.url -ne "https://github.com/$repo/releases/download/$version/$($book.file)" -or
        (Get-Item -LiteralPath $file).Length -ne $book.bytes -or
        (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne $book.sha256) { throw "Invalid asset $file" }
    $files += $file
    $expected += "$($book.sha256)  $($book.file)"
    $notes += "- [$($book.title)](https://github.com/$repo/blob/$version/licenses/$($book.id).txt) - $($book.entries) entries"
}
$bilingual = Get-Content -Raw -Encoding UTF8 bilingual.json | ConvertFrom-Json
if ($bilingual.version -ne $version) { throw 'Bilingual manifest version mismatch' }
$titles = @{
    'oxford' = 'Oxford Advanced Learner''s English-Chinese Dictionary (9th edition)'
    'merriam-webster' = 'Merriam-Webster''s Advanced Learner''s English-Chinese Dictionary'
    'cambridge' = 'Cambridge Advanced Learner''s English-Chinese Dictionary (3rd edition)'
}
$notes += '', 'Bilingual dictionaries (unmodified third-party FreeMdict files; publishers retain copyright):', ''
foreach ($prop in $bilingual.books.PSObject.Properties) {
    $id = $prop.Name
    $book = $prop.Value
    if (!$titles.ContainsKey($id)) { throw "Unknown bilingual book $id" }
    foreach ($part in @($book.file) + @($book.images | Where-Object { $null -ne $_ })) {
        $name = $part.url.Split('/')[-1]
        $file = "dist/$name"
        if ($part.url -ne "https://github.com/$repo/releases/download/$version/$name" -or
            $name -notmatch '^[a-z0-9-]+\.(mdx|mdd|zip)$' -or
            (Get-Item -LiteralPath $file).Length -ne $part.bytes -or
            (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne $part.sha256) { throw "Invalid bilingual asset $file" }
        $files += $file
        $expected += "$($part.sha256)  $name"
    }
    $notes += "- [$($titles[$id])](https://github.com/$repo/blob/$version/licenses/bilingual.txt)"
}
$expected += "$((Get-FileHash bilingual.json -Algorithm SHA256).Hash.ToLowerInvariant())  bilingual.json"
$files += 'bilingual.json'
$source = 'dist/webster.source.zip'
$expected += "$((Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash.ToLowerInvariant())  webster.source.zip"
$files += $source
$notes += '', 'Webster is a historical English-only transcription, licensed under GPL v2. The editable JSON and license are included in webster.source.zip.'
$expected += "$((Get-FileHash manifest.json -Algorithm SHA256).Hash.ToLowerInvariant())  manifest.json"
if ((Compare-Object $expected (Get-Content dist/checksums.sha256))) { throw 'Stale checksums' }
$files += 'manifest.json', 'dist/checksums.sha256'
$notes += '', 'Each .sqlite.zip includes a SQLite database and its license notice. Verify all downloads against checksums.sha256.'
gh release create $version @files --repo $repo --target $commit --title "LightDict Data $version" --notes ($notes -join [Environment]::NewLine) --draft
if ($LASTEXITCODE -ne 0) { throw 'Draft creation failed' }
