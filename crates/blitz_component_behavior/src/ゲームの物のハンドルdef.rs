//! @explain @see ゲームの物のハンドル: ゲームの物の型の欄が、部分木の中の別のゲームの物(欄の種類3)か、エディターで結ぶゲームの物(欄の種類4)を受け取る型。どちらで結ぶかは、欄の属性 `#[入れ子]` か `#[エディターで結ぶ]` で書く。
//! 今は型を宣言するだけであり、指す先を持たず、作る関数も無い。指す先は、実行中に世界へプレハブを出す第9段階で足す。derive は型引数から、参照先のゲームの物の型を読み取る。
//! 型引数に `Clone` などを求めないため、derive を使わず手で実装を書く。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断11の欄の種類3と4、「ゲームのコードは、ハンドル<型> で受け取る」の項。

use std::fmt;
use std::marker::PhantomData;

use blitz_design::M不変Data;

pub struct ゲームの物のハンドル<型>(PhantomData<fn() -> 型>);

impl<型> M不変Data for ゲームの物のハンドル<型> {}

impl<型> Clone for ゲームの物のハンドル<型> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<型> Copy for ゲームの物のハンドル<型> {}

impl<型> fmt::Debug for ゲームの物のハンドル<型> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ゲームの物のハンドル").field(&self.0).finish()
    }
}
