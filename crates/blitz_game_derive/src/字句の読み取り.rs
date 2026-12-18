//! @explain @contract 字句の読み取り: 3つの derive が共通で使う、derive の入力の字句の読み取り処理。型の属性の不変の識別子、名前の付いた欄の列、欄の属性の旧名と範囲と結び方、欄の型のパス、欄の名前と旧名の重なりを読む。
//! どの工程も、記述ミスを、原因の字句を指すコンパイルエラー(`syn::Error`)で返す。

#[path = "字句の読み取り/不変の識別子の属性.rs"]
mod 不変の識別子の属性;
#[path = "字句の読み取り/名前の付いた欄の読み取り.rs"]
mod 名前の付いた欄の読み取り;
#[path = "字句の読み取り/型のパスの読み取り.rs"]
mod 型のパスの読み取り;
#[path = "字句の読み取り/旧名の属性.rs"]
mod 旧名の属性;
#[path = "字句の読み取り/欄の名前の重なりの確認.rs"]
mod 欄の名前の重なりの確認;
#[path = "字句の読み取り/範囲の属性def.rs"]
mod 範囲の属性def;
#[path = "字句の読み取り/範囲の端の数の字句.rs"]
mod 範囲の端の数の字句;
#[path = "字句の読み取り/結び方の属性def.rs"]
mod 結び方の属性def;

pub(crate) use 不変の識別子の属性::try_parse不変の識別子の属性;
pub(crate) use 名前の付いた欄の読み取り::{check型引数を持たない, try_名前の付いた欄list};
pub(crate) use 型のパスの読み取り::{try_find型の引数, 括弧を外した型};
pub(crate) use 旧名の属性::try_parse旧名の属性list;
pub(crate) use 欄の名前の重なりの確認::check欄の名前が重ならない;
pub(crate) use 範囲の属性def::範囲の属性;
pub(crate) use 結び方の属性def::{check結び方が無い, 結び方の属性};
