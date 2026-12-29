param([string]$Archive = '', [string]$Picture = '')
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if (!$Archive) { $Archive = (Get-ChildItem "$root\dist\focus-*-windows-x86_64.zip" | Select-Object -First 1).FullName }
if (!$Picture) { $Picture = Join-Path (Split-Path -Parent $Archive) 'windows.png' }
$name = [IO.Path]::GetFileNameWithoutExtension($Archive)
$version = $name -replace '^focus-(.*)-windows-x86_64$', '$1'
$work = Join-Path ([IO.Path]::GetTempPath()) "focus-try-$PID"
$vault = "$work\vault"
$utf8 = New-Object Text.UTF8Encoding $false
$script:failed = 0
[Console]::OutputEncoding = $utf8
[Console]::InputEncoding = $utf8

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public class Desk {
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
  [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr window, int x, int y, int w, int h, bool paint);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint what, uint x, uint y, int by, UIntPtr extra);
  [DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint what, UIntPtr extra);
}
"@
[Desk]::SetProcessDPIAware() | Out-Null

function Report([string]$what, [bool]$holds, $said = '') {
    if ($holds) { Write-Output "ok: $what" } else { Write-Output "FAILED: ${what}: $said"; $script:failed = 1 }
}

function Wait-For([scriptblock]$holds, [int]$seconds = 15) {
    $end = (Get-Date).AddSeconds($seconds)
    while ((Get-Date) -lt $end) {
        if (& $holds) { return $true }
        Start-Sleep -Milliseconds 100
    }
    [bool](& $holds)
}

function Start-Hidden([string]$program, [string]$arguments, [string]$told = '') {
    $asked = New-Object Diagnostics.ProcessStartInfo $program, $arguments
    $asked.UseShellExecute = $false
    $asked.CreateNoWindow = $true
    $asked.RedirectStandardInput = $true
    $asked.RedirectStandardOutput = $true
    $asked.RedirectStandardError = $true
    $asked.StandardOutputEncoding = $utf8
    $run = [Diagnostics.Process]::Start($asked)
    $said = $run.StandardOutput.ReadToEndAsync()
    $refused = $run.StandardError.ReadToEndAsync()
    if ($told) {
        $bytes = $utf8.GetBytes($told)
        $run.StandardInput.BaseStream.Write($bytes, 0, $bytes.Length)
        $run.StandardInput.BaseStream.Flush()
    }
    $run.StandardInput.Close()
    if (!$run.WaitForExit(30000)) { $run.Kill(); return 'it does not end' }
    if ($said.Result.Trim()) { $said.Result.Trim() } else { $refused.Result.Trim() }
}

function Ask([string]$tool, [string]$arguments) {
    $told = '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"try","version":"1"}}}' + "`n" +
        '{"jsonrpc":"2.0","method":"notifications/initialized"}' + "`n" +
        '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"' + $tool + '","arguments":' + $arguments + '}}' + "`n"
    Start-Hidden "$folder\focus-mcp.exe" "--vault `"$vault`" --write" $told
}

function Type-Keys([string]$keys, [int]$pause = 400) {
    if ([Desk]::GetForegroundWindow() -ne $script:window) { [Desk]::keybd_event(0x12, 0, 0, [UIntPtr]::Zero); [Desk]::SetForegroundWindow($script:window) | Out-Null; [Desk]::keybd_event(0x12, 0, 2, [UIntPtr]::Zero) }
    [Windows.Forms.SendKeys]::SendWait($keys)
    Start-Sleep -Milliseconds $pause
}

function Read-Note([string]$note) { [IO.File]::ReadAllText("$vault\$note", $utf8) }

try {
    New-Item -ItemType Directory "$vault\Folder" | Out-Null
    [IO.File]::WriteAllText("$vault\First.md", "# First`n`nA note about otters, with [[Second note]] and $([char]::ConvertFromUtf32(0x1F600)).`n", $utf8)
    [IO.File]::WriteAllText("$vault\Folder\Second note.md", "# Second note`n`n- [ ] a task`n`nWritten before.`n", $utf8)
    foreach ($part in 'config', 'data', 'cache') { [Environment]::SetEnvironmentVariable("FOCUS_$($part.ToUpper())_DIR", "$work\$part") }
    [Environment]::SetEnvironmentVariable('FOCUS_ASSETS', $null)

    Expand-Archive $Archive "$work\archive"
    $inside = @(Get-ChildItem "$work\archive" | ForEach-Object Name)
    Report 'the archive has one folder' (($inside -join ' ') -eq $name) $inside
    $folder = "$work\archive\$name"
    $said = Start-Hidden "$folder\focus-mcp.exe" '--version'
    Report 'the program for the agents starts' ($said -match [regex]::Escape($version)) $said
    $shown = (Get-Item "$folder\focus.exe").VersionInfo.ProductVersion
    Report 'the application says its version' ($shown -eq $version) $shown

    $said = Ask 'search_notes' '{"query":"otters"}'
    Report 'an agent finds a note by its words' ($said -match 'First\.md') $said
    $said = Ask 'export_note' '{"path":"First.md","format":"pdf"}'
    $made = Get-ChildItem "$vault\Export" -Filter *.pdf -ErrorAction SilentlyContinue | Select-Object -First 1
    $begins = if ($made) { [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes($made.FullName)) } else { '' }
    Report 'a note becomes a PDF, with its emoji in color' ($begins.StartsWith('%PDF-') -and $begins.Contains('/Type3')) $said

    $started = Get-Date
    $run = Start-Process "$folder\focus.exe" "`"$vault`"" -PassThru
    $null = $run.Handle
    $shows = Wait-For { $run.Refresh(); $run.HasExited -or $run.MainWindowHandle -ne [IntPtr]::Zero } 30
    $script:window = if ($run.HasExited) { [IntPtr]::Zero } else { $run.MainWindowHandle }
    Report 'the window opens' ($script:window -ne [IntPtr]::Zero) "nothing after $([int]((Get-Date) - $started).TotalSeconds) s"
    if ($script:window -ne [IntPtr]::Zero) {
        [Desk]::MoveWindow($script:window, 0, 0, 1000, 700, $true) | Out-Null
        Start-Sleep -Seconds 2
        Type-Keys '^k' 600
        Type-Keys 'second' 900
        Type-Keys '{ENTER}' 1200
        $said = Ask 'app_current_note' '{}'
        Report 'the window opens the note that is asked for, and says so to an agent' ($said -match 'Second note\.md') $said
        Type-Keys '^{END}'
        Type-Keys 'Typed on Windows.'
        [Windows.Forms.Clipboard]::SetText(" Pasted: $([char]0xE9)$([char]0xE0)$([char]0xE7) $([char]0x4F60).")
        Type-Keys '^v'
        Type-Keys '^s' 200
        $wanted = "Typed on Windows. Pasted: $([char]0xE9)$([char]0xE0)$([char]0xE7) $([char]0x4F60)."
        $kept = Wait-For { (Read-Note 'Folder\Second note.md').Contains($wanted) }
        Report 'what is typed and pasted is in the file' $kept (Read-Note 'Folder\Second note.md')
        Type-Keys '^a'
        Type-Keys '^c'
        Report 'a copy leaves the window' ([Windows.Forms.Clipboard]::GetText() -match 'Typed on Windows') ([Windows.Forms.Clipboard]::GetText())
        [Desk]::SetCursorPos(560, 400) | Out-Null
        foreach ($by in -240, 240) { [Desk]::mouse_event(0x800, 0, 0, $by, [UIntPtr]::Zero); Start-Sleep -Milliseconds 200 }
        [IO.File]::WriteAllText("$vault\Third.md", "# Third`n`nFrom elsewhere.`n", $utf8)
        Start-Sleep -Milliseconds 1500
        Type-Keys '^k' 600
        Type-Keys 'third' 900
        Type-Keys '{ENTER}' 1200
        $said = Ask 'app_current_note' '{}'
        Report 'a note that another program adds is found' ($said -match 'Third\.md') $said

        $screen = [Windows.Forms.SystemInformation]::VirtualScreen
        $image = New-Object Drawing.Bitmap $screen.Width, $screen.Height
        [Drawing.Graphics]::FromImage($image).CopyFromScreen($screen.X, $screen.Y, 0, 0, $image.Size)
        $image.Save($Picture)
        $colors = @{}
        for ($x = 10; $x -lt 990; $x += 7) { for ($y = 10; $y -lt 690; $y += 7) { $colors[$image.GetPixel($x, $y).ToArgb()] = 1 } }
        Report 'the window is drawn' ($colors.Count -gt 12) "$($colors.Count) colors"

        $run.Refresh()
        Report 'it answers' $run.Responding
        $run.CloseMainWindow() | Out-Null
        Report 'it ends when its window is closed' ($run.WaitForExit(10000) -and $run.ExitCode -eq 0) "code $($run.ExitCode)"
    } elseif ($run.HasExited) { Write-Output "        it ended with $('0x{0:x8}' -f $run.ExitCode)" }
    $faults = @(Get-WinEvent -FilterHashtable @{ LogName = 'Application'; ProviderName = 'Application Error'; StartTime = $started } -ErrorAction SilentlyContinue | Where-Object { $_.Message -match 'focus' })
    Report 'Windows saw no fault' ($faults.Count -eq 0) ($faults | ForEach-Object Message)
    $crash = @(Get-ChildItem $work -Recurse -Filter crash*.log -ErrorAction SilentlyContinue | Where-Object Length -gt 0)
    Report 'nothing is told of a crash' ($crash.Count -eq 0) ($crash | ForEach-Object { Get-Content $_.FullName -TotalCount 20 })
} finally {
    if ($run -and !$run.HasExited) { $run.Kill(); $run.WaitForExit() }
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}
exit $script:failed
