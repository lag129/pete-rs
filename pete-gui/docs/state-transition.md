# 状態遷移

```rust
enum Session {
    Starting,
    Idle(Box<Pete>),
    Sending,
}
```

```mermaid
stateDiagram-v2
    [*] --> Starting
    Starting --> Idle: Peteを起動
    Idle --> Sending: 送信
    Sending --> Idle: 応答を受信
    Sending --> Idle: エラー
```

## エラー型

```rust
enum GuiError {
    Settings,
    Pete(PeteError),
}
```

| 発生場所                 | エラー               | 動作                                 |
|--------------------------|----------------------|--------------------------------------|
| 設定ファイルの読み込み   | Settings             | アラート表示し、終了する             |
| 起動（設定ファイルあり） | Pete(Initialization) | アラート表示し、終了する             |
| 起動（設定ダイアログ）   | Pete(Initialization) | ダイアログにエラー表示し、入力し直す |
| 履歴読み込み             | Pete(Database)       | エラー表示し、Idleに進む             |
| 設定ファイルの作成       | Settings             | ダイアログにエラー表示し、入力し直す |
| 送信                     | Pete(その他)         | エラー表示し、Idleに戻る             |