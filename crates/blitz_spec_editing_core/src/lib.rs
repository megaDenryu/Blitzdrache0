//! @explain @coupled @see 仕様編集の道具のコア(ネイティブ版エディターの層5のうち、画面と Web を持たない側)。
//!
//! 道具のコアとは、1つの道具について、編集ファイルの型・コマンドの型・取り消しの材料の型と、その計算を持つ層のことである。
//! 編集ファイルは、仕様シートの List である `仕様データ` であり、移植元(GameScriptingTheory)の `editor_data/仕様データ.json` と同じ形で保存する(配列の形。`保存の形def.rs`)。
//! コマンドは全体置換と部分変更を扱い、取り消しの材料は置き換える前の仕様データの全体(`置き換える前の仕様データ`)である。
//! 確認は形(欄の有無と種類)だけであり、形のほかの不変条件は足さない。移植元のサーバーも確認しておらず、足すと移植元のデータを開けなくなるおそれがあるためである。
//!
//! 注意: このクレートは Web の契約と ts-rs を知らない。ゲームが仕様データを読むようになったときに、Web の契約を引かずに使えるようにするためである。直接の依存の向きは `xtask/src/conform/依存の白リスト/ledger.rs` の白リストが機械で強制する。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第4段の実装の設計.md`「持ち主と依存の向き」「保存の形と編集ファイル」。

#![forbid(unsafe_code)]

#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;
#[path = "仕様カラムdef.rs"]
mod 仕様カラムdef;
#[path = "仕様カラムのキーdef.rs"]
mod 仕様カラムのキーdef;
#[path = "仕様カラムの型の名前def.rs"]
mod 仕様カラムの型の名前def;
#[path = "仕様カラムの接頭辞def.rs"]
mod 仕様カラムの接頭辞def;
#[path = "仕様シートdef.rs"]
mod 仕様シートdef;
#[path = "仕様シートの共用体名def.rs"]
mod 仕様シートの共用体名def;
#[path = "仕様シートの説明def.rs"]
mod 仕様シートの説明def;
#[path = "仕様シートの識別子def.rs"]
mod 仕様シートの識別子def;
#[path = "仕様シート名def.rs"]
mod 仕様シート名def;
#[path = "仕様データdef.rs"]
mod 仕様データdef;
#[path = "仕様データのread_error.rs"]
mod 仕様データのread_error;
#[path = "仕様データの置き換えのコマンドdef.rs"]
mod 仕様データの置き換えのコマンドdef;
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
pub use 仕様カラムのキーdef::仕様カラムのキー;
pub use 仕様カラムの型の名前def::仕様カラムの型の名前;
pub use 仕様カラムの接頭辞def::仕様カラムの接頭辞;
pub use 仕様シートdef::仕様シート;
pub use 仕様シートの共用体名def::仕様シートの共用体名;
pub use 仕様シートの説明def::仕様シートの説明;
pub use 仕様シートの識別子def::仕様シートの識別子;
pub use 仕様シート名def::仕様シート名;
pub use 仕様データdef::仕様データ;
pub use 仕様データのread_error::仕様データのreadError;
pub use 仕様データの置き換えのコマンドdef::仕様データの置き換えCommand;
pub use 仕様バリアントdef::仕様バリアント;
pub use 値オブジェクトの基底型def::値オブジェクトの基底型Kind;
pub use 値オブジェクト定義def::値オブジェクト定義;
pub use 置き換える前の仕様データdef::置き換える前の仕様データ;

#[path = "仕様データの部分変更def.rs"]
mod 仕様データの部分変更def;
pub use 仕様データの部分変更def::{仕様データの部分変更, 仕様データの部分変更Error};
#[path = "仕様行の差し替えdef.rs"]
mod 仕様行の差し替えdef;
pub use 仕様行の差し替えdef::仕様行の差し替え;
