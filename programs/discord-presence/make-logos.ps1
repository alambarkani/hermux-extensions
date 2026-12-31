<# Draws the file type logos and lists which files they belong to, from the icons of HermuxCode.
   Discord loads the logos from the main branch on GitHub, so they have to be pushed. #>
param([string]$Icons = (Join-Path $PSScriptRoot '..\..\..\hermux-code\assets\icons'))
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$size = 512
$glyphSize = 330
$background = [Drawing.ColorTranslator]::FromHtml('#1e1f26')

$iconSet = Get-Content (Join-Path $Icons 'seti-icons.json') -Raw -Encoding UTF8 | ConvertFrom-Json
$fonts = New-Object Drawing.Text.PrivateFontCollection
$fonts.AddFontFile((Resolve-Path (Join-Path $Icons 'seti.ttf')).Path)
$logos = Join-Path $PSScriptRoot 'logos'
New-Item $logos -ItemType Directory -Force | Out-Null

function Save-Logo($icon, $path) {
    $bitmap = New-Object Drawing.Bitmap $size, $size
    $graphics = [Drawing.Graphics]::FromImage($bitmap)
    $graphics.SmoothingMode = 'AntiAlias'
    $graphics.Clear($background)

    $glyph = New-Object Drawing.Drawing2D.GraphicsPath
    $glyph.AddString($icon.glyph, $fonts.Families[0], 0, $size, [Drawing.PointF]::Empty, [Drawing.StringFormat]::GenericTypographic)
    $bounds = $glyph.GetBounds()
    $scale = $glyphSize / [Math]::Max($bounds.Width, $bounds.Height)
    $graphics.TranslateTransform($size / 2, $size / 2)
    $graphics.ScaleTransform($scale, $scale)
    $graphics.TranslateTransform(-($bounds.X + $bounds.Width / 2), -($bounds.Y + $bounds.Height / 2))
    $brush = New-Object Drawing.SolidBrush ([Drawing.ColorTranslator]::FromHtml($icon.dark))
    $graphics.FillPath($brush, $glyph)

    $bitmap.Save($path, [Drawing.Imaging.ImageFormat]::Png)
    $brush, $glyph, $graphics, $bitmap | ForEach-Object { $_.Dispose() }
}

function Get-LogoNames($iconsByFile) {
    $names = [ordered]@{}
    foreach ($entry in $iconsByFile.PSObject.Properties | Sort-Object Name) {
        $names[$entry.Name] = $entry.Value.TrimStart('_')
    }
    $names
}

foreach ($icon in $iconSet.icons.PSObject.Properties) {
    Save-Logo $icon.Value (Join-Path $logos "$($icon.Name.TrimStart('_')).png")
}
$fileTypes = [ordered]@{
    default    = $iconSet.default.TrimStart('_')
    extensions = Get-LogoNames $iconSet.extensions
    names      = Get-LogoNames $iconSet.names
}
[IO.File]::WriteAllText((Join-Path $PSScriptRoot 'src\file-types.json'), ($fileTypes | ConvertTo-Json) + "`n")
Copy-Item (Join-Path $Icons 'seti-LICENSE.txt') (Join-Path $logos 'LICENSE.txt')
