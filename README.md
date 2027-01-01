<div align="center">

<img src="assets/icon.png" width="120" alt="иконка mashiro" />

# mashiro

неофициальный десктопный клиент яндекс музыки на vue и tauri.

<img src="assets/screenshot.png" width="900" alt="главный скриншот mashiro" />
<br>
</div>

> **ветка `tauri` в разработке**
>
> приложение переписывается, точных сроков пока нет.
> если хочется просто пользоваться клиентом, скачайте [стабильный релиз](https://github.com/aeviww/yandex-music-client/releases).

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

после клонирования репозитория переключитесь на ветку `tauri`:

```bash
git switch tauri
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


## лицензия

[AGPL-3.0-or-later](LICENSE).

