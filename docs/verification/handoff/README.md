# 引き継ぎ表の記録

UX-15の[引き継ぎ表](../../specs/workflow/編集ソフト間の引き継ぎ/design.md#引き継ぎ表)を置く場所。基準案件と見本の作り方は[.prproj 見本の作成手順](../prproj-samples.md)。1回の実施ごとに、[雛形](TEMPLATE.csv)を写したCSVを1ファイル追加する。既存の表は書き換えない。

- ファイル名：`<日付>-<方向>-<基準案件ID>.csv`（例：`2026-12-01-premiere-to-cutset-A.csv`）。
- 文字コードはUTF-8、1行目は雛形と同じ見出し。1行に1要素・1場所を書く。
- 画面の写しは版管理の外（`plan/`）に置き、表には相対パスだけを書く。素材の絶対パスやユーザー名を書かない。
- 記録者の欄は役割名か、本人が選んだ名前にする。

## 列

| 見出し | 意味 | 書き方 |
| --- | --- | --- |
| `record_id` | 記録ID | `HO-YYYYMMDD-NN`。日付は `date` と同じ。全ファイルで重複させない |
| `direction` | 方向 | `cutset-to-premiere` か `premiere-to-cutset` |
| `route` | 経路 | `fcp7-xml`（FCP7 XML）か `prproj`（.prproj） |
| `base_case` | 基準案件ID | `A`、`B` など |
| `input_sha256` | 入力sha256 | 渡したファイルのsha256（小文字16進64桁） |
| `output_sha256` | 出力sha256 | 受け取り側で保存・書き出したファイルのsha256 |
| `cutset_revision` | Cutsetのコミットと作業ツリーの状態 | 例：`88e913d1 clean` |
| `premiere_environment` | Premiereの版（ビルド番号）・OS・言語設定 | 例：`25.0 (build 1) macOS 15 ja-JP` |
| `category` | 分類 | 骨格・編集の詳細・音・画・文字・整理・相手側由来 |
| `element_key` | 要素キー | [要素一覧](../../specs/workflow/編集ソフト間の引き継ぎ/requirements.md#受入条件)のキー、または `origin.*` |
| `location` | 場所 | シーケンス名／トラック番号／クリップ番号 |
| `expected` | 期待値 | 作成票の値 |
| `observed` | 観測値 | 受け取り側で見た値 |
| `judgement` | 判定 | そのまま・値違い・手直し・欠落・未確認（[判定の分類](../../specs/workflow/編集ソフト間の引き継ぎ/design.md#判定の分類と困り度)） |
| `fix_description` | 手直しの内容 | 手直しのときに書く |
| `fix_minutes` | 手直しの所要分 | 手直しのときに正の整数で書く |
| `listed_before_export` | 書き出し前の一覧に出たか | 出た・出ない・対象外 |
| `reported_after_import` | 読込後の報告に出たか | 出た・出ない・対象外 |
| `trouble_level` | 困り度 | 1・2・3 |
| `evidence_path` | 証拠の相対パス | 例：`plan/handoff/2026-12-01-A/v1-cut.png` |
| `recorder` | 記録者 | 役割名か、本人が選んだ名前 |
| `date` | 日付 | `YYYY-MM-DD` |

設計の「手直しの内容と所要分」は、時間を集計するため `fix_description` と `fix_minutes` の2列に分けた。

Cutsetが作る一覧は、Cutset→Premiereでは書き出し前の一覧、Premiere→Cutsetでは読込後の報告。相手側が作る方の列は `対象外` にしてよい。

読込・書き出しの命令（`file.import`・`file.exportInterchange`・`file.exportAaf`・`file.exportOmf`）は、文の一覧 `report` に加えて `reportEntries` を返す。各項目は分かる範囲で要素キー `key` と場所 `location`（`sequence`・`track`（`V1`・`A2`）・`clip`（トラック内で1からの番号）・`clipName`）を持ち、表の `element_key`・`location` と突き合わせられる。書き出しの場所はCutsetのシーケンス、読込の場所は受け取った文書の並び。キーの対応は `crates/interchange/src/report_keys.rs`。要素一覧に当たらない文（構造の読み飛ばし、Cutset側の効果の欠落など）はキーを持たない。

引き継ぎフォルダー（`file.exportHandoff`、書き出し ▸ 引き継ぎ用）の `04_handoff.tsv` は、雛形と同じ列で書き出し前の一覧を1行1要素・1場所に並べた下書き。方向・経路・分類・要素キー・場所・日付を埋め、判定は「未確認」、書き出し前の一覧は「出た」、読込後の報告は「対象外」にしてある。記録ID・sha256・版・観測値は記録者が埋め、名前を規則どおりにしてこのフォルダーに置く。`04_handoff.json` は同じ項目に文・件数・選んだ扱いを足したもの。

## 検査

```sh
python3 tools/handoff_records.py
python3 tools/test_handoff_records.py
```

`tools/handoff_records.py` は雛形以外のCSVをすべて読み、次を確かめる。記録がまだ無いときはその旨を出して終了コード0、問題があれば理由を出して終了コード1。

- 見出しが雛形と同じ。ファイル名の方向・基準案件と各行が一致し、1ファイル内で実施の情報（方向・経路・基準案件・sha256・版）が揃っている。
- 要素キーが要素一覧か `origin.*` にあり、分類と合っている。
- 判定・困り度・一覧の欄が決まった値。「未確認」が残っていない。「手直し」には内容と所要分がある。
- 「欠落」「値違い」は、その方向でCutsetが作る一覧に `出た`、もう一方も `出た` か `対象外`。
- 基準案件ごとに両方向の記録があり、各方向で要素一覧の全キーに判定がある。骨格（`skeleton.*`）はすべて「そのまま」。その案件に無い要素は、期待値と観測値を「なし」として判定する。

ファイルごとに行数・判定の件数・手直しの合計分を出す。この検査は記録が揃って整合していることだけを示し、Premiereで実際に開けたことは示さない。合否の数値（手直しの合計15分など）の判断はオーナーが表を見て行う。
