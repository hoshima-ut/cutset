# デスクトップのメニュー一覧

Macでメニューバーを開いたときの場所から引けます。項目名は日本語表示のデスクトップから取得し、Macの［Cutset］メニューに移る設定項目はその位置に掲載しています。探したい名前が分かる場合は、アプリ内の［ヘルプ］→［コマンドを検索…］でも探せます。

## メニューを選ぶ

[Cutset](#cutset) ・ [ファイル](#ファイル) ・ [編集](#編集) ・ [クリップ](#クリップ) ・ [シーケンス](#シーケンス) ・ [マーカー](#マーカー) ・ [グラフィックス](#グラフィックス) ・ [表示](#表示) ・ [ウィンドウ](#ウィンドウ) ・ [ヘルプ](#ヘルプ)

この一覧は、最近の案件や個人のプリセットを追加していない状態のメニューです。右クリックで開く項目や、編集パネル内のボタンは分野別の[機能一覧](README.md)で確認できます。キーは確認に使用した設定です。自分で変更した割り当てはアプリの `?` で確認してください。

## Cutset

このほかに、macOSが提供する［Cutset を隠す］や［Cutset を終了］、ヘルプと共通の［Cutset について］やGitHubへのリンクがあります。

| 項目（上位のメニュー → 項目名） | キー | 命令 |
| --- | --- | --- |
| 設定 → 一般 | `⌘,` | `app.settings.general` |
| 設定 → 外観 | — | `app.settings.appearance` |
| 設定 → オーディオ | — | `app.settings.audio` |
| 設定 → オーディオハードウェア | — | `app.settings.audioHardware` |
| 設定 → 自動保存 | — | `app.settings.autoSave` |
| 設定 → カラー | — | `app.settings.color` |
| 設定 → グラフィックス | — | `app.settings.graphics` |
| 設定 → ラベル | — | `app.settings.labels` |
| 設定 → メディア | — | `app.settings.media` |
| 設定 → メディア分析と文字起こし | — | `app.settings.mediaAnalysis` |
| 設定 → メディアキャッシュ | — | `app.settings.mediaCache` |
| 設定 → メモリー | — | `app.settings.memory` |
| 設定 → 再生 | — | `app.settings.playback` |
| 設定 → プラグイン | — | `app.settings.plugins` |
| 設定 → タイムライン | — | `app.settings.timeline` |
| 設定 → トリム | — | `app.settings.trim` |

## ファイル

| 項目（上位のメニュー → 項目名） | キー | 命令 |
| --- | --- | --- |
| プロジェクトを開く… | `⌘O` | `file.open` |
| 閉じる | `⌘W` | `file.close` |
| プロジェクトを閉じる | `⌘⇧W` | `file.closeProject` |
| すべてのプロジェクトを閉じる | — | `file.closeAllProjects` |
| 他のプロジェクトをすべて閉じる | — | `file.closeAllOtherProjects` |
| 保存 | `⌘S` | `file.save` |
| 別名で保存… | `⌘⇧S` | `file.saveAs` |
| コピーを保存… | `⌘⌥S` | `file.saveCopy` |
| テンプレートとして保存… | — | `file.saveAsTemplate` |
| すべて保存 | — | `file.saveAll` |
| 保存済みの状態に戻す | — | `file.revert` |
| 未保存の変更を復元… | — | `file.recover` |
| メディアをリンク… | — | `media.linkMedia` |
| オフラインに設定… | — | `media.makeOffline` |
| メディアブラウザーから読み込み | `⌘⌥I` | `file.importFromMediaBrowser` |
| 読み込み… | `⌘I` | `file.import` |
| 連番画像を読み込み… | — | `file.importImageSequence` |
| 復旧の版を別名で開く… | — | `file.openRecoveryAs` |
| プロジェクトマネージャー… | — | `file.projectManager` |
| プロジェクト設定 → 一般… | — | `file.projectSettings.general` |
| プロジェクト設定 → スクラッチディスク… | — | `file.projectSettings.scratchDisks` |
| プロジェクト設定 → 取り込み設定… | — | `project.ingestSettings` |
| メディアファイルのプロパティを取得 → ファイル… | — | `file.mediaPropertiesFile` |
| メディアファイルのプロパティを取得 → 選択項目… | `⌘⇧H` | `file.mediaProperties` |
| 新規 → プロジェクト… | `⌘⌥N` | `file.newProject` |
| 新規 → デモプロジェクト | — | `file.openDemoProject` |
| 新規 → シーケンス… | `⌘N` | `file.newSequence` |
| 新規 → クリップからシーケンスを作成 | — | `file.newSequenceFromClip` |
| 新規 → ビン | `⌘/` | `file.newBin` |
| 新規 → 選択項目からビンを作成 | `⇧B` | `file.newBinFromSelection` |
| 新規 → 検索ビン | — | `file.newSearchBin` |
| 新規 → オフラインファイル… | — | `file.newOfflineFile` |
| 新規 → 調整レイヤー… | — | `file.newAdjustmentLayer` |
| 新規 → カラーバーとトーン… | — | `file.newBarsAndTone` |
| 新規 → ブラックビデオ… | — | `file.newBlackVideo` |
| 新規 → カラーマット… | — | `file.newColorMatte` |
| 新規 → ユニバーサルカウントリーダー… | — | `file.newCountingLeader` |
| 新規 → 透明ビデオ… | — | `file.newTransparentVideo` |
| 書き出し → EDL… | — | `file.exportEdl` |
| 書き出し → 選択項目を Cutset プロジェクトとして書き出し… | — | `file.exportSelectionProject` |
| 書き出し → Avid Log Exchange… | — | `file.exportAle` |
| 書き出し → OpenTimelineIO… | — | `file.exportOtio` |
| 書き出し → Final Cut Pro XML… | — | `file.exportFcp7Xml` |
| 書き出し → FCPXML… | — | `file.exportFcpxml` |
| 書き出し → AAF… | — | `file.exportAaf` |
| 書き出し → OMF… | — | `file.exportOmf` |
| 書き出し → メディア… | — | `file.exportMedia` |
| 書き出し → キャプション… | — | `captions.export` |
| 書き出し → モーショングラフィックステンプレート… | — | `file.exportGraphicsTemplate` |
| 書き出し → 書き出し | `⌘M` | `mode.export` |
| 最近使ったファイルを開く → 最近使ったファイルを消去 | — | `file.clearRecent` |
| 読み込み元 → デモ素材 | — | `file.importDemoFootage` |

## 編集

| 項目（上位のメニュー → 項目名） | キー | 命令 |
| --- | --- | --- |
| 取り消し | `⌘Z` | `edit.undo` |
| やり直し | `⌘⇧Z` | `edit.redo` |
| 切り取り | `⌘X` | `edit.cut` |
| コピー | `⌘C` | `edit.copy` |
| 貼り付け | `⌘V` | `edit.paste` |
| 挿入して貼り付け | `⌘⇧V` | `edit.pasteInsert` |
| 属性を貼り付け… | `⌘⌥V` | `edit.pasteAttributes` |
| 属性を削除… | — | `edit.removeAttributes` |
| 消去 | `Backspace` | `edit.clear` |
| リップル削除 | `⇧Delete` | `edit.rippleDelete` |
| 先頭フレームをリップル削除 | — | `edit.rippleDeleteHead` |
| すべて選択 | `⌘A` | `edit.selectAll` |
| 一致するクリップをすべて選択 | — | `edit.selectAllMatching` |
| すべての選択を解除 | `⌘⇧A` | `edit.deselectAll` |
| 検索… | `⌘F` | `edit.find` |
| 次を検索 | — | `edit.findNext` |
| 複製 | `⌘⇧/` | `edit.duplicate` |
| 未使用の項目を削除 | — | `edit.removeUnused` |
| 重複を統合 | — | `edit.consolidateDuplicates` |
| オリジナルを編集 | `⌘E` | `edit.editOriginal` |
| キーボードショートカット… | `⌘⌥K` | `app.keyboardShortcuts` |
| ラベル → ラベルグループを選択 | — | `edit.selectLabelGroup` |
| ラベル → バイオレット | — | `edit.label.violet` |
| ラベル → アイリス | — | `edit.label.iris` |
| ラベル → カリビアン | — | `edit.label.caribbean` |
| ラベル → ラベンダー | — | `edit.label.lavender` |
| ラベル → セルリアン | — | `edit.label.cerulean` |
| ラベル → フォレスト | — | `edit.label.forest` |
| ラベル → ローズ | — | `edit.label.rose` |
| ラベル → マンゴー | — | `edit.label.mango` |
| ラベル → パープル | — | `edit.label.purple` |
| ラベル → ブルー | — | `edit.label.blue` |
| ラベル → ティール | — | `edit.label.teal` |
| ラベル → マゼンタ | — | `edit.label.magenta` |
| ラベル → タン | — | `edit.label.tan` |
| ラベル → グリーン | — | `edit.label.green` |
| ラベル → ブラウン | — | `edit.label.brown` |
| ラベル → イエロー | — | `edit.label.yellow` |
| 表示言語 → English | — | `app.language.english` |
| 表示言語 → Bahasa Indonesia | — | `app.language.indonesian` |
| 表示言語 → Bosanski | — | `app.language.bosnian` |
| 表示言語 → Čeština | — | `app.language.czech` |
| 表示言語 → Deutsch | — | `app.language.german` |
| 表示言語 → Español | — | `app.language.spanish` |
| 表示言語 → Français | — | `app.language.french` |
| 表示言語 → Italiano | — | `app.language.italian` |
| 表示言語 → Polski | — | `app.language.polish` |
| 表示言語 → Português (Brasil) | — | `app.language.portuguese` |
| 表示言語 → Svenska | — | `app.language.swedish` |
| 表示言語 → Türkçe | — | `app.language.turkish` |
| 表示言語 → Русский | — | `app.language.russian` |
| 表示言語 → Українська | — | `app.language.ukrainian` |
| 表示言語 → 日本語 | — | `app.language.japanese` |
| 表示言語 → 简体中文 | — | `app.language.chinese` |
| 表示言語 → 한국어 | — | `app.language.korean` |

## クリップ

| 項目（上位のメニュー → 項目名） | キー | 命令 |
| --- | --- | --- |
| 名前を変更… | — | `clip.rename` |
| サブクリップを作成… | `⌘U` | `clip.makeSubclip` |
| サブクリップを編集… | — | `clip.editSubclip` |
| オフラインファイルを編集… | — | `clip.editOffline` |
| ソース設定… | — | `clip.sourceSettings` |
| 速度・長さ… | `⌘R` | `clip.speedDuration` |
| シーンの編集点を検出… | — | `clip.sceneEditDetection` |
| 有効 | `⇧E` | `clip.enable` |
| リンク | `⌘L` | `clip.link` |
| グループ | `⌘G` | `clip.group` |
| グループ解除 | `⌘⇧G` | `clip.ungroup` |
| ネスト… | — | `clip.nest` |
| 挿入 | `,` | `source.insert` |
| 上書き | `.` | `source.overwrite` |
| ソースクリップからキャプションを復元 | — | `clip.restoreCaptionsFromSource` |
| メタデータを更新… | — | `clip.updateMetadata` |
| オーディオ波形を生成 | — | `clip.generateAudioWaveform` |
| シーケンスに自動配置… | — | `clip.automateToSequence` |
| 同期… | — | `clip.synchronize` |
| クリップを結合… | — | `clip.mergeClips` |
| マルチカメラソースシーケンスを作成… | — | `clip.createMulticam` |
| オーディオオプション → オーディオゲイン… | `G` | `clip.audioGain` |
| オーディオオプション → モノラルに分割 | — | `clip.breakoutToMono` |
| オーディオオプション → オーディオを抽出 | — | `clip.extractAudio` |
| クリップで置換 → ソースモニターから | — | `clip.replaceFromSource` |
| クリップで置換 → ソースモニターから (マッチフレーム) | — | `clip.replaceFromSourceMatchFrame` |
| クリップで置換 → ビンから | — | `clip.replaceFromBin` |
| ビデオオプション → フレームホールドオプション… | — | `clip.frameHoldOptions` |
| ビデオオプション → フレームホールドを追加 | — | `clip.frameHold` |
| ビデオオプション → フレームホールドセグメントを挿入 | — | `clip.insertFrameHoldSegment` |
| ビデオオプション → フィールドオプション… | — | `clip.fieldOptions` |
| ビデオオプション → フレームサイズに合わせてスケール | — | `clip.scaleToFrameSize` |
| ビデオオプション → フレームに合わせる | — | `clip.fitToFrame` |
| ビデオオプション → フレームを埋める | — | `clip.fillFrame` |
| ビデオオプション → 時間補間 → フレームサンプリング | — | `clip.timeInterpolation.frameSampling` |
| ビデオオプション → 時間補間 → フレームブレンド | — | `clip.timeInterpolation.frameBlending` |
| ビデオオプション → 時間補間 → オプティカルフロー | — | `clip.timeInterpolation.opticalFlow` |
| プロキシ → プロキシを作成… | — | `media.createProxies` |
| プロキシ → プロキシを関連付け… | — | `media.attachProxies` |
| プロキシ → プロキシの関連付けを解除 | — | `media.detachProxies` |
| プロキシ → フル解像度メディアに再接続… | — | `media.reconnectFullRes` |
| マルチカメラ → 有効 | — | `clip.multicamEnable` |
| マルチカメラ → フラット化 | — | `clip.multicamFlatten` |
| リミックス → リミックスを有効にする | — | `clip.remix.enable` |
| リミックス → リミックスのプロパティ… | — | `clip.remix.properties` |
| リミックス → リミックスを元に戻す | — | `clip.remix.revert` |
| 変更 → オーディオチャンネル… | `⇧G` | `clip.audioChannels` |
| 変更 → 素材を解釈… | — | `clip.interpretFootage` |
| 変更 → タイムコード… | — | `clip.modifyTimecode` |

## シーケンス

| 項目（上位のメニュー → 項目名） | キー | 命令 |
| --- | --- | --- |
| シーケンス設定… | — | `sequence.settings` |
| イン点からアウト点までのエフェクトをレンダリング | `Enter` | `sequence.renderEffectsInToOut` |
| イン点からアウト点までをレンダリング | — | `sequence.renderInToOut` |
| 選択範囲をレンダリング | — | `sequence.renderSelection` |
| オーディオをレンダリング | — | `sequence.renderAudio` |
| レンダリングファイルを削除 | — | `sequence.deleteRenderFiles` |
| イン点からアウト点までのレンダリングファイルを削除 | — | `sequence.deleteRenderFilesInToOut` |
| マッチフレーム | `F` | `sequence.matchFrame` |
| 逆マッチフレーム | `⇧R` | `sequence.reverseMatchFrame` |
| 編集点を追加 | `⌘K` | `sequence.addEdit` |
| すべてのトラックに編集点を追加 | `⌘⇧K` | `sequence.addEditAllTracks` |
| トリム編集 | `⇧T` | `trim.edit` |
| ビデオトランジションを適用 | `⌘D` | `sequence.applyVideoTransition` |
| オーディオトランジションを適用 | `⌘⇧D` | `sequence.applyAudioTransition` |
| 選択範囲に既定のトランジションを適用 | `⇧D` | `trim.applyDefaultTransition` |
| リフト | `;` | `sequence.lift` |
| 抽出 | `'` | `sequence.extract` |
| ギャップを詰める | — | `sequence.closeGap` |
| タイムラインでスナップ | `S` | `sequence.snap` |
| リンクされた選択 | — | `sequence.linkedSelection` |
| 選択範囲が再生ヘッドに追従 | — | `sequence.selectionFollowsPlayhead` |
| スルー編集点を表示 | — | `sequence.showThroughEdits` |
| ミックストラックをノーマライズ… | — | `sequence.normalizeMixTrack` |
| サブシーケンスを作成 | `⇧U` | `sequence.makeSubsequence` |
| シーケンスを文字起こし… | — | `sequence.transcribe` |
| シーケンスを簡略化… | — | `sequence.simplify` |
| トラックを追加… | — | `sequence.addTracks` |
| トラックを削除… | — | `sequence.deleteTracks` |
| カラーマネジメント… | — | `sequence.colorSettings` |
| オーディオサブミックストラックを追加 | — | `mixer.addSubmix` |
| キャプション → 新規キャプショントラックを追加… | `⌘⌥A` | `captions.newTrack` |
| キャプション → 再生ヘッドの位置にキャプションを追加 | `⌘⌥C` | `captions.add` |
| キャプション → 次のキャプションセグメントへ移動 | `⌘⌥Down` | `captions.next` |
| キャプション → 前のキャプションセグメントへ移動 | `⌘⌥Up` | `captions.previous` |
| キャプション → すべてのキャプショントラックを表示 | — | `captions.showAll` |
| キャプション → アクティブなキャプショントラックのみ表示 | — | `captions.showActiveOnly` |
| キャプション → すべてのキャプショントラックを非表示 | — | `captions.hideAll` |
| ギャップへ移動 → シーケンス内の次 | `⇧;` | `sequence.goToNextGap` |
| ギャップへ移動 → シーケンス内の前 | `⌥;` | `sequence.goToPrevGap` |
| ギャップへ移動 → トラック内の次 | — | `sequence.goToNextGapInTrack` |
| ギャップへ移動 → トラック内の前 | — | `sequence.goToPrevGapInTrack` |
| 文字起こし → 文字起こし… | — | `transcript.generate` |
| 文字起こし → 文字起こしを削除 | — | `transcript.delete` |
| 文字起こし → 無音部分を削除 | — | `transcript.removePauses` |
| 文字起こし → フィラーワードを削除 | — | `transcript.removeFillers` |
| 文字起こし → 文字起こしからキャプションを作成… | — | `transcript.createCaptions` |

## マーカー

| 項目（上位のメニュー → 項目名） | キー | 命令 |
| --- | --- | --- |
| イン点をマーク | `I` | `markers.markIn` |
| アウト点をマーク | `O` | `markers.markOut` |
| クリップをマーク | `X` | `markers.markClip` |
| 選択範囲をマーク | `/` | `markers.markSelection` |
| イン点へ移動 | `⇧I` | `markers.goToIn` |
| アウト点へ移動 | `⇧O` | `markers.goToOut` |
| イン点をクリア | `⌥I` | `markers.clearIn` |
| アウト点をクリア | `⌥O` | `markers.clearOut` |
| イン点とアウト点をクリア | `⌥X` | `markers.clearInOut` |
| マーカーを追加 | `M` | `markers.add` |
| 範囲マーカーを追加 | `⌃⇧M` | `markers.addRange` |
| イン点からアウト点までの範囲マーカーを追加 | `⌃M` | `markers.addRangeInOut` |
| 次のマーカーへ移動 | `⇧M` | `markers.goNext` |
| 前のマーカーへ移動 | `⌘⇧M` | `markers.goPrev` |
| 選択したマーカーをクリア | `⌥M` | `markers.clearCurrent` |
| マーカーを CSV として書き出し… | — | `markers.exportCsv` |
| マーカーをクリア | `⌘⌥M` | `markers.clearAll` |
| すべての色のマーカーを表示 | — | `markers.showAllMarkerColors` |
| チャプターマーカーを追加… | — | `markers.addChapter` |
| フラッシュキューマーカーを追加… | — | `markers.addFlashCue` |
| シーケンスマーカーをリップル | — | `markers.rippleSequenceMarkers` |
| コピーと貼り付けにシーケンスマーカーを含める | — | `markers.copyPasteIncludesSequenceMarkers` |
| スプリットへ移動 → ビデオのイン点 | — | `markers.goToSplitVideoIn` |
| スプリットへ移動 → ビデオのアウト点 | — | `markers.goToSplitVideoOut` |
| スプリットへ移動 → オーディオのイン点 | — | `markers.goToSplitAudioIn` |
| スプリットへ移動 → オーディオのアウト点 | — | `markers.goToSplitAudioOut` |
| スプリットをマーク → ビデオのイン点 | — | `markers.markSplitVideoIn` |
| スプリットをマーク → ビデオのアウト点 | — | `markers.markSplitVideoOut` |
| スプリットをマーク → オーディオのイン点 | — | `markers.markSplitAudioIn` |
| スプリットをマーク → オーディオのアウト点 | — | `markers.markSplitAudioOut` |

## グラフィックス

| 項目（上位のメニュー → 項目名） | キー | 命令 |
| --- | --- | --- |
| すべてのパラメーターをリセット | — | `graphics.resetAllParameters` |
| 長さをリセット | — | `graphics.resetDuration` |
| モーショングラフィックステンプレートとして書き出し… | — | `graphics.template.export` |
| モーショングラフィックステンプレートをインストール… | — | `graphics.template.install` |
| キャプションをグラフィックに変換 | — | `graphics.upgradeCaption` |
| ソースグラフィックに変換 | — | `graphics.upgradeToSourceGraphic` |
| プロジェクト内のフォントを置換… | — | `file.replaceFonts` |
| グループとしてビデオフレームに整列 → 左 | — | `graphics.alignGroup.left` |
| グループとしてビデオフレームに整列 → 水平方向の中央に整列 | — | `graphics.alignGroup.hcenter` |
| グループとしてビデオフレームに整列 → 右 | — | `graphics.alignGroup.right` |
| グループとしてビデオフレームに整列 → 上 | — | `graphics.alignGroup.top` |
| グループとしてビデオフレームに整列 → 垂直方向の中央に整列 | — | `graphics.alignGroup.vcenter` |
| グループとしてビデオフレームに整列 → 下 | — | `graphics.alignGroup.bottom` |
| ビデオフレームに整列 → 左 | — | `graphics.alignFrame.left` |
| ビデオフレームに整列 → 水平方向の中央に整列 | — | `graphics.alignFrame.hcenter` |
| ビデオフレームに整列 → 右 | — | `graphics.alignFrame.right` |
| ビデオフレームに整列 → 上 | — | `graphics.alignFrame.top` |
| ビデオフレームに整列 → 垂直方向の中央に整列 | — | `graphics.alignFrame.vcenter` |
| ビデオフレームに整列 → 下 | — | `graphics.alignFrame.bottom` |
| 均等配置 → 垂直方向に均等配置 | — | `graphics.distributeVertically` |
| 均等配置 → 垂直方向の間隔を均等化 | — | `graphics.distributeSpaceVertically` |
| 均等配置 → 水平方向に均等配置 | — | `graphics.distributeHorizontally` |
| 均等配置 → 水平方向の間隔を均等化 | — | `graphics.distributeSpaceHorizontally` |
| 新規レイヤー → テキスト | `⌘T` | `graphics.newText` |
| 新規レイヤー → 縦書き | — | `graphics.newVerticalText` |
| 新規レイヤー → 長方形 | `⌘⌥R` | `graphics.newRectangle` |
| 新規レイヤー → 楕円 | `⌘⌥E` | `graphics.newEllipse` |
| 新規レイヤー → 多角形 | — | `graphics.newPolygon` |
| 新規レイヤー → ファイルから… | — | `graphics.newFromFile` |
| 選択 → 次のグラフィックを選択 | — | `graphics.selectNextGraphic` |
| 選択 → 前のグラフィックを選択 | — | `graphics.selectPreviousGraphic` |
| 選択 → 次のレイヤーを選択 | `⌘⌥]` | `graphics.selectNextLayer` |
| 選択 → 前のレイヤーを選択 | `⌘⌥[` | `graphics.selectPreviousLayer` |
| 選択範囲に整列 → 左 | — | `graphics.alignSelection.left` |
| 選択範囲に整列 → 水平方向の中央に整列 | — | `graphics.alignSelection.hcenter` |
| 選択範囲に整列 → 右 | — | `graphics.alignSelection.right` |
| 選択範囲に整列 → 上 | — | `graphics.alignSelection.top` |
| 選択範囲に整列 → 垂直方向の中央に整列 | — | `graphics.alignSelection.vcenter` |
| 選択範囲に整列 → 下 | — | `graphics.alignSelection.bottom` |
| 重ね順 → 最前面へ | `⌘⇧]` | `graphics.bringToFront` |
| 重ね順 → 前面へ | `⌘]` | `graphics.bringForward` |
| 重ね順 → 背面へ | `⌘[` | `graphics.sendBackward` |
| 重ね順 → 最背面へ | `⌘⇧[` | `graphics.sendToBack` |

## 表示

| 項目（上位のメニュー → 項目名） | キー | 命令 |
| --- | --- | --- |
| プロキシを切り替え | — | `media.toggleProxies` |
| ズームイン | `=` | `view.zoomIn` |
| ズームアウト | `-` | `view.zoomOut` |
| シーケンス全体にズーム | `\` | `view.zoomToSequence` |
| インターフェイスのズームをリセット | — | `view.resetInterfaceZoom` |
| 高画質再生 | — | `view.highQualityPlayback` |
| ルーラーを表示 | — | `view.showRulers` |
| ガイドを表示 | — | `view.showGuides` |
| ガイドをロック | — | `view.lockGuides` |
| ガイドを追加… | — | `view.addGuide` |
| ガイドをクリア | — | `view.clearGuides` |
| プログラムモニターでスナップ | — | `view.snapInProgramMonitor` |
| 動的なオーディオ波形 | — | `view.dynamicAudioWaveforms` |
| マルチカメラ表示 | `⇧0` | `multicam.toggleView` |
| ガイドテンプレート → セーフマージン | — | `view.safeMargins` |
| ガイドテンプレート → ガイドをテンプレートとして保存… | — | `view.guideTemplates.save` |
| ガイドテンプレート → ガイドを管理… | — | `view.guideTemplates.manage` |
| 一時停止時の解像度 → フル | — | `view.pausedRes.full` |
| 一時停止時の解像度 → 1/2 | — | `view.pausedRes.half` |
| 一時停止時の解像度 → 1/4 | — | `view.pausedRes.quarter` |
| 一時停止時の解像度 → 1/8 | — | `view.pausedRes.eighth` |
| 一時停止時の解像度 → 1/16 | — | `view.pausedRes.sixteenth` |
| 倍率 → 合わせる | — | `view.magnification.fit` |
| 倍率 → 10% | — | `view.magnification.10` |
| 倍率 → 25% | — | `view.magnification.25` |
| 倍率 → 50% | — | `view.magnification.50` |
| 倍率 → 75% | — | `view.magnification.75` |
| 倍率 → 100% | — | `view.magnification.100` |
| 倍率 → 150% | — | `view.magnification.150` |
| 倍率 → 200% | — | `view.magnification.200` |
| 倍率 → 400% | — | `view.magnification.400` |
| 倍率 → 800% | — | `view.magnification.800` |
| 倍率 → 1600% | — | `view.magnification.1600` |
| 再生時の解像度 → フル | — | `view.playbackRes.full` |
| 再生時の解像度 → 1/2 | — | `view.playbackRes.half` |
| 再生時の解像度 → 1/4 | — | `view.playbackRes.quarter` |
| 再生時の解像度 → 1/8 | — | `view.playbackRes.eighth` |
| 再生時の解像度 → 1/16 | — | `view.playbackRes.sixteenth` |
| 外観 → 最も暗い | — | `view.theme.dark` |
| 外観 → ダーク | — | `view.theme.medium` |
| 外観 → ライト | — | `view.theme.light` |
| 外観 → 次の外観モード | — | `view.appearanceMode.next` |
| 表示モード → コンポジットビデオ | — | `view.display.composite` |
| 表示モード → アルファ | — | `view.display.alpha` |
| 表示モード → レッド | — | `view.display.red` |
| 表示モード → グリーン | — | `view.display.green` |
| 表示モード → ブルー | — | `view.display.blue` |
| 表示モード → マルチカメラ | — | `view.display.multicam` |
| 表示モード → オーディオ波形 | — | `view.display.audioWaveform` |
| 表示モード → 比較表示 | — | `view.display.comparison` |
| 表示モード → ビデオとオーディオ波形の分割表示 | — | `view.display.videoAndWaveform` |

## ウィンドウ

| 項目（上位のメニュー → 項目名） | キー | 命令 |
| --- | --- | --- |
| 新規プロジェクトパネル | — | `projectPanel.newPanel` |
| プロジェクト | `⇧1` | `window.panel.Project` |
| メディアブラウザー | `⇧8` | `window.panel.MediaBrowser` |
| ライブラリ | — | `window.panel.Libraries` |
| 情報 | — | `window.panel.Info` |
| エフェクト | `⇧7` | `window.panel.Effects` |
| マーカー | — | `window.panel.Markers` |
| 履歴 | — | `window.panel.History` |
| ソース | `⇧2` | `window.panel.Source` |
| エフェクトコントロール | `⇧5` | `window.panel.EffectControls` |
| オーディオクリップミキサー | `⇧9` | `window.panel.AudioClipMixer` |
| メタデータ | — | `window.panel.Metadata` |
| プログラム | `⇧4` | `window.panel.Program` |
| タイムライン | `⇧3` | `window.panel.Timeline` |
| ツール | — | `window.panel.Tools` |
| メーター | — | `window.panel.AudioMeters` |
| オーディオトラックミキサー | `⇧6` | `window.panel.AudioTrackMixer` |
| カラーグレーディング | — | `window.panel.LumetriColor` |
| ビデオスコープ | — | `window.panel.LumetriScopes` |
| 基本グラフィックス | — | `window.panel.EssentialGraphics` |
| 基本サウンド | — | `window.panel.EssentialSound` |
| テキスト読み上げ | — | `window.panel.TextToSpeech` |
| プロパティ | — | `window.panel.Properties` |
| テキスト | — | `window.panel.Text` |
| Lined Script | — | `window.panel.Script` |
| イベント | — | `window.panel.Events` |
| 進行状況 | — | `window.panel.Progress` |
| リファレンスモニター | — | `window.panel.ReferenceMonitor` |
| タイムコード | — | `window.panel.Timecode` |
| プロジェクトメモ | — | `window.panel.ProjectNotes` |
| 操作マニュアル | — | `window.panel.UserManual` |
| ワークスペース → Lined Script | — | `window.workspace.script` |
| ワークスペース → すべてのパネル | `⌥⇧9` | `window.workspace.allpanels` |
| ワークスペース → アセンブリ | `⌥⇧2` | `window.workspace.assembly` |
| ワークスペース → エフェクト | `⌥⇧4` | `window.workspace.effects` |
| ワークスペース → オーディオ | `⌥⇧5` | `window.workspace.audio` |
| ワークスペース → カラー | `⌥⇧3` | `window.workspace.color` |
| ワークスペース → キャプションとグラフィックス | `⌥⇧6` | `window.workspace.captionsandgraphics` |
| ワークスペース → シンプル | — | `window.workspace.simple` |
| ワークスペース → レビュー | `⌥⇧8` | `window.workspace.review` |
| ワークスペース → 垂直 | — | `window.workspace.vertical` |
| ワークスペース → 学習 | `⌥⇧7` | `window.workspace.learning` |
| ワークスペース → 編集 | `⌥⇧1` | `window.workspace.editing` |
| ワークスペース → 保存したレイアウトにリセット | `⌥⇧0` | `window.workspace.reset` |
| ワークスペース → このワークスペースへの変更を保存 | — | `window.workspace.saveChanges` |
| ワークスペース → 新規ワークスペースとして保存… | — | `window.workspace.saveAs` |
| ワークスペース → ワークスペースを編集… | — | `window.workspace.edit` |

## ヘルプ

| 項目（上位のメニュー → 項目名） | キー | 命令 |
| --- | --- | --- |
| 操作マニュアル | `F1` | `help.filmcraftHelp` |
| GitHub のソースコード | — | `help.github` |
| ハンドブック | — | `help.handbook` |
| ログファイルを表示… | — | `help.revealLogFiles` |
| システム互換性レポート… | — | `help.systemCompatibilityReport` |
| アップデートを確認… | — | `app.checkForUpdates` |
| Cutset について | — | `app.about` |
| コマンドを検索… | `⌘⇧P` | `app.commandSearch` |
| キーの早見表 | `⇧/` | `app.keyCheatSheet` |

[全分野に戻る](README.md) ・ [編集命令一覧](engine.md)
