function Clear-OldPackages {
    param([string]$DeliveryRoot, [string]$Version)
    $pattern = "^Phichous-v(?<ver>[0-9]+\.[0-9]+\.[0-9]+)-(?:android-arm64-v8a\.apk|win64\.zip)(?:\.sha256|\.idsig)?$"
    $rootPath = [System.IO.Path]::GetFullPath($DeliveryRoot).TrimEnd('\\')
    foreach ($entry in Get-ChildItem -LiteralPath $rootPath -File) {
        $old = [regex]::Match($entry.Name, $pattern)
        if (-not $old.Success -or ([version]$old.Groups['ver'].Value -ge [version]$Version)) { continue }
        $entryPath = [System.IO.Path]::GetFullPath($entry.FullName)
        if ([System.IO.Path]::GetDirectoryName($entryPath) -ne $rootPath) { throw 'Package cleanup path escaped the delivery directory' }
        Remove-Item -LiteralPath $entryPath -Force
        Write-Output "已清理旧包：$($entry.Name)"
    }
}
