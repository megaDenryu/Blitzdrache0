//! @purpose @see 規約適合の機械検査。`.claude/規約/` の規約を文章で守らせるのではなく、検査コードで守らせる。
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
#[path = "conform/コード健康診断の出力先.rs"]
mod コード健康診断の出力先;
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
#[path = "conform/テストのファイルの取り込みdef.rs"]
pub(crate) mod テストのファイルの取り込みdef;
#[path = "conform/テストの項目の範囲.rs"]
pub(crate) mod テストの項目の範囲;
#[path = "conform/デバイスを待たない再読み込み.rs"]
pub(crate) mod デバイスを待たない再読み込み;
#[path = "conform/ドキュメントの参照.rs"]
pub(crate) mod ドキュメントの参照;
#[path = "conform/ドキュメントの節.rs"]
pub(crate) mod ドキュメントの節;
#[path = "conform/ドキュメントの規約の検査の入口.rs"]
mod ドキュメントの規約の検査の入口;
#[path = "conform/パスの組み立ての検査.rs"]
pub(crate) mod パスの組み立ての検査;
#[path = "conform/ファイル単位.rs"]
pub(crate) mod ファイル単位;
#[path = "conform/ファイル名のリテラルの重複.rs"]
pub(crate) mod ファイル名のリテラルの重複;
#[path = "conform/モジュールの取り込みの境界.rs"]
pub(crate) mod モジュールの取り込みの境界;
#[path = "conform/モジュールの宣言def.rs"]
mod モジュールの宣言def;
#[path = "conform/リポジトリの中のソースの読み手def.rs"]
pub(crate) mod リポジトリの中のソースの読み手def;
#[path = "conform/ワークスペースの依存の機能.rs"]
pub(crate) mod ワークスペースの依存の機能;
#[path = "conform/一ファイルの検査結果def.rs"]
mod 一ファイルの検査結果def;
#[path = "conform/不正なallow.rs"]
pub(crate) mod 不正なallow;
#[path = "conform/依存の白リスト.rs"]
pub(crate) mod 依存の白リスト;
#[path = "conform/健康診断の判定def.rs"]
pub(crate) mod 健康診断の判定def;
#[path = "conform/共有dllの依存の包含の検査.rs"]
mod 共有dllの依存の包含の検査;
#[path = "conform/判定の閾値def.rs"]
pub(crate) mod 判定の閾値def;
#[path = "conform/判定付きの数def.rs"]
pub(crate) mod 判定付きの数def;
#[path = "conform/剛体の生の3つ組.rs"]
pub(crate) mod 剛体の生の3つ組;
#[path = "conform/助詞形の参照.rs"]
mod 助詞形の参照;
#[path = "conform/原文の字句解析.rs"]
pub(crate) mod 原文の字句解析;
#[path = "conform/参照の形kind.rs"]
mod 参照の形kind;
#[path = "conform/型の分量の経過観察.rs"]
pub(crate) mod 型の分量の経過観察;
#[path = "conform/変えたファイルの取得.rs"]
mod 変えたファイルの取得;
#[path = "conform/宣言の間のコメント行.rs"]
pub(crate) mod 宣言の間のコメント行;
#[path = "conform/射影関数の宣言の検査.rs"]
pub(crate) mod 射影関数の宣言の検査;
#[path = "conform/履歴を書き足せなかった理由def.rs"]
mod 履歴を書き足せなかった理由def;
#[path = "conform/工程の時間の履歴.rs"]
mod 工程の時間の履歴;
#[path = "conform/工程の時間の履歴の古い行.rs"]
mod 工程の時間の履歴の古い行;
#[path = "conform/工程の時間の計測.rs"]
pub(crate) mod 工程の時間の計測;
#[path = "conform/抽出器が受理する正規形の検査.rs"]
mod 抽出器が受理する正規形の検査;
#[path = "conform/文言の契約.rs"]
mod 文言の契約;
#[path = "conform/検査した件数の報告.rs"]
mod 検査した件数の報告;
#[path = "conform/検査の成否def.rs"]
mod 検査の成否def;
#[path = "conform/検査対象の絞りdef.rs"]
pub(crate) mod 検査対象の絞りdef;
#[path = "conform/標準ライブラリを動的に取り込む指定の検査.rs"]
mod 標準ライブラリを動的に取り込む指定の検査;
#[path = "conform/注意して見るもの.rs"]
pub(crate) mod 注意して見るもの;
#[path = "conform/深度の契約.rs"]
mod 深度の契約;
#[path = "conform/照明問い合わせの宣言.rs"]
pub(crate) mod 照明問い合わせの宣言;
#[path = "conform/禁止文字列.rs"]
pub(crate) mod 禁止文字列;
#[path = "conform/節の参照.rs"]
mod 節の参照;
#[path = "conform/経過観察の記録.rs"]
pub(crate) mod 経過観察の記録;
#[path = "conform/行数.rs"]
pub(crate) mod 行数;
#[path = "conform/行数の経過観察.rs"]
pub(crate) mod 行数の経過観察;
#[path = "conform/行数の記録の区分def.rs"]
pub(crate) mod 行数の記録の区分def;
#[path = "conform/複数のファイルを横断する検査.rs"]
mod 複数のファイルを横断する検査;
#[path = "conform/見出しとの近さ.rs"]
mod 見出しとの近さ;
#[path = "conform/見本の立体の整合.rs"]
mod 見本の立体の整合;
#[path = "conform/規約の検査の入口.rs"]
mod 規約の検査の入口;
#[path = "conform/親の型を丸ごと受け取る自由関数.rs"]
pub(crate) mod 親の型を丸ごと受け取る自由関数;
#[path = "conform/記録の状態def.rs"]
pub(crate) mod 記録の状態def;
#[path = "conform/設計オントロジーの規約検査.rs"]
pub(crate) mod 設計オントロジーの規約検査;
#[path = "conform/読み取った節の参照def.rs"]
mod 読み取った節の参照def;
#[path = "conform/走査した原文の一覧.rs"]
pub(crate) mod 走査した原文の一覧;
#[path = "conform/足場テストの検査.rs"]
pub(crate) mod 足場テストの検査;

pub use ドキュメントの規約の検査の入口::ドキュメントの規約を検査する;
pub use 規約の検査の入口::規約を検査する;
pub use 足場テストの検査::足場テストの残りを検査する;

#[path = "conform/見本の緩い規約.rs"]
pub(crate) mod 見本の緩い規約;
