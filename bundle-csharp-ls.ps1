<# Puts the official release of csharp-ls into the bin folder of the C# extension.
   For a newer one, change the version, the checksum and the licenses of its libraries. #>
$ErrorActionPreference = 'Stop'
# Downloads are many times slower with the progress bar.
$ProgressPreference = 'SilentlyContinue'

$version = '0.30.0'
$checksum = '51ef23b9134d2c046bbc0cad7f2e11a2e0256fdbd85d3c146759ba9a25754f12'
$programFolder = 'tools/net11.0/any/'
# The editor is in English, and translations are most of the files.
$unneeded = '*.resources.dll', '*.pdb', 'DotnetToolSettings.xml'

$bin = Join-Path $PSScriptRoot 'csharp-language\bin'
$package = Join-Path ([IO.Path]::GetTempPath()) "$([Guid]::NewGuid())-csharp-ls.zip"
try {
    Invoke-WebRequest "https://api.nuget.org/v3-flatcontainer/csharp-ls/$version/csharp-ls.$version.nupkg" -OutFile $package -UseBasicParsing
    if ((Get-FileHash $package -Algorithm SHA256).Hash -ne $checksum) { throw 'The checksum of csharp-ls is wrong.' }

    if (Test-Path $bin) { Remove-Item $bin -Recurse }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $content = [IO.Compression.ZipFile]::OpenRead($package)
    try {
        foreach ($entry in $content.Entries) {
            $isUnneeded = $unneeded | Where-Object { $entry.Name -like $_ }
            if (-not $entry.FullName.StartsWith($programFolder) -or $isUnneeded) { continue }
            $target = Join-Path $bin $entry.FullName.Substring($programFolder.Length)
            New-Item (Split-Path $target) -ItemType Directory -Force | Out-Null
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $target)
        }
    }
    finally {
        $content.Dispose()
    }
}
finally {
    Remove-Item $package -ErrorAction SilentlyContinue
}
Get-ChildItem $bin -Recurse -File | Measure-Object Length -Sum | Select-Object Count, Sum
