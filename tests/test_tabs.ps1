$shell = New-Object -ComObject Shell.Application
Write-Host "Total Explorer Windows:" $shell.Windows().Count
for ($i = 0; $i -lt $shell.Windows().Count; $i++) {
    $win = $shell.Windows().Item($i)
    if ($win -ne $null) {
        Write-Host "--- Tab $i ---"
        Write-Host "HWND:" $win.HWND "Type:" $win.Type "Name:" $win.LocationName "URL:" $win.LocationURL "Visible:" $win.Visible
        try {
            $doc = $win.Document
            if ($doc -ne $null) {
                $sel = $doc.SelectedItems()
                Write-Host "  Selected count:" $sel.Count
                for ($j = 0; $j -lt $sel.Count; $j++) {
                    Write-Host "    Selected:" $sel.Item($j).Path
                }
                $focused = $doc.FocusedItem
                if ($focused -ne $null) {
                    Write-Host "  Focused Item:" $focused.Path
                }
            }
        } catch {
            Write-Host "  Doc Error:" $_
        }
    }
}
