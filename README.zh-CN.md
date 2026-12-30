<div align="center">

# markdown-memory-curator-rs

<img src="docs/hero.zh-CN.png" alt="markdown-memory-curator 扫描 Markdown 笔记库，提出要删除的重复行，并且只在你批准该文件的 ID 之后才改写" width="820"/>

[![license](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
![rust](https://img.shields.io/badge/rust-1.89%2B-orange)
![dependencies](https://img.shields.io/badge/dependencies-0-brightgreen)
![platform](https://img.shields.io/badge/platform-unix-lightgrey)

[English](README.md) · [繁體中文](README.zh-TW.md) · **简体中文** · [日本語](README.ja.md) · [한국어](README.ko.md)

</div>

## markdown-memory-curator-rs 是什么？

markdown-memory-curator-rs 用来审查本地 Markdown 笔记库中重复的笔记和更新日志条目。它先列出打算删除的内容，然后等你决定；只有在你批准某个文件的 ID 之后，才会改写那个文件。可执行文件只用 Rust 标准库，可在 Unix 上用 Rust 1.89 及以上版本构建，不需要模型、网络服务或脚本运行时。

## 快速上手

```sh
# 1. 构建（不需要下载任何 crate）
cargo build --locked --offline
tool=target/debug/markdown-memory-curator-rs

# 2. 扫描笔记库并刷新待审列表，不会改写任何笔记
"$tool" --vault ./notes nightly

# 3. 随时可以再看一遍已保存的列表
"$tool" --vault ./notes status

# 4. 批准你同意的条目
"$tool" --vault ./notes approve ID1 ID2
```

把 `ID1 ID2` 换成待审列表第一列的值。列表每一行包含 ID、路径和原始行号，最后一行是条目数：

```text
3f9c1a7b2d4e5f60	notes/a.md	remove lines [3]
pending=1
```

批准之前，请先核对路径和行号。第 2 步可以交给你常用的调度器运行，第 4 步请保留给人亲自操作。

## 命令

```text
markdown-memory-curator-rs [--vault DIR] propose|nightly|status|approve ID...
```

| 命令 | 作用 |
|---|---|
| `propose` | 扫描笔记库并替换整份待审列表，不改写笔记。 |
| `nightly` | 与 `propose` 做同样的扫描，名字是为定时运行起的。 |
| `status` | 打印已保存的待审列表，不重新扫描。 |
| `approve ID...` | 先把整批选中的条目与一次全新的扫描核对，再逐个备份并改写文件。 |

| 选项 | 默认值 | 说明 |
|---|---|---|
| `--vault DIR` | 当前目录 | 要处理的笔记库，必须写在命令之前。 |
| `--help`、`-h` | — | 打印用法。 |

每个 ID 对应一个文件；文件的路径或内容一变，ID 也随之改变。`approve` 会拒绝未知的 ID、不在已保存列表中的 ID，以及列表生成之后文件又被修改过的条目。选中的 ID 只要有一个没通过检查，就什么都不会写入。

## 哪些算重复

扫描会递归遍历可见的 Markdown 文件（`.md`），跳过符号链接，也跳过名称以点开头的条目。文件必须是有效的 UTF-8。

- 同一小节内，第一个匹配的顶层列表项（`- `、`* ` 或 `+ `）或独立的单行笔记会保留，之后重复出现的才会被提议删除。
- 比较时忽略行尾空白。
- 标题行，或 `---`、`===` 这样的分隔线，会开始新的小节并重置比较。
- 围栏代码块、文件开头的 front matter 和缩进文本一律不动。列表项后面如果跟着缩进的续行，也不会处理。
- 保留下来的行逐字节原样保留，包括换行符。

这是一个以“行”为单位的审查辅助工具。遇到结构复杂的列表或有意的重复，请仔细看过提议再批准。

## 存储与恢复

| 笔记库内的路径 | 内容 |
|---|---|
| `.curator/` | 状态目录。工具运行期间会加锁，此时再次运行会报告 `vault is busy`。 |
| `.curator/pending.tsv` | 待审列表：ID、路径、要删除的行号。 |
| `.curator/backups/ID.md` | 每个已批准文件的完整备份，在替换之前写入。 |

- 如果同名备份已经存在且内容不同，改写会停止。
- 文件先在目标目录内暂存、同步，再通过重命名替换，笔记原有的权限也会保留。
- 批准以单个文件为单位，不会只写一半；但后面的文件出错时，前面已批准的更改不会撤回。
- 批准期间请不要用其他编辑器改动这些文件。
- 想撤销某次批准，请对比备份与当前文件、恢复内容，再运行一次 `propose`。

笔记库和备份都请妥善保管，不要公开。

## 开发

```sh
cargo test --locked --offline
cargo clippy --locked --offline --all-targets -- -D warnings
```

测试使用临时笔记库，覆盖重复扫描、选择性批准、过期提议、备份冲突，以及备份内容是否逐字节一致。这个 crate 禁用 `unsafe`。

## 许可证

MIT 许可证，详见 [LICENSE](LICENSE)。
