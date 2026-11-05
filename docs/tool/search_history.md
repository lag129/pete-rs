# search_history
ユーザからのプロンプトの内容から、SQLiteに保存されている会話履歴を検索する

```json
{
    "type": "function",
    "function": {
        "name": "search_history",
        "description": "Search past conversations for messages containing any of the keywords. Use this when the user refers to something discussed before.",
        "parameters": {
            "type": "object",
            "required": ["keywords"],
            "properties": {
                "keywords": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Keywords to search. It is also possible to include synonyms and related terms."
                }
            }
        }
    }
}
```

## 返却結果の方針
- 検索結果は10件まで送る
    - 新しい順で返す
    - 直近6件はプロンプトとして送るため、検索ではその6件を除く
    - 複数キーワードの場合は、重複を除き新しい順に10件送る
- 結果がない（0件の）場合、空列を返す
- ESCAPE句を使ってエスケープ
- 結果の形式はJSONで、`role`, `content`, `created_at`とする
