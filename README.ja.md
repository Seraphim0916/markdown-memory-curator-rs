<div align="center">

# markdown-memory-curator-rs

<img src="docs/hero.ja.png" alt="markdown-memory-curator は Markdown ボールトを走査して削除候補の重複行を提案し、ファイルの ID が承認されてはじめて書き換える" width="820"/>

[![license](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
![rust](https://img.shields.io/badge/rust-1.89%2B-orange)
![dependencies](https://img.shields.io/badge/dependencies-0-brightgreen)
![platform](https://img.shields.io/badge/platform-unix-lightgrey)

[English](README.md) · [繁體中文](README.zh-TW.md) · [简体中文](README.zh-CN.md) · **日本語** · [한국어](README.ko.md)

</div>

## markdown-memory-curator-rs とは？

markdown-memory-curator-rs は、ローカルの Markdown ボールトにある重複したメモや変更履歴の項目をレビューするためのツールです。削除する候補を一覧にしたうえで待機し、ファイルの ID を承認したときにだけ、そのファイルを書き換えます。実行ファイルが使うのは Rust の標準ライブラリだけです。Unix 上の Rust 1.89 以降で動作し、モデルもネットワークサービスもスクリプトのランタイムも必要ありません。

## クイックスタート

```sh
# 1. ビルド（クレートのダウンロードは不要）
cargo build --locked --offline
tool=target/debug/markdown-memory-curator-rs

# 2. ボールトを走査してレビュー一覧を更新する。メモは書き換えない
"$tool" --vault ./notes nightly

# 3. 保存済みの一覧はいつでも読み直せる
"$tool" --vault ./notes status

# 4. 納得した項目を承認する
"$tool" --vault ./notes approve ID1 ID2
```

`ID1 ID2` は、レビュー一覧の 1 列目の値に置き換えてください。一覧の各行には ID、パス、元の行番号が並び、最後に件数が表示されます。

```text
3f9c1a7b2d4e5f60	notes/a.md	remove lines [3]
pending=1
```

承認する前に、パスと行番号を確認してください。手順 2 はお好みのスケジューラから実行し、手順 4 は人が対話的に行うようにしてください。

## コマンド

```text
markdown-memory-curator-rs [--vault DIR] propose|nightly|status|approve ID...
```

| コマンド | 動作 |
|---|---|
| `propose` | ボールトを走査し、レビュー一覧を置き換えます。メモは書き換えません。 |
| `nightly` | `propose` と同じ走査です。定期実行向けの名前です。 |
| `status` | 走査せずに、保存済みのレビュー一覧を表示します。 |
| `approve ID...` | 選択した項目すべてを新しい走査結果と照合してから、ファイルごとにバックアップして書き換えます。 |

| オプション | 既定値 | 意味 |
|---|---|---|
| `--vault DIR` | カレントディレクトリ | 対象のボールト。コマンドより前に指定します。 |
| `--help`、`-h` | — | 使い方を表示します。 |

ID は 1 つにつき 1 ファイルを表し、ファイルのパスか内容が変わると ID も変わります。`approve` は、未知の ID、保存済みの一覧にない ID、一覧の作成後にファイルが変更された項目を拒否します。選択した ID のうち 1 つでもこの確認に通らなければ、何も書き込みません。

## 重複とみなす条件

走査では、可視の Markdown ファイル（`.md`）を再帰的にたどります。シンボリックリンクと、名前がドットで始まるものは対象外です。ファイルは有効な UTF-8 である必要があります。

- 同じセクション内では、最初に現れたトップレベルの箇条書き（`- `、`* `、`+ `）または独立した 1 行のメモを残し、それ以降の同じ行を削除候補にします。
- 比較では行末の空白を無視します。
- 見出し行、または `---` や `===` の行で新しいセクションが始まり、比較はリセットされます。
- フェンス付きコードブロック、ファイル先頭のフロントマター、インデントされたテキストには手を付けません。インデントされた継続行が続く箇条書きも対象外です。
- 残す行は、改行コードも含めてバイト単位でそのまま保持します。

これは行単位のレビュー補助ツールです。複雑なリストや意図的な繰り返しについては、提案内容をよく確認してください。

## 保存と復元

| ボールト内のパス | 内容 |
|---|---|
| `.curator/` | 状態ディレクトリ。ツールの実行中はロックされ、同時にもう一度実行すると `vault is busy` と報告されます。 |
| `.curator/pending.tsv` | レビュー一覧（ID、パス、削除する行番号）。 |
| `.curator/backups/ID.md` | 承認した各ファイルの完全なコピー。置き換えの前に書き込まれます。 |

- 同じ名前のバックアップがすでにあり、内容が異なる場合は書き換えを中止します。
- ファイルは書き込み先のディレクトリ内でステージし、同期してからリネームします。メモのパーミッションは維持されます。
- 承認はファイル単位でアトミックです。あとのファイルでエラーが起きても、それより前の承認は適用されたままになります。
- 承認の最中は、ほかのエディタで編集しないでください。
- 承認を取り消すには、バックアップと現在のファイルを比較して内容を戻し、もう一度 `propose` を実行します。

ボールトとバックアップは非公開のまま保管してください。

## 開発

```sh
cargo test --locked --offline
cargo clippy --locked --offline --all-targets -- -D warnings
```

テストは一時的なボールトを使い、繰り返しの走査、選択的な承認、古くなった提案、バックアップの衝突、バックアップがバイト単位で一致することを確認します。このクレートは `unsafe` を禁止しています。

## ライセンス

MIT ライセンスです。[LICENSE](LICENSE) をご覧ください。
