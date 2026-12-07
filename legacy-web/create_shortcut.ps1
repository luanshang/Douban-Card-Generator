$ErrorActionPreference = 'Stop'
$projectDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$desktopDir = [Environment]::GetFolderPath('Desktop')
$shortcutPath = Join-Path $desktopDir '豆瓣模板生成器.lnk'
$targetPath = Join-Path $projectDir 'start.bat'
$iconPath = Join-Path $projectDir 'douban.ico'

$shell = New-Object -ComObject WScript.Shell
$shortcut = $shell.CreateShortcut($shortcutPath)
$shortcut.TargetPath = $targetPath
$shortcut.WorkingDirectory = $projectDir
if (Test-Path $iconPath) {
    $shortcut.IconLocation = $iconPath
}
$shortcut.Description = '一键获取豆瓣发帖模板'
$shortcut.Save()

Write-Host "Created desktop shortcut: $shortcutPath"
