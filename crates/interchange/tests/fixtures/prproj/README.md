# .prproj の見本

[prproj案件の読込（IO-57）](../../../../../docs/specs/media-delivery/prproj案件の読込/tasks.md#具体的な試験)と[編集ソフト間の引き継ぎ（UX-15）](../../../../../docs/specs/workflow/編集ソフト間の引き継ぎ/tasks.md#具体的な試験)の試験が読む見本の置き場所。見本は見本作成者が[作成手順](../../../../../docs/verification/prproj-samples.md)に沿って作り、開発者が登録する。

## 置くもの

見本1件につき、同じ案件から作った次のファイルを同じ名前の先頭部分でそろえる。

| ファイル | 中身 |
| --- | --- |
| `sNN-<内容>.prproj` | 見本の案件ファイル（gzip のまま） |
| `sNN-<内容>.xml` | 同じ案件から書き出した FCP7 XML |
| `sNN-<内容>.otio` | 同じ案件から書き出した OpenTimelineIO（書き出せる版のとき） |
| `sNN-<内容>.sheet.md` | 作成票（意図した値の一覧） |
| `sNN-<内容>.prproj.attribution` | 来歴（[雛形](TEMPLATE.attribution.txt)を写して埋める） |

- 名前の例：`s01-minimal`、`s02-tracks`、`s10-v26`。基準案件は `base-a`、`base-b`。
- 名前に製品名（`premiere`・`adobe`）を入れない。`cargo xtask assets` が拒否する。
- 素材（動画・音声）は置かない。素材は `cargo xtask fixtures` で再生成し、来歴にその命令を書く。

## 200 KB を超える見本

1ファイルでも 200 KB を超える見本は、このフォルダーに置かない。コーパス用のリポジトリにコミットし、試験はコミットと sha256 を固定して取得する。リポジトリの名前と公開範囲はオーナーが決める（[#5](https://github.com/hoshima-ut/cutset/issues/5)）。決まるまでは、作成者の共通フォルダー `/Users/Shared/cutset-handoff/` に置いたままにし、コミットしない。

## 個人情報

見本・XML・OTIO・作成票・来歴のどこにも、個人を指す情報を入れない。

- 素材と案件は共通のパス `/Users/Shared/cutset-handoff/` の下で作る。それ以外のホームディレクトリ（ユーザー名を含むパス）を含めない。
- `.local` で終わるコンピューター名、メールアドレス、本名（本人が公開に同意した表記を除く）を含めない。
- 試験 `prproj::fixtures::no_personal_paths` が、このフォルダーのすべてのファイル（`.prproj` は展開して）を調べる。

```sh
RUST_MIN_STACK=16777216 cargo test --locked -p filmcraft-interchange --test it -- prproj::fixtures
```

## 来歴と ATTRIBUTION.md

`.prproj` は `cargo xtask assets` の対象。登録する変更で、来歴ファイル（`<見本>.prproj.attribution`）と `ATTRIBUTION.md` の行を同時に加える。XML・OTIO・作成票は同じ来歴ファイルに sha256 とファイル名を書く。

`ATTRIBUTION.md` の「Asset files」の表に加える行の記入例：

```text
| `crates/interchange/tests/fixtures/prproj/s01-minimal.prproj` | <作成者が公開に同意した表記> | Original work: sample 1 of IO-57, made from Cutset synthetic media under /Users/Shared/cutset-handoff/ (with s01-minimal.xml, s01-minimal.otio, s01-minimal.sheet.md) | MIT OR Apache-2.0 |
```

登録の前に次を通す。

```sh
cargo xtask assets
RUST_MIN_STACK=16777216 cargo test --locked -p filmcraft-interchange --test it -- prproj
```
