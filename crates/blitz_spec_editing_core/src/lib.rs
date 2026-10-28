//! 仕様編集の道具のコア(ネイティブ版エディターの層5のうち、画面と Web を持たない側)。
//!
//! 道具のコアとは、1つの道具について、編集ファイルの型・コマンドの型・取り消しの材料の型と、その計算を持つ層のことである。
//! 編集ファイルは、仕様シートの並びである `仕様データ` であり、移植元(GameScriptingTheory)の `editor_data/仕様データ.json` と同じ形で保存する(版1。`保存の形def.rs`)。
//! 仕様編集は文書保管型である。コマンドは編集ファイルの中身をまるごと置き換える `仕様データの置き換えCommand` のただ1種類であり、取り消しの材料は置き換える前の仕様データの全体(`置き換える前の仕様データ`)である。
//! 検証は形(欄の有無と種類)だけであり、形のほかの不変条件は足さない。移植元のサーバーも確かめておらず、足すと移植元のデータを開けなくなるおそれがあるためである。
//!
//! 注意: このクレートは Web の契約と ts-rs を知らない。ゲームが仕様データを読むようになったときに、Web の契約を引かずに使えるようにするためである。直接の依存の向きは `xtask/src/conform/依存の白リスト/ledger.rs` の白リストが機械で強制する。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第4段の実装の設計.md`「持ち主と依存の向き」「保存の形と編集ファイル」。

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;
#[path = "仕様カラムdef.rs"]
mod 仕様カラムdef;
#[path = "仕様シートdef.rs"]
mod 仕様シートdef;
#[path = "仕様データdef.rs"]
mod 仕様データdef;
#[path = "仕様データの置き換えのコマンドdef.rs"]
mod 仕様データの置き換えのコマンドdef;
#[path = "仕様データの読み込みerrordef.rs"]
mod 仕様データの読み込みerrordef;
#[path = "仕様バリアントdef.rs"]
mod 仕様バリアントdef;
#[path = "保存の形def.rs"]
mod 保存の形def;
#[path = "値オブジェクトの基底型def.rs"]
mod 値オブジェクトの基底型def;
#[path = "値オブジェクト定義def.rs"]
mod 値オブジェクト定義def;
#[path = "置き換える前の仕様データdef.rs"]
mod 置き換える前の仕様データdef;

pub use 仕様カラムdef::仕様カラム;
pub use 仕様シートdef::仕様シート;
pub use 仕様データdef::仕様データ;
pub use 仕様データの置き換えのコマンドdef::仕様データの置き換えCommand;
pub use 仕様データの読み込みerrordef::仕様データの読み込みError;
pub use 仕様バリアントdef::仕様バリアント;
pub use 値オブジェクトの基底型def::値オブジェクトの基底型Kind;
pub use 値オブジェクト定義def::値オブジェクト定義;
pub use 置き換える前の仕様データdef::置き換える前の仕様データ;

#[path = "仕様カラムの欄parameterdef.rs"]
mod 仕様カラムの欄parameterdef;
#[path = "仕様シートの欄parameterdef.rs"]
mod 仕様シートの欄parameterdef;
pub use 仕様カラムの欄parameterdef::仕様カラムの欄Parameter;
pub use 仕様シートの欄parameterdef::仕様シートの欄Parameter;
