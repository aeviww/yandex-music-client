<div align="center">

<img src="desktop/native/icon.png" width="112" alt="mashiro" />

# mashiro

неофициальный десктоп-клиент яндекс музыки на rust и egui, без webview.

[![релиз native](https://img.shields.io/github/v/release/aeviww/yandex-music-client?filter=noweb-v*&include_prereleases&style=flat-square&label=native&color=ff0085)](https://github.com/aeviww/yandex-music-client/releases)
[![сборка](https://img.shields.io/github/actions/workflow/status/aeviww/yandex-music-client/build.yml?branch=main&style=flat-square&label=build)](https://github.com/aeviww/yandex-music-client/actions/workflows/build.yml)
[![тесты](https://img.shields.io/github/actions/workflow/status/aeviww/yandex-music-client/tests.yml?branch=main&style=flat-square&label=tests)](https://github.com/aeviww/yandex-music-client/actions/workflows/tests.yml)
[![лицензия](https://img.shields.io/badge/license-AGPL--3.0-ff0085?style=flat-square)](LICENSE)

[![rust](https://img.shields.io/badge/rust-stable-242424?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![egui](https://img.shields.io/badge/egui-0.31-242424?style=flat-square)](https://github.com/emilk/egui)
![windows](https://img.shields.io/badge/windows-x64-242424?style=flat-square)
![linux](https://img.shields.io/badge/linux-x64-242424?style=flat-square&logo=linux&logoColor=white)
![macos](https://img.shields.io/badge/macos-arm64-242424?style=flat-square&logo=apple&logoColor=white)

[![stars](https://img.shields.io/github/stars/aeviww/yandex-music-client?style=flat-square&color=ff0085)](https://github.com/aeviww/yandex-music-client/stargazers)
[![downloads](https://img.shields.io/github/downloads/aeviww/yandex-music-client/total?style=flat-square&color=ff0085)](https://github.com/aeviww/yandex-music-client/releases)
[![issues](https://img.shields.io/github/issues/aeviww/yandex-music-client?style=flat-square)](https://github.com/aeviww/yandex-music-client/issues)

[сайт](https://themashiro.cv) · [скачать](#установка) · [возможности](#возможности) · [темы](https://themashiro.cv/theme) · [сборка](#сборка)

<img src="assets/screenshots/native-01.png" alt="главная страница mashiro" width="100%" />

</div>

## о проекте

mashiro - кастомный клиент яндекс музыки с открытым исходным кодом, написанный на rust и egui. для работы не нужны node.js и webview.

код старой версии на tauri находится в ветке [`tauri`](https://github.com/aeviww/yandex-music-client/tree/tauri), её релизы помечены тегами `b1.x`. актуальные релизы native выходят под тегами `noweb-v*`.

## установка

сборки можно скачать в [релизах](https://github.com/aeviww/yandex-music-client/releases). актуальный релиз - [native 0.3.0](https://github.com/aeviww/yandex-music-client/releases/tag/noweb-v0.3.0).

| система | сборка |
| :--- | :--- |
| windows x64 | [exe](https://github.com/aeviww/yandex-music-client/releases/download/noweb-v0.3.0/mashiro-native-windows-x64.exe) |
| linux x64 | [tar.gz](https://github.com/aeviww/yandex-music-client/releases/download/noweb-v0.3.0/mashiro-native-linux-x64.tar.gz) |
| macos arm64 | [сборка из исходников](#сборка) (dmg в этом релизе отсутствует) |

на windows достаточно запустить exe, на linux - распаковать архив и запустить `mashiro`. для стриминга нужен свой аккаунт яндекс музыки; доступ к трекам зависит от подписки и доступности в сервисе.

## возможности

### воспроизведение и коллекция

- «моя волна», рекомендации, подборки по жанрам и настроениям, поиск треков, альбомов и артистов.
- lossless, 10-полосный эквалайзер, визуализация спектра и мини-плеер поверх других окон.
- очередь с поиском, перемешиванием, повтором, сохранением в плейлист и восстановлением после запуска.
- синхронизация очереди и закреплений, скрытие плейлистов, лайки и дизлайки, экспорт коллекции в json.
- локальная музыка, загрузка своих файлов в яндекс музыку и редактирование загруженных треков.
- фильтр версий треков через [fckcensor](https://github.com/Hazzz895/FckCensor), автопропуск дизлайков и метки подозрительных ai-треков по данным [slopless](https://github.com/alexeyfv/slopless). метка не является доказательством того, что трек создан ии.
- статистика прослушиваний и тайминг воспроизведения.

<table>
<tr>
<td width="50%"><img src="assets/screenshots/native-05.png" alt="плейлист и очередь" /><br /><sub>плейлист и очередь</sub></td>
<td width="50%"><img src="assets/screenshots/native-08.png" alt="поиск и подборки" /><br /><sub>поиск и подборки</sub></td>
</tr>
</table>

### тексты песен и оформление

- синхронизированные тексты с источниками яндекс музыка, lrclib, netease и lyrics.ovh.
- настройка шрифта, фона, анимаций, выравнивания и задержки строк; перевод текста.
- встроенные темы и [каталог сообщества](https://themashiro.cv/theme).
- конструктор тем с живым предпросмотром: цвета, шрифты, обои, скругления, расположение элементов интерфейса и эффекты.
- импорт и экспорт тем в json, публикация своих тем в каталог после модерации.

<img src="assets/screenshots/native-03.png" alt="полноэкранный текст песни" width="100%" />

<div align="center"><img src="assets/screenshots/native-04.png" alt="мини-плеер" width="440" /></div>

### совместное прослушивание и интеграции

- комнаты через релейный сервер или локальную сеть, синхронизация трека и очереди, чат и приглашения друзей.
- передача управления другим участникам комнаты.
- discord rich presence, настраиваемые кнопки и отображение текущего трека.
- приглушение музыки во время разговоров, управление из трея и горячие клавиши (возможности зависят от os).
- отправка ссылок на треки, уведомления о новых версиях и обновления.

<table>
<tr>
<td width="50%"><img src="assets/screenshots/native-02.png" alt="совместное прослушивание" /><br /><sub>совместное прослушивание</sub></td>
<td width="50%"><img src="assets/screenshots/native-07.png" alt="настройки приглушения" /><br /><sub>приглушение музыки</sub></td>
</tr>
<tr>
<td width="50%"><img src="assets/screenshots/native-06.png" alt="обновления" /><br /><sub>обновления</sub></td>
<td width="50%"><img src="assets/screenshots/native-09.png" alt="подборки по настроению" /><br /><sub>подборки по настроению</sub></td>
</tr>
</table>

## аккаунт mashiro

аккаунт mashiro не обязателен для прослушивания. его можно связать с приложением через [themashiro.cv](https://themashiro.cv), чтобы использовать профиль, друзей, приглашения в комнаты, каталог тем и публикацию треков по ссылке.

в настройках приватности можно отдельно управлять видимостью активности и статистики, скрыть имя и аватар или отключить связь с сайтом.

<table>
<tr>
<td width="50%"><img src="assets/screenshots/web-02.png" alt="каталог тем" /><br /><sub>каталог тем</sub></td>
<td width="50%"><img src="assets/screenshots/web-03.png" alt="профиль mashiro" /><br /><sub>профиль mashiro</sub></td>
</tr>
</table>

<details>
<summary>сайт mashiro</summary>
<br />
<img src="assets/screenshots/web-01.png" alt="главная страница themashiro.cv" width="100%" />
</details>

## приватность

- oauth-токен яндекса хранится в системном хранилище учётных данных (keyring).
- настройки и локальная история хранятся на устройстве; синхронизация активности и статистики с профилем зависит от выбранных настроек.
- аналитика включается только с согласия. отправляются тип события, версия приложения и случайный id установки, без названий треков и данных аккаунта. отключить её можно в настройках.

настройки: `%APPDATA%\.mashiro\native.json` на windows и `~/.mashiro/native.json` на linux и macos.

## сборка

понадобится [rust](https://rustup.rs/) (stable). для windows также нужны visual studio build tools с компонентами c++; для macos - xcode command line tools.

на ubuntu/debian сначала установите системные зависимости:

```bash
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libasound2-dev libpulse-dev libudev-dev libdbus-1-dev libgtk-3-dev libayatana-appindicator3-dev
```

```bash
git clone https://github.com/aeviww/yandex-music-client.git
cd yandex-music-client/desktop/native
cargo run --locked
```

релизная сборка:

```bash
cargo build --release --locked
```

готовый файл - `desktop/native/target/release/mashiro` (`mashiro.exe` на windows).

debug-сборка по умолчанию использует локальный сайт `http://127.0.0.1:3000`. чтобы работать с основным сайтом, установите переменную окружения `MASHIRO_LOCAL_SITE=0`. релизная сборка использует основной сайт.

тесты: `cargo test --locked` из `desktop/native`.

## связанные проекты

| репозиторий | описание |
| :--- | :--- |
| [mashiro-server](https://github.com/aeviww/mashiro-server) | сайт, api, авторизация, профили, друзья и каталог тем |
| [mashiro-together](https://github.com/aeviww/mashiro-together) | релейный сервер для совместного прослушивания |

## участие в разработке

если нашли баг или хотите предложить функцию, создайте [issue](https://github.com/aeviww/yandex-music-client/issues/new/choose). пулл-реквесты тоже приветствуются.

## лицензия

[agpl-3.0](LICENSE).

mashiro не является официальным клиентом яндекс музыки и не связан с ооо «яндекс». проект использует неофициальный api, поэтому некоторые функции могут зависеть от изменений на стороне сервиса.

<div align="center">

[themashiro.cv](https://themashiro.cv)

</div>
