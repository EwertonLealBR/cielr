# Installs cielR for this user, or updates it to the latest release.
# Usage: irm https://raw.githubusercontent.com/ashx-j/cielr/main/install.ps1 | iex
# CIELR_INSTALL_DIR names another folder than .local\bin in the user's folder.

# In a block of its own, so that none of its settings stay in the user's shell.
& {
    $ErrorActionPreference = 'Stop'
    # Windows PowerShell 5.1 downloads many times slower while it shows the progress.
    $ProgressPreference = 'SilentlyContinue'
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    $folder = if ($env:CIELR_INSTALL_DIR) { $env:CIELR_INSTALL_DIR } else { Join-Path $env:USERPROFILE '.local\bin' }
    $program = Join-Path $folder 'cielr.exe'
    $temp = Join-Path $folder ".cielr-install.$([IO.Path]::GetRandomFileName())"
    New-Item -ItemType Directory -Force $temp | Out-Null
    try {
        Invoke-WebRequest -UseBasicParsing -OutFile "$temp\cielr.zip" 'https://github.com/ashx-j/cielr/releases/latest/download/cielr-windows-x86_64.zip'
        Expand-Archive "$temp\cielr.zip" "$temp\new"
        $version = & "$temp\new\cielr.exe" --version
        # Windows deletes no program that runs, but it renames one. The next install deletes it.
        Remove-Item "$folder\cielr.old-*.exe" -ErrorAction SilentlyContinue
        if (Test-Path $program) { Move-Item $program "$folder\cielr.old-$([IO.Path]::GetRandomFileName()).exe" }
        Move-Item "$temp\new\cielr.exe" $program
        Remove-Item "$folder\cielr.old-*.exe" -ErrorAction SilentlyContinue
    } finally {
        Remove-Item -Recurse -Force $temp
    }
    Write-Host "Installed $version in $folder."

    # Read from the registry as it is written there, so that variables such as %USERPROFILE% stay in it.
    $key = 'HKCU:\Environment'
    $path = (Get-Item $key).GetValue('Path', '', 'DoNotExpandEnvironmentNames')
    $folders = [Environment]::ExpandEnvironmentVariables($path) -split ';' | ForEach-Object { $_.TrimEnd('\') }
    if ($folders -notcontains $folder.TrimEnd('\')) {
        Set-ItemProperty $key Path (@($path.TrimEnd(';'), $folder) -ne '' -join ';') -Type ExpandString
        # Setting any variable tells the programs that run that PATH changed.
        [Environment]::SetEnvironmentVariable('CIELR_INSTALLED', '1', 'User')
        [Environment]::SetEnvironmentVariable('CIELR_INSTALLED', $null, 'User')
        $env:Path = "$env:Path;$folder"
        Write-Host "Added $folder to your PATH."
    }
    Write-Host 'To use it in T3 Code, open Settings, Providers, Add provider, "Set up manually", then "Run a local command".'
    Write-Host 'The command is cielr and the argument is acp.'
}
