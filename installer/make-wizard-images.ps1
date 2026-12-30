# Generates 24-bit BMP wizard branding images for Inno Setup 6 from CosmicFiles' app icon.
# Uses built-in .NET System.Drawing (no external dependencies).

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = Split-Path -Parent $scriptDir
$iconPath = Join-Path $root "crates\rf-app\assets\cosmicfiles.png"
$outDir = Join-Path $scriptDir "assets"

if (-not (Test-Path $iconPath)) {
    throw "Source icon not found: $iconPath"
}
New-Item -ItemType Directory -Force -Path $outDir | Out-Null

$bgColor = [System.Drawing.Color]::FromArgb(30, 30, 30)       # #1E1E1E
$accentColor = [System.Drawing.Color]::FromArgb(0, 123, 255)  # #007BFF
$dividerColor = [System.Drawing.Color]::FromArgb(52, 56, 66)  # subtle rule
$subTextColor = [System.Drawing.Color]::FromArgb(170, 176, 186)

$srcIcon = [System.Drawing.Image]::FromFile($iconPath)

try {
    # --- 1. Sidebar image: 328x628 (2x scale of Inno Setup's 164x314) ---
    $w = 328
    $h = 628
    $bmp = New-Object System.Drawing.Bitmap($w, $h, [System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    try {
        $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
        $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
        $g.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit

        $g.Clear($bgColor)

        # Left vertical electric blue accent bar (6px)
        $accentBrush = New-Object System.Drawing.SolidBrush($accentColor)
        $g.FillRectangle($accentBrush, 0, 0, 6, $h)
        $accentBrush.Dispose()

        # Subtle bottom accent line
        $divBrush = New-Object System.Drawing.SolidBrush($dividerColor)
        $g.FillRectangle($divBrush, 44, 412, $w - 82, 2)
        $divBrush.Dispose()

        # Centered icon (144x144) in upper-middle area
        $iconSize = 144
        $iconX = [int](($w + 6 - $iconSize) / 2)
        $iconY = 148
        $g.DrawImage($srcIcon, $iconX, $iconY, $iconSize, $iconSize)

        # Format for centered text
        $sf = New-Object System.Drawing.StringFormat
        $sf.Alignment = [System.Drawing.StringAlignment]::Center
        $sf.LineAlignment = [System.Drawing.StringAlignment]::Near

        # Title: CosmicFiles
        $titleFont = New-Object System.Drawing.Font("Segoe UI", 22, [System.Drawing.FontStyle]::Bold, [System.Drawing.GraphicsUnit]::Pixel)
        $whiteBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::White)
        $titleRect = New-Object System.Drawing.RectangleF(12, 326, ($w - 18), 42)
        $g.DrawString("CosmicFiles", $titleFont, $whiteBrush, $titleRect, $sf)
        $titleFont.Dispose()
        $whiteBrush.Dispose()

        # Subtitle: Windows File Manager
        $subFont = New-Object System.Drawing.Font("Segoe UI", 14, [System.Drawing.FontStyle]::Regular, [System.Drawing.GraphicsUnit]::Pixel)
        $subBrush = New-Object System.Drawing.SolidBrush($subTextColor)
        $subRect = New-Object System.Drawing.RectangleF(12, 366, ($w - 18), 30)
        $g.DrawString("Windows File Manager", $subFont, $subBrush, $subRect, $sf)

        # Footer tagline
        $footFont = New-Object System.Drawing.Font("Segoe UI", 11.5, [System.Drawing.FontStyle]::Regular, [System.Drawing.GraphicsUnit]::Pixel)
        $footRect = New-Object System.Drawing.RectangleF(32, 434, ($w - 58), 70)
        $g.DrawString("Fast, native, GPU-accelerated`nfile management for Windows.", $footFont, $subBrush, $footRect, $sf)
        $footFont.Dispose()
        $subFont.Dispose()
        $subBrush.Dispose()
        $sf.Dispose()

        $sidebarPath = Join-Path $outDir "wizard-sidebar.bmp"
        $bmp.Save($sidebarPath, [System.Drawing.Imaging.ImageFormat]::Bmp)
        Write-Host "Generated $sidebarPath ($($w)x$($h))"
    }
    finally {
        $g.Dispose()
        $bmp.Dispose()
    }

    # --- 2. Small header image: 110x116 (2x scale of Inno Setup's 55x58) ---
    $sw = 110
    $sh = 116
    $sbmp = New-Object System.Drawing.Bitmap($sw, $sh, [System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
    $sg = [System.Drawing.Graphics]::FromImage($sbmp)
    try {
        $sg.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
        $sg.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $sg.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality

        $sg.Clear($bgColor)

        $sIconSize = 84
        $sIconX = [int](($sw - $sIconSize) / 2)
        $sIconY = [int](($sh - $sIconSize) / 2)
        $sg.DrawImage($srcIcon, $sIconX, $sIconY, $sIconSize, $sIconSize)

        $smallPath = Join-Path $outDir "wizard-small.bmp"
        $sbmp.Save($smallPath, [System.Drawing.Imaging.ImageFormat]::Bmp)
        Write-Host "Generated $smallPath ($($sw)x$($sh))"
    }
    finally {
        $sg.Dispose()
        $sbmp.Dispose()
    }
}
finally {
    $srcIcon.Dispose()
}
