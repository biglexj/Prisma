Add-Type -ReferencedAssemblies System.Windows.Forms, System.Drawing -TypeDefinition @"
using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Windows.Forms;

public class WinFormsHookTest
{
    private const int WH_KEYBOARD_LL = 13;
    private const int WM_KEYDOWN = 0x0100;
    private const byte VK_SPACE = 0x20;

    private delegate IntPtr HookProc(int nCode, IntPtr wParam, IntPtr lParam);
    private static HookProc _proc = HookCallback;
    private static IntPtr _hookID = IntPtr.Zero;
    public static int HitCount = 0;

    public static void Run()
    {
        IntPtr hMod = GetModuleHandle(null);
        _hookID = SetWindowsHookEx(WH_KEYBOARD_LL, _proc, hMod, 0);
        Console.WriteLine("Hook ID: 0x" + _hookID.ToString("X"));

        Timer timer = new Timer();
        timer.Interval = 2000;
        timer.Tick += (s, e) => {
            timer.Stop();
            Application.ExitThread();
        };
        timer.Start();

        Timer simTimer = new Timer();
        simTimer.Interval = 500;
        simTimer.Tick += (s, e) => {
            simTimer.Stop();
            Console.WriteLine("Simulating key via SendKeys...");
            SendKeys.SendWait(" ");
        };
        simTimer.Start();

        Application.Run();

        UnhookWindowsHookEx(_hookID);
        Console.WriteLine("Total Hits with Application.Run: " + HitCount);
    }

    private static IntPtr HookCallback(int nCode, IntPtr wParam, IntPtr lParam)
    {
        if (nCode >= 0 && wParam == (IntPtr)WM_KEYDOWN)
        {
            HitCount++;
            int vkCode = Marshal.ReadInt32(lParam);
            Console.WriteLine(">>> SUCCESS! KEY RECEIVED BY HOOK: vk=0x" + vkCode.ToString("X"));
        }
        return CallNextHookEx(_hookID, nCode, wParam, lParam);
    }

    [DllImport("user32.dll", SetLastError = true)]
    private static extern IntPtr SetWindowsHookEx(int idHook, HookProc lpfn, IntPtr hMod, uint dwThreadId);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool UnhookWindowsHookEx(IntPtr hhk);

    [DllImport("user32.dll")]
    private static extern IntPtr CallNextHookEx(IntPtr hhk, int nCode, IntPtr wParam, IntPtr lParam);

    [DllImport("kernel32.dll", CharSet = CharSet.Auto, SetLastError = true)]
    private static extern IntPtr GetModuleHandle(string lpModuleName);
}
"@

[WinFormsHookTest]::Run()
