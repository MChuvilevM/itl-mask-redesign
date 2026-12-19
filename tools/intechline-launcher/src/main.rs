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
    busy_started_at: Option<Instant>,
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
            state.busy_started_at = Some(Instant::now());
            state.status = label.to_owned();
            state.logs.push(format!("> {label}"));
        }
        let shared = Arc::clone(&self.shared);
        thread::spawn(move || {
            let started = Instant::now();
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| task(Arc::clone(&shared))));
            if result.is_err() {
                Self::log(&shared, "Внутренняя ошибка: операция аварийно завершилась");
                Self::set_status(&shared, "Внутренняя ошибка операции");
            }
            // Show the opening animation for at least 1.8 seconds, without delaying longer tasks.
            let remaining = Duration::from_millis(1800).saturating_sub(started.elapsed());
            thread::sleep(remaining);
            if let Ok(mut state) = shared.lock() {
                state.busy = false;
                state.busy_started_at = None;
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
        let git_ok = hide_console(&mut Command::new("git")).arg("--version").output()
            .map(|result| result.status.success()).unwrap_or(false);
        let python_ok = hide_console(&mut Command::new("py")).args(["-3", "--version"]).output()
            .map(|result| result.status.success()).unwrap_or(false)
            || hide_console(&mut Command::new("python")).arg("--version").output()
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
        if hide_console(&mut Command::new("winget")).arg("--version").output().is_err() {
            Self::log(&shared, "winget не найден. Открываю официальные страницы установки.");
            let _ = open::that("https://aka.ms/getwinget");
            let _ = open::that("https://git-scm.com/download/win");
            let _ = open::that("https://www.python.org/downloads/windows/");
            Self::set_status(&shared, "Установите App Installer, Git и Python по открытым ссылкам");
            return;
        }

        for (label, package_id) in missing {
            Self::log(&shared, format!("Устанавливаю {label} через winget..."));
            let output = hide_console(&mut Command::new("winget"))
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
        let git = hide_console(&mut Command::new("git"))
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
            let output = hide_console(&mut Command::new("git"))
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

        // Reuse the server started by this launcher instead of failing on its occupied port.
        let tracked_server_running = {
            let mut state = shared.lock().map_err(|_| "Не удалось проверить состояние локального сервера".to_owned())?;
            match state.server.as_mut() {
                Some(server) => match server.try_wait() {
                    Ok(None) => true,
                    Ok(Some(_)) | Err(_) => false,
                },
                None => false,
            }
        };
        if tracked_server_running && TcpStream::connect(("127.0.0.1", PORT)).is_ok() {
            Self::log(shared, "Локальный сервер уже работает — повторно использую его");
            return Ok(format!("http://127.0.0.1:{PORT}"));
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
            hide_console(&mut command);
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
        ctx.request_repaint_after(Duration::from_millis(16));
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
        let (busy, status, logs, busy_started_at) = {
            let state = self.shared.lock().expect("launcher state poisoned");
            (state.busy, state.status.clone(), state.logs.clone(), state.busy_started_at)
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
                                let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
                                let target = if response.is_pointer_button_down_on() { 0.94 } else if response.hovered() { 1.035 } else { 1.0 };
                                let animated = ctx.animate_value_with_time(response.id.with("logo-scale"), target, 0.14);
                                let image_rect = egui::Rect::from_center_size(rect.center(), size * animated);
                                ui.painter().image(logo.id(), image_rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                                if response.hovered() { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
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
                    ui.label(egui::RichText::new(status.as_str()).size(13.0).color(egui::Color32::from_rgb(38, 54, 91)));
                    if busy {
                        ui.spinner();
                    }
                });
                ui.add_space(8.0);
                ui.label(egui::RichText::new("ЖУРНАЛ РАБОТЫ").size(11.0).strong().color(egui::Color32::from_rgb(75, 154, 154)));
                egui::Frame::none()
                    .fill(egui::Color32::WHITE)
                    .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(228, 233, 235)))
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

        // Animated Intechline paint-spray splash while a task is running.
        if busy {
            ctx.request_repaint();
            let time = ctx.input(|input| input.time) as f32;
            let reveal_progress = busy_started_at
                .map(|started| started.elapsed().as_secs_f32() / 1.8)
                .unwrap_or(0.0)
                .clamp(0.0, 1.0);
            let screen = ctx.screen_rect();
            let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("intechline-startup-splash")));
            painter.rect_filled(screen, 0.0, egui::Color32::from_rgba_unmultiplied(13, 25, 39, 238));
            let card = egui::Rect::from_center_size(screen.center(), egui::vec2(470.0, 350.0));
            painter.rect_filled(card, 24.0, egui::Color32::from_rgb(248, 250, 250));
            painter.rect_stroke(card, 24.0, egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(214, 226, 228)));
            painter.text(egui::pos2(card.center().x, card.top() + 38.0), egui::Align2::CENTER_CENTER,
                "INTECHLINE", egui::FontId::proportional(15.0), egui::Color32::from_rgb(75, 154, 154));

            if let Some(logo) = &self.logo {
                let source = logo.size_vec2();
                let size = source * (300.0 / source.x).min(130.0 / source.y).min(1.0);
                let logo_rect = egui::Rect::from_center_size(egui::pos2(card.center().x - 12.0, card.center().y - 20.0), size);
                let progress = reveal_progress;
                let reveal_y = logo_rect.top() + logo_rect.height() * progress;
                let clip = egui::Rect::from_min_max(logo_rect.min, egui::pos2(logo_rect.right(), reveal_y));
                painter.with_clip_rect(clip).image(logo.id(), logo_rect,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                for i in 0..34 {
                    let seed = i as f32;
                    let x = logo_rect.left() + ((seed * 37.7 + time * 91.0).sin() * 0.5 + 0.5) * logo_rect.width();
                    let y = reveal_y + (seed * 12.9).sin() * 7.0;
                    let radius = 0.8 + ((seed * 4.1 + time * 5.0).sin() * 0.5 + 0.5) * 2.0;
                    painter.circle_filled(egui::pos2(x, y), radius, egui::Color32::from_rgba_unmultiplied(75, 154, 154, 190));
                }
            }

            let can_center = egui::pos2(card.right() - 76.0, card.center().y + 18.0);
            let bob = (time * 3.2).sin() * 4.0;
            let can = egui::Rect::from_center_size(can_center + egui::vec2(0.0, bob), egui::vec2(25.0, 58.0));
            painter.rect_filled(can, 6.0, egui::Color32::from_rgb(75, 154, 154));
            painter.rect_filled(egui::Rect::from_min_size(egui::pos2(can.center().x - 6.0, can.top() - 8.0), egui::vec2(12.0, 9.0)), 2.0, egui::Color32::from_rgb(38, 54, 91));
            for i in 0..7 {
                let phase = time * 5.0 + i as f32 * 0.8;
                let dot = egui::pos2(can.left() - 8.0 - (phase.cos() * 7.0).abs(), can.top() + 14.0 + phase.sin() * 18.0);
                painter.circle_filled(dot, 1.2 + phase.sin().abs() * 1.3, egui::Color32::from_rgb(75, 154, 154));
            }

            painter.text(egui::pos2(card.center().x, card.bottom() - 75.0), egui::Align2::CENTER_CENTER,
                status.as_str(), egui::FontId::proportional(16.0), egui::Color32::from_rgb(38, 54, 91));
            let bar = egui::Rect::from_center_size(egui::pos2(card.center().x, card.bottom() - 42.0), egui::vec2(340.0, 5.0));
            painter.rect_filled(bar, 3.0, egui::Color32::from_rgb(224, 233, 234));
            let pulse_width = 72.0;
            let pulse_x = bar.left() + ((time * 150.0) % (bar.width() + pulse_width)) - pulse_width;
            let fill = egui::Rect::from_min_max(egui::pos2(pulse_x.max(bar.left()), bar.top()), egui::pos2((pulse_x + pulse_width).min(bar.right()), bar.bottom()));
            painter.rect_filled(fill, 3.0, egui::Color32::from_rgb(75, 154, 154));
            painter.text(egui::pos2(card.center().x, card.bottom() - 18.0), egui::Align2::CENTER_CENTER,
                "ПОДГОТАВЛИВАЕМ ДЕМОНСТРАЦИЮ", egui::FontId::proportional(10.0), egui::Color32::from_rgb(112, 130, 137));
        }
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
