param(
    [string]$Exe,
    [string]$WorkDir = "",
    [string]$OutDir = "tools",
    [int]$WaitSec = 5,
    [string]$Steps = "",
    [string]$Log = ""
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
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int n);
  [DllImport("user32.dll")] public static extern int GetSystemMetrics(int nIndex);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L,T,R,B; }
  [DllImport("user32.dll")] static extern uint SendInput(uint n, INPUT[] d, int cb);
  [StructLayout(LayoutKind.Sequential)] struct MOUSEINPUT { public int dx; public int dy; public int mouseData; public uint dwFlags; public uint time; public IntPtr dwExtraInfo; }
  [StructLayout(LayoutKind.Sequential)] struct INPUT { public uint type; public MOUSEINPUT mi; }
  const uint MOVE=0x0001, DOWN=0x0002, UP=0x0004, ABS=0x8000, WHEEL=0x0800;
  public static void Move(int sx, int sy) {
    int vw = GetSystemMetrics(0);
    int vh = GetSystemMetrics(1);
    int fx = (int)((double)sx / vw * 65535);
    int fy = (int)((double)sy / vh * 65535);
    INPUT[] ins = new INPUT[1];
    ins[0].type=0; ins[0].mi.dx=fx; ins[0].mi.dy=fy; ins[0].mi.dwFlags=MOVE|ABS;
    SendInput((uint)ins.Length, ins, Marshal.SizeOf(typeof(INPUT)));
  }
  public static void Click(int sx, int sy) {
    int vw = GetSystemMetrics(0);
    int vh = GetSystemMetrics(1);
    int fx = (int)((double)sx / vw * 65535);
    int fy = (int)((double)sy / vh * 65535);
    INPUT[] ins = new INPUT[3];
    ins[0].type=0; ins[0].mi.dx=fx; ins[0].mi.dy=fy; ins[0].mi.dwFlags=MOVE|ABS;
    ins[1].type=0; ins[1].mi.dx=fx; ins[1].mi.dy=fy; ins[1].mi.dwFlags=DOWN|ABS;
    ins[2].type=0; ins[2].mi.dx=fx; ins[2].mi.dy=fy; ins[2].mi.dwFlags=UP|ABS;
    SendInput((uint)ins.Length, ins, Marshal.SizeOf(typeof(INPUT)));
  }
  public static void Wheel(int sx, int sy, int ticks) {
    Move(sx, sy);
    int vw = GetSystemMetrics(0);
    int vh = GetSystemMetrics(1);
    int fx = (int)((double)sx / vw * 65535);
    int fy = (int)((double)sy / vh * 65535);
    INPUT[] ins = new INPUT[1];
    ins[0].type=0; ins[0].mi.dx=fx; ins[0].mi.dy=fy; ins[0].mi.mouseData=ticks*120; ins[0].mi.dwFlags=WHEEL|ABS;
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
}
'@
Add-Type -TypeDefinition $sig

[void][W]::SetProcessDPIAware()
Start-Sleep -Milliseconds 100

if ($Log -eq "") { $Log = Join-Path $OutDir "drive.log" }
$stdoutF = Join-Path $OutDir "drive.out.log"
$stderrF = $Log
if ($WorkDir -ne "") { $p = Start-Process -FilePath $Exe -WorkingDirectory $WorkDir -RedirectStandardOutput $stdoutF -RedirectStandardError $stderrF -PassThru -WindowStyle Hidden }
else { $p = Start-Process -FilePath $Exe -RedirectStandardOutput $stdoutF -RedirectStandardError $stderrF -PassThru -WindowStyle Hidden }
Start-Sleep -Seconds $WaitSec

if ($p.HasExited) { Write-Output ("EXITED code=" + $p.ExitCode); Write-Output "----STDERR(head)----"; Get-Content $stderrF -ErrorAction SilentlyContinue | Select-Object -First 30; exit 2 }
$h = [W]::FindByPid([uint32]$p.Id)
if ($h -eq [IntPtr]::Zero) { Write-Output "NO-VISIBLE-WINDOW"; Stop-Process -Id $p.Id -Force; exit 3 }

function Shot([string]$tag) {
  $r = New-Object W+RECT
  [void][W]::GetWindowRect($h, [ref]$r)
  $w = $r.R - $r.L; $ht = $r.B - $r.T
  $bmp = New-Object System.Drawing.Bitmap $w, $ht
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($r.L, $r.T, 0, 0, (New-Object System.Drawing.Size $w, $ht))
  $path = Join-Path $OutDir ("shot_" + $tag + ".png")
  $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
  $g.Dispose(); $bmp.Dispose()
  Write-Output ("SHOT " + $tag + " " + $w + "x" + $ht)
}

[void][W]::ShowWindow($h, 3)  # maximize
Start-Sleep -Seconds 1
Shot "00_home"

foreach ($s in ($Steps -split ';')) {
  if ($s.Trim() -eq "") { continue }
  $parts = $s.Split(',')
  if ($parts[0] -eq "wait") { Start-Sleep -Seconds 2; Shot $parts[1]; continue }
  $r = New-Object W+RECT
  [void][W]::GetWindowRect($h, [ref]$r)
  [void][W]::SetForegroundWindow($h)
  Start-Sleep -Milliseconds 200
  if ($parts[0] -eq "scroll") {
    $sx = $r.L + [int]$parts[1]; $sy = $r.T + [int]$parts[2]; $tk = [int]$parts[3]; $tag = $parts[4]
    [W]::Wheel($sx, $sy, $tk)
    Start-Sleep -Seconds 1
    Shot $tag
    continue
  }
  $wx = [int]$parts[0]; $wy = [int]$parts[1]; $tag = $parts[2]
  [W]::Click(($r.L + $wx), ($r.T + $wy))
  Start-Sleep -Seconds 2
  Shot $tag
}

Write-Output ("ALIVE pid=" + $p.Id)
Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 1
Write-Output "----STDERR(panic/error grep)----"
Get-Content $stderrF -ErrorAction SilentlyContinue | Select-String -Pattern "panicked|error|ERROR|WARN|failed|Failed|invalid" | Select-Object -First 40
