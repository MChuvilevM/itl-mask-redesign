#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use eframe::egui;
use std::{
    net::{TcpListener, TcpStream},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
fn hide_console(command: &mut Command) -> &mut Command {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
    command
}

#[cfg(not(target_os = "windows"))]
fn hide_console(command: &mut Command) -> &mut Command {
    command
}

const SITE_URL: &str = "https://itl-mask.ru/";
const REPO_URL: &str = "https://github.com/MChuvilevM/itl-mask-redesign.git";
const REPO_DIR: &str = "IntechlineDemo";
const PORT: u16 = 8080;

#[derive(Default)]
struct Shared {
    busy: bool,
    status: String,
    logs: Vec<String>,
    server: Option<Child>,
}

struct Launcher {
    shared: Arc<Mutex<Shared>>,
    logo: Option<egui::TextureHandle>,
}

impl Launcher {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "rubik".to_owned(),
            egui::FontData::from_static(include_bytes!(concat!(env!("OUT_DIR"), "/Rubik.ttf"))),
        );
        fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "rubik".to_owned());
        cc.egui_ctx.set_fonts(fonts);
        let logo = image::load_from_memory(include_bytes!("../../../assets/intechline-logo.png"))
            .ok()
            .map(|image| {
                let image = image.to_rgba8();
                let size = [image.width() as usize, image.height() as usize];
                let pixels = image.into_raw();
                let color_image = egui::ColorImage::from_rgba_unmultiplied(size, &pixels);
                cc.egui_ctx.load_texture("intechline-logo", color_image, egui::TextureOptions::LINEAR)
            });
        Self {
            logo,
            shared: Arc::new(Mutex::new(Shared {
                status: "Готов к работе".to_owned(),
                ..Default::default()
            })),
        }
    }

    fn log(shared: &Arc<Mutex<Shared>>, message: impl Into<String>) {
        if let Ok(mut state) = shared.lock() {
            state.logs.push(message.into());
            if state.logs.len() > 250 {
                state.logs.remove(0);
            }
        }
    }

    fn set_status(shared: &Arc<Mutex<Shared>>, status: &str) {
        if let Ok(mut state) = shared.lock() {
            state.status = status.to_owned();
        }
    }

    fn start_task(&self, label: &'static str, task: fn(Arc<Mutex<Shared>>)) {
        {
            let mut state = self.shared.lock().expect("launcher state poisoned");
            if state.busy {
                return;
            }
            state.busy = true;
            state.status = label.to_owned();
            state.logs.push(format!("> {label}"));
        }
        let shared = Arc::clone(&self.shared);
        thread::spawn(move || {
            task(Arc::clone(&shared));
            if let Ok(mut state) = shared.lock() {
                state.busy = false;
            }
        });
    }

    fn open_site(shared: Arc<Mutex<Shared>>) {
        match open::that(SITE_URL) {
            Ok(()) => {
                Self::log(&shared, "Сайт открыт в браузере");
                Self::set_status(&shared, "Сайт открыт");
            }
            Err(error) => {
                Self::log(&shared, format!("Не удалось открыть браузер: {error}"));
                Self::set_status(&shared, "Ошибка открытия сайта");
            }
        }
    }

    fn install_dependencies(shared: Arc<Mutex<Shared>>) {
        let git_ok = Command::new("git").arg("--version").output()
            .map(|result| result.status.success()).unwrap_or(false);
        let python_ok = Command::new("py").args(["-3", "--version"]).output()
            .map(|result| result.status.success()).unwrap_or(false)
            || Command::new("python").arg("--version").output()
                .map(|result| result.status.success()).unwrap_or(false);

        let mut missing = Vec::new();
        if !git_ok {
            missing.push(("Git for Windows", "Git.Git"));
        }
        if !python_ok {
            missing.push(("Python 3.13", "Python.Python.3.13"));
        }

        if missing.is_empty() {
            Self::log(&shared, "Git и Python уже установлены");
            Self::set_status(&shared, "Все зависимости уже установлены");
            return;
        }

        Self::log(&shared, "Проверяю наличие Windows Package Manager (winget)...");
        if Command::new("winget").arg("--version").output().is_err() {
            Self::log(&shared, "winget не найден. Открываю официальные страницы установки.");
            let _ = open::that("https://aka.ms/getwinget");
            let _ = open::that("https://git-scm.com/download/win");
            let _ = open::that("https://www.python.org/downloads/windows/");
            Self::set_status(&shared, "Установите App Installer, Git и Python по открытым ссылкам");
            return;
        }

        for (label, package_id) in missing {
            Self::log(&shared, format!("Устанавливаю {label} через winget..."));
            let output = Command::new("winget")
                .args([
                    "install", "--id", package_id, "--exact", "--silent",
                    "--accept-package-agreements", "--accept-source-agreements",
                ])
                .output();
            match output {
                Ok(result) => {
                    let stdout = String::from_utf8_lossy(&result.stdout);
                    let stderr = String::from_utf8_lossy(&result.stderr);
                    if !stdout.trim().is_empty() {
                        Self::log(&shared, stdout.trim().to_owned());
                    }
                    if !stderr.trim().is_empty() {
                        Self::log(&shared, stderr.trim().to_owned());
                    }
                    if !result.status.success() {
                        Self::log(&shared, format!("Не удалось установить {label} (код {}).", result.status));
                        Self::set_status(&shared, "Установка зависимостей завершилась с ошибкой");
                        return;
                    }
                    Self::log(&shared, format!("{label}: установка завершилась успешно"));
                }
                Err(error) => {
                    Self::log(&shared, format!("Не удалось запустить winget для {label}: {error}"));
                    Self::set_status(&shared, "Ошибка запуска установщика");
                    return;
                }
            }
        }
        Self::log(&shared, "Установка завершена. Перезапустите лаунчер, чтобы Windows обновила PATH.");
        Self::set_status(&shared, "Зависимости установлены — перезапустите лаунчер");
    }

    fn local_demo(shared: Arc<Mutex<Shared>>) {
        let result = Self::prepare_and_start_server(&shared);
        match result {
            Ok(url) => {
                Self::log(&shared, format!("Локальная демонстрация запущена: {url}"));
                Self::set_status(&shared, "Локальная демонстрация работает");
                if let Err(error) = open::that(&url) {
                    Self::log(&shared, format!("Сервер работает, но браузер не открылся: {error}"));
                }
            }
            Err(error) => {
                Self::log(&shared, format!("ОШИБКА: {error}"));
                Self::set_status(&shared, "Не удалось запустить демонстрацию");
            }
        }
    }

    fn prepare_and_start_server(shared: &Arc<Mutex<Shared>>) -> Result<String, String> {
        let home = std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .ok_or_else(|| "Не удалось определить USERPROFILE".to_owned())?;
        let folder = home.join("Desktop").join(REPO_DIR);

        Self::log(shared, "Проверяю Git...");
        let git = Command::new("git")
            .arg("--version")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .map_err(|_| "Git не найден. Установите Git for Windows и повторите запуск".to_owned())?;
        if !git.status.success() {
            return Err("Git установлен некорректно или недоступен в PATH".to_owned());
        }

        if folder.join(".git").exists() {
            Self::log(shared, "Найдена локальная копия — выполняю git pull --ff-only");
            let output = Command::new("git")
                .args(["-C", folder.to_string_lossy().as_ref(), "pull", "--ff-only"])
                .output()
                .map_err(|e| format!("Не удалось выполнить git pull: {e}"))?;
            Self::log(shared, String::from_utf8_lossy(&output.stdout).trim().to_owned());
            if !output.status.success() {
                let error = String::from_utf8_lossy(&output.stderr);
                return Err(format!("git pull завершился с ошибкой: {}", error.trim()));
            }
        } else {
            if folder.exists() {
                return Err(format!(
                    "Папка {} уже существует, но это не Git-репозиторий. Переименуйте или удалите её",
                    folder.display()
                ));
            }
            Self::log(shared, "Клонирую приватный репозиторий на Рабочий стол...");
            let output = hide_console(&mut Command::new("git"))
                .args(["clone", REPO_URL, folder.to_string_lossy().as_ref()])
                .output()
                .map_err(|e| format!("Не удалось запустить git clone: {e}"))?;
            Self::log(shared, String::from_utf8_lossy(&output.stdout).trim().to_owned());
            if !output.status.success() {
                let error = String::from_utf8_lossy(&output.stderr);
                return Err(format!(
                    "Не удалось клонировать репозиторий. Проверьте доступ к GitHub и авторизацию Git Credential Manager: {}",
                    error.trim()
                ));
            }
        }

        Self::log(shared, "Проверяю порт 8080...");
        let listener = TcpListener::bind(("127.0.0.1", PORT))
            .map_err(|_| format!("Порт {PORT} уже занят. Закройте программу, использующую этот порт, и повторите"))?;
        drop(listener);

        Self::log(shared, "Запускаю локальный HTTP-сервер...");
        let mut child = Self::python_command(&folder)?;
        let deadline = Instant::now() + Duration::from_secs(8);
        let mut ready = false;
        while Instant::now() < deadline {
            if TcpStream::connect(("127.0.0.1", PORT)).is_ok() {
                ready = true;
                break;
            }
            if let Some(status) = child.try_wait().map_err(|e| format!("Ошибка проверки сервера: {e}"))? {
                return Err(format!("Python HTTP-сервер завершился сразу после запуска: {status}"));
            }
            thread::sleep(Duration::from_millis(200));
        }
        if !ready {
            let _ = child.kill();
            return Err("Python HTTP-сервер не ответил за 8 секунд".to_owned());
        }

        if let Ok(mut state) = shared.lock() {
            if let Some(mut old) = state.server.take() {
                let _ = old.kill();
            }
            state.server = Some(child);
        }
        Ok(format!("http://127.0.0.1:{PORT}"))
    }

    fn python_command(folder: &PathBuf) -> Result<Child, String> {
        let attempts: [(&str, &[&str]); 2] = [
            ("py", &["-3", "-m", "http.server", "8080", "--bind", "127.0.0.1", "--directory"]),
            ("python", &["-m", "http.server", "8080", "--bind", "127.0.0.1", "--directory"]),
        ];
        let mut last_error = String::new();
        for (program, args) in attempts {
            let mut command = Command::new(program);
            command.args(args).arg(folder).stdout(Stdio::null()).stderr(Stdio::null());
            match command.spawn() {
                Ok(child) => return Ok(child),
                Err(error) => last_error = error.to_string(),
            }
        }
        Err(format!(
            "Python не найден. Установите Python 3 и включите его в PATH. Подробности: {last_error}"
        ))
    }
}

impl Drop for Launcher {
    fn drop(&mut self) {
        if let Ok(mut state) = self.shared.lock() {
            if let Some(child) = state.server.as_mut() {
                let _ = child.kill();
            }
        }
    }
}

impl eframe::App for Launcher {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(250));
        let mut visuals = egui::Visuals::light();
        visuals.window_fill = egui::Color32::WHITE;
        visuals.panel_fill = egui::Color32::from_rgb(244, 247, 247);
        visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(244, 247, 247);
        visuals.widgets.noninteractive.rounding = egui::Rounding::same(12.0);
        visuals.widgets.inactive.rounding = egui::Rounding::same(14.0);
        visuals.widgets.hovered.rounding = egui::Rounding::same(14.0);
        visuals.widgets.active.rounding = egui::Rounding::same(14.0);
        visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(75, 154, 154);
        visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(75, 154, 154);
        visuals.widgets.inactive.fg_stroke.color = egui::Color32::WHITE;
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(52, 126, 128);
        visuals.widgets.hovered.fg_stroke.color = egui::Color32::WHITE;
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(38, 54, 91);
        visuals.widgets.active.fg_stroke.color = egui::Color32::WHITE;
        visuals.selection.bg_fill = egui::Color32::from_rgb(75, 154, 154);
        ctx.set_visuals(visuals);
        let (busy, status, logs) = {
            let state = self.shared.lock().expect("launcher state poisoned");
            (state.busy, state.status.clone(), state.logs.clone())
        };

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(egui::Color32::from_rgb(244, 247, 247)).inner_margin(egui::Margin::same(26.0)))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    egui::Frame::none()
                        .fill(egui::Color32::WHITE)
                        .rounding(egui::Rounding::same(12.0))
                        .inner_margin(egui::Margin::symmetric(20.0, 16.0))
                        .show(ui, |ui| {
                            ui.add_space(3.0);
                            if let Some(logo) = &self.logo {
                                let source = logo.size_vec2();
                                let scale = (280.0 / source.x).min(86.0 / source.y).min(1.0);
                                let size = source * scale;
                                ui.add(egui::Image::new((logo.id(), size)));
                            }
                            ui.add_space(8.0);
                            ui.label(egui::RichText::new("КОМПЛЕКСНЫЕ РЕШЕНИЯ ДЛЯ ПРОМЫШЛЕННОЙ ОКРАСКИ")
                                .size(10.0).strong().color(egui::Color32::from_rgb(75, 154, 154)));
                        });
                });

                ui.add_space(30.0);
                let button = |ui: &mut egui::Ui, title: &str, subtitle: &str, enabled: bool| {
                    ui.add_enabled_ui(enabled, |ui| {
                        let response = ui.add_sized(
                            [ui.available_width(), 64.0],
                            egui::Button::new(
                                egui::RichText::new(format!("{title}\n{subtitle}"))
                                    .size(15.0)
                                    .strong()
                                    .color(egui::Color32::WHITE),
                            )
                            .fill(egui::Color32::from_rgb(75, 154, 154))
                            .rounding(egui::Rounding::same(14.0)),
                        );
                        response
                    }).inner
                };

                if button(ui, "ОТКРЫТЬ САЙТ В БРАУЗЕРЕ", "Перейти на itl-mask.ru", !busy).clicked() {
                    self.start_task("Открываю сайт...", Self::open_site);
                }
                ui.add_space(12.0);
                if button(ui, "ЗАПУСТИТЬ ЛОКАЛЬНУЮ ДЕМОНСТРАЦИЮ", "Обновить сайт из GitHub и открыть localhost", !busy).clicked() {
                    self.start_task("Запускаю локальную демонстрацию...", Self::local_demo);
                }

                ui.add_space(12.0);
                if button(ui, "УСТАНОВИТЬ ЗАВИСИМОСТИ", "Автоматически установить Git и Python 3", !busy).clicked() {
                    self.start_task("Устанавливаю Git и Python...", Self::install_dependencies);
                }

                ui.add_space(22.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("СТАТУС").size(11.0).strong().color(egui::Color32::from_rgb(75, 154, 154)));
                    ui.label(egui::RichText::new(status).size(13.0).color(egui::Color32::from_rgb(38, 54, 91)));
                    if busy {
                        ui.spinner();
                    }
                });
                ui.add_space(8.0);
                ui.label(egui::RichText::new("ЖУРНАЛ РАБОТЫ").size(11.0).strong().color(egui::Color32::from_rgb(75, 154, 154)));
                egui::Frame::none()
                    .fill(egui::Color32::WHITE)
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(228, 233, 235)))
                    .rounding(egui::Rounding::same(10.0))
                    .inner_margin(10.0)
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical().max_height(150.0).stick_to_bottom(true).show(ui, |ui| {
                            for line in logs.iter().rev().take(60).rev() {
                                ui.label(egui::RichText::new(line).monospace().size(11.0).color(egui::Color32::from_rgb(71, 88, 101)));
                            }
                        });
                    });
                ui.add_space(10.0);
                ui.label(egui::RichText::new("Для локальной демонстрации также нужен доступ к приватному GitHub-репозиторию").size(10.0).color(egui::Color32::from_rgb(109, 123, 136)));
            });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([650.0, 660.0])
            .with_min_inner_size([580.0, 600.0])
            .with_title("Интехлайн — запуск сайта"),
        ..Default::default()
    };
    eframe::run_native(
        "Интехлайн — запуск сайта",
        options,
        Box::new(|cc| Ok(Box::new(Launcher::new(cc)))),
    )
}
