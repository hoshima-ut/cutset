# セッション復旧の設計（UI-20）

[要件](requirements.md) ・ [設計](design.md) ・ [作業・試験](tasks.md) ・ [分野一覧](../README.md)

## 操作と状態遷移

異常終了後に前回保存版と復旧候補の時刻を並べ、候補を別の作業コピーとして開く。

## データと処理境界

復旧記録を案件ID・保存世代・確定操作境界に結び付け、作業面や機器の設定は別に復元する。

## 既存実装との対応

方針は「既存部品を利用」。対象マイルストーンは[M5](../../../development/milestones.md)。

上流コードの照合先：[crates/engine/src/autosave.rs](../../../../crates/engine/src/autosave.rs)。

既存CLIで列挙できる関連命令。引数とメニューは実バイナリで照合済み。挙動の確認方法は作業表に記載する。

| 命令 | 入力 | 定義・登録の参照先 |
| --- | --- | --- |
| <code>file.autoSaveNow</code> | <code>{}</code> | [commands.rs](../../../../crates/engine/src/commands.rs) |
| <code>file.autoSaveStatus</code> | <code>{}</code> | [commands.rs](../../../../crates/engine/src/commands.rs) |
| <code>file.discardRecovery</code> | <code>{"id":str?,"all":bool?}</code> | [commands.rs](../../../../crates/engine/src/commands.rs) |
| <code>file.listAutoSaves</code> | <code>{}</code> | [commands.rs](../../../../crates/engine/src/commands.rs) |
| <code>file.openRecoveryAs</code> | <code>{"version":path,"path":path?,"open":bool=true}</code> | [recovery_versions.rs](../../../../crates/engine/src/recovery_versions.rs) |
| <code>file.recover</code> | <code>{"id":str?}</code> | [commands.rs](../../../../crates/engine/src/commands.rs) |
| <code>file.recoveryList</code> | <code>{}</code> | [commands.rs](../../../../crates/engine/src/commands.rs) |
| <code>file.recoveryVersions</code> | <code>{"project":path?}</code> | [recovery_versions.rs](../../../../crates/engine/src/recovery_versions.rs) |

編集画面・支援技術・エージェント操作の共通条件は[分野別の操作契約](../../shared/interaction.md)を適用する。
