# 素材の再リンクの作業・試験（IO-23）

[要件](requirements.md) ・ [設計](design.md) ・ [作業・試験](tasks.md) ・ [分野一覧](../README.md)

## 実装と検証

ハーネスの作業IDは `BUILD-IO-23`、受入IDは `AC-IO-23`。

- [ ] 関連する上流部品の挙動と、設計に追加した条件の差分を確認する。
- [ ] [状態遷移とデータ境界](design.md)を実装経路で照合し、不足分を実装する。
- [ ] 下の入力で結果を照合し、[例外と復旧](requirements.md#例外と復旧)のケースを再現する。実行した版と結果を記録する。

## 具体的な試験

別フォルダーに同名で50フレームと75フレームの素材を置く。元の75フレームに合う方を接続すると、2配置の画とタイミングが戻る。

- QA-09　同名の別テイクを別ディレクトリに置き、プロキシで編集後、別端末の原本へ戻す。カットはOTIO、字幕の本文・時刻はSRTの付属ファイルで渡し、相手が各1か所を修正して返す。 期待結果：指紋・素材時刻・配置IDから正しいテイクを確認。字幕の書体・位置は参照映像と別途照合。交換で観測不能な効果を明示。戻りでは許可した変更とその波及だけが発生する。

## 既存テストとの対応

ソースで確認した試験の入口。機能全体の合格判定はこのページの具体例で行う。

- [auto_relink_by_prefix_and_by_folder_search](../../../../crates/engine/src/relink_tests.rs#L91) は <code>media.autoRelink</code> を呼ぶ。
- [relink_strict_tests](../../../../crates/engine/src/relink_strict_tests.rs) は、名前だけ同じ別素材（尺・開始タイムコード・リール名の違い）を自動でつながず <code>needsConfirmation</code> に並べること、完全一致はつなぐこと、一回の取り消しで自動接続が全部戻ることを確かめる（#28）。
- [forced_relink_takes_the_new_files_properties](../../../../crates/engine/src/relink_tests.rs#L169) は <code>media.relink</code> を呼ぶ。
- [make_offline_delete_only_removes_the_media_the_item_was_linked_to](../../../../crates/engine/src/relink_tests.rs#L440) は <code>media.makeOffline</code> を呼ぶ。
