<# Builds the programs of the extensions and puts each into the bin folder of its extension. #>
$ErrorActionPreference = 'Stop'

foreach ($program in Get-ChildItem (Join-Path $PSScriptRoot 'programs') -Directory) {
    # Cargo only reads the configuration of the program from inside of its folder.
    Push-Location $program.FullName
    try {
        cargo build --release --locked
        if ($LASTEXITCODE -ne 0) { throw "Building $($program.Name) failed." }
        $bin = Join-Path $PSScriptRoot "$($program.Name)\bin"
        New-Item $bin -ItemType Directory -Force | Out-Null
        Copy-Item "target\release\$($program.Name).exe" $bin
        Get-Item "$bin\$($program.Name).exe" | Select-Object Name, Length
    }
    finally {
        Pop-Location
    }
}
