# Reports the overlay's windows and their display affinity, so exclusion from
# screen capture can be verified without reading pixels.
# 0x11 = WDA_EXCLUDEFROMCAPTURE, 0x1 = WDA_MONITOR (older Windows fallback).
Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
public class Aff {
  [DllImport("user32.dll")] public static extern bool GetWindowDisplayAffinity(IntPtr h, out uint a);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr p);
  [DllImport("user32.dll")] public static extern int GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern int GetClassNameW(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  public delegate bool EnumProc(IntPtr h, IntPtr p);
}
"@
$targets = Get-Process UnChess -ErrorAction SilentlyContinue
if (-not $targets) { $targets = Get-Process UnChessOverlay -ErrorAction SilentlyContinue }
if (-not $targets) { "OVERLAY_NOT_RUNNING"; exit 1 }
$pids = [uint32[]]@($targets | ForEach-Object { [uint32]$_.Id })
$script:found = @()
$cb = {
  param($h, $p)
  $procId = 0
  [Aff]::GetWindowThreadProcessId($h, [ref]$procId) | Out-Null
  if ($pids -contains $procId) {
    $cls = New-Object System.Text.StringBuilder 256
    [Aff]::GetClassNameW($h, $cls, 256) | Out-Null
    $aff = 0
    $ok = [Aff]::GetWindowDisplayAffinity($h, [ref]$aff)
    $script:found += [pscustomobject]@{
      Class = $cls.ToString()
      Visible = [Aff]::IsWindowVisible($h)
      Affinity = ('0x{0:X}' -f $aff)
      Excluded = ($ok -and $aff -eq 0x11)
    }
  }
  return $true
}
[Aff]::EnumWindows($cb, [IntPtr]::Zero) | Out-Null
$script:found | Format-Table -AutoSize
if (($script:found | Where-Object { $_.Excluded }).Count -gt 0) { "EXCLUSION_OK" } else { "EXCLUSION_MISSING" }