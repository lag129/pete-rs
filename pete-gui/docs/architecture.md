# アーキテクチャ

## ディレクトリ構成

```
src/
 ├── main.rs
 ├── chat.rs
 └── settings.rs
```

## ライブラリ構成

```mermaid
flowchart LR
    cli("pete-cli")
    gui("pete-gui")
    core("pete-core")
    data("ローカルLLM / SQLite")
    cli --> core
    gui --> core
    core --> data
```

- `pete-gui`は、`pete-core`を使用してローカルLLMとのやり取りを行う

### 外部ライブラリ

- gpui-kit
- serde
- serde_json
- rust-i18n
- sys-locale

## スレッド

- UI上から`pete-core`の`chat()`を非同期処理で呼び出す
- `Arc<Mutex<Pete>>`で値を保持し、送信時に複製してバックグラウンドへ渡す
