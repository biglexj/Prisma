Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
using System.Text;

public class ShellTest {
    [DllImport("user32.dll")]
    public static extern IntPtr GetForegroundWindow();

    [DllImport("user32.dll", SetLastError = true, CharSet = CharSet.Auto)]
    public static extern int GetClassName(IntPtr hWnd, StringBuilder lpClassName, int nMaxCount);

    [DllImport("user32.dll", ExactSpelling = true)]
    public static extern IntPtr GetAncestor(IntPtr hwnd, uint flags);

    public static string GetActiveInfo() {
        IntPtr fg = GetForegroundWindow();
        StringBuilder sb = new StringBuilder(256);
        GetClassName(fg, sb, 256);
        IntPtr root = GetAncestor(fg, 2); // GA_ROOT
        StringBuilder rootSb = new StringBuilder(256);
        GetClassName(root, rootSb, 256);
        return $"FG: {fg} Class: {sb} | Root: {root} RootClass: {rootSb}";
    }
}
"@

Write-Host "Ventana activa: " ( [ShellTest]::GetActiveInfo() )

# Probar obtención de archivo seleccionado mediante Shell.Application COM
try {
    $shell = New-Object -ComObject Shell.Application
    Write-Host "Shell.Application Windows Count:" $shell.Windows().Count
    for ($i = 0; $i -lt $shell.Windows().Count; $i++) {
        $win = $shell.Windows().Item($i)
        if ($win -ne $null) {
            Write-Host "Window $i HWND:" $win.HWND "LocationName:" $win.LocationName "LocationURL:" $win.LocationURL
            $selected = $win.Document.SelectedItems()
            $count = $selected.Count
            Write-Host ("  Selected items count: " + $count)
            for ($j = 0; $j -lt $count; $j++) {
                $item = $selected.Item($j)
                Write-Host ("    Item: " + $item.Path)
            }
        }
    }
} catch {
    Write-Host "Error COM:" $_
}
