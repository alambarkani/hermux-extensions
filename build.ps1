<# Builds the programs of the extensions and puts each into the bin folder of its extension. #>
$ErrorActionPreference = 'Stop'
# Programs contain the paths of their sources, which would publish the name of the Windows user.
$withoutUserName = "target.'cfg(windows)'.rustflags=['--remap-path-prefix=$env:USERPROFILE=home']"

foreach ($program in Get-ChildItem (Join-Path $PSScriptRoot 'programs') -Directory) {
    # Cargo only reads the configuration of the program from inside of its folder.
    Push-Location $program.FullName
    try {
        cargo build --release --locked --config $withoutUserName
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
