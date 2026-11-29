# <img src="assets/app-icon/cutset-wordmark.svg" width="320" alt="Cutset">

Cutsetは、FilmCraftをベースにしたオープンソースの動画編集ソフトです。AIによる編集支援と、他の動画編集ソフトとの編集データの受け渡しに取り組んでいます。

**まず動画を1本作る**　[はじめての動画編集](docs/manual/getting-started.md)では、内蔵の映像を短く切り、MP4で保存します。特定の操作を探す方は[目的別の操作一覧](docs/manual/operation-reference.md)か[全機能リファレンス](docs/manual/reference/README.md)を開いてください。

## 編集画面で変えたこと

パネルの配置とキー操作はPremiereと同じ型を保ち、編集者の手数と待ち時間が減る所を変えています。判断の記録は[画面の設計](docs/architecture/editor-ux.md)にあります。

- 起動するとホームが開き、前回の案件が選ばれた状態からReturnで開けます。見つからない素材の数は開く前に分かります。[ホーム](docs/manual/project-and-media.md#ホームから始める)
- 開けなくなった案件は、自動保存された復旧の版を中身で比べ、写しとして開けます。元のファイルには書き込みません。[復旧の版](docs/manual/project-and-media.md#復旧の版から開く)
- 操作を名前や「カット」のような普段の言葉で探して実行できます（`⌘⇧P`）。今のキー割り当ては `?` で一覧できます。[目的別の操作一覧](docs/manual/operation-reference.md)
- 既定のキーは多くの操作でPremiereと同じで、同じ割り当てのプリセットも選べます。[キーの違い](docs/architecture/editor-ux.md#既定割当とpremiere互換の違い)
- ［プロパティ］は選択に追従します。複数のクリップはまとめて変更でき、何も選んでいないときはシーケンスの設定を変えられます。[目的別の操作一覧](docs/manual/operation-reference.md#編集点効果色を調整する)
- タイトルや字幕の文言を、`Tab` で次へ移りながら続けて直せます。[タイトルと字幕](docs/manual/operation-reference.md#タイトル字幕音声を仕上げる)
- 書き出し画面から、別の編集者への引き継ぎフォルダーと、音声仕上げ用のAAFを書き出せます。[受け渡し](docs/manual/operation-reference.md#別の編集者別のツールへ渡す)

## インストールと使い方

Macへの導入、素材の読み込み、カット、字幕、書き出しの手順をまとめています。配布担当者は署名と公証を済ませたDMGを作成できます。[Macへのインストール](docs/manual/install.md) ・ [動作環境](docs/manual/install.md#動作環境) ・ [操作マニュアル](docs/manual/README.md) ・ [配布用DMGの作成](docs/development/build-installer.md)

## 仕様と開発計画

既存機能と追加機能の動作、検証条件、実装の順序を公開しています。[ドキュメント](docs/README.md) ・ [機能別の仕様](docs/specs/index.md) ・ [マイルストーン](docs/development/milestones.md) ・ [AIモデルと個人プランの設計](docs/architecture/model-connections.md)

## 変更を始める前に

Git・Python 3.9以上・Gitleaks 8.30.1を用意し、クローンごとにリポジトリ直下で `tools/install-hooks` を一度実行します。`python3 tools/check_handbook.py` で文書の入口、`tools/secret-guard staged` でコミット予定の内容を確認できます。[秘密情報の保護と復旧](docs/security/credentials.md)

## 手元で起動する

macOSではXcode Command Line ToolsとRust stable 1.95以上を用意し、リポジトリのルートで次を実行します。現在のCargoパッケージ名と生成バイナリ名は上流と同じです。他のOSの前提と、ビルド時に追加できる日本語フォントは上流の手引きにあります。[開発環境](docs/development/rust.md)

```sh
cargo test --locked -p filmcraft-time
cargo build --locked --release -p filmcraft -p filmcraft-cli
mkdir -p target/first-run
./target/release/filmcraft --demo --data-dir "$PWD/target/first-run/profile"
```

## 開発に参加する

- ソースを初めて読む方は、[ディレクトリ案内](docs/development/repository-map.md)で構成を確認し、[Rustコードの読み方](docs/development/reading-rust.md)でマーカーの追加と取り消しを追えます。
- Cutsetの目的・設計・作業順は[開発ハンドブック](docs/development/README.md)で確認できます。AIエージェントによる変更は[エージェント向けの入口](AGENTS.md)から始めます。
- 編集エンジンの構造、ローカルテスト、既存の編集命令はFilmCraftの技術資料を参照します。[構成](docs/architecture/engine.md) · [テスト](docs/verification/engine.md) · [CLI・MCP](docs/reference/filmcraft/agents.md)
- FilmCraft v0.21.0の機能一覧と対応環境は、上流のREADMEで確認できます。[上流の機能一覧](https://github.com/storytold/filmcraft/blob/v0.21.0/README.md)

## ライセンスとクレジット

ロゴのSVG原稿とアイコンの使い分けは[ロゴガイド](docs/development/visual-identity.md)にまとめています。

FilmCraft本体はMITまたはApache-2.0を選択して利用できます。著作権表示は「Copyright (c) 2026 ArtCraft Team and the FilmCraft contributors」です。フォント、画像などの素材には個別の条件があり、ArtCraftの名称・ロゴにはブランド利用条件が適用されます。[MIT](LICENSE-MIT) · [Apache-2.0](LICENSE-APACHE) · [NOTICE](NOTICE) · [素材の帰属表示](ATTRIBUTION.md) · [ブランド利用条件](docs/brand/LICENSE-brand.txt)
