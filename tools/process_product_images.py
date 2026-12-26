from pathlib import Path
from PIL import Image
from rembg import new_session, remove

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "assets" / "images" / "equipment"
OUTPUT = ROOT / "assets" / "images" / "processed"

# Только предметные фотографии маскировочных материалов.
# Камеры, линии и производственные фотографии намеренно не обрабатываются.
PREFIXES = ("Заглушки", "Колпачки", "Высечки", "Лента")
SUPPORTED = {".png", ".jpg", ".jpeg", ".webp"}
# Эти два кадра rembg обрабатывает некорректно, поэтому оставляем оригиналы.
EXCLUDED = {"Высечки.PNG", "Высечки 4.PNG"}

def main() -> None:
    files = sorted(
        p for p in SOURCE.iterdir()
        if p.is_file()
        and p.suffix.lower() in SUPPORTED
        and p.name.startswith(PREFIXES)
        and p.name not in EXCLUDED
    )
    if not files:
        raise SystemExit(f"Не найдены исходники для обработки: {SOURCE}")

    OUTPUT.mkdir(parents=True, exist_ok=True)
    session = new_session("u2net")

    for source in files:
        with Image.open(source) as original:
            image = original.convert("RGBA")
            result = remove(
                image,
                session=session,
                alpha_matting=True,
                alpha_matting_foreground_threshold=240,
                alpha_matting_background_threshold=10,
                alpha_matting_erode_size=10,
                post_process_mask=True,
            )
            # Не обрезаем холст: сохраняем одинаковую композицию исходника.
            destination = OUTPUT / f"{source.stem}.png"
            result.save(destination, format="PNG", optimize=True)
            print(f"OK: {source.name} -> {destination.relative_to(ROOT)}")

    print(f"Готово. Обработано изображений: {len(files)}")
    print("Исходные файлы не изменялись.")
    print(f"Обработанные PNG сохранены в: {OUTPUT.relative_to(ROOT)}")

if __name__ == "__main__":
    main()
