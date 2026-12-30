<div align="center">

# markdown-memory-curator-rs

<img src="docs/hero.zh-TW.png" alt="markdown-memory-curator 掃描 Markdown 筆記庫、提出要移除的重複行，並且只在你核准該檔案的 ID 之後才改寫" width="820"/>

[![license](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
![rust](https://img.shields.io/badge/rust-1.89%2B-orange)
![dependencies](https://img.shields.io/badge/dependencies-0-brightgreen)
![platform](https://img.shields.io/badge/platform-unix-lightgrey)

[English](README.md) · **繁體中文** · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md)

</div>

## markdown-memory-curator-rs 是什麼？

markdown-memory-curator-rs 用來審查本機 Markdown 筆記庫裡重複的筆記與變更紀錄。它先列出打算移除的內容，然後等你決定；只有在你核准某個檔案的 ID 之後，才會改寫那個檔案。執行檔只用 Rust 標準函式庫，可在 Unix 上以 Rust 1.89 以上版本建置，不需要模型、網路服務或腳本執行環境。

## 快速上手

```sh
# 1. 建置（不需要下載任何 crate）
cargo build --locked --offline
tool=target/debug/markdown-memory-curator-rs

# 2. 掃描筆記庫並更新待審清單，不會改寫任何筆記
"$tool" --vault ./notes nightly

# 3. 隨時可以再看一次已儲存的清單
"$tool" --vault ./notes status

# 4. 核准你同意的項目
"$tool" --vault ./notes approve ID1 ID2
```

把 `ID1 ID2` 換成待審清單第一欄的值。清單每一行包含 ID、路徑和原始行號，最後一行是筆數：

```text
3f9c1a7b2d4e5f60	notes/a.md	remove lines [3]
pending=1
```

核准之前，請先確認路徑和行號。第 2 步可以交給你慣用的排程器執行，第 4 步請保留給人親自操作。

## 指令

```text
markdown-memory-curator-rs [--vault DIR] propose|nightly|status|approve ID...
```

| 指令 | 作用 |
|---|---|
| `propose` | 掃描筆記庫並換掉整份待審清單，不改寫筆記。 |
| `nightly` | 和 `propose` 做同樣的掃描，名稱是為排程執行而取的。 |
| `status` | 印出已儲存的待審清單，不重新掃描。 |
| `approve ID...` | 先拿整批選取的項目和一次全新的掃描比對，再逐一備份並改寫檔案。 |

| 選項 | 預設值 | 說明 |
|---|---|---|
| `--vault DIR` | 目前的目錄 | 要處理的筆記庫，必須寫在指令之前。 |
| `--help`、`-h` | — | 印出用法。 |

每個 ID 對應一個檔案；檔案的路徑或內容一變，ID 也會跟著變。`approve` 會拒絕不認得的 ID、不在已儲存清單裡的 ID，以及清單產生後檔案又被改過的項目。選取的 ID 只要有一個檢查不合格，就什麼都不會寫入。

## 哪些算是重複

掃描會遞迴走訪可見的 Markdown 檔（`.md`），略過符號連結，也略過名稱以點開頭的項目。檔案必須是有效的 UTF-8。

- 同一個段落內，第一個相符的頂層項目符號行（`- `、`* ` 或 `+ `）或獨立的單行筆記會保留，之後重複出現的才會被提案移除。
- 比對時忽略行尾空白。
- 標題行，或 `---`、`===` 這類分隔線，會開始新的段落並重設比對。
- 圍欄程式碼區塊、檔案開頭的 front matter 和縮排文字一律不動。項目符號行後面若接著縮排的延續行，也不會處理。
- 保留下來的行會逐位元組原樣保留，包含換行字元。

這是以「行」為單位的審查輔助工具。遇到結構複雜的清單或刻意重複的內容，請仔細看過提案再核准。

## 儲存與復原

| 筆記庫內的路徑 | 內容 |
|---|---|
| `.curator/` | 狀態目錄。工具執行期間會上鎖，此時再執行一次會回報 `vault is busy`。 |
| `.curator/pending.tsv` | 待審清單：ID、路徑、要移除的行號。 |
| `.curator/backups/ID.md` | 每個核准檔案的完整備份，在取代之前寫入。 |

- 如果同名備份已經存在而且內容不同，改寫會停下來。
- 檔案會先在目的目錄內暫存、同步，再以重新命名的方式換上去，筆記原本的權限也會保留。
- 核准以單一檔案為單位，不會只寫一半；但後面的檔案出錯時，前面已核准的變更不會收回。
- 核准期間請不要用其他編輯器動這些檔案。
- 想撤銷某次核准，請比對備份與目前的檔案、把內容還原，再執行一次 `propose`。

筆記庫和備份都請妥善保管，不要公開。

## 開發

```sh
cargo test --locked --offline
cargo clippy --locked --offline --all-targets -- -D warnings
```

測試使用暫存的筆記庫，涵蓋重複掃描、選擇性核准、過期提案、備份衝突，以及備份內容是否逐位元組相同。這個 crate 禁用 `unsafe`。

## 授權

MIT 授權，詳見 [LICENSE](LICENSE)。
