param(
    [string]$Exe,
    [string]$WorkDir = "",
    [string]$OutDir = "tools",
    [int]$WaitSec = 4,
    # 每项 "x,y,tag"：窗口相对物理像素坐标（点击启动中心的卡片「进入」按钮）
    [string]$Targets = ""
)

Add-Type -AssemblyName System.Drawing

$sig = @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public class W2 {
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc cb, IntPtr l);
  public delegate bool EnumWindowsProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern int GetWindowTextLength(IntPtr h);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int n);
  [DllImport("user32.dll")] public static extern int GetSystemMetrics(int nIndex);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L,T,R,B; }
  [DllImport("user32.dll")] static extern uint SendInput(uint n, INPUT[] d, int cb);
  [StructLayout(LayoutKind.Sequential)] struct MOUSEINPUT { public int dx; public int dy; public int mouseData; public uint dwFlags; public uint time; public IntPtr dwExtraInfo; }
  [StructLayout(LayoutKind.Sequential)] struct INPUT { public uint type; public MOUSEINPUT mi; }
  const uint MOVE=0x0001, DOWN=0x0002, UP=0x0004, ABS=0x8000;
  public static void Click(int sx, int sy) {
    int vw = GetSystemMetrics(0); int vh = GetSystemMetrics(1);
    int fx = (int)((double)sx / vw * 65535); int fy = (int)((double)sy / vh * 65535);
    INPUT[] ins = new INPUT[3];
    ins[0].type=0; ins[0].mi.dx=fx; ins[0].mi.dy=fy; ins[0].mi.dwFlags=MOVE|ABS;
    ins[1].type=0; ins[1].mi.dx=fx; ins[1].mi.dy=fy; ins[1].mi.dwFlags=DOWN|ABS;
    ins[2].type=0; ins[2].mi.dx=fx; ins[2].mi.dy=fy; ins[2].mi.dwFlags=UP|ABS;
    SendInput((uint)ins.Length, ins, Marshal.SizeOf(typeof(INPUT)));
  }
  public static IntPtr FindByPid(uint target) {
    IntPtr found = IntPtr.Zero;
    EnumWindows((h,l)=>{
      uint pid; GetWindowThreadProcessId(h, out pid);
      if(pid==target && IsWindowVisible(h)) { int len=GetWindowTextLength(h); if(len>0){ found=h; return false; } }
      return true;
    }, IntPtr.Zero);
    return found;
  }
  public static IntPtr[] FindAllByPid(uint target) {
    System.Collections.Generic.List<IntPtr> list = new System.Collections.Generic.List<IntPtr>();
    EnumWindows((h,l)=>{
      uint pid; GetWindowThreadProcessId(h, out pid);
      if(pid==target && IsWindowVisible(h)) {
        RECT rr; GetWindowRect(h, out rr);
        int w = rr.R - rr.L; int ht = rr.B - rr.T;
        if (w > 200 && ht > 200) { list.Add(h); }
      }
      return true;
    }, IntPtr.Zero);
    return list.ToArray();
  }
}
'@
Add-Type -TypeDefinition $sig
[void][W2]::SetProcessDPIAware()

function Shot([IntPtr]$h, [string]$tag) {
  $r = New-Object W2+RECT
  [void][W2]::GetWindowRect($h, [ref]$r)
  $w = $r.R - $r.L; $ht = $r.B - $r.T
  if ($w -le 0 -or $ht -le 0) { Write-Output ("BADRECT $tag"); return }
  $bmp = New-Object System.Drawing.Bitmap $w, $ht
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($r.L, $r.T, 0, 0, (New-Object System.Drawing.Size $w, $ht))
  $bmp.Save((Join-Path $OutDir ("ex_" + $tag + ".png")), [System.Drawing.Imaging.ImageFormat]::Png)
  $g.Dispose(); $bmp.Dispose()
}

function ShotAll([uint32]$procId, [string]$tag) {
  $hs = [W2]::FindAllByPid($procId)
  $i = 0
  foreach ($h in $hs) {
    [void][W2]::SetForegroundWindow($h)
    Start-Sleep -Milliseconds 500
    $r = New-Object W2+RECT
    [void][W2]::GetWindowRect($h, [ref]$r)
    $w = $r.R - $r.L; $ht = $r.B - $r.T
    if ($w -le 0 -or $ht -le 0) { continue }
    $bmp = New-Object System.Drawing.Bitmap $w, $ht
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($r.L, $r.T, 0, 0, (New-Object System.Drawing.Size $w, $ht))
    $suffix = if ($hs.Length -gt 1) { "_$i" } else { "" }
    $bmp.Save((Join-Path $OutDir ("ex_" + $tag + $suffix + ".png")), [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $bmp.Dispose()
    $i++
  }
  return $i
}

foreach ($t in ($Targets -split ';')) {
  if ($t.Trim() -eq "") { continue }
  $parts = $t.Split(',')
  $wx = [int]$parts[0]; $wy = [int]$parts[1]; $tag = $parts[2]

  $outF = Join-Path $OutDir ("ex_$tag.out.log")
  $errF = Join-Path $OutDir ("ex_$tag.err.log")
  if ($WorkDir -ne "") { $p = Start-Process -FilePath $Exe -WorkingDirectory $WorkDir -RedirectStandardOutput $outF -RedirectStandardError $errF -PassThru -WindowStyle Hidden }
  else { $p = Start-Process -FilePath $Exe -RedirectStandardOutput $outF -RedirectStandardError $errF -PassThru -WindowStyle Hidden }
  Start-Sleep -Seconds $WaitSec

  if ($p.HasExited) { Write-Output ("[$tag] EXITED-AT-START code=" + $p.ExitCode); continue }
  $h = [W2]::FindByPid([uint32]$p.Id)
  if ($h -eq [IntPtr]::Zero) { Write-Output "[$tag] NO-WINDOW"; Stop-Process -Id $p.Id -Force; continue }
  [void][W2]::ShowWindow($h, 3); Start-Sleep -Seconds 1
  [void][W2]::SetForegroundWindow($h); Start-Sleep -Milliseconds 300
  $r = New-Object W2+RECT; [void][W2]::GetWindowRect($h, [ref]$r)
  [W2]::Click(($r.L + $wx), ($r.T + $wy))
  Start-Sleep -Seconds 3
  if ($p.HasExited) { Write-Output ("[$tag] CRASHED code=" + $p.ExitCode) }
  else { $n = ShotAll ([uint32]$p.Id) $tag; Write-Output ("[$tag] OK windows=$n") }
  Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue
  Start-Sleep -Milliseconds 300
}
Write-Output "==== SWEEP DONE ===="
