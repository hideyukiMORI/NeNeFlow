# Render the existing Painter::logo strokes with the built-in Navy palette.
param([Parameter(Mandatory)][string]$OutputDirectory)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$src = Join-Path $PSScriptRoot '../../crates/flow_view/src'
$source = Get-Content -Raw -LiteralPath (Join-Path $src 'painter.rs')
$body = [regex]::Match($source, '(?s)fn logo\(.+?for \(a, b\) in \[(.*?)\]').Groups[1].Value
$lines = [regex]::Matches($body, '\(\((\d+)\., (\d+)\.\), \((\d+)\., (\d+)\.\)\)')
if ($lines.Count -ne 7) { throw 'Review the changed Flow logo geometry.' }
$palette = Get-Content -Raw -LiteralPath (Join-Path $src 'theme/base.rs')
$navy = [regex]::Match($palette, 'seed\("Navy", 0x([a-f0-9]{6}), 0x[a-f0-9]{6}, 0x([a-f0-9]{6})\)')
if (!$navy.Success) { throw 'Navy palette not found.' }
$paper = [Drawing.ColorTranslator]::FromHtml('#' + $navy.Groups[1].Value)
$ink = [Drawing.ColorTranslator]::FromHtml('#' + $navy.Groups[2].Value)
$frames = [ordered]@{}
foreach ($size in 16,24,32,44,48,50,64,150,256,300) {
    $bitmap = [Drawing.Bitmap]::new($size, $size)
    $graphics = [Drawing.Graphics]::FromImage($bitmap)
    $scale = $size / 28.0
    $pen = [Drawing.Pen]::new($ink, [single]([Math]::Max(1.5, 2 * $scale)))
    $stream = [IO.MemoryStream]::new()
    try {
        $graphics.Clear($paper)
        $graphics.SmoothingMode = [Drawing.Drawing2D.SmoothingMode]::AntiAlias
        $pen.StartCap = $pen.EndCap = [Drawing.Drawing2D.LineCap]::Round
        foreach ($line in $lines) {
            $x1 = ([int]$line.Groups[1].Value - 7) * $scale
            $y1 = ([int]$line.Groups[2].Value - 3) * $scale
            $x2 = ([int]$line.Groups[3].Value - 7) * $scale
            $y2 = ([int]$line.Groups[4].Value - 3) * $scale
            $graphics.DrawLine($pen, [single]$x1, [single]$y1, [single]$x2, [single]$y2)
        }
        $bitmap.Save($stream, [Drawing.Imaging.ImageFormat]::Png)
        if ($size -in 44,50,150,300) {
            [IO.File]::WriteAllBytes((Join-Path $OutputDirectory "Logo$size.png"), $stream.ToArray())
        } else {
            $frames.Add($size, $stream.ToArray())
        }
    } finally {
        $stream.Dispose()
        $pen.Dispose()
        $graphics.Dispose()
        $bitmap.Dispose()
    }
}
$icon = [IO.BinaryWriter]::new([IO.File]::Open((Join-Path $OutputDirectory 'Flow.ico'), [IO.FileMode]::CreateNew))
try {
    $icon.Write([uint16]0)
    $icon.Write([uint16]1)
    $icon.Write([uint16]$frames.Count)
    $offset = 6 + 16 * $frames.Count
    foreach ($frame in $frames.GetEnumerator()) {
        $icon.Write([byte]($frame.Key % 256))
        $icon.Write([byte]($frame.Key % 256))
        $icon.Write([uint16]0)
        $icon.Write([uint16]1)
        $icon.Write([uint16]32)
        $icon.Write([uint32]$frame.Value.Length)
        $icon.Write([uint32]$offset)
        $offset += $frame.Value.Length
    }
    foreach ($bytes in $frames.Values) { $icon.Write([byte[]]$bytes) }
} finally {
    $icon.Dispose()
}
