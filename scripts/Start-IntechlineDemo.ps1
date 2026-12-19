[CmdletBinding()]
param(
    [string]$TargetPath = (Join-Path ([Environment]::GetFolderPath("Desktop")) "Intechline-Demo"),
    [int]$PreferredPort = 8080
)

$ErrorActionPreference = "Stop"
$RepoUrl = "https://github.com/MChuvilevM/itl-mask-redesign.git"
$Branch = "main"

function Stop-WithMessage([string]$Message) {
    Write-Host ""
    Write-Host $Message -ForegroundColor Red
    Write-Host ""
    Read-Host "Нажмите Enter для выхода"
    exit 1
}

Write-Host "==========================================" -ForegroundColor Cyan
Write-Host "       Запуск демонстрации Интехлайн" -ForegroundColor Cyan
Write-Host "==========================================" -ForegroundColor Cyan
Write-Host ""

if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
    Stop-WithMessage "Не найден Git. Установите Git for Windows: https://git-scm.com/download/win"
}

$PythonCommand = $null
if (Get-Command py -ErrorAction SilentlyContinue) {
    $PythonCommand = "py"
} elseif (Get-Command python -ErrorAction SilentlyContinue) {
    $PythonCommand = "python"
} else {
    Stop-WithMessage "Не найден Python. Установите Python 3: https://www.python.org/downloads/windows/ и включите Add Python to PATH"
}

$Parent = Split-Path -Parent $TargetPath
if (-not (Test-Path $Parent)) {
    New-Item -ItemType Directory -Path $Parent -Force | Out-Null
}

if (Test-Path (Join-Path $TargetPath ".git")) {
    Write-Host "Репозиторий уже есть. Получаю последние изменения..." -ForegroundColor Yellow
    git -C $TargetPath pull --ff-only origin $Branch
    if ($LASTEXITCODE -ne 0) {
        Stop-WithMessage "Не удалось обновить репозиторий. Проверьте подключение и авторизацию GitHub."
    }
} elseif (Test-Path $TargetPath) {
    Stop-WithMessage "Папка '$TargetPath' уже существует, но это не Git-репозиторий. Укажите другую папку или переименуйте её."
} else {
    Write-Host "Клонирую сайт из GitHub..." -ForegroundColor Yellow
    git clone --branch $Branch --single-branch $RepoUrl $TargetPath
    if ($LASTEXITCODE -ne 0) {
        Stop-WithMessage "Клонирование не удалось. Репозиторий приватный: войдите в GitHub через Git Credential Manager или настройте доступ Git."
    }
}

$IndexPath = Join-Path $TargetPath "index.html"
if (-not (Test-Path $IndexPath)) {
    Stop-WithMessage "В репозитории не найден index.html. Запуск отменён."
}

$Port = $PreferredPort
while ($Port -lt ($PreferredPort + 20)) {
    $Connection = Get-NetTCPConnection -LocalPort $Port -State Listen -ErrorAction SilentlyContinue
    if (-not $Connection) { break }
    $Port++
}
if ($Port -ge ($PreferredPort + 20)) {
    Stop-WithMessage "Не удалось найти свободный порт в диапазоне $PreferredPort-$($PreferredPort + 19)."
}

$ServerCommand = "Set-Location -LiteralPath '$TargetPath'; $PythonCommand -m http.server $Port"
$EncodedCommand = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($ServerCommand))
Start-Process -FilePath "powershell.exe" -ArgumentList @("-NoExit", "-ExecutionPolicy", "Bypass", "-EncodedCommand", $EncodedCommand)

Start-Sleep -Seconds 2
$SiteUrl = "http://localhost:$Port"
Start-Process $SiteUrl

Write-Host ""
Write-Host "Сайт запущен: $SiteUrl" -ForegroundColor Green
Write-Host "Папка проекта: $TargetPath" -ForegroundColor Gray
Write-Host ""
Write-Host "Окно сервера не закрывайте, пока показываете сайт." -ForegroundColor Yellow
Write-Host "Чтобы остановить сайт, закройте окно сервера или нажмите Ctrl+C в нём."
Write-Host ""
Read-Host "Нажмите Enter, чтобы закрыть это окно"
