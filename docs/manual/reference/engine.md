# 編集命令一覧

Cutsetは案件の編集・保存・書き出しの操作を命令名でも呼び出せます。ここでは開発ビルドのCLIが列挙した756命令を収録します。メニューやキーで探すときは[デスクトップのメニュー一覧](menus.md)を使ってください。

## 入力と使える条件を確認する

配布用CLIの `cutset-cli` を使う例です。ソースからビルドした場合は実行ファイル名が `filmcraft-cli` です。この例は案件を書き換えず、必要な入力と現在の有効状態を表示します。

```sh
cutset-cli --demo describe clip.audioGain
cutset-cli commands captions --json
```

`params` に必要な入力、`enabled` に現在の選択状態で呼べるかが表示されます。表では `?` は省略可能、`=` は既定値、`str` は文字列を表します。たとえば `{"name":str}` には `{"name":"練習"}` のように入力します。デスクトップのコマンド検索では現在のパネル・対象・割り当てに応じて候補が変わります。[CLI・自動化の手順](../../reference/filmcraft/agents.md)

## 目的別に引く

[録音と音声試聴](#audio) ・ [字幕](#captions) ・ [クリップ](#clip) ・ [クリップミキサー](#clipmixer) ・ [色空間](#color) ・ [カスタムカラー](#colors) ・ [命令の列挙](#command) ・ [コピー、貼り付け、履歴](#edit) ・ [エフェクト](#effects) ・ [音声の役割・ダッキング](#essentialsound) ・ [イベントの記録](#events) ・ [書き出しとキュー](#export) ・ [案件とファイル](#file) ・ [フォント](#fonts) ・ [タイトルとグラフィック](#graphics) ・ [環境の診断](#help) ・ [履歴](#history) ・ [処理の進み具合](#jobs) ・ [ラベル](#labels) ・ [カラー補正](#lumetri) ・ [LUT](#lut) ・ [マーカーと範囲](#markers) ・ [マスク](#masks) ・ [素材とプロキシ](#media) ・ [素材ブラウザー](#mediabrowser) ・ [素材キャッシュ](#mediacache) ・ [メタデータ](#metadata) ・ [トラックミキサー](#mixer) ・ [マルチカメラ](#multicam) ・ [性能情報](#perf) ・ [再生ヘッド](#playhead) ・ [設定](#prefs) ・ [エフェクトプリセット](#presets) ・ [プロジェクトパネル](#project) ・ [映像スコープ](#scopes) ・ [台本](#script) ・ [シーケンス](#sequence) ・ [キーボード](#shortcuts) ・ [ソースモニター](#source) ・ [状態の取得](#state) ・ [タイムライン](#timeline) ・ [文字起こし](#transcript) ・ [トリム](#trim) ・ [音声合成](#tts)

## audio

録音と音声試聴

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `audio.toggleScrubbing` | スクラブ中のオーディオを切り替え | なし |
| `audio.voiceover.settings` | ナレーション録音設定 | <code>{"source":str?,"inputChannel":n?,"name":str?,"countdownSoundCues":bool?,"prerollSeconds":f64?,"postrollSeconds":f64?}</code> |
| `audio.voiceover.start` | ナレーションの録音を開始 | <code>{"track":"A1"&#124;id?,"time":ticks?,"preroll":seconds?}</code> |
| `audio.voiceover.stop` | ナレーションの録音を停止 | <code>{"time":ticks?,"dir":str?,"discard":bool?}</code> |
| `audio.voiceover.sync` | ナレーションのキャプチャを同期 | <code>{"time":ticks?}</code> |

## captions

字幕

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `captions.add` | 再生ヘッドの位置にキャプションを追加 | <code>{"track":id&#124;"C1"?,"text":str?,"time":ticks?,"seconds":f64?,"durationSeconds":f64=3}</code> |
| `captions.delete` | キャプションを削除 | <code>{"captions":[id]?,"ripple":bool=false}</code> |
| `captions.deleteTrack` | キャプショントラックを削除 | <code>{"track":id&#124;"C1"}</code> |
| `captions.duplicate` | Duplicate Captions | <code>{"captions":[id]?,"delta":ticks&#124;"deltaFrames":i64}</code> |
| `captions.export` | キャプション… | <code>{"path":str,"format":"srt&#124;vtt&#124;scc&#124;mcc&#124;stl&#124;ttml&#124;dfxp"? (default: from the extension),"track":id&#124;"C1"?,"dropFrame":bool=true}</code> |
| `captions.goTo` | Go to Caption | <code>{"caption":id}</code> |
| `captions.hideAll` | すべてのキャプショントラックを非表示 | なし |
| `captions.import` | Import Captions… | <code>{"path":str,"name":str?,"language":str?}</code> |
| `captions.list` | List Captions | <code>{"track":id&#124;"C1"?}</code> |
| `captions.merge` | キャプションを結合 | <code>{"captions":[id]?}</code> |
| `captions.move` | Move Captions | <code>{"captions":[id]?,"delta":ticks&#124;"deltaFrames":i64}</code> |
| `captions.newTrack` | 新規キャプショントラックを追加… | <code>{"format":"Subtitle&#124;CEA-608&#124;CEA-708&#124;Teletext","name":str?,"language":str?}</code> |
| `captions.next` | 次のキャプションセグメントへ移動 | なし |
| `captions.previous` | 前のキャプションセグメントへ移動 | なし |
| `captions.select` | Select Captions | <code>{"captions":[id],"add":bool?}</code> |
| `captions.setStyle` | Caption Track Style | <code>{"track":id&#124;"C1","font":str?,"fontStyle":str="SemiBold" (Regular, Medium, Bold…)?,"size":f32?,"color":"#rrggbb[aa]"?,"background":bool?,"backgroundColor":"#rrggbbaa"?,"align":"left&#124;center&#124;right"?,"anchor":"top&#124;middle&#124;bottom"?,"margin":0..0.45 (fraction of frame height)?,"lineSpacing":f32?,"outline":f32?,"outlineColor":str?,"reset":bool?}</code> |
| `captions.setText` | キャプションのテキストを編集 | <code>{"caption":id?,"text":str?,"speaker":str&#124;null?}</code> |
| `captions.setTimes` | Set Caption In/Out | <code>{"caption":id?,"startTime&#124;startFrame&#124;startSeconds&#124;startTimecode":…,"endTime&#124;endFrame&#124;endSeconds&#124;endTimecode":…}</code> |
| `captions.setTrack` | Caption Track Settings | <code>{"track":id&#124;"C1","name":str?,"format":str?,"language":str?,"enabled":bool?,"locked":bool?,"syncLock":bool?}</code> |
| `captions.showActiveOnly` | アクティブなキャプショントラックのみ表示 | <code>{"track":id&#124;"C1"?}</code> |
| `captions.showAll` | すべてのキャプショントラックを表示 | なし |
| `captions.split` | キャプションを分割 | <code>{"caption":id?,"time":ticks?}</code> |
| `captions.trim` | Trim Caption | <code>{"caption":id,"edge":"in&#124;out","delta":ticks&#124;"deltaFrames":i64}</code> |

## clip

クリップ

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `clip.audioChannels` | オーディオチャンネル… | <code>{"items":[id]?,"format":"mono&#124;stereo&#124;5.1&#124;adaptive","clips":[[channel]]?,"channels":[channel]?}</code> |
| `clip.audioGain` | オーディオゲイン… | <code>{"clips":[id]?,"mode":"set&#124;adjust&#124;normalizeMax&#124;normalizeAll"?,"db":f64,"relative":bool?}</code> |
| `clip.audioPeak` | Audio Clip Peak Amplitude | <code>{"clips":[id]?}</code> |
| `clip.automateToSequence` | シーケンスに自動配置… | <code>{"items":[id]?,"ordering":"sort&#124;selection"?,"placement":"sequentially&#124;unnumberedMarkers"?,"method":"insert&#124;overwrite"?,"overlapFrames":n=30,"stillFrames":n?,"videoTransition":bool=true,"audioTransition":bool=true,"ignoreAudio":bool=false,"ignoreVideo":bool=false}</code> |
| `clip.breakoutToMono` | モノラルに分割 | <code>{"items":[id]?}</code> |
| `clip.clearPosterFrame` | ポスターフレームをクリア | <code>{"item":id?}</code> |
| `clip.createMulticam` | マルチカメラソースシーケンスを作成… | <code>{"items":[id]?,"name":str?,"method":"in&#124;out&#124;timecode&#124;marker&#124;audio","ignoreHours":bool?,"marker":str?,"offset":frames?,"audio":"camera1&#124;all&#124;switch","cameraNames":"clip&#124;track&#124;metadata","processedBin":bool?,"reference":item?}</code> |
| `clip.editOffline` | オフラインファイルを編集… | <code>{"item":id?,"mediaName":str?,"tapeName":str?,"description":str?,"scene":str?,"shot":str?,"logNote":str?}</code> |
| `clip.editSubclip` | サブクリップを編集… | <code>{"item":id?,"start":ticks?,"end":ticks?,"startFrame":i64?,"endFrame":i64?,"restrictTrims":bool?,"convertToMaster":bool?}</code> |
| `clip.enable` | 有効 | <code>{"clips":[id]?}</code> |
| `clip.extractAudio` | オーディオを抽出 | <code>{"items":[id]?,"dir":str?}</code> |
| `clip.fieldOptions` | フィールドオプション… | <code>{"clips":[id]?,"reverseFieldDominance":bool=false,"processing":"none&#124;alwaysDeinterlace&#124;flickerRemoval"?}</code> |
| `clip.fillFrame` | フレームを埋める | <code>{"clips":[id]?}</code> |
| `clip.fitToFrame` | フレームに合わせる | <code>{"clips":[id]?}</code> |
| `clip.frameHold` | フレームホールドを追加 | <code>{"clips":[id]?,"time":ticks?}</code> |
| `clip.frameHoldOptions` | フレームホールドオプション… | <code>{"clips":[id]?,"enabled":bool=true,"holdOn":"sourceTimecode&#124;sequenceTime&#124;in&#124;out&#124;playhead"?,"time":ticks?,"timecode":str?,"holdFilters":bool=false}</code> |
| `clip.generateAudioWaveform` | オーディオ波形を生成 | <code>{"items":[id]?}</code> |
| `clip.group` | グループ | なし |
| `clip.insertFrameHoldSegment` | フレームホールドセグメントを挿入 | <code>{"clip":id?,"time":ticks?,"seconds":f64=2}</code> |
| `clip.interpretFootage` | 素材を解釈… | <code>{"items":[id]?,"colorSpace":"auto"&#124;"&lt;color space id&gt;"?,"pixelAspect":[num,den]&#124;"file"?}</code> |
| `clip.link` | リンク | <code>{"clips":[id]?}</code> |
| `clip.makeSubclip` | サブクリップを作成… | <code>{"item":id?,"clip":id?,"name":str?,"start":ticks?,"end":ticks?,"startFrame":i64?,"endFrame":i64?,"restrictTrims":bool=true}</code> |
| `clip.mergeClips` | クリップを結合… | <code>{"items":[id]?,"method":"in&#124;out&#124;timecode&#124;marker&#124;audio","name":str?,"removeVideoAudio":bool?,"ignoreHours":bool?,"marker":str?,"offset":frames?}</code> |
| `clip.modifyTimecode` | タイムコード… | <code>{"item":id?,"timecode":"HH:MM:SS:FF"?,"frame":i64?,"tapeName":str?,"reset":bool?}</code> |
| `clip.multicamEnable` | 有効 | <code>{"clips":[id]?,"enabled":bool?}</code> |
| `clip.multicamFlatten` | フラット化 | <code>{"clips":[id]?}</code> |
| `clip.nest` | ネスト… | <code>{"name":str?}</code> |
| `clip.nudgeVolumeDown1` | 音量を -1dB 微調整 | なし |
| `clip.nudgeVolumeDown3` | 音量を -3dB 微調整 | なし |
| `clip.nudgeVolumeUp1` | 音量を +1dB 微調整 | なし |
| `clip.nudgeVolumeUp3` | 音量を +3dB 微調整 | なし |
| `clip.remix` | リミックス | <code>{"clip":id?,"duration":ticks?,"seconds":f64?,"frame":n?,"timecode":str?,"segments":0..100?,"variations":0..100?}</code> |
| `clip.remix.enable` | リミックスを有効にする | <code>{"clip":id?}</code> |
| `clip.remix.properties` | リミックスのプロパティ… | <code>{"clip":id?,"duration":ticks?,"seconds":f64?,"frame":n?,"timecode":str?,"segments":0..100?,"variations":0..100?}</code> |
| `clip.remix.revert` | リミックスを元に戻す | <code>{"clip":id?}</code> |
| `clip.rename` | 名前を変更… | <code>{"clip":id?,"clips":[id]?,"item":id?,"name":str?}</code> |
| `clip.replaceFromBin` | ビンから | <code>{"clips":[id]?,"item":id?,"keepSourceIn":bool=false}</code> |
| `clip.replaceFromSource` | ソースモニターから | <code>{"clips":[id]?}</code> |
| `clip.replaceFromSourceMatchFrame` | ソースモニターから (マッチフレーム) | <code>{"clips":[id]?}</code> |
| `clip.restoreCaptionsFromSource` | ソースクリップからキャプションを復元 | なし |
| `clip.revealInProject` | プロジェクトで表示 | <code>{"clip":id?}</code> |
| `clip.scaleToFrameSize` | フレームサイズに合わせてスケール | なし |
| `clip.sceneEditDetection` | シーンの編集点を検出… | <code>{"clips":[id]?,"sensitivity":0..100=50,"minShotFrames":n=6,"applyCuts":bool=true,"createSubclips":bool=false,"generateMarkers":bool=false,"wait":bool=false}</code> |
| `clip.setPosterFrame` | ポスターフレームを設定 | <code>{"item":id?,"time":ticks?}</code> |
| `clip.setTimeInterpolation` | Set Time Interpolation | <code>{"clips":[id]?,"mode":"frameSampling&#124;frameBlending&#124;opticalFlow"}</code> |
| `clip.sourceSettings` | ソース設定… | <code>{"item":id?}</code> |
| `clip.speedDuration` | 速度・長さ… | <code>{"clips":[id]?,"speed":percent=100,"reverse":bool,"ripple":bool,"maintainPitch":bool? (Maintain Audio Pitch; unchanged when left out),"interpolation":"frameSampling&#124;frameBlending&#124;opticalFlow"?}</code> |
| `clip.synchronize` | 同期… | <code>{"method":"in&#124;out&#124;timecode&#124;marker&#124;audio","clips":[id]?,"reference":clip?,"track":"V1"&#124;"A1"?,"ignoreHours":bool?,"marker":str?,"offset":frames?}</code> |
| `clip.timeInterpolation.frameBlending` | フレームブレンド | <code>{"clips":[id]?}</code> |
| `clip.timeInterpolation.frameSampling` | フレームサンプリング | <code>{"clips":[id]?}</code> |
| `clip.timeInterpolation.opticalFlow` | オプティカルフロー | <code>{"clips":[id]?}</code> |
| `clip.ungroup` | グループ解除 | なし |
| `clip.updateMetadata` | メタデータを更新… | <code>{"items":[id]?}</code> |
| `clip.volumeDown` | クリップの音量を下げる | なし |
| `clip.volumeDownMany` | クリップの音量を大幅に下げる | なし |
| `clip.volumeUp` | クリップの音量を上げる | なし |
| `clip.volumeUpMany` | クリップの音量を大幅に上げる | なし |

## clipMixer

クリップミキサー

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `clipMixer.release` | Release Clip Mixer Control | <code>{"track":"A1"&#124;id,"lane":"volume&#124;pan","time":ticks?}</code> |
| `clipMixer.set` | Audio Clip Mixer Adjust | <code>{"clip":id,"effect":"volume"&#124;"panner","param":"level"&#124;"balance","value":f64,"keyframe":bool?,"time":ticks?,"begin":bool?}</code> |
| `clipMixer.setMode` | Audio Clip Mixer Automation Mode | <code>{"track":"A1"&#124;id,"mode":"Off&#124;Read&#124;Latch&#124;Touch&#124;Write"}</code> |
| `clipMixer.touch` | Touch Clip Mixer Control | <code>{"track":"A1"&#124;id,"lane":"volume&#124;pan","value":f64,"time":ticks?}</code> |

## color

色空間

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `color.spaces` | List Colour Spaces | なし |

## colors

カスタムカラー

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `colors.addCustom` | カスタムカラーを追加 | <code>{"color":hex,"name":str?}</code> |
| `colors.removeCustom` | カスタムカラーを削除 | <code>{"color":hex}</code> |
| `colors.updateCustom` | カスタムカラーを編集 | <code>{"color":hex,"replacement":hex?,"name":str?}</code> |

## command

命令の列挙

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `command.list` | List Commands | なし |

## edit

コピー、貼り付け、履歴

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `edit.clear` | 消去 | <code>{"clips":[id]?,"clip":id?} (explicit clips work without a selection)</code> |
| `edit.consolidateDuplicates` | 重複を統合 | なし |
| `edit.copy` | コピー | なし |
| `edit.cut` | 切り取り | なし |
| `edit.deselectAll` | すべての選択を解除 | なし |
| `edit.duplicate` | 複製 | なし |
| `edit.editOriginal` | オリジナルを編集 | <code>{"items":[id]?}</code> |
| `edit.find` | 検索… | <code>{"scope":"project&#124;timeline"?,"column":str?,"operator":"contains&#124;matches&#124;beginsWith&#124;endsWith&#124;doesNotContain"?,"text":str?,"rows":[{"column":str,"operator":str,"text":str}]?,"matchAll":bool=true,"caseSensitive":bool=false,"in":"all&#124;clips&#124;markers"?}</code> |
| `edit.findNext` | 次を検索 | なし |
| `edit.label` | ラベル | <code>{"label":"preset&#124;#RRGGBB","clips":[id]?,"items":[id]?,"sequence":id?,"saveColor":bool?}</code> |
| `edit.label.blue` | ブルー | <code>{"items":[id]?,"clips":[id]?}</code> |
| `edit.label.brown` | ブラウン | <code>{"items":[id]?,"clips":[id]?}</code> |
| `edit.label.caribbean` | カリビアン | <code>{"items":[id]?,"clips":[id]?}</code> |
| `edit.label.cerulean` | セルリアン | <code>{"items":[id]?,"clips":[id]?}</code> |
| `edit.label.forest` | フォレスト | <code>{"items":[id]?,"clips":[id]?}</code> |
| `edit.label.green` | グリーン | <code>{"items":[id]?,"clips":[id]?}</code> |
| `edit.label.iris` | アイリス | <code>{"items":[id]?,"clips":[id]?}</code> |
| `edit.label.lavender` | ラベンダー | <code>{"items":[id]?,"clips":[id]?}</code> |
| `edit.label.magenta` | マゼンタ | <code>{"items":[id]?,"clips":[id]?}</code> |
| `edit.label.mango` | マンゴー | <code>{"items":[id]?,"clips":[id]?}</code> |
| `edit.label.purple` | パープル | <code>{"items":[id]?,"clips":[id]?}</code> |
| `edit.label.rose` | ローズ | <code>{"items":[id]?,"clips":[id]?}</code> |
| `edit.label.tan` | タン | <code>{"items":[id]?,"clips":[id]?}</code> |
| `edit.label.teal` | ティール | <code>{"items":[id]?,"clips":[id]?}</code> |
| `edit.label.violet` | バイオレット | <code>{"items":[id]?,"clips":[id]?}</code> |
| `edit.label.yellow` | イエロー | <code>{"items":[id]?,"clips":[id]?}</code> |
| `edit.paste` | 貼り付け | なし |
| `edit.pasteAttributes` | 属性を貼り付け… | <code>{"clips":[id]?,"motion":bool=true,"opacity":bool=true,"timeRemapping":bool=true,"volume":bool=true,"channelVolume":bool=true,"panner":bool=true,"effects":bool&#124;[effectId]=true,"scaleTimes":bool=true}</code> |
| `edit.pasteInsert` | 挿入して貼り付け | なし |
| `edit.pasteMedia` | Paste Media | <code>{"paths":[str],"insert":bool?,"place":bool=true,"bin":binId?}</code> |
| `edit.redo` | やり直し | なし |
| `edit.removeAttributes` | 属性を削除… | <code>{"clips":[id]?,"motion":bool=true,"opacity":bool=true,"timeRemapping":bool=true,"volume":bool=true,"channelVolume":bool=true,"panner":bool=true,"effects":bool&#124;[effectId]=true}</code> |
| `edit.removeUnused` | 未使用の項目を削除 | なし |
| `edit.rippleDelete` | リップル削除 | <code>{"clips":[id]?,"clip":id?} (explicit clips work without a selection)</code> |
| `edit.rippleDeleteHead` | 先頭フレームをリップル削除 | <code>{"clips":[id]?,"clip":id?}</code> |
| `edit.selectAll` | すべて選択 | なし |
| `edit.selectAllMatching` | 一致するクリップをすべて選択 | <code>{"clips":[id]?}</code> |
| `edit.selectLabelGroup` | ラベルグループを選択 | なし |
| `edit.undo` | 取り消し | なし |

## effects

エフェクト

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `effects.addKeyframe` | キーフレームを追加/削除 | <code>{"clip":id,"effect":str&#124;index,"param":str,"mask":n?,"time":ticks?}</code> |
| `effects.apply` | Apply Effect | <code>{"clips":[id]?,"effect":"gaussian_blur&#124;Gaussian Blur&#124;…"}</code> |
| `effects.deleteKeyframe` | Delete Keyframe | <code>{"clip":id,"effect":str&#124;index,"param":str,"mediaTime":ticks}</code> |
| `effects.list` | List Effects | <code>{"kind":"Video"&#124;"Audio"&#124;"VideoTransition"&#124;"AudioTransition"?,"folder":"Video Transitions/Wipe"?,"detail":bool?}</code> |
| `effects.moveKeyframe` | Move Keyframe | <code>{"clip":id,"effect":str&#124;index,"param":str,"mediaTime":ticks,"to":ticks,"value":any?,"merge":bool?,"begin":bool?}</code> |
| `effects.moveKeyframes` | Move Keyframes | <code>{"keyframes":[{"clip":id,"effect":index,"param":str,"mask":n?,"time":mediaTicks}],"delta":timelineTicks}</code> |
| `effects.remove` | エフェクトを削除 | <code>{"clip":id,"index":n}</code> |
| `effects.reset` | エフェクトをリセット | <code>{"clip":id,"index":n}</code> |
| `effects.resetParam` | パラメーターをリセット | <code>{"clip":id,"effect":str&#124;index,"param":str}</code> |
| `effects.select` | Select Effect | <code>{"clip":id,"effect":index&#124;id}&#124;{"none":true}</code> |
| `effects.setDefaultTransition` | Set Selected as Default Transition | <code>{"effect":"constant_power&#124;constant_gain&#124;exponential_fade&#124;&lt;video transition&gt;"}</code> |
| `effects.setInterpolation` | Keyframe Interpolation | <code>{"clip":id,"effect":str&#124;index,"param":str,"mediaTime":ticks,"interpolation":"linear&#124;bezier&#124;autoBezier&#124;continuousBezier&#124;hold&#124;easeIn&#124;easeOut"}&#124;{"keyframes":[{"clip":id,"effect":index,"param":str,"mask":n?,"time":mediaTicks}],"interpolation":str}</code> |
| `effects.setKeyframe` | Edit Keyframe | <code>{"clip":id,"effect":str&#124;index,"param":str,"mediaTime":ticks,"value":any?,"inInfluence":0..1?,"outInfluence":0..1?,"merge":bool?,"begin":bool?}</code> |
| `effects.setParam` | Set Effect Parameter | <code>{"clip":id&#124;"clips":[id] (every listed clip takes the value in one undo step; clips on locked tracks are skipped and listed in `skipped`),"effect":"motion"&#124;index,"param":str,"mask":n?,"value":num&#124;[x,y]&#124;"#rrggbb"&#124;bool&#124;path&#124;"option name" (a choice takes its index or its name),"time":ticks? (where the keyframe goes when the parameter is animated, kept there even outside the clip; default: the playhead, pinned to the clip; a parameter that is not animated gets a new static value whatever the time),"keyframe":bool? (true: write a keyframe at `time` and animate the parameter),"axis":"x"&#124;"y"? (a point parameter: `value` is a number for that axis, and each clip keeps its other one),"merge":bool&#124;key?,"begin":bool?}</code> |
| `effects.toggleAnimation` | Toggle Animation | <code>{"clip":id,"effect":str&#124;index,"param":str,"mask":n?}</code> |
| `effects.toggleEnabled` | Toggle Effect | <code>{"clip":id,"index":n}</code> |

## essentialSound

音声の役割・ダッキング

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `essentialSound.applyPreset` | Apply Sound Preset | <code>{"clips":[id]?,"preset":str,"type":"dialogue&#124;music&#124;sfx&#124;ambience"?}</code> |
| `essentialSound.autoMatch` | ラウドネスを自動マッチ | <code>{"clips":[id]?,"target":lufs?}</code> |
| `essentialSound.clearType` | オーディオの種類をクリア | <code>{"clips":[id]?}</code> |
| `essentialSound.deletePreset` | Delete Sound Preset | <code>{"name":str,"type":"dialogue&#124;music&#124;sfx&#124;ambience"?}</code> |
| `essentialSound.generateDucking` | ダッキングキーフレームを生成 | <code>{"clips":[id]?}</code> |
| `essentialSound.inspect` | Inspect Essential Sound | <code>{"clips":[id]?}</code> |
| `essentialSound.savePreset` | Save Sound Preset | <code>{"clips":[id]?,"name":str}</code> |
| `essentialSound.set` | Essential Sound Setting | <code>{"clips":[id]?,"key":"repair.noise.on&#124;repair.noise.amount&#124;repair.humHz&#124;clarity.eqPreset&#124;creative.reverbPreset&#124;ducking.reduceDb&#124;volume.levelDb&#124;mute&#124;…","value":any,"values":{key:value}?,"begin":bool?}</code> |
| `essentialSound.setType` | Set Audio Type | <code>{"clips":[id]?,"type":"dialogue&#124;music&#124;sfx&#124;ambience"}</code> |

## events

イベントの記録

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `events.clear` | すべてのイベントをクリア | なし |
| `events.list` | List Events | <code>{"level":"info&#124;warning&#124;error"?,"since":id?}</code> |

## export

書き出しとキュー

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `export.formats` | List Export Formats | なし |
| `export.presets.delete` | Delete Export Preset | <code>{"name":str}</code> |
| `export.presets.export` | Export Export Presets | <code>{"path":str,"names":[str]?}</code> |
| `export.presets.favorite` | Favorite Export Preset | <code>{"name":str,"favorite":bool?}</code> |
| `export.presets.get` | Get Export Preset | <code>{"name":str}</code> |
| `export.presets.import` | Import Export Presets | <code>{"path":str}</code> |
| `export.presets.list` | List Export Presets | <code>{"query":str?,"category":str?,"format":str?,"favorites":bool?}</code> |
| `export.presets.save` | Save Export Preset | <code>{"name":str,"from":str?,"settings":ExportSettings?,"category":str?,"description":str?,"overwrite":bool=true, …flat overrides}</code> |
| `export.queue.add` | Send to Export Queue | <code>{…settings params,"path":str&#124;dir?,"sequences":[id]?,"ranges":[range]?,"start":bool?,"wait":bool?}</code> |
| `export.queue.cancel` | キュー内の書き出しをキャンセル | <code>{"id":id?,"wait":bool?}</code> |
| `export.queue.clear` | 終了した書き出しをクリア | <code>{"all":bool=false}</code> |
| `export.queue.list` | List Export Queue | なし |
| `export.queue.move` | Reorder Queued Export | <code>{"id":id,"to":index?,"by":int?}</code> |
| `export.queue.remove` | Remove Queued Export | <code>{"id":id}</code> |
| `export.queue.retry` | Retry Queued Export | <code>{"id":id,"start":bool?,"wait":bool?}</code> |
| `export.queue.start` | 書き出しキューを開始 | <code>{"wait":bool=false}</code> |
| `export.queue.stop` | 書き出しキューを停止 | なし |
| `export.quick` | クイック書き出し | <code>{"preset":str?,"path":str?,"wait":bool?, …settings params}</code> |
| `export.resolve` | Resolve Export Settings | <code>{…settings params, "path":str?}</code> |

## file

案件とファイル

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `file.autoSaveNow` | 今すぐ自動保存 | なし |
| `file.autoSaveStatus` | Auto Save Status | なし |
| `file.close` | 閉じる | <code>{"item":id?}</code> |
| `file.closeAllOtherProjects` | 他のプロジェクトをすべて閉じる | なし |
| `file.closeAllProjects` | すべてのプロジェクトを閉じる | <code>{"force":bool?}</code> |
| `file.closeProject` | プロジェクトを閉じる | <code>{"force":bool?}</code> |
| `file.discardRecovery` | 未保存の変更を破棄 | <code>{"id":str?,"all":bool?}</code> |
| `file.exportAaf` | AAF… | <code>{"path":str,"sequence":id?,"mixdownVideo":bool?,"mixdownFormat":"mov&#124;mxf"?,"breakoutToMono":bool?,"audio":"embedded&#124;separate&#124;linked"?,"audioFormat":"wav&#124;aiff&#124;mxf"?,"sampleRate":int?,"bitDepth":"16&#124;24"?,"trimAudio":bool?,"handles":frames?,"renderAudioEffects":bool?,"smallSectors":bool?}</code> |
| `file.exportAle` | Avid Log Exchange… | <code>{"path":str,"items":[id]?}</code> |
| `file.exportAudioFinishing` | Audio Finishing (AAF + Guide Video)… | <code>{"path":str?,"sequence":id?,"guideVideo":bool?,"audio":"embedded&#124;separate"?,"sampleRate":int?,"bitDepth":"16&#124;24"?,"handles":frames?,"wait":bool=false}</code> |
| `file.exportEdl` | EDL… | <code>{"path":str}</code> |
| `file.exportFcp7Xml` | Final Cut Pro XML… | <code>{"path":str}</code> |
| `file.exportFcpxml` | FCPXML… | <code>{"path":str}</code> |
| `file.exportFrame` | フレームを書き出し | <code>{"path":str?,"format":"png&#124;jpeg&#124;tiff&#124;bmp"?,"depth":8&#124;16?,"import":bool?,"target":"source&#124;program"?,"item":id?,"sequence":id?,"time":ticks?}</code> |
| `file.exportGraphicsTemplate` | モーショングラフィックステンプレート… | <code>as graphics.template.export</code> |
| `file.exportHandoff` | For Handoff… | <code>{"path":str,"format":"fcp7xml&#124;aaf&#124;otio&#124;fcpxml"=fcp7xml,"sequence":id?,"copyMedia":bool=true,"referenceVideo":bool=false,"choices":{key:"separate&#124;omit"}?,"wait":bool=false}</code> |
| `file.exportInterchange` | Export Interchange | <code>{"format":"edl&#124;xml&#124;fcpxml&#124;otio&#124;aaf&#124;omf"=xml,"path":str,"sequence":id?}</code> |
| `file.exportMedia` | メディア… | <code>{"path":str,"preset":str?,"settings":ExportSettings?,"format":"h264&#124;hevc&#124;prores&#124;dnxhr&#124;apv&#124;mjpeg&#124;mxf-op1a&#124;mxf-opatom&#124;png&#124;tiff&#124;bmp&#124;jpg&#124;tga&#124;dpx&#124;exr&#124;gif&#124;wav&#124;aiff&#124;aac&#124;mp3&#124;flac"?,"audioCodec":"auto&#124;aac&#124;pcm&#124;flac"?,"flacLevel":0..8=5,"width":u32?,"height":u32?,"fps":f64?,"bitrateKbps":u32?,"bitrateMode":"cbr&#124;vbr1Pass&#124;vbr2Pass&#124;crf"?,"crf":0..51=23,"hardwareEncoding":"off&#124;auto"?,"scale":f32=1,"audio":bool=true,"quality":0..100,"burnCaptions":bool=false,"alpha":bool=false,"exrCompression":"none&#124;rle&#124;zips&#124;zip"?,"captionSidecar":"srt&#124;vtt"?,"loudnessLufs":f64?,"proresProfile":"proxy&#124;lt&#124;standard&#124;hq&#124;4444&#124;4444xq"?,"dnxProfile":"lb&#124;sq&#124;hq&#124;hqx"?,"apvProfile":"422-10&#124;422-12&#124;444-10&#124;444-12&#124;4444-10&#124;4444-12&#124;400-10"?,"h264Profile":"baseline&#124;main&#124;high&#124;high10"?,"h264IntraOnly":bool=false,"mxfVideoCodec":"dnxhr&#124;proRes&#124;h264"?,"sequence":id?,"range":"entire&#124;inOut&#124;workArea&#124;custom"?,"startSeconds":f64?,"endSeconds":f64?,"wait":bool=false}</code> |
| `file.exportOmf` | OMF… | <code>{"path":str,"sequence":id?,"title":str?,"audio":"embedded&#124;separate"?,"audioFormat":"wav&#124;aiff"?,"sampleRate":int?,"bitDepth":"16&#124;24"?,"trimAudio":bool?,"handles":frames?,"renderAudioEffects":bool?,"breakoutToMono":bool?}</code> |
| `file.exportOtio` | OpenTimelineIO… | <code>{"path":str}</code> |
| `file.exportSelectionProject` | 選択項目を Cutset プロジェクトとして書き出し… | <code>{"path":str,"items":[id]?}</code> |
| `file.handoffCheck` | Check Handoff | <code>{"format":"fcp7xml&#124;aaf&#124;otio&#124;fcpxml"=fcp7xml,"sequence":id?}</code> |
| `file.import` | 読み込み… | <code>{"paths":[str],"bin":binId?,"imageSequence":bool?,"replace":bool?}</code> |
| `file.importAaf` | Import AAF… | <code>{"path":str,"bin":binId?}</code> |
| `file.importDemoFootage` | デモ素材 | <code>{"scene":"OceanSunset&#124;Aurora&#124;CityNight&#124;Dunes&#124;Plasma&#124;Forest"}</code> |
| `file.importFromMediaBrowser` | メディアブラウザーから読み込み | <code>{"paths":[str]?,"imageSequence":bool?}</code> |
| `file.importImageSequence` | 連番画像を読み込み… | <code>{"path":str,"bin":binId?}</code> |
| `file.listAutoSaves` | Browse Auto-Saves | なし |
| `file.mediaProperties` | 選択項目… | <code>{"items":[id]?}</code> |
| `file.mediaPropertiesFile` | ファイル… | <code>{"path":str}</code> |
| `file.newAdjustmentLayer` | 調整レイヤー… | <code>{"seconds":f64=5,"bin":binId?}</code> |
| `file.newBarsAndTone` | カラーバーとトーン… | <code>{"seconds":f64=10,"bin":binId?}</code> |
| `file.newBin` | ビン | <code>{"name":str,"parent":binId?}</code> |
| `file.newBinFromSelection` | 選択項目からビンを作成 | <code>{"items":[id]?,"name":str?}</code> |
| `file.newBlackVideo` | ブラックビデオ… | <code>{"seconds":f64,"bin":binId?}</code> |
| `file.newColorMatte` | カラーマット… | <code>{"color":"#rrggbb"?,"seconds":f64=5,"bin":binId?}</code> |
| `file.newCountingLeader` | ユニバーサルカウントリーダー… | <code>{"bin":binId?}</code> |
| `file.newOfflineFile` | オフラインファイル… | <code>{"name":str?,"fileName":str?,"tapeName":str?,"video":bool=true,"audio":bool=true,"width":u32?,"height":u32?,"fps":f64?,"sampleRate":u32=48000,"channels":u32=2,"timecode":"HH:MM:SS:FF"?,"seconds":f64=10,"description":str?}</code> |
| `file.newProject` | プロジェクト… | <code>{"name":str}</code> |
| `file.newProjectFromTemplate` | New Project from Template | <code>{"template":name&#124;path,"name":str?}</code> |
| `file.newSearchBin` | 検索ビン | <code>{"name":str?,"column":str?,"operator":str?,"text":str?,"rows":[..]?,"matchAll":bool?,"caseSensitive":bool?}</code> |
| `file.newSequence` | シーケンス… | <code>{"name":str,"width":u32=1920,"height":u32=1080,"fps":f64=23.976,"sampleRate":u32=48000,"video":n=3,"audio":n=3,"mix":"Stereo&#124;Mono&#124;5.1&#124;Adaptive"?,"trackType":"Standard&#124;Mono&#124;5.1&#124;Adaptive"?,"fromItem":itemId?,"fromItems":[itemId]?,"bin":binId?}</code> |
| `file.newSequenceFromClip` | クリップからシーケンスを作成 | <code>{"items":[id]?}</code> |
| `file.newTransparentVideo` | 透明ビデオ… | <code>{"bin":binId?}</code> |
| `file.open` | プロジェクトを開く… | <code>{"path":str}</code> |
| `file.openAsCopy` | 別名で開く | <code>{"path":path,"open":bool=true}</code> |
| `file.openDemoProject` | デモプロジェクト | なし |
| `file.openRecoveryAs` | 復旧の版を別名で開く… | <code>{"version":path,"path":path?,"open":bool=true}</code> |
| `file.projectManager` | プロジェクトマネージャー… | <code>{"destination":str,"mode":"collect&#124;consolidate","sequences":[id]?,"excludeUnused":bool=true,"handles":frames=30,"preset":"prores_lt&#124;prores_hq&#124;h264&#124;…","includeProxies":bool,"includePreviews":bool=false,"projectName":str?,"dryRun":bool=false,"overwrite":bool=false,"wait":bool=false}</code> |
| `file.projectMarker` | Project Open Elsewhere | <code>{"path":path}</code> |
| `file.projectSettings.general` | 一般… | <code>{"renderer":"gpu&#124;software"?,"videoDisplay":"timecode&#124;feet35&#124;feet16&#124;frames"?,"audioDisplay":"samples&#124;milliseconds"?,"captureFormat":"DV&#124;HDV"?,"titleSafe":[h,v]?,"actionSafe":[h,v]?}</code> |
| `file.projectSettings.scratchDisks` | スクラッチディスク… | <code>{"captured":path&#124;null?,"videoPreviews":path&#124;null?,"audioPreviews":path&#124;null?,"autoSave":path&#124;null?}</code> |
| `file.recover` | 未保存の変更を復元… | <code>{"id":str?}</code> |
| `file.recoveryList` | List Recoverable Sessions | なし |
| `file.recoveryVersions` | 復旧の版の一覧 | <code>{"project":path?}</code> |
| `file.replaceFonts` | プロジェクト内のフォントを置換… | <code>{"from":family&#124;{"family","style"?},"to":family&#124;{"family","style"?},"toStyle":str?}</code> |
| `file.reveal` | Finder で表示 | <code>{"items":[id]?}</code> |
| `file.revert` | 保存済みの状態に戻す | なし |
| `file.save` | 保存 | <code>{"path":str?}</code> |
| `file.saveAll` | すべて保存 | なし |
| `file.saveAs` | 別名で保存… | <code>{"path":str}</code> |
| `file.saveAsTemplate` | テンプレートとして保存… | <code>{"name":str?,"path":str?}</code> |
| `file.saveCopy` | コピーを保存… | <code>{"path":str}</code> |
| `file.templates` | List Project Templates | なし |

## fonts

フォント

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `fonts.list` | List Fonts | <code>{"system":bool=true (scan the system font folders)}</code> |

## graphics

タイトルとグラフィック

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `graphics.align` | Align Layers | <code>{"clip":id?,"layers":[n]?,"align":"left&#124;hcenter&#124;right&#124;top&#124;vcenter&#124;bottom","to":"frame&#124;group&#124;selection"="frame" (frame: each layer; group: the layers' union; one layer always aligns to the frame)}</code> |
| `graphics.alignFrame.bottom` | 下 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.alignFrame.hcenter` | 水平方向の中央に整列 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.alignFrame.left` | 左 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.alignFrame.right` | 右 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.alignFrame.top` | 上 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.alignFrame.vcenter` | 垂直方向の中央に整列 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.alignGroup.bottom` | 下 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.alignGroup.hcenter` | 水平方向の中央に整列 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.alignGroup.left` | 左 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.alignGroup.right` | 右 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.alignGroup.top` | 上 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.alignGroup.vcenter` | 垂直方向の中央に整列 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.alignSelection.bottom` | 下 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.alignSelection.hcenter` | 水平方向の中央に整列 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.alignSelection.left` | 左 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.alignSelection.right` | 右 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.alignSelection.top` | 上 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.alignSelection.vcenter` | 垂直方向の中央に整列 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.alignTextCenter` | テキストを中央揃え | なし |
| `graphics.alignTextLeft` | テキストを左揃え | なし |
| `graphics.alignTextRight` | テキストを右揃え | なし |
| `graphics.arrangeLayer` | Arrange Graphic Layer | <code>{"clip":id?,"layer":n?,"to":"front&#124;back&#124;forward&#124;backward"&#124;index}</code> |
| `graphics.bringForward` | 前面へ | <code>{"clip":id?,"layer":n?}</code> |
| `graphics.bringToFront` | 最前面へ | <code>{"clip":id?,"layer":n?}</code> |
| `graphics.deleteLayer` | グラフィックレイヤーを削除 | <code>{"clip":id?,"layer":n?}</code> |
| `graphics.distribute` | Distribute Layers | <code>{"clip":id?,"layers":[n] (3 or more)?,"axis":"horizontal&#124;vertical","space":bool=false (equal gaps instead of equal centre spacing)}</code> |
| `graphics.distributeHorizontally` | 水平方向に均等配置 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.distributeSpaceHorizontally` | 水平方向の間隔を均等化 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.distributeSpaceVertically` | 垂直方向の間隔を均等化 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.distributeVertically` | 垂直方向に均等配置 | <code>{"clip":id?,"layers":[n]? (default: the selected layers; selected video clips move by Motion Position)}</code> |
| `graphics.fontSizeDown` | フォントサイズを 1 単位下げる | なし |
| `graphics.fontSizeDown5` | フォントサイズを 5 単位下げる | なし |
| `graphics.fontSizeUp` | フォントサイズを 1 単位上げる | なし |
| `graphics.fontSizeUp5` | フォントサイズを 5 単位上げる | なし |
| `graphics.fonts.used` | List Fonts Used | なし |
| `graphics.leadingDown` | 行送りを 1 単位減らす | なし |
| `graphics.leadingDown5` | 行送りを 5 単位減らす | なし |
| `graphics.leadingUp` | 行送りを 1 単位増やす | なし |
| `graphics.leadingUp5` | 行送りを 5 単位増やす | なし |
| `graphics.list` | List Graphic Layers | <code>{"clip":id?}</code> |
| `graphics.moveLayers` | Move Graphic Layers | <code>{"clip":id?,"layers":[n]? (default: the selected layers),"delta":[dx,dy] (graphic pixels)}</code> |
| `graphics.newEllipse` | 楕円 | <code>{"position":[x,y]?,"size":[w,h]=[400,200],"clip":id?,"seconds":f64=5,"track":index?,"time":ticks?}</code> |
| `graphics.newFromFile` | ファイルから… | <code>{"path":str,"time":ticks?,"track":index?} (imports the image or video and places it above the clips at the playhead)</code> |
| `graphics.newPolygon` | 多角形 | <code>{"position":[x,y]?,"size":[w,h]=[300,300],"sides":n=6,"clip":id?,"seconds":f64=5,"track":index?,"time":ticks?}</code> |
| `graphics.newRectangle` | 長方形 | <code>{"position":[x,y]?,"size":[w,h]=[400,200],"clip":id?,"seconds":f64=5,"track":index?,"time":ticks?}</code> |
| `graphics.newShape` | シェイプ | <code>{"shape":"rectangle&#124;ellipse&#124;polygon&#124;path","position":[x,y]? (the shape's centre),"size":[w,h]=[400,200],"points":[[x,y],…]?,"clip":id? (add the shape to this graphic),"seconds":f64=5,"track":index?,"time":ticks?}</code> |
| `graphics.newText` | テキスト | <code>{"text":str="New Text","position":[x,y]? (point text: its alignment point on the first baseline; with `box`: the box's top-left corner),"box":[w,h]? (paragraph text wrapped in a box this size),"clip":id?,"newClip":bool?,"vertical":bool=false,"size":px=100,"font":str?,"fontStyle":str?,"seconds":f64=5,"track":index?,"time":ticks?}</code> |
| `graphics.newVerticalText` | 縦書き | <code>{"text":str="New Text","position":[x,y]?,"clip":id?,"size":px=100,"seconds":f64=5,"time":ticks?}</code> |
| `graphics.nudgeDown` | 選択したオブジェクトを 1 単位下へ微調整 | なし |
| `graphics.nudgeDown5` | 選択したオブジェクトを 5 単位下へ微調整 | なし |
| `graphics.nudgeLeft` | 選択したオブジェクトを 1 単位左へ微調整 | なし |
| `graphics.nudgeLeft5` | 選択したオブジェクトを 5 単位左へ微調整 | なし |
| `graphics.nudgeRight` | 選択したオブジェクトを 1 単位右へ微調整 | なし |
| `graphics.nudgeRight5` | 選択したオブジェクトを 5 単位右へ微調整 | なし |
| `graphics.nudgeUp` | 選択したオブジェクトを 1 単位上へ微調整 | なし |
| `graphics.nudgeUp5` | 選択したオブジェクトを 5 単位上へ微調整 | なし |
| `graphics.pin` | レスポンシブデザイン - 位置 | <code>{"clip":id?,"layer":n&#124;name?,"to":"frame"&#124;"none"&#124;layer index&#124;layer name,"edges":["left","top","right","bottom"]&#124;"all"="all"}</code> |
| `graphics.resetAllParameters` | すべてのパラメーターをリセット | <code>{"clip":id?,"layers":[n]? (default: the selected layers, else all)}</code> |
| `graphics.resetDuration` | 長さをリセット | <code>{"clip":id?,"seconds":f64=5 (the default graphic duration; limited by the next clip on the track)}</code> |
| `graphics.selectLayer` | Select Graphic Layer | <code>{"clip":id?,"layers":[n]}</code> |
| `graphics.selectNextGraphic` | 次のグラフィックを選択 | なし |
| `graphics.selectNextLayer` | 次のレイヤーを選択 | なし |
| `graphics.selectPreviousGraphic` | 前のグラフィックを選択 | なし |
| `graphics.selectPreviousLayer` | 前のレイヤーを選択 | なし |
| `graphics.sendBackward` | 背面へ | <code>{"clip":id?,"layer":n?}</code> |
| `graphics.sendToBack` | 最背面へ | <code>{"clip":id?,"layer":n?}</code> |
| `graphics.set` | Set Graphic Properties | <code>{"clip":id?,"clips":[id]? (instead of `clip`: the same props on that layer of each listed graphic clip, as one undo step),"layer":n&#124;name?,"props":{"font":"Inter","font_style":"Bold","size":120,"align":"center","tracking":50,"leading":0,"fill_color":"#ffcc00","stroke":true,"stroke_width":6,"background":true,"shadow":true,"position":[x,y],"scale":100,"rotation":0,"opacity":100,…},"time":ticks? (timeline time, default the playhead: a property that is already animated gets or changes a keyframe there, any other changes its fixed value),"keyframe":bool? (true: every property in `props` gets a keyframe at `time` and becomes animated; the result lists each one's keyframe count),"merge":bool?,"begin":bool?}</code> |
| `graphics.setCharStyle` | Character Style | <code>{"clip":id?,"layer":n&#124;name?,"start":char=0,"end":char=len,"style":{"font":str,"fontStyle":str,"size":px,"color":"#rrggbb","stroke":bool,"strokeColor":"#rrggbb","strokeWidth":px,"strokeType":"outer&#124;center&#124;inner","stroke2":bool,"stroke2Color":"#rrggbb","stroke2Width":px,"stroke2Type":"outer&#124;center&#124;inner","bold":bool,"italic":bool,"underline":bool,"strikethrough":bool,"tracking":n,"baselineShift":px,"caps":"normal&#124;all caps&#124;small caps"},"clear":bool? (remove styles from the range),"merge":bool?,"begin":bool? (start a new undo gesture)}</code> |
| `graphics.setResponsiveTime` | レスポンシブデザイン - 時間 | <code>{"clip":id?,"introFrames":n?,"outroFrames":n? (or introSeconds / outroSeconds, or ticks as intro / outro),"merge":bool?,"begin":bool? (start a new undo gesture)}</code> |
| `graphics.setRoll` | Roll/Crawl Options | <code>{"clip":id?,"mode":"off&#124;roll&#124;crawlLeft&#124;crawlRight"?,"startOffScreen":bool?,"endOffScreen":bool?,"prerollFrames":n?,"easeInFrames":n?,"easeOutFrames":n?,"postrollFrames":n? (or …Seconds, or ticks as preroll/easeIn/easeOut/postroll),"merge":bool?,"begin":bool? (start a new undo gesture)}</code> |
| `graphics.setText` | Edit Text | <code>{"clip":id?,"layer":n&#124;name?,"text":str,"merge":bool? (coalesce with the previous Edit Text undo step of the same layer)}</code> |
| `graphics.setTextType` | テキストレイヤーの種類 | <code>{"clip":id?,"layer":n&#124;name?,"type":"point&#124;paragraph" (point: no box, handles scale the text; paragraph: the text wraps in a box that handles resize)}</code> |
| `graphics.template.apply` | Apply Graphics Template | <code>{"template":id&#124;name&#124;path,"values":{control id or name: value}?,"time":ticks?,"track":index?}</code> |
| `graphics.template.controls` | List Template Properties | <code>{"clip":id?}</code> |
| `graphics.template.export` | モーショングラフィックステンプレートとして書き出し… | <code>{"clip":id?,"name":str,"category":str="My Templates","description":str?,"controls":[{"layer":n&#124;name,"param":"text&#124;fill_color&#124;size&#124;font&#124;position&#124;enabled&#124;…","name":str?,"kind":"text&#124;color&#124;slider&#124;checkbox&#124;font&#124;position"?,"min":f64?,"max":f64?,"id":str?}]? (default: each text layer's text),"path":str? (default: the user templates folder),"embedFonts":bool=false,"fontLicense":str?}</code> |
| `graphics.template.install` | モーショングラフィックステンプレートをインストール… | <code>{"path":str (a .fcgt file; Adobe .mogrt files are refused)}</code> |
| `graphics.template.list` | List Graphics Templates | <code>{"query":str? (search names, categories, descriptions, tags),"category":str?,"source":"builtin&#124;user"?}</code> |
| `graphics.template.remove` | Remove Graphics Template | <code>{"template":id&#124;name (a user template)}</code> |
| `graphics.template.set` | Set Template Property | <code>{"clip":id?,"control":id&#124;name,"value":any,"merge":bool? (a drag: one undo step),"begin":bool? (start a new undo gesture)} or {"clip":id?,"values":{control: value},"merge":bool?,"begin":bool?}</code> |
| `graphics.template.thumbnail` | Graphics Template Thumbnail | <code>{"template":id&#124;name&#124;path,"width":px=320,"path":str? (write a PNG there; else returned as pngBase64)}</code> |
| `graphics.upgradeCaption` | キャプションをグラフィックに変換 | <code>{"captions":[id]? (default: the selected captions, else the one under the playhead)}</code> |
| `graphics.upgradeToSourceGraphic` | ソースグラフィックに変換 | <code>{"clip":id?}</code> |

## help

環境の診断

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `help.systemReport` | システム互換性レポート | なし |

## history

履歴

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `history.clear` | 履歴を消去 | なし |
| `history.deleteRedoable` | やり直し可能な操作を削除 | なし |
| `history.list` | List History | なし |

## jobs

処理の進み具合

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `jobs.cancel` | Cancel Job | <code>{"job":id}</code> |
| `jobs.list` | List Jobs | なし |

## labels

ラベル

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `labels.deletePreset` | Delete Label Color Preset | <code>{"name":str}</code> |
| `labels.exportPreset` | Export Label Color Preset | <code>{"path":str}</code> |
| `labels.importPreset` | Import Label Color Preset | <code>{"path":str}</code> |
| `labels.presets` | ラベルカラープリセット | なし |

## lumetri

カラー補正

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `lumetri.applyMatch` | マッチを適用 | <code>{"clip":id?,"referenceTime":ticks?&#124;"referenceFrame":n?&#124;"referenceTimecode":str?,"faceDetection":bool=true}</code> |
| `lumetri.applyPreset` | カラーグレーディングプリセットを適用 | <code>{"name":str,"clips":[id]?}</code> |
| `lumetri.exportCube` | Export .cube… | <code>{"clip":id?,"path":str,"size":n=33}</code> |
| `lumetri.presetThumbnails` | カラーグレーディングプリセットのサムネイル | <code>{"folder":str?,"names":[str]?,"width":n=160,"columns":n=4,"path":str?}</code> |
| `lumetri.presets` | カラーグレーディングプリセットを一覧表示 | <code>{"folder":str?}</code> |
| `lumetri.setInputLut` | 入力 LUT を設定 | <code>{"clip":id?,"lut":"lib:&lt;id&gt;"&#124;"builtin:&lt;id&gt;"&#124;""?,"path":str?}</code> |
| `lumetri.setLook` | クリエイティブのルックを設定 | <code>{"clip":id?,"lut":"lib:&lt;id&gt;"&#124;"builtin:&lt;id&gt;"&#124;""?,"path":str?}</code> |
| `lumetri.setSection` | カラーグレーディングのセクションを切り替え | <code>{"clip":id?,"section":"basic"&#124;"creative"&#124;"curves"&#124;"wheels"&#124;"hsl"&#124;"vignette","on":bool?}</code> |

## lut

LUT

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `lut.export` | Export LUT | <code>{"lut":"lib:&lt;id&gt;"&#124;"builtin:&lt;id&gt;","path":str,"format":"cube"&#124;"3dl"?}</code> |
| `lut.import` | Import LUT… | <code>{"path":str,"name":str?}</code> |
| `lut.list` | List LUTs | なし |
| `lut.remove` | Remove LUT | <code>{"id":str}</code> |

## markers

マーカーと範囲

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `markers.add` | マーカーを追加 | <code>{"target":"program&#124;source","time":ticks?,"name":str?,"comment":str?,"color":label_or_hex?,"author":str?,"durationFrames":i64?}</code> |
| `markers.addChapter` | チャプターマーカーを追加… | <code>{"time":ticks?,"name":str?,"comment":str?,"color":label_or_hex?,"author":str?}</code> |
| `markers.addFlashCue` | フラッシュキューマーカーを追加… | <code>{"time":ticks?,"name":str?,"comment":str?,"color":label_or_hex?,"author":str?}</code> |
| `markers.addRange` | 範囲マーカーを追加 | <code>{"time":ticks?,"durationFrames":i64=1s,"duration":ticks?,"name":str?,"comment":str?,"color":label_or_hex?,"author":str?}</code> |
| `markers.addRangeInOut` | イン点からアウト点までの範囲マーカーを追加 | <code>{"name":str?,"comment":str?,"color":label_or_hex?,"author":str?}</code> |
| `markers.clearAll` | マーカーをクリア | <code>{"target":"program&#124;source"}</code> |
| `markers.clearCurrent` | 選択したマーカーをクリア | <code>{"target":"program&#124;source"}</code> |
| `markers.clearIn` | イン点をクリア | <code>{"target":"program&#124;source"}</code> |
| `markers.clearInOut` | イン点とアウト点をクリア | <code>{"target":"program&#124;source"}</code> |
| `markers.clearOut` | アウト点をクリア | <code>{"target":"program&#124;source"}</code> |
| `markers.copyPasteIncludesSequenceMarkers` | コピーと貼り付けにシーケンスマーカーを含める | <code>{"on":bool?}</code> |
| `markers.delete` | マーカーを削除 | <code>{"target":"program&#124;source","sequence":id?,"item":id?,"marker":id&#124;"markers":[id]}</code> |
| `markers.edit` | マーカーを編集… | <code>{"target":"program&#124;source","sequence":id?,"item":id?,"marker":id&#124;"markers":[id],"time":ticks?,"frame":i64?,"durationFrames":i64?,"name":str?,"comment":str?,"author":str?,"url":str?,"color":label_or_hex?,"kind":"comment&#124;chapter&#124;segmentation&#124;webLink&#124;flashCue"?}</code> |
| `markers.exportCsv` | マーカーを CSV として書き出し… | <code>{"path":str} (all markers in the active sequence)</code> |
| `markers.filterColors` | Marker Colour Filter | <code>{"hidden":[label_or_hex]}&#124;{"color":label_or_hex,"visible":bool?}</code> |
| `markers.goNext` | 次のマーカーへ移動 | <code>{"target":"program&#124;source"}</code> |
| `markers.goPrev` | 前のマーカーへ移動 | <code>{"target":"program&#124;source"}</code> |
| `markers.goToIn` | イン点へ移動 | <code>{"target":"program&#124;source"}</code> |
| `markers.goToOut` | アウト点へ移動 | <code>{"target":"program&#124;source"}</code> |
| `markers.goToSplitAudioIn` | オーディオのイン点 | <code>{"target":"program&#124;source"}</code> |
| `markers.goToSplitAudioOut` | オーディオのアウト点 | <code>{"target":"program&#124;source"}</code> |
| `markers.goToSplitVideoIn` | ビデオのイン点 | <code>{"target":"program&#124;source"}</code> |
| `markers.goToSplitVideoOut` | ビデオのアウト点 | <code>{"target":"program&#124;source"}</code> |
| `markers.markClip` | クリップをマーク | なし |
| `markers.markIn` | イン点をマーク | <code>{"time":ticks?,"frame":i64?,"seconds":f64?,"timecode":str?,"target":"program&#124;source"}</code> |
| `markers.markOut` | アウト点をマーク | <code>{"time":ticks?,"frame":i64?,"seconds":f64?,"timecode":str?,"target":"program&#124;source"}</code> |
| `markers.markSelection` | 選択範囲をマーク | なし |
| `markers.markSplitAudioIn` | オーディオのイン点 | <code>{"time":ticks?,"frame":i64?,"seconds":f64?,"timecode":str?,"target":"program&#124;source"}</code> |
| `markers.markSplitAudioOut` | オーディオのアウト点 | <code>{"time":ticks?,"frame":i64?,"seconds":f64?,"timecode":str?,"target":"program&#124;source"}</code> |
| `markers.markSplitVideoIn` | ビデオのイン点 | <code>{"time":ticks?,"frame":i64?,"seconds":f64?,"timecode":str?,"target":"program&#124;source"}</code> |
| `markers.markSplitVideoOut` | ビデオのアウト点 | <code>{"time":ticks?,"frame":i64?,"seconds":f64?,"timecode":str?,"target":"program&#124;source"}</code> |
| `markers.rippleSequenceMarkers` | シーケンスマーカーをリップル | <code>{"on":bool?}</code> |
| `markers.showAllMarkerColors` | すべての色のマーカーを表示 | なし |

## masks

マスク

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `masks.add` | Create Mask | <code>{"clip":id?,"effect":index&#124;id?="opacity","shape":"ellipse"&#124;"polygon"&#124;"rectangle"&#124;"bezier","path":[[x,y]…]&#124;{vertices}?,"center":[x,y]?,"size":[w,h]?,"cornerRadius":px?}</code> |
| `masks.addVertex` | Add Mask Vertex | <code>{"clip":id?,"effect":index&#124;id?,"mask":n?,"after":n,"at":[x,y]}</code> |
| `masks.list` | List Masks | <code>{"clip":id?,"time":ticks?}</code> |
| `masks.moveVertex` | Move Mask Vertex | <code>{"clip":id?,"effect":index&#124;id?,"mask":n?,"vertex":n&#124;"vertices":[n],"handle":"point"&#124;"in"&#124;"out"?,"to":[x,y]?&#124;"delta":[dx,dy]?,"breakHandles":bool?,"merge":key?}</code> |
| `masks.remove` | マスクを削除 | <code>{"clip":id?,"effect":index&#124;id?,"mask":n?}</code> |
| `masks.removeVertex` | Delete Mask Vertex | <code>{"clip":id?,"effect":index&#124;id?,"mask":n?,"vertex":n}</code> |
| `masks.roundCorners` | Round Mask Corners | <code>{"clip":id?,"effect":index&#124;id?,"mask":n?,"radius":px,"vertices":[n]?}</code> |
| `masks.select` | Select Mask | <code>{"clip":id,"effect":index&#124;id,"mask":n}&#124;{"none":true}</code> |
| `masks.set` | マスクを変更 | <code>{"clip":id?,"effect":index&#124;id?,"mask":n?,"name":str?,"inverted":bool?,"mode":"none&#124;add&#124;subtract&#124;intersect&#124;lighten&#124;darken&#124;difference"?,"trackMethod":"position&#124;positionRotation&#124;positionScaleRotation"?,"feather":px?,"opacity":pct?,"expansion":px?,"path":path?,"time":ticks?,"merge":key?}</code> |
| `masks.toggleVertexSmooth` | Convert Mask Vertex | <code>{"clip":id?,"effect":index&#124;id?,"mask":n?,"vertex":n}</code> |
| `masks.track` | 選択したマスクをトラッキング | <code>{"clip":id?,"effect":index&#124;id?,"mask":n?,"direction":"forward"&#124;"backward"?,"frames":n?,"method":"position&#124;positionRotation&#124;positionScaleRotation"?,"wait":bool?}</code> |
| `masks.translate` | Move Mask | <code>{"clip":id?,"effect":index&#124;id?,"mask":n?,"delta":[dx,dy],"merge":key?}</code> |

## media

素材とプロキシ

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `media.attachProxies` | プロキシを関連付け… | <code>{"item":id,"path":str}&#124;{"items":[id],"paths":[str]},"force":bool=false</code> |
| `media.autoRelink` | Relink Moved Media | <code>{"from":str,"to":str}&#124;{"folder":str} + match options</code> |
| `media.colorInfo` | Media Colour Info | <code>{"item":id}</code> |
| `media.createProxies` | プロキシを作成… | <code>{"items":[id]?,"preset":"prores_proxy_quarter&#124;prores_proxy_half&#124;prores_lt_half&#124;h264_quarter&#124;h264_half"?,"destination":str?,"attach":bool=true,"wait":bool=false}</code> |
| `media.detachProxies` | プロキシの関連付けを解除 | <code>{"items":[id]?}</code> |
| `media.findMissing` | Find Missing Media | なし |
| `media.linkMedia` | メディアをリンク… | <code>{}  (opens the Link Media dialog; agents use media.relink / media.autoRelink)</code> |
| `media.makeOffline` | オフラインに設定… | <code>{"items":[id]?,"deleteFiles":bool=false}</code> |
| `media.offlineAll` | すべてオフライン | <code>{}  (mark every missing file offline, saved with the project, and close the Link Media dialog)</code> |
| `media.proxyPresets` | Proxy Presets | なし |
| `media.reconnectFullRes` | フル解像度メディアに再接続… | <code>{"item":id,"path":str}</code> |
| `media.refreshChanged` | 変更されたメディアを更新 | なし |
| `media.relink` | Relink Media | <code>{"item":id,"path":str,"force":bool=false,"confirmScriptSameFootage":bool=false,"relinkOthers":bool=true,"alignTimecode":bool=false,"match":{"fileName":bool,"extension":bool,"clipId":bool,"duration":bool,"mediaStart":bool,"metadata":bool}?}</code> |
| `media.relinkAll` | 見つかった素材を承認 | <code>{"links":[{"item":id,"path":str}],"alignTimecode":bool=false}</code> |
| `media.replaceFootage` | Replace Footage… | <code>{"item":id,"path":str}</code> |
| `media.search` | Search for Media | <code>{"folder":str,"item":id?,"exactName":bool=true}</code> |
| `media.status` | Media Status | <code>{"item":id?}</code> |
| `media.toggleProxies` | プロキシを切り替え | <code>{"enabled":bool?}</code> |

## mediaBrowser

素材ブラウザー

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `mediaBrowser.clearRecent` | 最近使用したディレクトリをクリア | なし |
| `mediaBrowser.favorite` | お気に入りに追加 | <code>{"path":str?,"remove":bool?}</code> |
| `mediaBrowser.import` | 読み込み | <code>{"paths":[str]?,"bin":binId?,"imageSequence":bool?}</code> |
| `mediaBrowser.list` | List Directory | <code>{"path":str?,"fileTypes":str?}</code> |
| `mediaBrowser.navigate` | Go to Directory | <code>{"path":str} &#124; {"back":true} &#124; {"forward":true} &#124; {"up":true}</code> |
| `mediaBrowser.openInSource` | ソースモニターで開く | <code>{"path":str?}</code> |
| `mediaBrowser.probe` | Media File Properties | <code>{"path":str}</code> |
| `mediaBrowser.roots` | Media Browser Locations | なし |
| `mediaBrowser.select` | Select Files | <code>{"paths":[str]}</code> |
| `mediaBrowser.settings` | メディアブラウザーの設定 | <code>{"fileTypes":"all&#124;video&#124;audio&#124;image&#124;project&#124;caption&#124;&lt;ext&gt;"?,"view":"list&#124;thumbnails"?,"columns":[str]?,"columnWidths":{str:f32}?,"importAsImageSequence":bool?,"hoverScrub":bool?,"thumbnailSize":f32?}</code> |

## mediaCache

素材キャッシュ

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `mediaCache.clean` | メディアキャッシュファイルを削除 | <code>{"all":bool?}</code> |
| `mediaCache.info` | Media Cache Info | なし |

## metadata

メタデータ

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `metadata.get` | Get Metadata | <code>{"item":id?,"clip":id?}</code> |
| `metadata.set` | Edit Metadata | <code>{"item":id?,"clip":id?,"field":"Name&#124;Label&#124;Description&#124;Scene&#124;Shot&#124;Log Note&#124;Comment&#124;Tape Name&#124;Client&#124;Camera Angle&#124;…","value":str} &#124; {"item":id?,"fields":{name:str}}</code> |

## mixer

トラックミキサー

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `mixer.addInsert` | Add Track Effect | <code>{"strip":"A1"&#124;"S1"&#124;"Mix"&#124;id,"effect":str,"slot":n?,"postFader":bool?}</code> |
| `mixer.addSend` | Add Send | <code>{"strip":"A1"&#124;"S1"&#124;id,"target":"S1"&#124;id,"levelDb":f64?,"preFader":bool?,"pan":f64?}</code> |
| `mixer.addSubmix` | オーディオサブミックストラックを追加 | <code>{"name":str?,"channels":"Mono&#124;Stereo&#124;5.1"?}</code> |
| `mixer.clearLane` | Clear Track Keyframes | <code>{"strip":"A1"&#124;"S1"&#124;"Mix"&#124;id,"lane":str?}</code> |
| `mixer.deleteKeyframe` | Delete Track Keyframe | <code>{"strip":"A1"&#124;"S1"&#124;"Mix"&#124;id,"lane":str?,"time":ticks}</code> |
| `mixer.deleteSubmix` | Delete Submix Track | <code>{"strip":"S1"&#124;id}</code> |
| `mixer.inspect` | Inspect Audio Track Mixer | <code>{"time":ticks?}</code> |
| `mixer.moveKeyframe` | Move Track Keyframe | <code>{"strip":"A1"&#124;"S1"&#124;"Mix"&#124;id,"lane":str?,"time":ticks,"newTime":ticks?,"value":f64?}</code> |
| `mixer.recordStart` | Start Automation Pass | <code>{"time":ticks?}</code> |
| `mixer.recordStop` | オートメーションを書き込み | <code>{"time":ticks?}</code> |
| `mixer.release` | Release Mixer Control | <code>{"strip":"A1"&#124;"S1"&#124;"Mix"&#124;id,"lane":str?,"time":ticks?}</code> |
| `mixer.removeInsert` | Remove Track Effect | <code>{"strip":"A1"&#124;"S1"&#124;"Mix"&#124;id,"slot":n}</code> |
| `mixer.removeSend` | センドを削除 | <code>{"strip":"A1"&#124;"S1"&#124;id,"send":n}</code> |
| `mixer.setInsert` | Track Effect Settings | <code>{"strip":"A1"&#124;"S1"&#124;"Mix"&#124;id,"slot":n,"enabled":bool?,"postFader":bool?,"params":{id:value}?}</code> |
| `mixer.setKeyframe` | Add Track Keyframe | <code>{"strip":"A1"&#124;"S1"&#124;"Mix"&#124;id,"lane":str?,"time":ticks?,"value":f64}</code> |
| `mixer.setSend` | Send Settings | <code>{"strip":"A1"&#124;"S1"&#124;id,"send":n,"levelDb":f64?,"pan":f64?,"preFader":bool?,"muted":bool?,"target":"S1"?}</code> |
| `mixer.setStrip` | Track Mixer Settings | <code>{"strip":"A1"&#124;"S1"&#124;"Mix"&#124;id,"name":str?,"volumeDb":f64?,"pan":f64?,"muted":bool?,"solo":bool?,"recordArm":bool?,"soloSafe":bool?,"mode":"Off&#124;Read&#124;Latch&#124;Touch&#124;Write"?,"output":"Mix"&#124;"S1"?,"inputMap":"Stereo&#124;Left&#124;Right&#124;Swap&#124;Mono"?,"channels":"Mono&#124;Stereo&#124;5.1"?}</code> |
| `mixer.setValue` | Set Mixer Control | <code>{"strip":"A1"&#124;"S1"&#124;"Mix"&#124;id,"lane":"volume&#124;pan&#124;mute&#124;send.&lt;i&gt;.level&#124;fx.&lt;slot&gt;.&lt;param&gt;","value":f64,"time":ticks?}</code> |
| `mixer.touch` | Touch Mixer Control | <code>{"strip":"A1"&#124;"S1"&#124;"Mix"&#124;id,"lane":"volume&#124;pan&#124;mute&#124;send.&lt;i&gt;.level&#124;fx.&lt;slot&gt;.&lt;param&gt;","value":f64,"time":ticks?}</code> |
| `mixer.writeAutomation` | Write Automation Points | <code>{"strip":"A1"&#124;"S1"&#124;"Mix"&#124;id,"lane":str?,"points":[[ticks,value]],"tolerance":f64?}</code> |

## multicam

マルチカメラ

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `multicam.audioFollowsVideo` | マルチカメラでオーディオをビデオに追従させる | <code>{"enabled":bool?}</code> |
| `multicam.autoAdjustQuality` | マルチカメラの再生画質を自動調整 | <code>{"enabled":bool?}</code> |
| `multicam.cut` | Cut to Camera | <code>{"camera":1..16&#124;"angle":0-based,"time":ticks?,"videoOnly":bool?}</code> |
| `multicam.cutToCamera` | Cut to Camera | <code>{"camera":1..16&#124;"angle":0-based,"time":ticks?,"videoOnly":bool?}</code> |
| `multicam.cutToCamera1` | カメラ 1 にカット | <code>{"videoOnly":bool?}</code> |
| `multicam.cutToCamera2` | カメラ 2 にカット | <code>{"videoOnly":bool?}</code> |
| `multicam.cutToCamera3` | カメラ 3 にカット | <code>{"videoOnly":bool?}</code> |
| `multicam.cutToCamera4` | カメラ 4 にカット | <code>{"videoOnly":bool?}</code> |
| `multicam.cutToCamera5` | カメラ 5 にカット | <code>{"videoOnly":bool?}</code> |
| `multicam.cutToCamera6` | カメラ 6 にカット | <code>{"videoOnly":bool?}</code> |
| `multicam.cutToCamera7` | カメラ 7 にカット | <code>{"videoOnly":bool?}</code> |
| `multicam.cutToCamera8` | カメラ 8 にカット | <code>{"videoOnly":bool?}</code> |
| `multicam.cutToCamera9` | カメラ 9 にカット | <code>{"videoOnly":bool?}</code> |
| `multicam.editCameras` | カメラを編集… | <code>{"sequence":id?,"cameras":[{"angle":0-based,"name":str?,"enabled":bool?}]?,"audio":"camera1&#124;all&#124;switch"?}</code> |
| `multicam.grid` | Multi-Camera Grid | <code>{"time":ticks?,"playing":bool?,"cellPixels":f32?,"playbackScale":f32?}</code> |
| `multicam.gridLayout` | マルチカメラのレイアウト | <code>{"layout":"auto&#124;2x2&#124;3x3&#124;4x4"}</code> |
| `multicam.inspect` | Inspect Multi-Camera | <code>{"time":ticks?}</code> |
| `multicam.nextPage` | 次のマルチカメラページ | なし |
| `multicam.page` | Multi-Camera Page | <code>{"page":0-based&#124;"next"&#124;"prev"}</code> |
| `multicam.prevPage` | 前のマルチカメラページ | なし |
| `multicam.recordStart` | Start Multi-Camera Recording | <code>{"time":ticks?}</code> |
| `multicam.recordStop` | マルチカメラの記録を停止 | <code>{"time":ticks?}</code> |
| `multicam.selectCamera1` | カメラ 1 を選択 | <code>{"videoOnly":bool?}</code> |
| `multicam.selectCamera2` | カメラ 2 を選択 | <code>{"videoOnly":bool?}</code> |
| `multicam.selectCamera3` | カメラ 3 を選択 | <code>{"videoOnly":bool?}</code> |
| `multicam.selectCamera4` | カメラ 4 を選択 | <code>{"videoOnly":bool?}</code> |
| `multicam.selectCamera5` | カメラ 5 を選択 | <code>{"videoOnly":bool?}</code> |
| `multicam.selectCamera6` | カメラ 6 を選択 | <code>{"videoOnly":bool?}</code> |
| `multicam.selectCamera7` | カメラ 7 を選択 | <code>{"videoOnly":bool?}</code> |
| `multicam.selectCamera8` | カメラ 8 を選択 | <code>{"videoOnly":bool?}</code> |
| `multicam.selectCamera9` | カメラ 9 を選択 | <code>{"videoOnly":bool?}</code> |
| `multicam.selectionTopDown` | マルチカメラの選択を上から順に | <code>{"enabled":bool?}</code> |
| `multicam.showPreviewMonitor` | マルチカメラプレビューモニターを表示 | <code>{"enabled":bool?}</code> |
| `multicam.switchAngle` | Switch Multi-Camera Angle | <code>{"camera":1..16 (shown order)&#124;"angle":0-based,"clips":[id]?,"time":ticks?,"videoOnly":bool?,"audioOnly":bool?}</code> |
| `multicam.transmitView` | マルチカメラ表示を送出 | <code>{"enabled":bool?}</code> |

## perf

性能情報

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `perf.stats` | Performance Statistics | なし |

## playhead

再生ヘッド

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `playhead.end` | シーケンスの終了位置へ移動 | なし |
| `playhead.nextEdit` | 次の編集点へ移動 | なし |
| `playhead.nextEditAnyTrack` | いずれかのトラックの次の編集点へ移動 | なし |
| `playhead.prevEdit` | 前の編集点へ移動 | なし |
| `playhead.prevEditAnyTrack` | いずれかのトラックの前の編集点へ移動 | なし |
| `playhead.selectedClipEnd` | 選択したクリップの終了位置へ移動 | なし |
| `playhead.selectedClipStart` | 選択したクリップの開始位置へ移動 | なし |
| `playhead.set` | 再生ヘッドを設定 | <code>{"time":ticks&#124;"frame":i64&#124;"seconds":f64&#124;"timecode":str}</code> |
| `playhead.start` | シーケンスの開始位置へ移動 | なし |
| `playhead.step` | Step Frames | <code>{"frames":i64}</code> |
| `playhead.stepBack` | 1 フレーム戻る | なし |
| `playhead.stepBack5` | 5 フレーム戻る | なし |
| `playhead.stepForward` | 1 フレーム進む | なし |
| `playhead.stepForward5` | 5 フレーム進む | なし |

## prefs

設定

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `prefs.get` | Get Preferences | <code>{"key":str?}</code> |
| `prefs.reset` | Reset Preferences | <code>{"category":str?}</code> |
| `prefs.schema` | Settings Schema | <code>{"category":str?}</code> |
| `prefs.set` | Set Preferences | <code>{"key":str,"value":any}&#124;{"values":{key:value}}</code> |

## presets

エフェクトプリセット

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `presets.apply` | Apply Preset | <code>{"preset":str,"clips":[id]?}</code> |
| `presets.delete` | プリセットを削除 | <code>{"name":str}</code> |
| `presets.export` | Export Presets | <code>{"path":str,"names":[str]?}</code> |
| `presets.import` | Import Presets | <code>{"path":str}</code> |
| `presets.list` | List Effect Presets | なし |
| `presets.rename` | Rename Preset | <code>{"name":str,"to":str}</code> |
| `presets.save` | プリセットを保存 | <code>{"clip":id?,"effects":[index]?,"name":str,"description":str?,"keyframes":"scale"&#124;"anchorIn"&#124;"anchorOut"&#124;"none"?}</code> |
| `presets.scan` | Scan Preset Library | なし |

## project

プロジェクトパネル

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `project.columns.list` | List Project Columns | なし |
| `project.columns.resize` | Resize Column | <code>{"column":str,"width":f32}</code> |
| `project.columns.set` | メタデータ表示 | <code>{"columns":[name&#124;{"name":str,"width":f32}]}</code> |
| `project.delete` | 消去 | <code>{"items":[id]?}</code> |
| `project.deleteSearchBin` | 検索ビンを削除 | <code>{"bin":id}</code> |
| `project.deselectAll` | すべてのプロジェクト項目の選択を解除 | なし |
| `project.editSearchBin` | Edit Search Bin | <code>{"bin":id,"name":str?,"column":str?,"operator":str?,"text":str?,"rows":[..]?,"matchAll":bool?,"caseSensitive":bool?}</code> |
| `project.freeform.alignToGrid` | グリッドに整列 | <code>{"bin":binId?,"grid":f32?,"width":f32?}</code> |
| `project.freeform.arrangements` | List Arrangements | <code>{"bin":binId?}</code> |
| `project.freeform.deleteArrangement` | 配置を削除 | <code>{"name":str,"bin":binId?}</code> |
| `project.freeform.layout` | Freeform Layout | <code>{"bin":binId?,"width":f32?}</code> |
| `project.freeform.move` | Move Clip Cards | <code>{"items":[id]?,"x":f32,"y":f32,"snap":bool?,"width":f32?} &#124; {"positions":{"&lt;id&gt;":[x,y]},"width":f32?}</code> |
| `project.freeform.options` | フリーフォーム表示のオプション… | <code>{"grid":f32?,"snap":bool?,"showNames":bool?,"showDurations":bool?,"cardSize":f32?}</code> |
| `project.freeform.reset` | グリッドにリセット | <code>{"bin":binId?}</code> |
| `project.freeform.resize` | クリップサイズ | <code>{"items":[id]?,"size":f32?,"step":1&#124;-1?,"width":f32?}</code> |
| `project.freeform.restoreArrangement` | 配置を復元 | <code>{"name":str,"bin":binId?}</code> |
| `project.freeform.saveArrangement` | 配置を保存 | <code>{"name":str,"bin":binId?,"width":f32?}</code> |
| `project.freeform.stack` | クリップをスタック | <code>{"items":[id]?,"width":f32?}</code> |
| `project.freeform.unstack` | クリップのスタックを解除 | <code>{"items":[id]?,"width":f32?}</code> |
| `project.ingestSettings` | 取り込み設定… | <code>{"enabled":bool?,"action":"copy&#124;transcode&#124;createProxies&#124;copyAndCreateProxies"?,"destination":str?,"preset":str?}</code> |
| `project.inspect` | Inspect Project | なし |
| `project.items` | List Project Panel Rows | <code>{"bin":binId?,"recursive":bool?}</code> |
| `project.matteColor` | Color Matte Color… | <code>{"item":id?,"color":"#rrggbb"}</code> |
| `project.moveToBin` | Move to Bin | <code>{"items":[id&#124;binId]?,"bin":binId&#124;null}</code> |
| `project.notes` | プロジェクトメモを取得 | なし |
| `project.renameBin` | Rename Bin | <code>{"bin":binId,"name":str}</code> |
| `project.searchBinItems` | Search Bin Contents | <code>{"bin":id}</code> |
| `project.select` | Select Project Items | <code>{"items":[id]}</code> |
| `project.selectAll` | すべてのプロジェクト項目を選択 | <code>{"bin":binId?,"expanded":[binId]?}</code> |
| `project.setMarks` | Set Source In/Out | <code>{"item":id,"in":ticks?&#124;null,"out":ticks?&#124;null}</code> |
| `project.setNotes` | プロジェクトメモを編集 | <code>{"text":str,"merge":str?}</code> |
| `project.sort` | Sort Project Items | <code>{"column":str,"descending":bool?}</code> |
| `project.view.get` | Project Panel View | なし |
| `project.view.set` | プロジェクトパネルの表示を設定 | <code>{"view":"list&#124;icon&#124;freeform"?,"iconSize":f32?,"fontSize":"small&#124;medium&#124;large&#124;extraLarge"?,"previewArea":bool?,"thumbnails":bool?,"thumbnailsShowEffects":bool?,"hoverScrub":bool?,"thumbnailControlsAllDevices":bool?,"iconSort":column&#124;{"column":str,"descending":bool}?}</code> |
| `project.viewPreset.delete` | Delete View Preset | <code>{"slot":1..10}</code> |
| `project.viewPreset.list` | List View Presets | なし |
| `project.viewPreset.rename` | Rename View Preset | <code>{"slot":1..10,"name":str}</code> |
| `project.viewPreset.restore` | 表示プリセットを復元 | <code>{"slot":1..10}</code> |
| `project.viewPreset.save` | 現在の表示をプリセットとして保存 | <code>{"slot":1..10?,"name":str?}</code> |
| `project.viewPreset.saveAs` | 新規表示プリセットとして保存 | <code>{"name":str?,"slot":1..10?}</code> |

## scopes

映像スコープ

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `scopes.read` | ビデオスコープを読み取る | <code>{"scopes":["waveform","parade","histogram","vectorscopeYuv","vectorscopeHls"]?,"waveformType":"rgb&#124;luma&#124;yc&#124;ycNoChroma"?,"paradeType":"rgb&#124;yuv&#124;rgbWhite"?,"colorSpace":"auto&#124;601&#124;709&#124;2100"?,"clamp":bool=true,"columns":n=8,"peaks":n=8,"bins":bool=true,"scale":0.5,"time":ticks?&#124;"frame"&#124;"seconds"&#124;"timecode"}</code> |

## script

台本

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `script.addMark` | Add Script Mark | <code>{"item":id,"take":id,"line":id,"sourceTime":ticks}</code> |
| `script.addSlate` | Add Script Slate | <code>{"item":id,"name":str}</code> |
| `script.addTake` | Add Script Take | <code>{"item":id,"slate":id?,"source":id,"startLine":id,"endLine":id,"x":number?}</code> |
| `script.copySection` | Copy Script Section | <code>{"item":id,"startLine":id,"endLine":id,"slates":[id]}</code> |
| `script.create` | New Script | <code>{"name":str,"bin":id?}</code> |
| `script.cueLine` | Cue Script Take Row | <code>{"item":id,"take":id,"line":id}</code> |
| `script.cueMark` | Cue Script Mark | <code>{"item":id,"take":id,"mark":id,"focus":bool?}</code> |
| `script.deleteLine` | Delete Script Line | <code>{"item":id,"line":id}</code> |
| `script.deleteMark` | Delete Script Mark | <code>{"item":id,"take":id,"mark":id}</code> |
| `script.deleteSlate` | Delete Script Setup | <code>{"item":id,"slate":id}</code> |
| `script.deleteTake` | Delete Script Take | <code>{"item":id,"take":id}</code> |
| `script.editLine` | Edit Script Line | <code>{"item":id,"line":id,"text":str}</code> |
| `script.importText` | Import Script Text | <code>{"name":str,"text":str,"bin":id?}</code> |
| `script.insertLine` | Insert Script Line | <code>{"item":id,"after":id?,"text":str}</code> |
| `script.inspect` | Inspect Script | <code>{"item":id}</code> |
| `script.mergeWithPrevious` | Join Script Lines | <code>{"item":id,"line":id,"text":str}</code> |
| `script.moveMark` | Move Script Mark | <code>{"item":id,"take":id,"mark":id,"line":id}</code> |
| `script.moveTake` | Reorder Script Take | <code>{"item":id,"take":id,"direction":-1&#124;1}</code> |
| `script.moveThumbnail` | Move Script Thumbnail | <code>{"item":id,"slate":id,"line":id,"x":number?}</code> |
| `script.pasteSection` | Paste Script Section | <code>{"item":id,"afterLine":id?,"section":object}</code> |
| `script.pasteText` | Paste Script Text | <code>{"item":id,"text":str,"afterLine":id?,"line":id?,"baseText":str?,"start":number?,"end":number?}</code> |
| `script.rebindTake` | Rebind Script Take | <code>{"item":id,"take":id,"source":id,"discardMarks":bool?,"allMatching":bool?}</code> |
| `script.setCoverage` | Set Script Take Coverage | <code>{"item":id,"take":id,"startLine":id,"endLine":id}</code> |
| `script.setLabel` | Set Script Scene/Page | <code>{"item":id,"line":id,"scene":str&#124;null?,"page":str&#124;null?}</code> |
| `script.setMarkTime` | Set Script Mark Time | <code>{"item":id,"take":id,"mark":id,"sourceTime":ticks}</code> |
| `script.setTakeStyle` | Set Script Take Style | <code>{"item":id,"take":id,"color":str?,"lineColors":[{"line":id,"color":str}]?,"offscreenLines":[id]?}</code> |
| `script.setThumbnailTime` | Set Script Thumbnail Frame | <code>{"item":id,"take":id,"time":ticks}</code> |
| `script.shiftSlate` | Move Script Setup | <code>{"item":id,"slate":id,"delta":number,"x":number?}</code> |
| `script.splitLine` | Split Script Line | <code>{"item":id,"line":id,"text":str,"at":number}</code> |

## sequence

シーケンス

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `sequence.addEdit` | 編集点を追加 | <code>{"time":ticks?}</code> |
| `sequence.addEditAllTracks` | すべてのトラックに編集点を追加 | <code>{"time":ticks?}</code> |
| `sequence.addTracks` | トラックを追加… | <code>{"video":n=1,"audio":n=0,"submix":n=0,"videoAfter":"first"&#124;"V2"&#124;n?,"audioAfter":"first"&#124;"A2"&#124;n?,"submixAfter":"first"&#124;"S1"&#124;n?,"audioType":"standard&#124;5.1&#124;adaptive&#124;mono"?,"submixType":"stereo&#124;5.1&#124;adaptive&#124;mono"?}</code> |
| `sequence.applyAudioTransition` | オーディオトランジションを適用 | <code>{"clip":id?,"effect":"constant_power&#124;Constant Power&#124;…"?,"frames":i64?,"edge":"in"&#124;"out"?,"align":"center"&#124;"start"&#124;"end"?,"params":{param:value}?,"reverse":bool?}</code> |
| `sequence.applyVideoTransition` | ビデオトランジションを適用 | <code>{"clip":id?,"effect":"cross_dissolve&#124;Cross Dissolve&#124;…"?,"frames":i64?,"edge":"in"&#124;"out"?,"align":"center"&#124;"start"&#124;"end"?,"params":{param:value}?,"reverse":bool?}</code> |
| `sequence.close` | シーケンスを閉じる | <code>{"item":id?}</code> |
| `sequence.closeGap` | ギャップを詰める | <code>{"track":"V1"&#124;id?,"time":ticks?}</code> |
| `sequence.closeOthers` | 他のタイムラインパネルを閉じる | <code>{"item":id?}</code> |
| `sequence.colorSettings` | カラーマネジメント… | <code>{"workingSpace":"rec709"&#124;"rec2100-pq"&#124;"rec2100-hlg"?,"wideGamut":bool?,"autoToneMap":bool?}</code> |
| `sequence.deleteRenderFiles` | レンダリングファイルを削除 | なし |
| `sequence.deleteRenderFilesInToOut` | イン点からアウト点までのレンダリングファイルを削除 | なし |
| `sequence.deleteTrack` | Delete Track | <code>{"track":"V3"&#124;id}</code> |
| `sequence.deleteTracks` | トラックを削除… | <code>{"video":"empty"&#124;"V2"&#124;id?,"audio":"empty"&#124;"A2"&#124;id?,"captions":"empty"&#124;"C2"&#124;id?}</code> |
| `sequence.duplicateFrames` | List Duplicate Frames | なし |
| `sequence.extract` | 抽出 | なし |
| `sequence.goToNextGap` | シーケンス内の次 | なし |
| `sequence.goToNextGapInTrack` | トラック内の次 | <code>{"track":"V1"&#124;id?}</code> |
| `sequence.goToPrevGap` | シーケンス内の前 | なし |
| `sequence.goToPrevGapInTrack` | トラック内の前 | <code>{"track":"V1"&#124;id?}</code> |
| `sequence.inspect` | Inspect Sequence | <code>{"item":id?}</code> |
| `sequence.joinThroughEdits` | スルー編集点を結合 | <code>{"clips":[id]?,"cut":[id,id]?,"all":bool?}</code> |
| `sequence.lift` | リフト | なし |
| `sequence.linkedSelection` | リンクされた選択 | <code>{"on":bool?}</code> |
| `sequence.makeSubsequence` | サブシーケンスを作成 | <code>{"name":str?}</code> |
| `sequence.matchFrame` | マッチフレーム | なし |
| `sequence.moveTab` | Move Sequence Tab | <code>{"item":id?,"index":int}</code> |
| `sequence.nestSequences` | シーケンスをネストまたは個別のクリップとして挿入・上書き | <code>{"on":bool?}</code> |
| `sequence.normalizeMixTrack` | ミックストラックをノーマライズ… | <code>{"db":f64=0}</code> |
| `sequence.open` | タイムラインで開く | <code>{"item":id}</code> |
| `sequence.removeTransition` | トランジションを消去 | <code>{"transitions":[id]?}</code> |
| `sequence.renderAudio` | オーディオをレンダリング | <code>{"wait":bool=false}</code> |
| `sequence.renderBar` | Render Bar | なし |
| `sequence.renderEffectsInToOut` | イン点からアウト点までのエフェクトをレンダリング | <code>{"wait":bool=false}</code> |
| `sequence.renderInToOut` | イン点からアウト点までをレンダリング | <code>{"wait":bool=false}</code> |
| `sequence.renderSelection` | 選択範囲をレンダリング | <code>{"wait":bool=false}</code> |
| `sequence.revealInProject` | プロジェクトでシーケンスを表示 | <code>{"item":id?}</code> |
| `sequence.revealNested` | ネストされたシーケンスを表示 | なし |
| `sequence.reverseMatchFrame` | 逆マッチフレーム | なし |
| `sequence.selectionFollowsPlayhead` | 選択範囲が再生ヘッドに追従 | <code>{"on":bool?}</code> |
| `sequence.setTransition` | Edit Transition Settings | <code>{"transition":id,"params":{param:value}?,"reverse":bool?,"reset":bool?,"duration":ticks?&#124;"frames":n?,"align":"center"&#124;"start"&#124;"end"?&#124;"start":ticks?,"merge":bool?,"begin":bool?}</code> |
| `sequence.setWorkArea` | Set Work Area | <code>{"start":ticks,"end":ticks}</code> |
| `sequence.setWorkAreaIn` | Set Work Area Bar In Point | <code>{"time":ticks?,"frame":i64?,"seconds":f64?,"timecode":str?}</code> |
| `sequence.setWorkAreaOut` | Set Work Area Bar Out Point | <code>{"time":ticks?,"frame":i64?,"seconds":f64?,"timecode":str?}</code> |
| `sequence.settings` | シーケンス設定… | <code>{"width":u32?,"height":u32?,"fps":f64?,"name":str?,"sampleRate":u32?,"mix":"Stereo&#124;Mono&#124;5.1&#124;Adaptive"?,"dropFrame":bool?,"videoDisplay":"timecode&#124;feet35&#124;feet16&#124;frames"?,"maxRenderQuality":bool?,"workingSpace":"rec709"&#124;"rec2100-pq"&#124;"rec2100-hlg"?,"wideGamut":bool?,"autoToneMap":bool?,"scaleMotion":bool=false}</code> |
| `sequence.showDuplicateFrameMarkers` | 重複フレームマーカーを表示 | <code>{"on":bool?}</code> |
| `sequence.showThroughEdits` | スルー編集点を表示 | <code>{"on":bool?}</code> |
| `sequence.simplify` | シーケンスを簡略化… | <code>{"name":str?,"removeDisabled":bool=true,"removeEmptyTracks":bool=true,"closeGaps":bool=false,"moveClipsDown":bool=false,"removeVideoEffects":bool=false,"removeAudioEffects":bool=false,"removeText":bool=false,"keep":"both&#124;video&#124;audio"?}</code> |
| `sequence.snap` | タイムラインでスナップ | <code>{"on":bool?}</code> |
| `sequence.throughEdits` | List Through Edits | なし |
| `sequence.transcribe` | シーケンスを文字起こし… | <code>{"track":"mix"&#124;"A1"&#124;id?,"language":"en&#124;auto"?,"diarize":bool?,"maxSpeakers":n?,"model":str?}</code> |
| `sequence.workAreaBar` | ワークエリアバー | <code>{"show":bool?}</code> |

## shortcuts

キーボード

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `shortcuts.audit` | Shortcut Audit | なし |
| `shortcuts.clear` | Clear Shortcut | <code>{"command":id,"keys":str?,"panel":str?}</code> |
| `shortcuts.conflicts` | Shortcut Conflicts | <code>{"platform":"mac&#124;windows&#124;linux"?}</code> |
| `shortcuts.deletePreset` | Delete Shortcut Preset | <code>{"name":str}</code> |
| `shortcuts.export` | Export Keyboard Shortcuts | <code>{"path":str}</code> |
| `shortcuts.forKey` | Shortcuts on a Key | <code>{"key":"K","platform":str?}</code> |
| `shortcuts.get` | Get Shortcuts of a Command | <code>{"command":id,"platform":str?}</code> |
| `shortcuts.import` | Import Keyboard Shortcuts | <code>{"path":str,"activate":bool=true}</code> |
| `shortcuts.list` | List Keyboard Shortcuts | <code>{"query":str?,"panel":str?,"assigned":bool?,"platform":"mac&#124;windows&#124;linux"?}</code> |
| `shortcuts.loadPreset` | Load Shortcut Preset | <code>{"name":str}</code> |
| `shortcuts.presets` | Keyboard Shortcut Presets | なし |
| `shortcuts.redo` | Redo Shortcut Change | なし |
| `shortcuts.resolve` | Resolve Shortcut | <code>{"keys":str,"panel":str?,"platform":str?}</code> |
| `shortcuts.savePreset` | Save Shortcut Preset As | <code>{"name":str}</code> |
| `shortcuts.set` | Assign Shortcut | <code>{"command":id,"keys":"Cmd+Shift+K","panel":str?,"add":bool?,"keepConflicts":bool?}</code> |
| `shortcuts.undo` | Undo Shortcut Change | なし |

## source

ソースモニター

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `source.close` | 閉じる | なし |
| `source.closeAll` | すべて閉じる | なし |
| `source.insert` | 挿入 | <code>{"matchSequence":bool=false}</code> |
| `source.inspect` | Inspect Source Monitor | なし |
| `source.open` | ソースモニターで開く | <code>{"item":id?,"clip":id?,"focus":bool?}</code> |
| `source.overwrite` | 上書き | <code>{"matchSequence":bool=false}</code> |
| `source.setPlayhead` | Set Source Playhead | <code>{"time":ticks&#124;"frame":i64&#124;"seconds":f64}</code> |

## state

状態の取得

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `state.inspect` | Inspect Editor State | なし |

## timeline

タイムライン

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `timeline.delete` | Delete Clips | <code>{"clips":[id]?,"clip":id?,"ripple":bool?} (deletes the named clips, else the selection; ripple closes the gap)</code> |
| `timeline.move` | Move Clips | <code>{"moves":[{"clip":id,"track":id&#124;"V2"&#124;"new" (after the last of its kind),"time":ticks&#124;{"seconds":f}&#124;{"frame":n}&#124;{"timecode":str}}],"insert":bool,"linked":bool?,"copy":bool?,"captions":[id]?}</code> |
| `timeline.moveAudioTargetsDown` | すべてのオーディオターゲットを下へ移動 | なし |
| `timeline.moveAudioTargetsUp` | すべてのオーディオターゲットを上へ移動 | なし |
| `timeline.moveVideoTargetsDown` | すべてのビデオターゲットを下へ移動 | なし |
| `timeline.moveVideoTargetsUp` | すべてのビデオターゲットを上へ移動 | なし |
| `timeline.nudgeDown` | 選択したクリップを下へ微調整 | なし |
| `timeline.nudgeLeft` | 選択したクリップを 1 フレーム左へ微調整 | なし |
| `timeline.nudgeLeft5` | 選択したクリップを 5 フレーム左へ微調整 | なし |
| `timeline.nudgeRight` | 選択したクリップを 1 フレーム右へ微調整 | なし |
| `timeline.nudgeRight5` | 選択したクリップを 5 フレーム右へ微調整 | なし |
| `timeline.nudgeUp` | 選択したクリップを上へ微調整 | なし |
| `timeline.place` | Place Clip | <code>{"item":id&#124;"items":[id] (back to back, one undo step),"track":"V1"&#124;id&#124;"A1" (sound only)&#124;"new" (a video track after the last)?,"audioTrack":"A1"&#124;id&#124;"new"?,"time":ticks&#124;"frame":i64&#124;"seconds":f64,"insert":bool,"sourceIn":ticks&#124;{"frame"&#124;"seconds"&#124;"timecode"}?,"duration":ticks&#124;{"frame"&#124;"seconds"&#124;"timecode"}?,"video":bool=true,"audio":bool=true,"matchSequence":bool=false (an empty sequence first takes the clip's frame size and rate)}</code> |
| `timeline.rateStretch` | Rate Stretch | <code>{"clip":id,"edge":"in&#124;out","delta":ticks,"linked":bool?}</code> |
| `timeline.razor` | Razor | <code>{"time":ticks,"track":"V1"&#124;id?,"clip":id?}</code> |
| `timeline.roll` | Rolling Edit | <code>{"left":id,"right":id,"delta":ticks&#124;"deltaFrames":i64,"followLinks"?:bool}</code> |
| `timeline.select` | Select Clips | <code>{"clips":[id],"transitions":[id]?,"add":bool,"toggle":bool,"linked":bool?}</code> |
| `timeline.selectClipAtPlayhead` | 再生ヘッドの位置のクリップを選択 | なし |
| `timeline.selectGap` | Select Gap | <code>{"track":"V1"&#124;id,"time":ticks&#124;"frame":n&#124;"seconds":f}</code> |
| `timeline.selectNextClip` | 次のクリップを選択 | なし |
| `timeline.selectPrevClip` | 前のクリップを選択 | なし |
| `timeline.setTargeting` | Track Targeting | <code>{"track":"V1"&#124;id,"targeted":bool?,"sourcePatch":bool?}</code> |
| `timeline.setTrack` | Track Settings | <code>{"track":"V1"&#124;id,"locked":bool?,"syncLock":bool?,"enabled":bool?,"muted":bool?,"solo":bool?,"name":str?,"volumeDb":f64?,"pan":f64?,"label":"Violet&#124;Iris&#124;…"&#124;""&#124;null?}</code> |
| `timeline.slide` | スライド | <code>{"clip":id,"delta":ticks&#124;"deltaFrames":i64}</code> |
| `timeline.slideLeft` | 選択したクリップを 1 フレーム左へスライド | なし |
| `timeline.slideLeft5` | 選択したクリップを 5 フレーム左へスライド | なし |
| `timeline.slideRight` | 選択したクリップを 1 フレーム右へスライド | なし |
| `timeline.slideRight5` | 選択したクリップを 5 フレーム右へスライド | なし |
| `timeline.slip` | Slip | <code>{"clip":id,"delta":ticks&#124;"deltaFrames":i64}</code> |
| `timeline.slipLeft` | 選択したクリップを 1 フレーム左へスリップ | なし |
| `timeline.slipLeft5` | 選択したクリップを 5 フレーム左へスリップ | なし |
| `timeline.slipPreview` | Slip Preview | <code>{"clip":id,"delta":ticks&#124;"deltaFrames":i64}</code> |
| `timeline.slipRight` | 選択したクリップを 1 フレーム右へスリップ | なし |
| `timeline.slipRight5` | 選択したクリップを 5 フレーム右へスリップ | なし |
| `timeline.toggleAllAudioTargets` | すべてのオーディオターゲットを切り替え | なし |
| `timeline.toggleAllSourceAudio` | すべてのソースオーディオを切り替え | なし |
| `timeline.toggleAllSourceVideo` | すべてのソースビデオを切り替え | なし |
| `timeline.toggleAllVideoTargets` | すべてのビデオターゲットを切り替え | なし |
| `timeline.toggleMuteTargetedAudio` | ターゲット設定されたすべてのオーディオトラックのミュートを切り替え | なし |
| `timeline.toggleOutputTargetedVideo` | ターゲット設定されたすべてのビデオトラックの出力を切り替え | なし |
| `timeline.toggleSoloTargetedAudio` | ターゲット設定されたすべてのオーディオトラックのソロを切り替え | なし |
| `timeline.toggleTargetA1` | オーディオ 1 のターゲットを切り替え | なし |
| `timeline.toggleTargetA2` | オーディオ 2 のターゲットを切り替え | なし |
| `timeline.toggleTargetA3` | オーディオ 3 のターゲットを切り替え | なし |
| `timeline.toggleTargetA4` | オーディオ 4 のターゲットを切り替え | なし |
| `timeline.toggleTargetA5` | オーディオ 5 のターゲットを切り替え | なし |
| `timeline.toggleTargetA6` | オーディオ 6 のターゲットを切り替え | なし |
| `timeline.toggleTargetA7` | オーディオ 7 のターゲットを切り替え | なし |
| `timeline.toggleTargetA8` | オーディオ 8 のターゲットを切り替え | なし |
| `timeline.toggleTargetV1` | ビデオ 1 のターゲットを切り替え | なし |
| `timeline.toggleTargetV2` | ビデオ 2 のターゲットを切り替え | なし |
| `timeline.toggleTargetV3` | ビデオ 3 のターゲットを切り替え | なし |
| `timeline.toggleTargetV4` | ビデオ 4 のターゲットを切り替え | なし |
| `timeline.toggleTargetV5` | ビデオ 5 のターゲットを切り替え | なし |
| `timeline.toggleTargetV6` | ビデオ 6 のターゲットを切り替え | なし |
| `timeline.toggleTargetV7` | ビデオ 7 のターゲットを切り替え | なし |
| `timeline.toggleTargetV8` | ビデオ 8 のターゲットを切り替え | なし |
| `timeline.trim` | トリム編集 | <code>{"clip":id,"edge":"in&#124;out","mode":"regular&#124;ripple","delta":ticks&#124;"deltaFrames":i64,"linked":bool?}</code> |

## transcript

文字起こし

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `transcript.createCaptions` | 文字起こしからキャプションを作成… | <code>{"maxChars":n?,"lines":1&#124;2?,"minSeconds":f?,"maxSeconds":f?,"gapFrames":n?,"format":str?,"name":str?}</code> |
| `transcript.delete` | 文字起こしを削除 | <code>{"items":[id]?}</code> |
| `transcript.downloadModel` | 音声認識モデルをダウンロード | <code>{"model":"whisper-base"?}</code> |
| `transcript.extract` | Extract Selected Text | <code>{"from":word,"to":word?}</code> |
| `transcript.generate` | 文字起こし… | <code>{"items":[id]?,"model":"whisper-base"?,"language":"en&#124;auto"?,"diarize":bool?,"maxSpeakers":n?}</code> |
| `transcript.inspect` | Inspect Transcript | <code>{"paragraphGapSeconds":f?}</code> |
| `transcript.lift` | Lift Selected Text | <code>{"from":word,"to":word?}</code> |
| `transcript.models` | List Speech Models | なし |
| `transcript.removeFillers` | フィラーワードを削除 | <code>{"fillers":[str]?}</code> |
| `transcript.removePauses` | 無音部分を削除 | <code>{"minSeconds":f?,"keepSeconds":f?}</code> |
| `transcript.renameSpeaker` | Rename Speaker… | <code>{"speaker":"Speaker 1"&#124;index,"name":str,"item":id?}</code> |
| `transcript.search` | Search Transcript | <code>{"query":str}</code> |
| `transcript.select` | Mark Selected Text | <code>{"from":word,"to":word?}</code> |
| `transcript.set` | Import Transcript | <code>{"item":id,"transcript":{"language":str,"speakers":[{"name":str}],"words":[{"text":str,"start":tick,"end":tick,"speaker":n?}]}}</code> |

## trim

トリム

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `trim.applyDefaultTransition` | 選択範囲に既定のトランジションを適用 | <code>{"clips":[id]?}</code> |
| `trim.backward` | 後方へトリム | なし |
| `trim.backwardMany` | 後方へ複数フレームトリム | なし |
| `trim.cancelDynamic` | ダイナミックトリムをキャンセル | なし |
| `trim.clear` | 編集点の選択を解除 | なし |
| `trim.edit` | トリム編集 | なし |
| `trim.extendNextEdit` | 次の編集点を再生ヘッドまで延長 | なし |
| `trim.extendPreviousEdit` | 前の編集点を再生ヘッドまで延長 | なし |
| `trim.extendToPlayhead` | 選択した編集点を再生ヘッドまで延長 | なし |
| `trim.forward` | 前方へトリム | なし |
| `trim.forwardMany` | 前方へ複数フレームトリム | なし |
| `trim.monitor` | Trim Monitor State | なし |
| `trim.next` | 次の編集点を再生ヘッドまでトリム | なし |
| `trim.nudge` | Trim by Frames | <code>{"frames":i64}</code> |
| `trim.playAround` | Play Around Edit | <code>{"clock":seconds,"loop":bool=true,"toggle":bool?}</code> |
| `trim.previous` | 前の編集点を再生ヘッドまでトリム | なし |
| `trim.rippleNext` | 次の編集点を再生ヘッドまでリップルトリム | なし |
| `trim.ripplePrevious` | 前の編集点を再生ヘッドまでリップルトリム | なし |
| `trim.selectEditPoint` | Select Edit Point | <code>{"clip":id,"edge":"in&#124;out","kind":"trim&#124;ripple&#124;roll","add":bool?}</code> |
| `trim.selectNearest` | Select Nearest Edit Point | <code>{"kind":"rippleIn&#124;rippleOut&#124;roll&#124;trimIn&#124;trimOut"}</code> |
| `trim.shuttle` | Dynamic Trim (Shuttle) | <code>{"direction":"forward&#124;reverse","slow":bool?,"clock":seconds}</code> |
| `trim.shuttleStop` | ダイナミックトリムを停止 | <code>{"clock":seconds?}</code> |
| `trim.tick` | Advance Trim Playback | <code>{"clock":seconds}</code> |
| `trim.toggleType` | トリムの種類を切り替え | なし |

## tts

音声合成

| 命令 | 操作名 | 入力 |
| --- | --- | --- |
| `tts.create` | New Narration | <code>{"text":str,"voice":str?,"pitch":"extraLow&#124;low&#124;default&#124;high&#124;extraHigh"?,"pace":0.5..2?,"time":ticks?,"track":"A1"&#124;id?,"dir":str?}</code> |
| `tts.downloadVoices` | Download Natural Voices | <code>{"wait":bool?}</code> |
| `tts.edit` | ナレーションを編集 | <code>{"clip":id?,"text":str?,"voice":str?,"pitch":str?,"pace":f64?,"dir":str?}</code> |
| `tts.inspect` | Inspect Narration | <code>{"clip":id?,"item":id?}</code> |
| `tts.preview` | Preview Narration | <code>{"text":str?,"voice":str?,"pitch":"default"?,"pace":f64?,"sample":bool?,"clip":id?,"path":str?}</code> |
| `tts.render` | Synthesize Narration | <code>{"text":str?,"voice":str?,"pitch":str?,"pace":f64?,"sample":bool?,"clip":id?,"wait":bool?}</code> |
| `tts.voices` | List Narration Voices | なし |

[全分野に戻る](README.md)
