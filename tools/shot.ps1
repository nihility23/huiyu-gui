param(
    [string]$Exe,
    [string]$OutPng,
    [string]$WorkDir = "",
    [int]$WaitSec = 5
)

Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms

$sig = @'
using System;
using System.Runtime.InteropServices;
using System.Text;
using System.Drawing;
public class W {
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc cb, IntPtr l);
  public delegate bool EnumWindowsProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern int GetWindowTextLength(IntPtr h);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L,T,R,B; }
  public static IntPtr FindByPid(uint target) {
    IntPtr found = IntPtr.Zero;
    EnumWindows((h,l)=>{
      uint pid; GetWindowThreadProcessId(h, out pid);
      if(pid==target && IsWindowVisible(h)) {
        int len=GetWindowTextLength(h);
        if(len>0){ found=h; return false; }
      }
      return true;
    }, IntPtr.Zero);
    return found;
  }
}
'@
Add-Type -TypeDefinition $sig

if ($WorkDir -ne "") {
  $p = Start-Process -FilePath $Exe -WorkingDirectory $WorkDir -PassThru
} else {
  $p = Start-Process -FilePath $Exe -PassThru
}
Start-Sleep -Seconds $WaitSec

if ($p.HasExited) {
  Write-Output ("EXITED code=" + $p.ExitCode)
  exit 2
}

$h = [W]::FindByPid([uint32]$p.Id)
if ($h -eq [IntPtr]::Zero) {
  Write-Output "NO-VISIBLE-WINDOW"
  Stop-Process -Id $p.Id -Force
  exit 3
}

$sb = New-Object System.Text.StringBuilder 512
[void][W]::GetWindowText($h, $sb, 512)
$title = $sb.ToString()

$r = New-Object W+RECT
[void][W]::GetWindowRect($h, [ref]$r)
$w = $r.R - $r.L
$ht = $r.B - $r.T

$bmp = New-Object System.Drawing.Bitmap $w, $ht
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.CopyFromScreen($r.L, $r.T, 0, 0, (New-Object System.Drawing.Size $w, $ht))
$bmp.Save($OutPng, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose()

Write-Output ("ALIVE pid=" + $p.Id + " title=[" + $title + "] rect=" + $w + "x" + $ht + " png=" + $OutPng)
