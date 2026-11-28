# 編集ソフト間の引き継ぎの作業・試験（UX-15）

[要件](requirements.md) ・ [設計](design.md) ・ [作業・試験](tasks.md) ・ [分野一覧](../README.md)

## 実装と検証

ハーネスの作業IDは `BUILD-UX-15`、受入IDは `AC-UX-15`。引き継ぎ表の様式と検査は作業 `HANDOFF-RECORDS`（受入 `HANDOFF-RECORDS`、検証 `HANDOFF-RECORDS-TESTS`）で登録済み。`AC-UX-15` には、実際の記録が[記録の置き場所](../../../verification/handoff/README.md)に入るまで検査を付けない。この検査は記録が揃って整合していること（現行の見本ごとに両方向の記録がある、全要素キーに判定がある、「未確認」がない、骨格がすべて「そのまま」、「欠落」の行は両方の一覧に出ている）だけを示し、Premiereで実際に開けたことは示さない。機械で判定できる範囲は[prproj案件の読込](../../media-delivery/prproj案件の読込/tasks.md)の受入IDに分けて登録する。

- [ ] 役割の指名と、時間の閾値の仮置きをオーナーが承認する。
- [x] H0 見本の置き場所・来歴の雛形・個人情報の検査と、見本作成者向けの[作成手順](../../../verification/prproj-samples.md)（基準案件A・Bと見本1〜10の組み方、作成票の様式、FCP7 XMLとOTIOの書き出し、渡し方）を整えた（[#5](https://github.com/hoshima-ut/cutset/issues/5)）。
- [x] H0 基準案件A・Bと見本1〜10の合成素材（ソースタイムコード付き4チャンネル、23.976／59.94 fps、3840×2160、可変フレームレートの縦長、44.1 kHz、カラーバーと基準音、日本語・絵文字名の複製）を `cargo xtask fixtures --handoff` 一つで生成し、属性・ffmpeg の引数・sha256 を `manifest.json` と `media.sha256` に書く。属性と再生成の一致は `xtask` の試験で確かめる（[#6](https://github.com/hoshima-ut/cutset/issues/6)、[作成手順の3](../../../verification/prproj-samples.md#3-共通フォルダーと素材を用意する)）。
- [ ] H0 基準案件A・Bと見本を作る（[#7](https://github.com/hoshima-ut/cutset/issues/7)）。
- [ ] H1 今のXML経路で両方向の引き継ぎ表を作り、困り度順に並べる。H1判定を記録する。
- [ ] H2〜H4 `.prproj` 読込（[IO-57](../../media-delivery/prproj案件の読込/tasks.md)）。
- [ ] H5 XML側の補強と引き継ぎフォルダー。
- [ ] H6 `.prproj` 書き出し（[IO-58](../../media-delivery/prproj案件の書き出し/requirements.md)）の着手判断。
- [x] 引き継ぎ表の様式（`docs/verification/handoff/README.md`・`TEMPLATE.csv`）と検査 `tools/handoff_records.py` を置き、合成した記録で欠け・未確認・欠落の未報告・見出し違い・未知の要素キーを失敗にする `tools/test_handoff_records.py` を、ハーネスの許可リストと回帰試験に加えた（作業 `HANDOFF-RECORDS`）。
- [ ] H1の記録が入ったら、`HANDOFF-RECORDS-TESTS` を `AC-UX-15` に登録する。そのときは記録が1件も無い状態を不合格にする。

## 具体的な試験

素材はすべて `cargo xtask fixtures` を拡張して生成する合成素材（カラーバー・番号入り映像・トーン音声）。属性だけを現実の受け渡しに寄せる。

**基準案件A（放送尺）**：29.97 fpsドロップフレーム、1920×1080、48 kHz。開始タイムコード 00:59:50:00、カラーバーと基準音10秒の後、本編が 01:00:00:00 から始まる。素材は5種類：ソースタイムコード付きの4チャンネル素材（1・2チャンネルを別のモノラルトラックへ分割）、23.976 fps素材、59.94 fps素材を50%速度、3840×2160素材をフレームに合わせて縮小、可変フレームレートの縦長素材。構成：BGMと効果音の別トラック、ナレーション、テロップ3枚、字幕トラック、ネスト1段、マルチカメラ（2アングル）、調整レイヤー1本、オフライン素材1件。

**基準案件B（Web用）**：25 fps、1080×1920縦。位置キーフレームで画面内を動かす素材、44.1 kHzの音素材の混在、日本語と絵文字を含むクリップ名・ビン名。

1. Premiere→Cutset：基準案件のXMLをCutsetで開き、引き継ぎ表を作る。`.prproj` 対応後は同じ案件の `.prproj` も開き、照合基準で両者が一致する。
2. Cutset→Premiere：Cutsetが書いたXMLをPremiereで開き、引き継ぎ表を作る。Premiereで保存し直した案件をCutsetで開き直し、元の案件とのカット点・開始タイムコードの差が0フレーム。
3. 欠落と値違いの報告：表で「欠落」「値違い」の要素は、Cutsetの書き出し前の一覧と読込後の報告の両方に、同じ要素キーで出る。

## 既存テストとの対応

ソースで確認した試験の入口。機能全体の合格判定はこのページの具体例で行う。

- XMLの往復：[crates/interchange/tests/it/fcp7.rs](../../../../crates/interchange/tests/it/fcp7.rs)（ハーネスの作業 `PREMIERE-XML`）。
- 音声ポスト：[crates/interchange/tests/it/aaf_omf.rs](../../../../crates/interchange/tests/it/aaf_omf.rs)（`PREMIERE-AAF`）。
