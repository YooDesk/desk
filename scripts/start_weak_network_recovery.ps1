# Default: verify pinned artifacts only. -Run starts one lab service set and
# repeats the recovery probe twice, with no automatic restart after failure.
[CmdletBinding()]
param(
    [switch]$Run,
    [ValidateSet('Recovery', 'Loss', 'Files', 'Fps', 'InputFiles', 'Rate5Mbps', 'Outage', 'Delay', 'Authority')][string]$Scenario = 'Recovery',
    [ValidateRange(1,5)][int]$Runs = 2,
    [ValidateSet('dependency2', 'dependency2-expiry2000')][string]$MediaProfile = 'dependency2',
    [ValidateSet('global', 'edge')][string]$EntryRole = 'global',
    [ValidateSet('global', 'edge')][string]$DeviceRole = 'global',
    [switch]$LegacyCarrier,
    [ValidateSet('Logout','ProtocolRevoke','SessionRevoke')][string]$AuthorityClose = 'Logout',
    [ValidateSet('None','Renew','AutoRenew','AccessExpiry')][string]$AuthorityLease = 'None'
)

$ErrorActionPreference = 'Stop'
$fpsMode = $Scenario -in @('Fps', 'InputFiles', 'Rate5Mbps', 'Outage', 'Delay')
if ($fpsMode -and $Runs -ne 1) { throw 'FPS scenarios require -Runs 1' }
if ($Scenario -eq 'Authority' -and $Runs -ne 1) { throw 'Authority scenario requires -Runs 1' }
if ($LegacyCarrier -and $Scenario -ne 'Authority') { throw 'LegacyCarrier is only supported by the no-video Authority probe' }
if ($AuthorityClose -ne 'Logout' -and $Scenario -ne 'Authority') { throw 'AuthorityClose is only supported by the no-video Authority probe' }
if ($AuthorityLease -ne 'None' -and $Scenario -ne 'Authority') { throw 'AuthorityLease is only supported by the no-video Authority probe' }
if ($AuthorityLease -eq 'AccessExpiry' -and $AuthorityClose -ne 'SessionRevoke') { throw 'AccessExpiry requires SessionRevoke to close the separate root authority explicitly' }
if ($fpsMode -and ($EntryRole -ne 'global' -or $DeviceRole -ne 'global')) {
    throw 'Physical FPS probes currently require Global entry and target; use protocol scenarios for the role matrix.'
}
$workspaceRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$gatewayPath = Join-Path $workspaceRoot 'desk/artifacts/media-p3/gateway-carrier-decoded-recovery.exe'
$nativePath = Join-Path $workspaceRoot 'desk/artifacts/weak-network-lab/bin/connector-http.exe'
$hostPath = Join-Path $workspaceRoot 'desk/artifacts/media-p3/reference-policy-v1-host.exe'
$libraryPath = Join-Path $workspaceRoot 'desk/artifacts/media-p3/host-retired-proof-desk.dll'
$expected = @{
    $gatewayPath = 'e8a43b5ddf0c7ed84e1d7175b5e7a566f07b0bb52d35292956fae5ec69cbdc69'
    $nativePath = 'c1357ac97e43e7938147f03c6778491d1917d3f4d47a909bb7b27fc66c236ab7'
    $hostPath = '6e073bd0f681522830c425e227aff78517a0bd7349d61f6bbc2de701af948ef4'
    $libraryPath = '5edfefcac772805d842f0948a4a715011b0196396f6369ce6f1b971b5c7edf2b'
}
foreach ($artifact in $expected.Keys) {
    if ((Get-FileHash -LiteralPath $artifact -Algorithm SHA256).Hash.ToLowerInvariant() -ne $expected[$artifact]) {
        throw "Pinned experiment artifact changed: $artifact"
    }
}
if ($Run) {
    $existing = @(Get-CimInstance Win32_Process | Where-Object {
        $_.ExecutablePath -and @($gatewayPath, $nativePath, $hostPath) -contains $_.ExecutablePath
    })
    if ($existing.Count) { throw 'Fixed lab services are already running; refusing to start replacements.' }
}

$savedFlags = @{}
$flagPattern = '^YOODESK_(MEDIA_|LAB_|NVENC_|VIDEO_|SCTP_|UDP_)'
Get-ChildItem Env: | Where-Object Name -Match $flagPattern | ForEach-Object {
    $savedFlags[$_.Name] = $_.Value
    Remove-Item -LiteralPath ('Env:' + $_.Name)
}
try {
    $env:YOODESK_MEDIA_ENTRY_ROLE = $EntryRole
    $env:YOODESK_MEDIA_DEVICE_ROLE = $DeviceRole
    foreach ($name in @('YOODESK_LAB_CARRIER_LANES', 'YOODESK_LAB_CARRIER_RESUME',
            'YOODESK_LAB_FILE_CREDENTIALS', 'YOODESK_LAB_SESSION_DIAGNOSTICS',
            'YOODESK_MEDIA_V2', 'YOODESK_MEDIA_CARRIER_LANES', 'YOODESK_MEDIA_CARRIER_RESUME',
            'YOODESK_MEDIA_SMOKE_OWNED_SOURCE', 'YOODESK_MEDIA_V2_DIAGNOSTICS',
            'YOODESK_MEDIA_BRIDGE_DIAGNOSTICS',
            'YOODESK_MEDIA_SMOKE_NATIVE_CLEANUP', 'YOODESK_VIDEO_METRICS',
            'YOODESK_VIDEO_QOS_DIAGNOSTICS')) {
        Set-Item -LiteralPath ('Env:' + $name) -Value '1'
    }
    switch ($Scenario) {
        'Recovery' { $env:YOODESK_MEDIA_DECODE_RECOVERY_PROBE = '1' }
        'Loss' {
            $env:YOODESK_SCTP_RECOVERY_DIAGNOSTICS = '1'
            $env:YOODESK_MEDIA_FRAGMENT_DIAGNOSTICS = '1'
            $env:YOODESK_MEDIA_SMOKE_LOSS = '1'
            $env:YOODESK_MEDIA_SMOKE_LOSS_DURATION_MS = '600000'
            $env:YOODESK_MEDIA_SMOKE_LOSS_PERCENT = '10'
        }
        'Files' {
            $env:YOODESK_SCTP_RECOVERY_DIAGNOSTICS = '1'
            $env:YOODESK_MEDIA_FRAGMENT_DIAGNOSTICS = '1'
            $env:YOODESK_MEDIA_SMOKE_FILES = '1'
            $env:YOODESK_MEDIA_SMOKE_UDP_FILES_DELAY_MS = '0'
            $env:YOODESK_MEDIA_SMOKE_UDP_FILES_LOSS_PERCENT = '5'
            $env:YOODESK_MEDIA_SMOKE_UDP_FILES_MIB = '64'
            $env:YOODESK_MEDIA_SMOKE_TURN_FILES_MIB = '64'
        }
        'Rate5Mbps' { $env:YOODESK_MEDIA_UDP_RATE_BPS = '5000000' }
        'Outage' { $env:YOODESK_MEDIA_UDP_DROP = '1' }
        'Delay' { $env:YOODESK_UDP_DELAY_MS = '50' }
    }
    $env:YOODESK_MEDIA_PROFILE = $MediaProfile
    $modeArguments = @('--media-smoke', '--media-smoke-runs', "$Runs")
    if ($Scenario -eq 'Authority') {
        Remove-Item Env:YOODESK_MEDIA_SMOKE_OWNED_SOURCE,Env:YOODESK_MEDIA_SMOKE_NATIVE_CLEANUP,Env:YOODESK_MEDIA_CARRIER_RESUME
        $modeArguments = @('--role-authority')
        $env:YOODESK_MEDIA_AUTHORITY_CLOSE = $AuthorityClose
        $env:YOODESK_MEDIA_AUTHORITY_LEASE = $AuthorityLease
        if ($LegacyCarrier) {
            $env:YOODESK_MEDIA_AUTHORITY_LEGACY = '1'
            Remove-Item Env:YOODESK_MEDIA_CARRIER_LANES,Env:YOODESK_LAB_CARRIER_LANES,Env:YOODESK_LAB_CARRIER_RESUME
        }
    }
    $mediaPath = 'turn'
    $captureFps = '20'
    $bitrate = '4000000'
    if ($fpsMode) {
        foreach ($name in @('YOODESK_MEDIA_CARRIER_RESUME', 'YOODESK_MEDIA_SMOKE_OWNED_SOURCE',
                'YOODESK_MEDIA_SMOKE_NATIVE_CLEANUP')) {
            Remove-Item -LiteralPath ('Env:' + $name) -ErrorAction SilentlyContinue
        }
        $env:YOODESK_MEDIA_WAKE_DISPLAY = '1'
        if ($Scenario -eq 'InputFiles') {
            $env:YOODESK_MEDIA_INPUT_PROBE = '1'
            $env:YOODESK_MEDIA_INPUT_FILES = '1'
        }
        $modeArguments = @('--media-fps')
        $mediaPath = 'stun'
        $captureFps = '144'
        $bitrate = '40000000'
    }
    $launcher = Join-Path $workspaceRoot 'gateway/scripts/desk_acceptance/start.py'
    $arguments = @($launcher, '--gateway', $gatewayPath, '--connector', $nativePath,
        '--web-service', $hostPath, '--desk-library', $libraryPath) + $modeArguments + @(
        '--media-wire-version', '2', '--media-path', $mediaPath,
        '--fps', $captureFps, '--bitrate-bps', $bitrate, '--video-reference-policy-v1', '1')
    if ($Run) {
        $stamp = [DateTime]::UtcNow.ToString('yyyyMMddTHHmmssfffffffZ')
        $log = Join-Path $workspaceRoot "desk/artifacts/fixed-recovery-$stamp.log"
        Write-Output "Launcher log: $log"
        # Windows PowerShell turns native stderr into ErrorRecords. Preserve
        # Python's finally cleanup even when a probe reports a failure there.
        $savedErrorAction = $ErrorActionPreference
        try {
            $ErrorActionPreference = 'Continue'
            & python @arguments *> $log
        } finally {
            $ErrorActionPreference = $savedErrorAction
        }
    } else {
        & python @arguments '--prepare-only'
    }
    if ($LASTEXITCODE -ne 0) { throw "Lab launcher failed with exit code $LASTEXITCODE" }
} finally {
    Get-ChildItem Env: | Where-Object Name -Match $flagPattern | ForEach-Object {
        Remove-Item -LiteralPath ('Env:' + $_.Name)
    }
    foreach ($name in $savedFlags.Keys) { Set-Item -LiteralPath ('Env:' + $name) -Value $savedFlags[$name] }
}
