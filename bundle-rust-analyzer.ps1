<# Puts the official release of rust-analyzer into the bin folder of the Rust extension.
   For a newer one, change the release and the checksum, which its page on GitHub shows. #>
$ErrorActionPreference = 'Stop'
# Downloads are many times slower with the progress bar.
$ProgressPreference = 'SilentlyContinue'

$release = '2026-12-28'
$archiveName = 'rust-analyzer-x86_64-pc-windows-msvc.zip'
$checksum = '905b2203b3160fa88dcac0e10e69d9eb08b5827596bdd15d907f8740769c2849'

$bin = Join-Path $PSScriptRoot 'rust-language\bin'
$archive = Join-Path ([IO.Path]::GetTempPath()) "$([Guid]::NewGuid())-$archiveName"
try {
    Invoke-WebRequest "https://github.com/rust-lang/rust-analyzer/releases/download/$release/$archiveName" -OutFile $archive -UseBasicParsing
    if ((Get-FileHash $archive -Algorithm SHA256).Hash -ne $checksum) { throw "The checksum of $archiveName is wrong." }

    New-Item $bin -ItemType Directory -Force | Out-Null
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $content = [IO.Compression.ZipFile]::OpenRead($archive)
    try {
        $program = $content.GetEntry('rust-analyzer.exe')
        [IO.Compression.ZipFileExtensions]::ExtractToFile($program, (Join-Path $bin 'rust-analyzer.exe'), $true)
    }
    finally {
        $content.Dispose()
    }
}
finally {
    Remove-Item $archive -ErrorAction SilentlyContinue
}
Get-Item "$bin\rust-analyzer.exe" | Select-Object Name, Length
