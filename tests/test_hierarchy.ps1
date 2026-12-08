Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
using System.Text;
using System.Collections.Generic;

public class WinEnum {
    public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);

    [DllImport("user32.dll")]
    public static extern bool EnumChildWindows(IntPtr hWndParent, EnumWindowsProc lpEnumFunc, IntPtr lParam);

    [DllImport("user32.dll", SetLastError = true, CharSet = CharSet.Auto)]
    public static extern int GetClassName(IntPtr hWnd, StringBuilder lpClassName, int nMaxCount);

    [DllImport("user32.dll")]
    public static extern bool IsWindowVisible(IntPtr hWnd);

    [DllImport("user32.dll")]
    public static extern IntPtr GetFocus();

    [DllImport("user32.dll")]
    public static extern bool GetGUIThreadInfo(uint idThread, ref GUITHREADINFO lpgui);

    [DllImport("user32.dll")]
    public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);

    [StructLayout(LayoutKind.Sequential)]
    public struct GUITHREADINFO {
        public int cbSize;
        public int flags;
        public IntPtr hwndActive;
        public IntPtr hwndFocus;
        public IntPtr hwndCapture;
        public IntPtr hwndMenuOwner;
        public IntPtr hwndMoveSize;
        public IntPtr hwndCaret;
        public RECT rcCaret;
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct RECT {
        public int left, top, right, bottom;
    }

    public static void InspectWindow(IntPtr parentHwnd) {
        uint pid;
        uint tid = GetWindowThreadProcessId(parentHwnd, out pid);
        GUITHREADINFO gui = new GUITHREADINFO();
        gui.cbSize = Marshal.SizeOf(gui);
        GetGUIThreadInfo(tid, ref gui);

        StringBuilder focusSb = new StringBuilder(256);
        if (gui.hwndFocus != IntPtr.Zero) {
            GetClassName(gui.hwndFocus, focusSb, 256);
        }
        Console.WriteLine("Explorer Thread ID: " + tid + " Focus HWND: " + gui.hwndFocus + " Focus Class: " + focusSb.ToString());

        EnumChildWindows(parentHwnd, (child, lParam) => {
            StringBuilder sb = new StringBuilder(256);
            GetClassName(child, sb, 256);
            string cls = sb.ToString();
            if (cls == "ShellTabWindowClass" || cls.Contains("DirectUI") || cls.Contains("SysListView") || cls.Contains("UIItemsView")) {
                bool vis = IsWindowVisible(child);
                Console.WriteLine("  Child: " + child + " Class: " + cls + " Visible: " + vis + " (IsFocus: " + (child == gui.hwndFocus) + ")");
            }
            return true;
        }, IntPtr.Zero);
    }
}
"@

$shell = New-Object -ComObject Shell.Application
$hwnd = [IntPtr]($shell.Windows().Item(0).HWND)
Write-Host "Inspecting Explorer HWND:" $hwnd
[WinEnum]::InspectWindow($hwnd)
