Add-Type -TypeDefinition @"
using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading;

public class TestHookAuto
{
    private const int WH_KEYBOARD_LL = 13;
    private const int WM_KEYDOWN = 0x0100;
    private const uint KEYEVENTF_KEYUP = 0x0002;
    private const byte VK_SPACE = 0x20;

    private delegate IntPtr HookProc(int nCode, IntPtr wParam, IntPtr lParam);
    private static HookProc _proc = HookCallback;
    private static IntPtr _hookID = IntPtr.Zero;
    public static int HitCount = 0;

    public static void Run()
    {
        IntPtr hMod = GetModuleHandle(null);
        _hookID = SetWindowsHookEx(WH_KEYBOARD_LL, _proc, hMod, 0);
        Console.WriteLine("Hook with GetModuleHandle(null): ID=0x" + _hookID.ToString("X") + " Error=" + Marshal.GetLastWin32Error());

        if (_hookID != IntPtr.Zero)
        {
            // Simular pulsación de tecla
            new Thread(() => {
                Thread.Sleep(500);
                Console.WriteLine("Simulando pulsación de tecla...");
                keybd_event(VK_SPACE, 0, 0, UIntPtr.Zero);
                Thread.Sleep(50);
                keybd_event(VK_SPACE, 0, KEYEVENTF_KEYUP, UIntPtr.Zero);
            }).Start();

            // Message pump
            DateTime end = DateTime.Now.AddSeconds(2);
            while (DateTime.Now < end)
            {
                MSG msg;
                if (PeekMessage(out msg, IntPtr.Zero, 0, 0, 1))
                {
                    TranslateMessage(ref msg);
                    DispatchMessage(ref msg);
                }
                Thread.Sleep(5);
            }

            UnhookWindowsHookEx(_hookID);
        }

        Console.WriteLine("Total Hits with GetModuleHandle(null): " + HitCount);

        // Prueba 2: con hMod = IntPtr.Zero
        HitCount = 0;
        _hookID = SetWindowsHookEx(WH_KEYBOARD_LL, _proc, IntPtr.Zero, 0);
        Console.WriteLine("\nHook with IntPtr.Zero: ID=0x" + _hookID.ToString("X") + " Error=" + Marshal.GetLastWin32Error());

        if (_hookID != IntPtr.Zero)
        {
            new Thread(() => {
                Thread.Sleep(500);
                Console.WriteLine("Simulando pulsación de tecla (test 2)...");
                keybd_event(VK_SPACE, 0, 0, UIntPtr.Zero);
                Thread.Sleep(50);
                keybd_event(VK_SPACE, 0, KEYEVENTF_KEYUP, UIntPtr.Zero);
            }).Start();

            DateTime end = DateTime.Now.AddSeconds(2);
            while (DateTime.Now < end)
            {
                MSG msg;
                if (PeekMessage(out msg, IntPtr.Zero, 0, 0, 1))
                {
                    TranslateMessage(ref msg);
                    DispatchMessage(ref msg);
                }
                Thread.Sleep(5);
            }

            UnhookWindowsHookEx(_hookID);
        }

        Console.WriteLine("Total Hits with IntPtr.Zero: " + HitCount);
    }

    private static IntPtr HookCallback(int nCode, IntPtr wParam, IntPtr lParam)
    {
        if (nCode >= 0 && wParam == (IntPtr)WM_KEYDOWN)
        {
            HitCount++;
            int vkCode = Marshal.ReadInt32(lParam);
            Console.WriteLine(">>> HOOK RECEIVED KEY! vk=0x" + vkCode.ToString("X"));
        }
        return CallNextHookEx(_hookID, nCode, wParam, lParam);
    }

    [StructLayout(LayoutKind.Sequential)]
    public struct MSG
    {
        public IntPtr hwnd;
        public uint message;
        public IntPtr wParam;
        public IntPtr lParam;
        public uint time;
        public int pt_x;
        public int pt_y;
    }

    [DllImport("user32.dll", SetLastError = true)]
    private static extern IntPtr SetWindowsHookEx(int idHook, HookProc lpfn, IntPtr hMod, uint dwThreadId);

    [DllImport("user32.dll", SetLastError = true)]
    private static extern bool UnhookWindowsHookEx(IntPtr hhk);

    [DllImport("user32.dll")]
    private static extern IntPtr CallNextHookEx(IntPtr hhk, int nCode, IntPtr wParam, IntPtr lParam);

    [DllImport("kernel32.dll", CharSet = CharSet.Auto, SetLastError = true)]
    private static extern IntPtr GetModuleHandle(string lpModuleName);

    [DllImport("user32.dll")]
    private static extern bool PeekMessage(out MSG lpMsg, IntPtr hWnd, uint wMsgFilterMin, uint wMsgFilterMax, uint wRemoveMsg);

    [DllImport("user32.dll")]
    private static extern bool TranslateMessage(ref MSG lpMsg);

    [DllImport("user32.dll")]
    private static extern IntPtr DispatchMessage(ref MSG lpMsg);

    [DllImport("user32.dll")]
    private static extern void keybd_event(byte bVk, byte bScan, uint dwFlags, UIntPtr dwExtraInfo);
}
"@

[TestHookAuto]::Run()
