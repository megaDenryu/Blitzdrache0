//! @explain @see 表の見せ方: カタログの画面が、見本の表の全部を両方向スクロールに入れて見せるか、書き出しの頁を1つだけ見せるかの区別。人が見て操作する実行では全部を見せ、書き出しは頁を1つずつ見せる。
//! 頁を見せるときは、表をスクロールに入れない。スクロールの中では、はみ出した分を測れないためである(`表を置いた後のパネルの空き`)。
//! 参照: `_doc/設計/カタログの書き出しと測る条件と並びの実装の設計.md` の判断1。

#[path = "表の見せ方def/表の頁def.rs"]
mod 表の頁def;
#[path = "表の見せ方def/表を置いた後のパネルの空きdef.rs"]
mod 表を置いた後のパネルの空きdef;

use blitz_design::{MValueObject, M不変Data};

pub(crate) use self::表の頁def::表の頁;
pub(crate) use self::表を置いた後のパネルの空きdef::{はみ出した向き, 表を置いた後のパネルの空き, 頁の収まり};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 表の見せ方 {
    全部をスクロールで見せる,
    頁を見せる(表の頁),
}
impl M不変Data for 表の見せ方 {}
impl MValueObject for 表の見せ方 {}
