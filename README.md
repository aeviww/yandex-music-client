<div align="center">

<img src="assets/icon.png" width="120" alt="иконка mashiro" />

# mashiro

неофициальный десктопный клиент яндекс музыки на vue и tauri.

<img src="assets/screenshot.png" width="900" alt="главный скриншот mashiro" />
<br>
</div>

> **v2 в разработке**
>
> приложение переписывается, точных сроков пока нет.
> если хочется просто пользоваться клиентом, скачайте [стабильный релиз из ветки `main`](https://github.com/aeviww/yandex-music-client/releases).

## скриншоты

<div align="center">
  <img src="assets/screenshots/screenshot_01.png" width="48%" alt="скриншот mashiro 1" />
  <img src="assets/screenshots/screenshot_02.png" width="48%" alt="скриншот mashiro 2" />
  <img src="assets/screenshots/screenshot_03.png" width="48%" alt="скриншот mashiro 3" />
  <img src="assets/screenshots/screenshot_04.png" width="48%" alt="скриншот mashiro 4" />
  <img src="assets/screenshots/screenshot_05.png" width="48%" alt="скриншот mashiro 5" />
  <img src="assets/screenshots/screenshot_06.png" width="48%" alt="скриншот mashiro 6" />
</div>


### режим разработки

после клонирования репозитория переключитесь на ветку `v2`:

```bash
git switch v2
cd desktop
npm install
npm run tauri:dev
```

### сборка

из папки `desktop`:

```bash
npm run tauri:build
```

готовые пакеты появятся в `desktop/src-tauri/target/release/bundle/`.

## поделиться mp3

в контекстном меню трека выберите **«Поделиться MP3»**. клиент загрузит трек на сервер публикации и скопирует ссылку на страницу, где его можно послушать или скачать.

по умолчанию используется `https://share.aevi.lol`. адрес сервера и токен можно поменять в **Настройки → Поделиться**.

## разрешения и аналитика

в **Настройки → Разрешения** можно менять режим сети, разрешать и блокировать домены, включать совместное прослушивание и публикацию треков.

аналитика выключена по умолчанию. если её включить, клиент отправляет через `analytics.aevi.lol` в PostHog версию приложения, случайный ID установки и события запуска, воспроизведения, открытия текстов и запуска «Моей волны». каждое событие отправляется один раз за запуск. при отключении аналитики ID удаляется с устройства. для сборки без аналитики задай `VITE_ANALYTICS_DISABLED=true`.

## лицензия

[AGPL-3.0-or-later](LICENSE).

Повторная передача одинакового MP3 в кэш комнаты пропускается по SHA-256 содержимого: хост сначала проверяет наличие файла, сервер возвращает прежний ID. Сервер также объединяет одинаковые одновременные загрузки. Проверка действует внутри комнаты и не открывает доступ к кэшу других комнат.
