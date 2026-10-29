param(
    [string]$Exe,
    [string]$WorkDir = "",
    [int]$Cx = 785,
    [int]$Cy = 1197,
    [string]$Shot = "probe"
)
Add-Type -AssemblyName System.Drawing
$sig = @'
using System;
using System.Runtime.InteropServices;
using System.Text;
using System.Collections.Generic;
public class PD {
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr l);
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int n);
  [DllImport("user32.dll")] public static extern int GetSystemMetrics(int i);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L,T,R,B; }
  [DllImport("user32.dll")] static extern uint SendInput(uint n, I[] d, int cb);
  [StructLayout(LayoutKind.Sequential)] struct M { public int dx; public int dy; public int md; public uint f; public uint t; public IntPtr e; }
  [StructLayout(LayoutKind.Sequential)] struct I { public uint type; public M mi; }
  public static void Click(int sx, int sy) {
    int vw = GetSystemMetrics(0); int vh = GetSystemMetrics(1);
    int fx = (int)((double)sx/vw*65535); int fy = (int)((double)sy/vh*65535);
    I[] a = new I[3];
    a[0].type=0; a[0].mi.dx=fx; a[0].mi.dy=fy; a[0].mi.f=0x0001|0x8000;
    a[1].type=0; a[1].mi.dx=fx; a[1].mi.dy=fy; a[1].mi.f=0x0002|0x8000;
    a[2].type=0; a[2].mi.dx=fx; a[2].mi.dy=fy; a[2].mi.f=0x0004|0x8000;
    SendInput((uint)a.Length, a, Marshal.SizeOf(typeof(I)));
  }
  public static List<string> Dump(uint tp) {
    var o = new List<string>();
    EnumWindows((h,l)=>{
      uint pid; GetWindowThreadProcessId(h, out pid);
      if (pid==tp && IsWindowVisible(h)) {
        RECT r; GetWindowRect(h, out r);
        var sb = new StringBuilder(256); GetWindowText(h, sb, 256);
        o.Add(string.Format("hwnd={0} rect=({1},{2} {3}x{4}) title=[{5}]", h.ToInt64(), r.L, r.T, r.R-r.L, r.B-r.T, sb.ToString()));
      }
      return true;
    }, IntPtr.Zero);
    return o;
  }
  public static List<IntPtr> Wins(uint tp) {
    var o = new List<IntPtr>();
    EnumWindows((h,l)=>{
      uint pid; GetWindowThreadProcessId(h, out pid);
      if (pid==tp && IsWindowVisible(h)) {
        RECT r; GetWindowRect(h, out r);
        if (r.R-r.L > 200 && r.B-r.T > 200) o.Add(h);
      }
      return true;
    }, IntPtr.Zero);
    return o;
  }
}
'@
Add-Type -TypeDefinition $sig
[void][PD]::SetProcessDPIAware()
if ($WorkDir -ne "") { $p = Start-Process -FilePath $Exe -WorkingDirectory $WorkDir -PassThru }
else { $p = Start-Process -FilePath $Exe -PassThru }
Start-Sleep 4
Write-Output "==== BEFORE click ===="
foreach ($x in [PD]::Dump([uint32]$p.Id)) { Write-Output $x }
$h = $p.MainWindowHandle
[void][PD]::ShowWindow($h, 3); Start-Sleep 1
[void][PD]::SetForegroundWindow($h); Start-Sleep 1
$r = New-Object PD+RECT; [void][PD]::GetWindowRect($h, [ref]$r)
Write-Output ("click at screen (" + ($r.L+$Cx) + "," + ($r.T+$Cy) + ")")
[PD]::Click(($r.L+$Cx), ($r.T+$Cy))
Start-Sleep 4
Write-Output "==== AFTER click ===="
foreach ($x in [PD]::Dump([uint32]$p.Id)) { Write-Output $x }
$i = 0
foreach ($hw in [PD]::Wins([uint32]$p.Id)) {
  [void][PD]::SetForegroundWindow($hw); Start-Sleep -Milliseconds 600
  $rr = New-Object PD+RECT; [void][PD]::GetWindowRect($hw, [ref]$rr)
  $w = $rr.R - $rr.L; $ht = $rr.B - $rr.T
  $bmp = New-Object System.Drawing.Bitmap $w, $ht
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($rr.L, $rr.T, 0, 0, (New-Object System.Drawing.Size $w, $ht))
  $bmp.Save((Join-Path "tools" ("ex_" + $Shot + "_" + $i + ".png")), [System.Drawing.Imaging.ImageFormat]::Png)
  $g.Dispose(); $bmp.Dispose(); $i++
}
Write-Output ("captured windows=" + $i)
Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue
