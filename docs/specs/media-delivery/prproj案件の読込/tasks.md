# prproj案件の読込の作業・試験（IO-57）

[要件](requirements.md) ・ [設計](design.md) ・ [作業・試験](tasks.md) ・ [分野一覧](../README.md)

## 実装と検証

ハーネスの作業IDは `BUILD-IO-57`、受入IDは `AC-IO-57`。着手は[UX-15](../../workflow/編集ソフト間の引き継ぎ/design.md#段階と出口)のH1判定の後。段階ごとに次の作業・受入・検査をグラフに登録する。packageは `filmcraft-interchange`、testは `it`。試験は `tests/it/prproj/` の下にモジュールを分け（1クレート1バイナリ）、`min_tests` は登録時点の通過件数にする。craft-libs側の試験は craft-libs の手順で回し、Cutset側では接続と照合の試験を回す。

| 作業ID | 先行 | 受入ID | 検査ID（絞り込み） |
| --- | --- | --- | --- |
| `PRPROJ-CONTAINER` | `HARNESS-CONTRACT` | `PRPROJ-REJECTS` | `PRPROJ-CONTAINER-TESTS`（`prproj::container::`） |
| `PRPROJ-HOSTILE` | `PRPROJ-CONTAINER` | `PRPROJ-REJECTS` | `PRPROJ-HOSTILE-TESTS`（`prproj::hostile::`） |
| `PRPROJ-SKELETON` | `PRPROJ-CONTAINER` | `PRPROJ-MATCHES-XML` | `PRPROJ-SKELETON-TESTS`（`prproj::skeleton::`） |
| `PRPROJ-DETAIL` | `PRPROJ-SKELETON` | `PRPROJ-MATCHES-XML` | `PRPROJ-DETAIL-TESTS`（`prproj::detail::`） |
| `PRPROJ-EFFECTS` | `PRPROJ-DETAIL` | `PRPROJ-MATCHES-XML` | `PRPROJ-EFFECTS-TESTS`（`prproj::effects::`） |

`AC-IO-57` には上の5つの検査をすべて登録する。試験は関係で書く（「見本Nの報告に要素キーXが含まれない」「許可表にない版は拒否する」）。件数や版の文字列そのものは確かめない。新しい版の見本で読込が失敗したら、その見本と失敗する試験を先に加えてから直す。

各作業の完了判定：

```sh
cargo fmt --check
cargo clippy -p filmcraft-interchange --all-targets -- -D warnings
cargo test --locked -p filmcraft-interchange --test it -- prproj::<段階>::
cargo xtask layers   # 依存を加えたとき
cargo xtask wasm     # interchange はL2
cargo xtask assets   # 見本を加えたとき
python3 tools/cutset_harness.py run PRPROJ-<段階>   # コミット済みのクリーンな作業ツリーで
```

- [x] 見本の受け入れ準備（[#5](https://github.com/hoshima-ut/cutset/issues/5)）：置き場所の[説明](../../../../crates/interchange/tests/fixtures/prproj/README.md)と来歴の[雛形](../../../../crates/interchange/tests/fixtures/prproj/TEMPLATE.attribution.txt)、見本作成者向けの[作成手順](../../../verification/prproj-samples.md)（作成票の様式を含む）、試験 `prproj::fixtures::no_personal_paths`（合成した見本で、ユーザー名入りのパス・`.local` のホスト名・メールアドレスを失敗にし、共通パスだけなら通す）を置いた。200 KB を超える見本を置くコーパス用リポジトリの名前と公開範囲はオーナーの判断待ち。
- [ ] 見本の作成と登録（[#7](https://github.com/hoshima-ut/cutset/issues/7)）：見本1〜10を受け取り、来歴・`ATTRIBUTION.md`・`cargo xtask assets`・個人情報の検査を通して登録する。
- [x] P1 容器と版（2026-12-02）：受け取った見本1件（版45、sha256 `1005a961…949f`）から構造を学び、`crates/interchange/src/prproj/` に実装した。展開は64 MiB／512 MiBの上限と検査値の確認、複数メンバーと末尾データの拒否。XMLは文書型宣言を拒否し、ノード数を1,600万に制限する（見本は2,686要素で、展開後の上限から逆算した値。見本の4倍では実際の案件が通らない）。版は `Project/@Version` を許可表（版・見本のsha256・確認日）で判定し、未確認の版は値を示して拒否する。木構造：未知の節点は保持しない。読込は確認済みの経路だけをたどり、IO-58で書き出しに着手するときに改めて決める。見本は個人のホームフォルダーを含むため登録していない。試験は同じ構造を手で書いた合成案件で行う。置き場所：オーナーの指示（「解析して反映して」）でCutset側に先に実装した。規約9からの逸脱で、craft-libsへの移動は別の変更にする。
- [x] P1 不正入力（一部）：容器・XML・文書型宣言・IDの重複・版・ルート・参照の欠落・自己を含むシーケンス・長さ0と負・切断・ビット反転・深い入れ子を `prproj::hostile::` に入れた（作業 `PRPROJ-HOSTILE`）。上限ちょうどと1超えは `container` の単体試験。パス・5.1チャンネル・未対応の種類は見本待ち。
- [ ] P2 骨格：シーケンス設定（フレーム長・画面サイズ・サンプル長）、トラック、切り点、素材パス、リンク、分割した音声のチャンネル、ミュート、ビン、ラベルを読む（作業 `PRPROJ-SKELETON`、実物の見本でも報告0件で再現）。開始タイムコードと正解XMLとの照合は見本1〜10の受領後。速度・切替・効果は要素キーと場所つきで報告する。
- [ ] P3 編集の詳細、P4 基本の調整：対象にした要素キーが全見本の取込報告に0件になる。
- [ ] 接続：`Format::Prproj`、`can_export`、`detect`、`EXTENSIONS` を加え、`file.open` が `.prproj` を新しい未保存の案件として開く（読めない場合は開いている案件を変えない）。画面の「開く」・ドロップ・Finder・CLIが同じ命令を使う。CLIで実物の見本を開き、原本のsha256と更新日時が変わらないことを確かめた。取込直後の件数の要約表示と、読み上げでの確認は未実施。

## 具体的な試験

見本は基準案件A・B（[UX-15](../../workflow/編集ソフト間の引き継ぎ/tasks.md#具体的な試験)）から要素を一つずつ抜き出した部分集合として作る。素材はすべてCutsetの合成素材。

1. 1シーケンス・1クリップ（最小）
2. 映像2トラック・音声3トラック、空白とリンクした音声、4チャンネル素材のモノラル分割
3. 同じ素材の別配置、In/Outの異なる切り出し、開始タイムコード 01:00:00:00（29.97ドロップフレーム）
4. 速度50%・200%・逆再生・静止
5. クロスディゾルブ、ディップ（黒）、音声のフェード
6. シーケンスマーカーとクリップマーカー、ビンの入れ子、ラベル色
7. ネストしたシーケンスと複数シーケンス
8. 位置・スケール・回転・不透明度・音量・パンのキーフレーム
9. 素材を移動してオフラインにした案件、日本語（NFDを含む）と絵文字のファイル名・シーケンス名
10. 対象の2つの版で同じ内容を保存したもの

**見本の置き場所と来歴**。200 KB未満の見本は `crates/interchange/tests/fixtures/prproj/` に置き、大きいものはコーパス用リポジトリにコミットとsha256を固定して置く。各見本に `X.attribution`（作成者が公開に同意した表記・ライセンス・Premiereの版とビルド番号・OS・言語設定・作成日・sha256・同時に書き出したXMLのsha256・素材を生成したコマンド・作成票）を付け、`ATTRIBUTION.md` に行を加えて `cargo xtask assets` を通す。作成者は素材を共通のパス `/Users/Shared/cutset-handoff/` に置いて案件を作る（[作成手順](../../../verification/prproj-samples.md)）。試験 `prproj::fixtures::no_personal_paths`（[crates/interchange/tests/it/prproj/fixtures.rs](../../../../crates/interchange/tests/it/prproj/fixtures.rs)）で、見本とXML・OTIOにそのパス以外のホームディレクトリ・ホスト名・メールアドレスが現れないことを確かめる。来歴の雛形は、`cargo xtask assets` が実在しない見本の来歴を拒否するため `TEMPLATE.attribution.txt` とした。

**不正入力**（`prproj::hostile::` に表でまとめる。すべて、パニックせずに `Err` を返すか報告付きで取り込み、途中の案件を作らない。壊れた入力はファイルとして置かず、試験の中で見本から作る）：

- 容器：0バイト、gzipでない平文XML、拡張子と中身の不一致、途中で切れたgzip、検査値の不一致、複数メンバー、展開爆弾、上限ちょうど（受理）と1バイト超え（拒否）、BOM付き・UTF-16
- 版：許可表にない版（見本の版の値だけを書き換えた派生）、想定外のルート要素
- 参照：存在しない素材ID、IDの重複、ネストの循環、自分自身を含むシーケンス、深さ `MAX_NESTING_DEPTH` ちょうどと1超え
- 骨格：クリップ0のシーケンス、トラック0、長さ0と1フレームのクリップ、先頭と末尾のクリップ、音声だけのシーケンス、5.1チャンネルとモノラル
- 値：速度0・負・極端な値、クリップ範囲外のキーフレーム
- パス：Windows形式、NFDの日本語、絵文字、非常に長い名前
- 未対応の種類：調整レイヤー、マルチカメラ、グラフィックのクリップ（要素キーと場所が報告に出る）
- 原本：読込の前後でsha256と更新日時が変わらず、書きかけのファイルが残らない

`proptest`（既存の開発用依存）で、切断・ビット反転・巨大展開・深い入れ子を加える。

## 既存テストとの対応

ソースで確認した試験の入口。機能全体の合格判定はこのページの具体例で行う。

- 正解XMLの読込：[crates/interchange/tests/it/fcp7.rs](../../../../crates/interchange/tests/it/fcp7.rs)（公開APIを通るので、共有ライブラリの本番経路を確かめる）。
- 壊れた入力の前例：[crates/interchange/tests/it/aaf_omf.rs](../../../../crates/interchange/tests/it/aaf_omf.rs)、ネストの循環：[crates/interchange/tests/it/cyclic_subclips.rs](../../../../crates/interchange/tests/it/cyclic_subclips.rs)。
