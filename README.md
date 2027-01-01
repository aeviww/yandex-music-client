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

[сайт](https://themashiro.cv) · [скачать](https://github.com/aeviww/yandex-music-client/releases/latest) · [все релизы](https://github.com/aeviww/yandex-music-client/releases) · [возможности](#возможности) · [темы](https://themashiro.cv/theme) · [сборка](#сборка)

<img src="assets/screenshots/native-01.png" alt="главная страница mashiro" width="100%" />

</div>

## о проекте

mashiro - кастомный клиент яндекс музыки с открытым исходным кодом, написанный на rust и egui. для работы не нужны node.js и webview.

код старой версии на tauri находится в ветке [`tauri`](https://github.com/aeviww/yandex-music-client/tree/tauri), её релизы помечены тегами `b1.x`. актуальные релизы native выходят под тегами `noweb-v*`.

## возможности

### воспроизведение

- четыре варианта качества звука, включая lossless с автоматическим выбором доступного качества. отображение кодека и битрейта.
- 10-полосный эквалайзер с пресетами, визуализация спектра по аудиосигналу и аудиореактивный фон.
- предзагрузка следующего трека, опциональное подрезание тишины в конце и автопропуск треков с дизлайком.
- очередь с поиском, перетаскиванием, перемешиванием, повтором, добавлением следующим или в конец.
- восстановление очереди, трека и позиции после перезапуска, с возможностью сразу продолжить воспроизведение.
- сохранение очереди в свой плейлист, открытие сохранённых очередей с других устройств в яндекс музыке.
- поведение в конце очереди: остановка, повтор или продолжение «моей волной».
- мини-плеер поверх других окон с настраиваемой шириной, визуализацией и основными элементами управления.

<div align="center"><img src="assets/screenshots/native-04.png" alt="мини-плеер" width="440" /></div>

### моя волна и каталог

- «моя волна» с настройками настроения, разнообразия и языка.
- волна по треку, артисту, плейлисту или жанру; сохранение станций с их настройками.
- рекомендации, новые релизы, подборки по настроению, жанры и поджанры, нейромузыка.
- поиск треков, альбомов, артистов и плейлистов с подсказками, историей и приоритетом точных совпадений.
- поиск песни по словам через genius и netease, поиск по своей библиотеке и фильтры по артисту, источнику и длительности.
- страницы артистов с популярными треками, дискографией, биографией, жанрами, фото, ссылками и статистикой.
- похожие треки, рекомендации по плейлисту, трейлеры артистов и плейлистов.

<table>
<tr>
<td width="50%"><img src="assets/screenshots/native-08.png" alt="поиск и подборки" /><br /><sub>поиск и подборки</sub></td>
<td width="50%"><img src="assets/screenshots/native-09.png" alt="подборки по настроению" /><br /><sub>подборки по настроению</sub></td>
</tr>
</table>

### коллекция и плейлисты

- любимые треки, артисты и альбомы, отдельный список дизлайков.
- создание и переименование своих плейлистов, изменение приватности, состава и порядка треков.
- скрытие плейлистов из основной коллекции с возможностью вернуть их.
- закрепление треков внутри плейлистов, а также треков, артистов, плейлистов, жанров и станций «моей волны». опциональная синхронизация закреплённых треков.
- экспорт коллекции в json с выбором разделов: плейлисты, любимые треки, артисты, альбомы, дизлайки и закрепления.
- воспроизведение локальных mp3, wav, ogg, flac, m4a и aac с чтением тегов и обложек. локальные треки доступны в общем поиске.
- загрузка своих аудиофайлов в яндекс музыку, редактирование названия и исполнителя загруженных треков.

<img src="assets/screenshots/native-05.png" alt="плейлист и очередь" width="100%" />

### фильтрация контента

- интеграция с [fckcensor](https://github.com/Hazzz895/FckCensor) для выбора версий без цензуры при воспроизведении.
- массовая замена версий треков в своих плейлистах и «мне нравится»: предварительный список, выбор треков, возможность использовать собственный файл и отмена замены состава списков. загруженные в аккаунт файлы при отмене остаются.
- пометки подозрительных ai-треков по статистике артистов из [slopless](https://github.com/alexeyfv/slopless), с выбором действия: ничего не делать, пропускать или ставить дизлайк и пропускать. пометка не означает, что трек точно создан ии.

### тексты песен

- синхронизированные тексты из яндекс музыки, lrclib, netease и lyrics.ovh с автоматическим или ручным выбором источника.
- автопрокрутка, перемотка кликом по строке, индивидуальная настройка тайминга и караоке-подсветка.
- перевод текста на русский, английский или украинский через google translate, под оригиналом или вместо него.
- настройка шрифта, размера, выравнивания, фона, свечения, анимаций и визуализатора.
- полноэкранный режим с обложкой и управлением, даже если у трека нет текста.

<img src="assets/screenshots/native-03.png" alt="полноэкранный текст песни" width="100%" />

### оформление

- встроенные светлые и тёмные темы, коллекция готовых оформлений и [каталог сообщества](https://themashiro.cv/theme).
- конструктор тем с живым предпросмотром, настройкой цветов, акцентов, шрифтов (ttf/otf), масштаба, отступов и скруглений.
- настройка боковой панели, строки поиска, расположения и видимости кнопок, плавающих панелей, высоты плеера и формы шкалы прогресса.
- обои, изображения и gif для фона и отдельных элементов, собственные анимации, эффекты снега, дождя, лепестков и светлячков.
- видеообложки при наличии у трека и доступном ffmpeg.
- создание, дублирование, импорт и экспорт тем в json, предпросмотр и установка тем из каталога, публикация своих тем через сайт.

### совместное прослушивание

- совместное прослушивание через релейный сервер или локальную сеть, создание комнаты и вход по коду или адресу.
- синхронизация трека, позиции, паузы и очереди между участниками, передача управления другому участнику.
- плавающая плашка комнаты, список участников, состояние загрузки и информация о подключении.
- приглашения друзей в комнаты и чат при входе через аккаунт mashiro и релейный сервер.
- режим «не беспокоить», настройка уведомлений и отключение приглашений от отдельных друзей.
- свой релейный сервер и возможность слушать вместе без аккаунта mashiro.

### интеграции и системные функции

- discord rich presence с настраиваемыми строками, application id, обложкой, таймером и кнопками ссылок.
- автоматическое приглушение музыки по звуку программ или микрофона, с настраиваемыми порогом, громкостью, плавностью и временем возврата.
- управление из системного трея, горячие клавиши и настраиваемые глобальные сочетания на windows.
- публикация трека по ссылке, в том числе опциональная публикация собственных mp3 на поддерживаемом сервере.
- проверка обновлений, уведомления о новых версиях и автообновления совместимых сборок.
- локальная статистика за неделю, месяц и год: история, прослушанное время, график активности, топ треков и артистов по времени или количеству воспроизведений.
- режим локальной музыки без входа, авторизация в яндекс музыке через код устройства или oauth-токен.

<table>
<tr>
<td width="50%"><img src="assets/screenshots/native-02.png" alt="совместное прослушивание" /><br /><sub>совместное прослушивание</sub></td>
<td width="50%"><img src="assets/screenshots/native-07.png" alt="настройки приглушения" /><br /><sub>приглушение музыки</sub></td>
</tr>
<tr>
<td colspan="2"><img src="assets/screenshots/native-06.png" alt="обновления" /><br /><sub>обновления</sub></td>
</tr>
</table>

некоторые возможности зависят от os и доступности сторонних сервисов. для видеообложек и нейромузыки может потребоваться ffmpeg.

## аккаунт mashiro

аккаунт mashiro не обязателен для прослушивания. его можно связать с приложением через [themashiro.cv](https://themashiro.cv), чтобы использовать профиль с именем и аватаром, друзей, приглашения в комнаты, каталог тем и публикацию треков по ссылке.

в настройках приватности можно отдельно управлять видимостью статуса онлайн, текущего трека, истории и статистики, включить режим невидимки, установить локальное имя, скрыть имя и аватар или отключить связь с сайтом.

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
