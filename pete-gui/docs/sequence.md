# シーケンス図

```mermaid
sequenceDiagram
    actor User
    participant GUI as pete-gui
    participant Core as pete-core
    Note over User, Core: 起動処理
    GUI ->> GUI: 設定読み込み
    alt 設定ファイルがない
        loop 起動と保存ができるまで
            GUI ->> GUI: ダイアログを表示
            User ->> GUI: 設定値を入力
            GUI ->> Core: Peteを起動
            Core -->> GUI: 結果を返却
            GUI ->> GUI: 設定ファイルを作成
        end
    else 設定ファイルがある
        GUI ->> Core: Peteを起動
        alt OK
            Core -->> GUI: 起動完了
        else Err
            Core -->> GUI: エラーを返却
            GUI ->> GUI: アラートの表示
            User ->> GUI: アラートを閉じる
            GUI ->> GUI: アプリ終了
        end
    end

    Note over User, Core: チャット処理
    User ->> GUI: プロンプト入力
    GUI ->> Core: プロンプト送信
    Note over GUI: Sending
    alt OK
        Core -->> GUI: 応答を返却
    else Err
        Core -->> GUI: エラーを返却
        GUI ->> GUI: エラーの表示
    end
    Note over GUI: Idle
    GUI ->> GUI: UIを更新
```
