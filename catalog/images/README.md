# Изображения каталога

Загружай сюда фотографии товаров и оборудования через GitHub — отправлять изображения в чат не нужно

## Как называть файлы

Используй латиницу, нижний регистр, дефисы и понятное название модели или артикула

Примеры:
- wagner-sprint-2-front.webp
- wagner-sprint-2-set.webp
- wagner-pxe-automatic.webp
- wagner-spraypack-e.webp
- masking-silicone-plug-12mm.webp
- masking-cap-silicone.webp
- masking-tape-polyester.webp
- gema-electrode-article.webp

## Рекомендуемые форматы

- WebP — предпочтительный формат для фотографий
- AVIF — подходит для современных браузеров
- PNG — для изображений с прозрачным фоном
- JPG — допустим для фотографий

Рекомендуемая ширина исходника — 1000–1600 пикселей

## Как связать изображение с карточкой

После загрузки укажем относительный путь в файле catalog/products.json

Пример:

    "id": "wagner-sprint-2",
    "image": "images/wagner-sprint-2-front.webp"

Файл должен находиться по адресу catalog/images/wagner-sprint-2-front.webp

Для одной модели можно загрузить несколько ракурсов — позже добавим галерею в карточку товара

## Важно

- Не меняй идентификаторы id в products.json без необходимости — корзина использует их для сохранения выбранных позиций
- Не используй в имени файла пробелы и кириллицу
- Не загружай дубли одной фотографии
- Если на фото есть артикул или шильдик, сохрани разрешение, чтобы маркировка читалась
- Перед публикацией проверим соответствие изображения конкретной модели или позиции

## Внешние каталожные фотографии

Для первичного наполнения карточек используются изображения, размещённые на CDN производителей. Они загружаются напрямую с сайтов правообладателей, поэтому при переносе сайта или изменении адресов CDN ссылки потребуется проверить.

Источники и соответствие карточкам:

- Airless — WAGNER GA 250/400AL: https://www.wagner-group.com/en/industry/products/liquid-coating/product/ga-250al/
- AirCoat — WAGNER GM 4700AC: https://www.wagner-group.com/en/industry/products/liquid-coating/product/gm-4700ac/
- Airspray — WAGNER TOPFINISH GA 1020/1030: https://www.wagner-group.com/en/industry/products/liquid-coating/product/topfinish-ga-1020-1030/
- Поршневой насос — WAGNER Leopard 35-70: https://www.wagner-group.com/us/industry/products/liquid-coating/product/leopard-35-70/
- Диафрагменный насос — WAGNER Cobra 40-10: https://www.wagner-group.com/us/industry/products/liquid-coating/product/cobra-40-10/

- Диафрагменный насос — SAMES KREMLIN 04D140: https://www.sames.com/africa/en/product/product-04d140
- Силиконовый шнур — Euromask ETO: https://www.euromask-shop.com/en/Tubing/ETO.aspx

Изображения показываются как иллюстрации соответствующих типов оборудования и изделий, а не как подтверждение наличия конкретных моделей на складе Интехлайн. Перед коммерческой публикацией нужно подтвердить разрешение на использование каталожных изображений у поставщиков. Логотипы поставщиков в электронной переписке сами по себе не являются подтверждением лицензии на фотографии.

- GEMA spare parts — illustrative assortment for Optiselect/Optigun: https://de.banglemachinery.com/spare-parts-for-optiselect-gm03-manual-powder-gun_p51.html
- GEMA spare parts — additional components: https://www.onurmakina.net/index.php/en/category/gema-spare-parts
- Important: supplier photos may show aftermarket/compatible parts, not necessarily original GEMA stock. Exact OEM status and applicability must be verified by part number.
