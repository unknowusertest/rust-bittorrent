# Сторонние компоненты

В дистрибутив входят следующие основные сторонние компоненты.

| Компонент | Версия | Лицензия | Автор / источник |
|---|---|---|---|
| librqbit | 9.1.0 | Apache-2.0 | Igor Katson, https://github.com/ikatson/rqbit |
| Tauri (tauri, tauri-build, tauri-plugin-dialog) | 2.13.x / 2.8.x / 2.9.0 | Apache-2.0 OR MIT | Tauri Programme within The Commons Conservancy, https://tauri.app |
| tray-icon / muda (трей и меню Tauri) | 0.27.0 / 0.22.2 | Apache-2.0 OR MIT | Tauri Programme within The Commons Conservancy, https://tauri.app |
| reqwest (HTTP-загрузки) | 0.13.5 | Apache-2.0 OR MIT | Sean McArthur, https://github.com/seanmonstar/reqwest |
| Tokio (асинхронная среда) | 1.54.2 | MIT | Tokio Contributors, https://tokio.rs |
| Tiny5 (пиксельный шрифт нью ретро) | 2022–2024 | SIL OFL 1.1 | The Tiny5 Project Authors, https://github.com/Gissio/font_tiny5 |
| Svelte | 5.61.0 | MIT | Svelte Contributors, https://svelte.dev |
| Vite (среда сборки и полифилы в бандле) | 8.4.3 | MIT | VoidZero Inc. и Vite contributors, https://vite.dev |
| WebView2 Runtime | системный | лицензия Microsoft | Microsoft, https://developer.microsoft.com/microsoft-edge/webview2/ |

Rust-зависимости перечислены в `Cargo.lock`; их лицензии — в метаданных соответствующих крейтов на crates.io. Копии полных текстов лицензий находятся в папке [`licenses/`](../licenses/).

WebView2 Runtime не распространяется вместе с приложением: используется установленный в системе runtime.
