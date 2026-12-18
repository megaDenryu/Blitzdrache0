//! @explain @coupled @see 仕様編集の道具の通信の変換(ネイティブ版エディターの層5のうち、Web の契約を知る側)。
//!
//! 仕様編集の道具のコア(`blitz_spec_editing_core`)と Web の契約を結ぶ。素データ(通信の形)の型と、素データと編集ファイルの変換と、道具の通信の変換の実装と、層3のファイルの種類の実装(拡張子・新しい仕様データ・操作の名前)を持つ。
//! 素データの型の名前と JSON の形は、移植元(GameScriptingTheory)の editor_server の仕様データの素データの型と同じである。ブラウザの編集モデルを、取り込み先だけ変えて移せるようにするためである。
//! 機能 `typescript` のときだけ ts-rs で素データの TypeScript の宣言を出し、実行ファイル `spec_editing_typescript` が本文を標準出力へ出す(`cargo xtask contract-export` が書く)。
//! 層6が、ビルドの種類と起動の仕方に依らずこの道具を、ファイルの種類と組にして登録する。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第4段の実装の設計.md`「持ち主と依存の向き」「素データ」。

#![forbid(unsafe_code)]

#[path = "仕様カラム素データdef.rs"]
mod 仕様カラム素データdef;
#[path = "仕様シート素データdef.rs"]
mod 仕様シート素データdef;
#[path = "仕様データの素データdef.rs"]
mod 仕様データの素データdef;
#[path = "仕様バリアント素データdef.rs"]
mod 仕様バリアント素データdef;
#[path = "仕様編集のファイルの種類def.rs"]
mod 仕様編集のファイルの種類def;
#[path = "仕様編集の道具def.rs"]
mod 仕様編集の道具def;
#[path = "値オブジェクト基底型def.rs"]
mod 値オブジェクト基底型def;
#[path = "値オブジェクト素データdef.rs"]
mod 値オブジェクト素データdef;

pub use 仕様カラム素データdef::仕様カラム素データ;
pub use 仕様シート素データdef::仕様シート素データ;
pub use 仕様データの素データdef::仕様データの素データ;
pub use 仕様バリアント素データdef::仕様バリアント素データ;
pub use 仕様編集のファイルの種類def::仕様編集のファイルの種類;
pub use 仕様編集の道具def::仕様編集の道具;
pub use 値オブジェクト基底型def::値オブジェクト基底型;
pub use 値オブジェクト素データdef::値オブジェクト素データ;

#[path = "仕様編集のコマンド素データdef.rs"]
mod 仕様編集のコマンド素データdef;
pub use 仕様編集のコマンド素データdef::仕様編集のコマンド素データ;

#[path = "行の表示と集計.rs"]
mod 行の表示と集計;
