<div align="center">

# markdown-memory-curator-rs

<img src="docs/hero.ko.png" alt="markdown-memory-curator는 Markdown 볼트를 검사해 삭제할 중복 줄을 제안하고, 파일의 ID를 승인한 뒤에만 고쳐 쓴다" width="820"/>

[![license](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
![rust](https://img.shields.io/badge/rust-1.89%2B-orange)
![dependencies](https://img.shields.io/badge/dependencies-0-brightgreen)
![platform](https://img.shields.io/badge/platform-unix-lightgrey)

[English](README.md) · [繁體中文](README.zh-TW.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · **한국어**

</div>

## markdown-memory-curator-rs란?

markdown-memory-curator-rs는 로컬 Markdown 볼트에서 중복된 노트와 변경 기록 항목을 검토하는 도구입니다. 무엇을 삭제할지 먼저 목록으로 보여 주고 기다리며, 파일의 ID를 승인했을 때에만 그 파일을 고쳐 씁니다. 실행 파일은 Rust 표준 라이브러리만 사용합니다. Unix에서 Rust 1.89 이상으로 동작하며 모델, 네트워크 서비스, 스크립트 런타임이 필요 없습니다.

## 빠른 시작

```sh
# 1. 빌드 (내려받을 크레이트 없음)
cargo build --locked --offline
tool=target/debug/markdown-memory-curator-rs

# 2. 볼트를 검사하고 검토 목록을 갱신합니다. 노트는 고쳐 쓰지 않습니다
"$tool" --vault ./notes nightly

# 3. 저장된 목록은 언제든 다시 볼 수 있습니다
"$tool" --vault ./notes status

# 4. 동의하는 항목을 승인합니다
"$tool" --vault ./notes approve ID1 ID2
```

`ID1 ID2`는 검토 목록 첫 번째 열의 값으로 바꾸세요. 목록의 각 줄에는 ID, 경로, 원래 줄 번호가 있고 마지막 줄에는 개수가 표시됩니다.

```text
3f9c1a7b2d4e5f60	notes/a.md	remove lines [3]
pending=1
```

승인하기 전에 경로와 줄 번호를 확인하세요. 2단계는 원하는 스케줄러에서 실행하고, 4단계는 사람이 직접 실행하세요.

## 명령

```text
markdown-memory-curator-rs [--vault DIR] propose|nightly|status|approve ID...
```

| 명령 | 하는 일 |
|---|---|
| `propose` | 볼트를 검사하고 검토 목록을 새로 씁니다. 노트는 고쳐 쓰지 않습니다. |
| `nightly` | `propose`와 같은 검사입니다. 예약 실행용 이름입니다. |
| `status` | 검사 없이 저장된 검토 목록을 출력합니다. |
| `approve ID...` | 선택한 항목 전체를 새 검사 결과와 대조한 뒤 파일마다 백업하고 고쳐 씁니다. |

| 옵션 | 기본값 | 의미 |
|---|---|---|
| `--vault DIR` | 현재 디렉터리 | 작업할 볼트. 명령보다 앞에 적습니다. |
| `--help`, `-h` | — | 사용법을 출력합니다. |

ID 하나는 파일 하나에 해당하며, 파일의 경로나 내용이 바뀌면 ID도 바뀝니다. `approve`는 알 수 없는 ID, 저장된 목록에 없는 ID, 목록을 만든 뒤 파일이 바뀐 항목을 거부합니다. 선택한 ID 중 하나라도 이 확인을 통과하지 못하면 아무것도 쓰지 않습니다.

## 중복으로 보는 기준

검사는 보이는 Markdown 파일(`.md`)을 재귀적으로 살핍니다. 심볼릭 링크와 이름이 점으로 시작하는 항목은 건너뜁니다. 파일은 올바른 UTF-8이어야 합니다.

- 같은 섹션 안에서는 처음 나온 최상위 글머리 기호 줄(`- `, `* `, `+ `)이나 독립된 한 줄짜리 노트를 남기고, 그 뒤에 반복되는 줄을 삭제 대상으로 제안합니다.
- 비교할 때 줄 끝의 공백은 무시합니다.
- 제목 줄이나 `---`, `===` 줄이 나오면 새 섹션이 시작되고 비교가 초기화됩니다.
- 펜스 코드 블록, 파일 맨 앞의 프런트 매터, 들여쓴 텍스트는 건드리지 않습니다. 들여쓴 이어지는 줄이 뒤따르는 글머리 기호 줄도 그대로 둡니다.
- 남는 줄은 줄바꿈 문자까지 바이트 단위로 그대로 유지됩니다.

이 도구는 줄 단위 검토 보조 도구입니다. 복잡한 목록이나 의도적인 반복은 제안 내용을 꼼꼼히 읽어 보세요.

## 저장과 복구

| 볼트 안의 경로 | 내용 |
|---|---|
| `.curator/` | 상태 디렉터리. 도구가 실행되는 동안 잠기며, 그 사이에 다시 실행하면 `vault is busy`라고 알립니다. |
| `.curator/pending.tsv` | 검토 목록: ID, 경로, 삭제할 줄 번호. |
| `.curator/backups/ID.md` | 승인한 파일마다 교체 전에 기록하는 원본 그대로의 사본. |

- 같은 이름의 백업이 이미 있고 내용이 다르면 고쳐 쓰기를 중단합니다.
- 파일은 대상 디렉터리 안에서 스테이징하고 동기화한 뒤 이름을 바꿔 교체하며, 노트의 권한은 유지됩니다.
- 승인은 파일 단위로 원자적입니다. 뒤쪽 파일에서 오류가 나도 앞서 승인한 변경은 적용된 채로 남습니다.
- 승인하는 동안에는 다른 편집기로 파일을 건드리지 마세요.
- 승인을 되돌리려면 백업과 현재 파일을 비교해 내용을 복원한 다음 `propose`를 다시 실행하세요.

볼트와 백업은 외부에 공개하지 말고 보관하세요.

## 개발

```sh
cargo test --locked --offline
cargo clippy --locked --offline --all-targets -- -D warnings
```

테스트는 임시 볼트를 사용하며 반복 검사, 선택적 승인, 오래된 제안, 백업 충돌, 백업의 바이트 단위 일치를 다룹니다. 이 크레이트는 `unsafe` 코드를 금지합니다.

## 라이선스

MIT 라이선스입니다. [LICENSE](LICENSE)를 참고하세요.
