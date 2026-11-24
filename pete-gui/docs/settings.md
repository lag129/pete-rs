# 設定ファイル

- `~/.config/pete/settings.json`から読み込む

```json
{
  "url": "http://localhost:8080",
  "model": "model-name",
  "font_size": 16
}
```

```rust
#[derive(Serialize, Deserialize)]
struct Settings {
    url: String,
    model: String,

    #[serde(default = "default_font_size")]
    font_size: f32,
}
```

- `font_size`がなければ16とする

## 起動時

- 初回起動時に設定ファイルがなければ作成する
- 設定ファイルが読み込めない場合、起動失敗とする

## 入力チェック

保存ボタンを押したときに確かめる。

- URLかモデル名が空なら、保存しない
- 保存する前にPeteを起動し、失敗したらダイアログにエラーを表示して入力し直してもらう
- 起動できたら設定ファイルを作成する
