//! 規約適合の機械検査。`.claude/規約/` の規約を文書ではなく検査コードで守らせる。
//! 参照: `.claude/規約/コード/分割.md` の「ファイル・関数の分割」と `.claude/規約/コード/型と誤り.md` の「型安全性」と `.claude/規約/コード/依存とパス.md` の「依存の設計」。

#[path = "conform/cargo設定ファイルの解析.rs"]
pub(crate) mod cargo設定ファイルの解析;
#[path = "conform/drop実装.rs"]
pub(crate) mod drop実装;
#[path = "conform/ecsの抽象名.rs"]
pub(crate) mod ecsの抽象名;
#[path = "conform/error.rs"]
pub(crate) mod error;
#[path = "conform/graphiteのコード.rs"]
pub(crate) mod graphiteのコード;
#[path = "conform/report.rs"]
mod report;
#[path = "conform/split_debt.rs"]
mod split_debt;
#[path = "conform/two_tier_fold_boundary.rs"]
pub(crate) mod two_tier_fold_boundary;
#[path = "conform/violation.rs"]
mod violation;
#[path = "conform/warning.rs"]
mod warning;
#[path = "conform/エディターがリポジトリを読まないことの検査.rs"]
pub(crate) mod エディターがリポジトリを読まないことの検査;
#[path = "conform/エディターのコアの描画依存の検査.rs"]
pub(crate) mod エディターのコアの描画依存の検査;
#[path = "conform/クレート依存の一覧def.rs"]
pub(crate) mod クレート依存の一覧def;
#[path = "conform/ゲームのスレッドの禁止.rs"]
mod ゲームのスレッドの禁止;
#[path = "conform/シェーダーの定数.rs"]
mod シェーダーの定数;
#[path = "conform/シェーダーの形.rs"]
pub(crate) mod シェーダーの形;
#[path = "conform/シェーダーの束縛.rs"]
mod シェーダーの束縛;
#[path = "conform/シェーダー定数の別名.rs"]
mod シェーダー定数の別名;
#[path = "conform/ソースごとの判定.rs"]
pub(crate) mod ソースごとの判定;
#[path = "conform/テストのディレクトリのレイアウト.rs"]
pub(crate) mod テストのディレクトリのレイアウト;
#[path = "conform/テストのファイル.rs"]
pub(crate) mod テストのファイル;
#[path = "conform/デバイスを待たない再読み込み.rs"]
pub(crate) mod デバイスを待たない再読み込み;
#[path = "conform/パスの組み立ての検査.rs"]
pub(crate) mod パスの組み立ての検査;
#[path = "conform/ファイル単位.rs"]
pub(crate) mod ファイル単位;
#[path = "conform/ファイル名のリテラルの重複.rs"]
pub(crate) mod ファイル名のリテラルの重複;
#[path = "conform/モジュールの取り込みの境界.rs"]
pub(crate) mod モジュールの取り込みの境界;
#[path = "conform/リポジトリの中のソースの読み手def.rs"]
pub(crate) mod リポジトリの中のソースの読み手def;
#[path = "conform/ワークスペースの依存の機能.rs"]
pub(crate) mod ワークスペースの依存の機能;
#[path = "conform/不正なallow.rs"]
pub(crate) mod 不正なallow;
#[path = "conform/依存の白リスト.rs"]
pub(crate) mod 依存の白リスト;
#[path = "conform/共有dllの依存の包含の検査.rs"]
mod 共有dllの依存の包含の検査;
#[path = "conform/剛体の生の3つ組.rs"]
pub(crate) mod 剛体の生の3つ組;
#[path = "conform/助詞形の参照.rs"]
mod 助詞形の参照;
#[path = "conform/原文の字句解析.rs"]
pub(crate) mod 原文の字句解析;
#[path = "conform/型の分量の台帳.rs"]
pub(crate) mod 型の分量の台帳;
#[path = "conform/宣言の間のコメント行.rs"]
pub(crate) mod 宣言の間のコメント行;
#[path = "conform/射影関数の宣言の検査.rs"]
pub(crate) mod 射影関数の宣言の検査;
#[path = "conform/廃止したビュー定数の照明.rs"]
pub(crate) mod 廃止したビュー定数の照明;
#[path = "conform/廃止した描画対象ごとのシェーダー定数.rs"]
pub(crate) mod 廃止した描画対象ごとのシェーダー定数;
#[path = "conform/廃止した材質スロットごとのセット.rs"]
pub(crate) mod 廃止した材質スロットごとのセット;
#[path = "conform/抽出器が受理する正規形の検査.rs"]
mod 抽出器が受理する正規形の検査;
#[path = "conform/文書の参照.rs"]
pub(crate) mod 文書の参照;
#[path = "conform/文書の節.rs"]
pub(crate) mod 文書の節;
#[path = "conform/文書の規約の検査の入口.rs"]
mod 文書の規約の検査の入口;
#[path = "conform/文言の契約.rs"]
mod 文言の契約;
#[path = "conform/既定の実装を持たない入口のトレイト.rs"]
mod 既定の実装を持たない入口のトレイト;
#[path = "conform/検査した件数の報告.rs"]
mod 検査した件数の報告;
#[path = "conform/検証の出力置き場.rs"]
mod 検証の出力置き場;
#[path = "conform/標準ライブラリを動的に取り込む指定の検査.rs"]
mod 標準ライブラリを動的に取り込む指定の検査;
#[path = "conform/深度の契約.rs"]
mod 深度の契約;
#[path = "conform/照明スロットへの単一の書き込み.rs"]
mod 照明スロットへの単一の書き込み;
#[path = "conform/照明問い合わせの宣言.rs"]
pub(crate) mod 照明問い合わせの宣言;
#[path = "conform/禁止文字列.rs"]
pub(crate) mod 禁止文字列;
#[path = "conform/節の参照.rs"]
mod 節の参照;
#[path = "conform/行数.rs"]
pub(crate) mod 行数;
#[path = "conform/行数の超過を許す台帳.rs"]
pub(crate) mod 行数の超過を許す台帳;
#[path = "conform/複数のファイルを横断する検査.rs"]
mod 複数のファイルを横断する検査;
#[path = "conform/見本の立体の整合.rs"]
mod 見本の立体の整合;
#[path = "conform/規約の検査の入口.rs"]
mod 規約の検査の入口;
#[path = "conform/親の型を丸ごと受け取る自由関数.rs"]
pub(crate) mod 親の型を丸ごと受け取る自由関数;
#[path = "conform/設計オントロジーの規約検査.rs"]
pub(crate) mod 設計オントロジーの規約検査;
#[path = "conform/走査した原文の一覧.rs"]
pub(crate) mod 走査した原文の一覧;
#[path = "conform/足場テストの検査.rs"]
pub(crate) mod 足場テストの検査;

pub use 文書の規約の検査の入口::文書の規約を検査する;
pub use 規約の検査の入口::規約を検査する;
pub use 足場テストの検査::足場テストの残りを検査する;
