$ErrorActionPreference = 'Stop'

$RepoRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$TargetDir = Join-Path $env:USERPROFILE '.gemini\config\plugins\antigravity-usage-monitor'
$HostExe = Join-Path $RepoRoot 'bin\usage-monitor-host.exe'

if (-not (Test-Path $HostExe)) {
    throw "Missing prebuilt binary: $HostExe"
}

New-Item -ItemType Directory -Force -Path `
    (Join-Path $TargetDir 'bin'), `
    (Join-Path $TargetDir 'assets'), `
    (Join-Path $TargetDir 'host-i18n\dist'), `
    (Join-Path $TargetDir 'sidecars\panel\shared'), `
    (Join-Path $TargetDir 'sidecars\panel\backend') | Out-Null

Copy-Item (Join-Path $RepoRoot 'plugin.json'), (Join-Path $RepoRoot 'pricing-catalog.json') -Destination $TargetDir -Force
Copy-Item (Join-Path $RepoRoot 'assets\*') -Destination (Join-Path $TargetDir 'assets') -Recurse -Force
Copy-Item (Join-Path $RepoRoot 'host-i18n\dist\*') -Destination (Join-Path $TargetDir 'host-i18n\dist') -Recurse -Force
Copy-Item $HostExe -Destination (Join-Path $TargetDir 'bin\usage-monitor-host.exe') -Force

$panelFiles = @(
    'app.js', 'styles.css', 'index.html', 'package.json', 'sidecar.json',
    'main.mjs', 'bridge-daemon.mjs', 'cli-statusline.mjs', 'standalone.mjs',
    'trajectory-metrics.mjs', 'mcp-entry.mjs'
)
foreach ($f in $panelFiles) {
    Copy-Item (Join-Path $RepoRoot "sidecars\panel\$f") -Destination (Join-Path $TargetDir "sidecars\panel\$f") -Force
}
Copy-Item (Join-Path $RepoRoot 'sidecars\panel\shared\*') -Destination (Join-Path $TargetDir 'sidecars\panel\shared') -Recurse -Force
Copy-Item (Join-Path $RepoRoot 'sidecars\panel\backend\*') -Destination (Join-Path $TargetDir 'sidecars\panel\backend') -Recurse -Force

$mcpJson = @'
{
  "mcpServers": {
    "host": {
      "command": "${PLUGIN_ROOT}/bin/usage-monitor-host.exe",
      "args": [
        "mcp"
      ],
      "env": {
        "USAGE_MONITOR_PLUGIN_DATA": "${PLUGIN_DATA}"
      }
    }
  }
}
'@
Set-Content -Path (Join-Path $TargetDir 'mcp_config.json') -Value $mcpJson -Encoding UTF8

Write-Host "[OK] Installed to $TargetDir"
Write-Host "Restart Antigravity to activate the plugin."
