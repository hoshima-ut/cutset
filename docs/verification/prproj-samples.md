# .prproj 見本の作成手順

見本作成者のための手順。Premiere で基準案件A・Bと見本1〜10を作り、同じ案件から `.prproj`・FCP7 XML・OpenTimelineIO（OTIO）を保存し、意図した値を作成票に書いて渡す（[#7](https://github.com/hoshima-ut/cutset/issues/7)）。見本の目的と一覧は[prproj案件の読込の作業・試験](../specs/media-delivery/prproj案件の読込/tasks.md#具体的な試験)、基準案件は[編集ソフト間の引き継ぎの作業・試験](../specs/workflow/編集ソフト間の引き継ぎ/tasks.md#具体的な試験)にある。受け取った見本の置き場所は[見本フォルダーの説明](../../crates/interchange/tests/fixtures/prproj/README.md)。

見本の提出は任意です。公開に同意した作成者が、下記の合成素材で新しく作った案件を使います。[見本の受け入れ方針](https://github.com/hoshima-ut/cutset/issues/4)

## 1. 作成者の条件

次のすべてに当てはまる人だけが作る。

1. Premiere のライセンスを自分で持っている。会社の端末なら、その端末で作ってよいことを確認済み。
2. 作ったファイル（`.prproj`・XML・OTIO・作成票）を **MIT OR Apache-2.0** で公開することに同意する。
3. 作成者の表記（本名・ハンドル名・「Cutset contributors」など）を自分で選び、その表記で記録されることに同意する。表記以外の個人情報は記録しない。
4. Cutset の `.prproj` 読込のコード（`crates/interchange` の接続、craft-libs の読取）を書かない・レビューしない。開発者に Premiere の内部の仕組みを説明しない。渡すのはファイルと作成票だけにする（[クリーンルーム規約](https://github.com/storytold/craft-contrib/blob/main/standards/clean-room.md)の役割の分離）。

## 2. 使ってよいもの・いけないもの

- 使ってよい：Cutset の合成素材、Premiere に標準で入っているトランジション・効果・調整の操作、テロップの書体は Cutset 同梱の Inter（`assets/fonts/Inter-Regular.ttf`、OFL-1.1）。
- 使わない：Adobe Stock、モーショングラフィックステンプレート、プリセット、LUT、Adobe Fonts の書体、自分の写真・動画・音声、他人が作った素材。
- 画面の写しは渡さない。必要なら自分の手元にだけ置く。

## 3. 共通フォルダーと素材を用意する

すべての作業を共通のパス `/Users/Shared/cutset-handoff/` の下で行う。ホームフォルダー（ユーザー名を含むパス）に素材や案件を置くと、その名前がファイルに残る。

```sh
mkdir -p /Users/Shared/cutset-handoff/media /Users/Shared/cutset-handoff/samples
```

| フォルダー | 中身 |
| --- | --- |
| `/Users/Shared/cutset-handoff/media/` | 合成素材。名前を変えない |
| `/Users/Shared/cutset-handoff/samples/<見本名>/` | 見本1件分のファイル一式（下の「6. 渡すファイル」） |

**素材**。合成素材は Cutset のチェックアウトで次の命令一つで作る（[#6](https://github.com/hoshima-ut/cutset/issues/6)）。必要なのは ffmpeg（別のプロセスとして実行するだけ）と、`xtask` のデバッグ版のビルドだけ。リリース版のビルドは要らない。自分で生成できない場合は、開発者が生成した素材一式と `media.sha256` を受け取り、同じパスに置く。

```sh
cargo xtask fixtures --handoff --out /Users/Shared/cutset-handoff/media
cd /Users/Shared/cutset-handoff/media && shasum -a 256 -c media.sha256
```

`--out` を省くと `target/fixtures/handoff/` に作る（コミットしない）。命令は毎回すべて作り直す。同じ版の ffmpeg なら2回目も同じ sha256 になる（ffmpeg 9.0.2 で確認）。生成先には次の2つも書かれる。

- `manifest.json`：素材ごとのファイル名・呼び名・指定した属性（解像度・フレームレート・ソースタイムコード・チャンネル数・サンプリング周波数・音の高さと大きさ）・ffmpeg の引数・大きさ・sha256、ffmpeg の版。
- `media.sha256`：同じ sha256 を `shasum -a 256 -c` で確かめられる形で。作成票の「素材の sha256 一覧」にはこのファイルを書く。

映像はすべて H.264、音声は 16 ビットの PCM。カラーバー以外の映像は左上に経過時間とフレーム番号が焼き込まれていて、画面でフレームの位置を読める。生成される素材：

| 呼び名 | ファイル名 | 内容 | 長さ |
| --- | --- | --- | --- |
| M1 | `m1-srctc-4ch.mov` | 1920×1080・29.97 fps ドロップフレーム、ソースタイムコード 10:00:00;00、音声4チャンネル（48 kHz、チャンネルごとに 440・550・660・880 Hz の音） | 60 秒 |
| M2 | `m2-23976.mov` | 1920×1080・23.976 fps、ソースタイムコード 01:00:00:00（ノンドロップ）、ステレオ 48 kHz | 15 秒 |
| M3 | `m3-5994.mov` | 1920×1080・59.94 fps ドロップフレーム、ソースタイムコード 12:00:00;00、ステレオ 48 kHz | 10 秒 |
| M4 | `m4-uhd.mov` | 3840×2160・29.97 fps ドロップフレーム、ソースタイムコード 20:00:00;00、ステレオ 48 kHz | 6 秒 |
| M5 | `m5-vfr-vertical.mp4` | 1080×1920 の縦長、可変フレームレート（フレームの間隔が 1/30 秒と 1/60 秒で混ざる、平均約 34 fps）、タイムコードなし・音声なし（スマートフォンの撮影に寄せた） | 12 秒 |
| M6 | `m6-44k1.wav` | 44.1 kHz のステレオ音声 | 12 秒 |
| M7 | `m7-bars-tone.mov` | SMPTE の HD カラーバーと 1 kHz・−20 dBFS の基準音（ステレオ 48 kHz）、1920×1080・29.97 fps ドロップフレーム、ソースタイムコード 00:59:50;00 | 12 秒 |

同じ命令で、見本9と基準案件Aが使う複製とフォルダーも作る。

| パス | 中身 |
| --- | --- |
| `s09/素材_日本語.mov` | M1 の複製。名前は NFC の日本語 |
| `s09/ガイド_パン.mov` | M1 の複製。名前は NFD の日本語（濁点・半濁点を分けた形） |
| `s09/🎬カット.mov` | M1 の複製。名前に絵文字 |
| `s09-moved/` | 見本9で素材を移す先（空） |
| `a-offline/m2-23976.mov` | M2 の複製。基準案件Aでオフラインにする素材 |

## 4. 作り方（共通）

1. 新しいプロジェクトを `/Users/Shared/cutset-handoff/samples/<見本名>/<見本名>.prproj` に作る。保存先を選ぶ設定（プレビューや自動保存など）がある場合は、すべてプロジェクトと同じ場所にする。参考：[新規プロジェクト](https://helpx.adobe.com/premiere/desktop/organize-media/create-projects/create-new-project.html)、[自動保存の設定](https://helpx.adobe.com/premiere/desktop/get-started/preferences-and-settings/auto-save-preferences.html)。
2. 素材は `/Users/Shared/cutset-handoff/media/` から読み込む。
3. 見本ごとの表（下の「5」）どおりに組む。シーケンス設定は特に断りがなければ **1920×1080・29.97 fps ドロップフレーム・48 kHz**（基準案件Aと同じ）。参考：[シーケンス設定](https://helpx.adobe.com/premiere/desktop/edit-projects/change-clip-sequence/sequence-settings-reference.html)。
4. 表の値は推奨。画面の都合で変えたときは、作成票に実際に設定した値を書く。時間は Premiere の表示どおりのタイムコード（ドロップフレームは `;` 区切り）で書く。
5. 作り終えたら保存し、同じ案件から次の2つを書き出す。ファイル名は `<見本名>.xml`・`<見本名>.otio`。
   - FCP7 XML：Premiere の書き出しメニューから XML（Final Cut Pro XML）を選ぶ。手順は[XMLの書き出し](https://helpx.adobe.com/premiere/desktop/render-and-export/export-files/export-a-project-as-a-final-cut-pro-xml-file.html)。
   - OTIO：Premiere 26.0 以降の書き出しメニューから OpenTimelineIO を選ぶ。仕様書にはまだ手順のページを載せていないので、Adobe のヘルプで手順を確かめ、そのページのアドレスを作成票の備考に書く。26.0 より前の版では書き出さず、来歴の `otio` を「なし」にする。
6. 書き出しの後に案件を変更したら、もう一度保存して両方を書き出し直す。3つのファイルは必ず同じ状態の案件から作る。
7. 作成票（下の「7」）と来歴（[雛形](../../crates/interchange/tests/fixtures/prproj/TEMPLATE.attribution.txt)）を書く。

## 5. 見本ごとの内容

時間は特に断りがなければシーケンスの開始からの位置。素材の範囲は「素材の先頭から何秒」で示す（作成票には画面に出るソースタイムコードを書く）。シーケンス名は見本名の大文字（例：`S01`）。

| 見本名 | 対応 | 組むもの | 参考 |
| --- | --- | --- | --- |
| `s01-minimal` | 見本1 | V1 に M1 の映像だけを1本。素材の 2〜7 秒（5 秒）を位置 0 に置く。開始タイムコード 00:00:00;00 | — |
| `s02-tracks` | 見本2 | 映像2・音声3トラック。V1：M1 の 0〜5 秒を位置 0、M1 の 10〜15 秒を位置 7 秒（間に 2 秒の空白）。M1 の音声チャンネル1を A1、チャンネル2を A2 にそれぞれモノラルで置き、V1 とリンクしたままにする（チャンネル3・4は使わない）。V2：M2 の 0〜3 秒を位置 1 秒。A3：M7 の音声 0〜5 秒を位置 0 | [音声チャンネルの割当](https://helpx.adobe.com/premiere/desktop/add-audio-effects/advanced-audio-techniques/map-source-audio-channels-on-import.html)、[モノラルへの分割](https://helpx.adobe.com/premiere/desktop/add-audio-effects/advanced-audio-techniques/break-a-stereo-track-into-mono-tracks.html)、[リンク](https://helpx.adobe.com/premiere/desktop/add-audio-effects/basic-audio-editing/link-audio-and-video-clips.html) |
| `s03-start-tc` | 見本3 | 開始タイムコード 01:00:00;00（29.97 ドロップフレーム）。V1 に M1 を3回：素材 0〜3 秒を 01:00:00;00、素材 10〜12 秒を 01:00:03;00、素材 0〜3 秒（1本目と同じ範囲）を 01:00:07;00 | [タイムコード](https://helpx.adobe.com/premiere/desktop/organize-media/apply-labeling/about-timecode.html) |
| `s04-speed` | 見本4 | V1 に4本を空白なしで並べる：M3 の 0〜2 秒を速度 50%（4 秒）、M1 の 2〜6 秒を速度 200%（2 秒）、M1 の 6〜8 秒を逆再生（100%、2 秒）、M1 の 8 秒のフレームを 2 秒の静止 | [速度・デュレーション](https://helpx.adobe.com/premiere/desktop/edit-projects/change-clip-speed/change-clip-speed-using-the-speedduration-option.html)、[静止](https://helpx.adobe.com/premiere/desktop/edit-projects/change-clip-speed/freeze-a-video-frame-for-the-duration-of-a-clip.html) |
| `s05-transitions` | 見本5 | V1 に M1 の 5〜9 秒・15〜19 秒・25〜29 秒を空白なしで並べる（各 4 秒）。1本目と2本目の間にクロスディゾルブ 30 フレーム（カットの中央）、2本目と3本目の間にディップ（黒）30 フレーム（中央）。A1 にリンクした音声チャンネル1、先頭に 30 フレームのフェードイン、末尾に 30 フレームのフェードアウト | [トランジションの設定](https://helpx.adobe.com/premiere/desktop/add-video-effects/apply-video-transitions/change-transition-settings.html)、[音声のフェード](https://helpx.adobe.com/premiere/desktop/add-audio-effects/apply-audio-transitions/fade-in-or-fade-out-clip-audio.html) |
| `s06-markers-bins` | 見本6 | V1 に M1 の 0〜6 秒。シーケンスマーカー2つ（00:00:01;00 名前 `start`、00:00:04;00 名前 `cue`、色を別々に）、クリップマーカー1つ（素材の 3 秒、名前 `clip-mark`）。ビンを入れ子に作る：`01_media` の中に `video` と `audio`、M1 を `video` に入れ、シーケンスを `02_sequences` に入れる。M1 とシーケンスにそれぞれ別のラベル色 | [マーカー](https://helpx.adobe.com/premiere/desktop/organize-media/apply-labeling/overview-of-markers.html)、[クリップのマーカー](https://helpx.adobe.com/premiere/desktop/organize-media/apply-labeling/add-a-marker-to-a-clip.html)、[ラベル](https://helpx.adobe.com/premiere/desktop/get-started/preferences-and-settings/labels-preferences.html) |
| `s07-nest` | 見本7 | シーケンス3つ。`S07-inner`：V1 に M1 の 0〜5 秒、A1 にリンクした音声。`S07-outer`：V1 に `S07-inner` を位置 2 秒に置き（ネスト）、その後ろに M2 の 0〜3 秒。`S07-other`：V1 に M7 の 0〜5 秒だけ（どこにも入れない） | [ネスト](https://helpx.adobe.com/premiere/desktop/edit-projects/edit-nested-sequences/nest-a-sequence-in-another-sequence.html) |
| `s08-keyframes` | 見本8 | V1 に M1 の 0〜10 秒、A1 にリンクした音声チャンネル1。クリップの先頭（0 秒）と 5 秒にキーフレーム：位置 (960, 540)→(1160, 640)、スケール 100→150、回転 0°→15°、不透明度 100%→50%、音量 0 dB→−6 dB、パン 中央→左50 | [キーフレームの追加](https://helpx.adobe.com/premiere/desktop/add-video-effects/control-effects-and-transitions-using-keyframes/add-keyframes.html)、[モーション](https://helpx.adobe.com/premiere/desktop/add-video-effects/commonly-used-effects/apply-motion-effect.html)、[パン](https://helpx.adobe.com/premiere/desktop/add-audio-effects/apply-audio-effects/pan-or-balance-a-track-in-timeline.html) |
| `s09-offline-names` | 見本9 | `media/s09/` にある M1 の複製3つ（「3」の表）を、3つとも V1 に 3 秒ずつ並べる。シーケンス名 `見本9_日本語🎬`。保存して Premiere を終了し、`素材_日本語.mov` を `media/s09-moved/` に移す。案件を開き直し、素材の場所を尋ねられたら探さずにオフラインのまま進め、保存する | — |
| `s10-v<版>` | 見本10 | 対象の2つの版（#4 で決める）で同じ内容を保存する。古い版で `s01-minimal` と同じ内容を作って `s10-v<古い版>` として保存・書き出す。それを新しい版で開き、別名 `s10-v<新しい版>` で保存・書き出す。新しい版で開いた後は何も変更しない | [以前の版との互換](https://helpx.adobe.com/premiere/desktop/organize-media/create-projects/backward-compatibility-of-projects.html) |
| `base-a` | 基準案件A | 下の「基準案件A」 | — |
| `base-b` | 基準案件B | 下の「基準案件B」 | — |

### 基準案件A（放送尺）

シーケンス `A`：1920×1080・29.97 fps ドロップフレーム・48 kHz、開始タイムコード 00:59:50;00。

| 位置 | トラック | 内容 |
| --- | --- | --- |
| 00:59:50;00〜01:00:00;00 | V1・A1 | M7 のカラーバーと基準音 10 秒 |
| 01:00:00;00〜 | V1 | M1 10 秒、M2 5 秒、M3 を速度 50%（素材 2.5 秒→5 秒）、M4 をフレームサイズに合わせて縮小して 5 秒、M5 5 秒、ネスト `A-nest`（M1 の 20〜25 秒を入れたシーケンス）5 秒、マルチカメラ 10 秒、の順に空白なしで並べる |
| 同上 | A1・A2 | V1 の M1 にリンクした音声チャンネル1・2を、それぞれ別のモノラルトラックへ |
| 全体 | A3 | ナレーション：M1 の音声チャンネル3だけを 3 本（01:00:02;00・01:00:12;00・01:00:22;00 から各 4 秒） |
| 01:00:00;00〜末尾 | A4 | BGM：M1 の音声チャンネル4を通しで |
| 3 か所 | A5 | 効果音：M7 の基準音 15 フレームを 01:00:05;00・01:00:15;00・01:00:25;00 |
| 3 か所 | V2 | テロップ3枚（各 3 秒、01:00:01;00・01:00:11;00・01:00:21;00）。文言 `Title 1`・`Title 2`・`Title 3`、書体 Inter、大きさと位置は作成票に書く |
| 3 か所 | 字幕トラック | 字幕3つ（テロップと同じ時刻、文言 `Caption 1`〜`Caption 3`） |
| 01:00:05;00〜01:00:10;00 | V3 | 調整レイヤー1本、標準の効果を1つ（効果名と値を作成票に書く） |
| 末尾 | V1 | オフライン素材1件：生成済みの `media/a-offline/m2-23976.mov`（M2 の複製）を読み込み、3 秒置いた後、Premiere を終了して複製を消し、開き直してオフラインのまま保存 |

マルチカメラは M1 と M2 の2アングルで作り、5 秒の位置で切り替える。参考：[マルチカメラのソースシーケンス](https://helpx.adobe.com/premiere/desktop/edit-projects/set-up-multi-camera-sequences-for-editing/create-a-multi-camera-source-sequence.html)、[調整レイヤー](https://helpx.adobe.com/premiere/desktop/add-video-effects/apply-video-effects/create-adjustment-layers.html)、[字幕](https://helpx.adobe.com/premiere/desktop/add-text-images/insert-captions/create-captions.html)。

### 基準案件B（Web縦）

シーケンス `B_縦型📱`：1080×1920・25 fps・48 kHz、開始タイムコード 00:00:00:00。

| 位置 | トラック | 内容 |
| --- | --- | --- |
| 0〜10 秒 | V1 | M5 10 秒 |
| 0〜10 秒 | V2 | M1 をスケール 50% にし、位置のキーフレームで 0 秒 (540, 480) → 5 秒 (540, 1440) と動かす。クリップ名を `インタビュー😀` に変える |
| 0〜10 秒 | A1 | M6（44.1 kHz）10 秒 |
| 0〜10 秒 | A2 | V2 の M1 にリンクした音声チャンネル1 |

ビン `素材_日本語🎞` を作り、M1・M5・M6 を入れる。

## 6. 渡すファイル

見本1件のフォルダーの中身：

```text
/Users/Shared/cutset-handoff/samples/s01-minimal/
  s01-minimal.prproj
  s01-minimal.xml
  s01-minimal.otio
  s01-minimal.sheet.md            作成票
  s01-minimal.prproj.attribution  来歴
```

sha256 と大きさを確かめ、来歴に書く。

```sh
cd /Users/Shared/cutset-handoff/samples/s01-minimal
shasum -a 256 s01-minimal.prproj s01-minimal.xml s01-minimal.otio
ls -l
```

1ファイルでも 200 KB を超えたら、来歴にその旨を書いて渡す。開発者がコーパス用のリポジトリに置く（[見本フォルダーの説明](../../crates/interchange/tests/fixtures/prproj/README.md#200-kb-を超える見本)）。

## 7. 作成票の様式

`<見本名>.sheet.md` に書く。1行に1要素・1場所。要素キーは[要素一覧](../specs/workflow/編集ソフト間の引き継ぎ/requirements.md#受入条件)のキー（Premiere 独自の要素は `origin.*`）。値は画面で設定した値だけを書き、ファイルの中身を読んで書かない。

```markdown
# 作成票：<見本名>

- 見本：<見本1 など>
- 作成者の表記：<来歴の author と同じ>
- Premiere の版（ビルド番号）・OS・表示言語：<例：26.0 (build 1)・macOS 15.6・ja-JP>
- 作成日：<YYYY-MM-DD>
- 素材の sha256 一覧：<media.sha256 など>

| 要素キー | 場所（シーケンス名／トラック番号／クリップ番号） | 意図した値 | 単位・書き方 | 備考 |
| --- | --- | --- | --- | --- |
| skeleton.sequence | S01 | 1920×1080、29.97 fps ドロップフレーム、48 kHz | — | |
| skeleton.start_tc | S01 | 00:00:00;00 | タイムコード | |
| skeleton.cut | S01／V1／1 | 配置 00:00:00;00〜00:00:05;00、素材 <In>〜<Out> | タイムコード | |
| skeleton.media | S01／V1／1 | m1-srctc-4ch.mov | ファイル名 | |
```

クリップ番号はトラックの先頭から 1, 2, 3…。配置の Out は最後のフレームの次（クリップの長さ＝Out−In）として書き、どちらで書いたかを備考に書く。

## 8. 個人情報が入っていないか確かめる

見本のフォルダーで次を実行する。どの命令も **何も表示されなければ合格**。表示されたら、その値がどこから来たか（保存先・素材の場所・名前）を直して作り直す。

```sh
cd /Users/Shared/cutset-handoff/samples/s01-minimal
P=s01-minimal
# ユーザー名を含むホームディレクトリ（/Users/Shared 以外）
gunzip -c "$P.prproj" | grep -n -o -E '/Users/[^/"<]+' | grep -v '/Users/Shared'
grep -n -o -E '/Users/[^/"<]+' "$P.xml" "$P.otio" "$P.sheet.md" | grep -v '/Users/Shared'
# 自分のログイン名
gunzip -c "$P.prproj" | grep -n -i -F "$(whoami)"
grep -n -i -F "$(whoami)" "$P.xml" "$P.otio" "$P.sheet.md"
# コンピューター名（.local）とメールアドレス
gunzip -c "$P.prproj" | grep -n -o -E '[A-Za-z0-9-]+\.local([^A-Za-z0-9]|$)'
gunzip -c "$P.prproj" | grep -n -o -E '[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}'
grep -n -o -E '[A-Za-z0-9-]+\.local([^A-Za-z0-9]|$)|[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}' "$P.xml" "$P.otio" "$P.sheet.md"
```

本名を公開しない場合は、`"$(whoami)"` の代わりに自分の姓や名でも同じように調べる。最終の判定は、開発者が登録するときに実行する試験 `prproj::fixtures::no_personal_paths`（`.prproj` を展開してすべてのファイルを調べる）で行う。

## 9. 渡し方

1. `/Users/Shared/cutset-handoff/samples/` の下に見本ごとのフォルダーをそろえる。
2. フォルダーごと zip にまとめ、提出者とメンテナーが合意した非公開の受け渡し場所に置く。
3. [#7](https://github.com/hoshima-ut/cutset/issues/7) に「置いた見本名」と「受け渡し場所に置いたこと」だけをコメントする。ファイルや画面の写しは issue に添付しない。
4. 自分でリポジトリにコミットしない。登録（`ATTRIBUTION.md` の行、試験、`cargo xtask assets`）は開発者が行う。
5. Premiere の新しい版が出たら、14 日以内に見本1・2・10を取り直す（[版の追従](../specs/workflow/編集ソフト間の引き継ぎ/design.md#版の追従)）。

## 10. 確認リスト

- [ ] 作成者の条件（ライセンス、MIT OR Apache-2.0 での公開、表記、読込コードに関わらない）に当てはまる
- [ ] 素材は `/Users/Shared/cutset-handoff/media/` の合成素材だけで、`shasum -a 256 -c media.sha256` が通った
- [ ] 案件の保存先と、保存先を選ぶ設定はすべて `/Users/Shared/cutset-handoff/samples/<見本名>/`
- [ ] Stock・テンプレート・プリセット・LUT・Adobe Fonts・自分の素材を使っていない。テロップの書体は Inter
- [ ] 見本1〜10と基準案件A・Bのそれぞれに `.prproj`・`.xml`・`.otio`（26.0 以降）がある
- [ ] 3つのファイルは同じ状態の案件から保存・書き出した
- [ ] 作成票に、組んだ要素をすべて要素キー・場所・値で書いた
- [ ] 来歴を雛形から書き、sha256・版とビルド番号・OS・表示言語・作成日・素材の命令を埋めた
- [ ] 「8」の命令で何も表示されなかった
- [ ] 200 KB を超えるファイルを来歴に書いた
- [ ] zip を受け渡し場所に置き、#7 にコメントした（コミットはしていない）
