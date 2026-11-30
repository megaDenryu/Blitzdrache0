//! 見本の行: カタログが並べる表の行と列。行は SengenEgui の部品の選択肢1つにつき1つ、列は部品の状態の区別である。
//! 行は、SengenEgui の `入力の部品`・`表示の部品`・`容器` の選択肢と1対1に当たる3つの列挙(入力の行・表示の行・容器の行)に分け、選択肢から行への対応を `_` の腕を持たない `match` で書く。
//! 全部の行の配列と行の名前は、列挙ごとの宣言から作る(`選択肢の一覧を宣言する!`)。手で持つ一覧が無いため、SengenEgui へ部品が足されると、足し忘れをコンパイルが落として止める。

#[path = "見本の行/マスの鍵def.rs"]
mod マスの鍵def;
#[path = "見本の行/並べる行def.rs"]
mod 並べる行def;
#[path = "見本の行/入力の行def.rs"]
mod 入力の行def;
#[path = "見本の行/容器の行def.rs"]
mod 容器の行def;
#[path = "見本の行/表示の行def.rs"]
mod 表示の行def;
#[path = "見本の行/見本の固定の仕方def.rs"]
mod 見本の固定の仕方def;
#[path = "見本の行/見本の状態def.rs"]
mod 見本の状態def;
#[path = "見本の行/見本の識別子def.rs"]
mod 見本の識別子def;
#[path = "見本の行/選択肢の一覧を宣言するマクロ.rs"]
mod 選択肢の一覧を宣言するマクロ;

pub(crate) use マスの鍵def::マスの鍵;
pub(crate) use 並べる行def::並べる行;
pub(crate) use 入力の行def::{入力の行, 入力の部品の行を判定する};
pub(crate) use 容器の行def::{容器の行, 容器の部品の行を判定する};
pub(crate) use 表示の行def::{表示の行, 表示の部品の行を判定する};
pub(crate) use 見本の固定の仕方def::見本の固定の仕方;
pub(crate) use 見本の状態def::見本の状態;
pub(crate) use 見本の識別子def::見本の識別子;
