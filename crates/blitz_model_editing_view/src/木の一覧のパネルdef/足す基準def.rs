//! 足す基準: メニューで足すときは選んだ行か押した行の直後。ドロップは木の並べ替えと共通の場所から決める。
//! 参照: `_doc/設計/ドロップの置き方をUnityに合わせる実装の設計.md`。

use blitz_design::{MValueObject, M不変Data};
use blitz_prefab_editing_core::{ゲームオブジェクトの木, ゲームオブジェクトの識別子, 兄弟の中の添字, 持ち込む先};

use super::木のドロップ先def::{find根の子の末尾の親と位置, find直後の位置, ドロップする物, 木のドロップ先};

/// 足す基準とは、新しい物の挿入位置をどの行から決めるかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 足す基準 {
    今の選び,
    右クリックした行(ゲームオブジェクトの識別子),
    ドロップ(木のドロップ先<()>),
}

impl M不変Data for 足す基準 {}
impl MValueObject for 足す基準 {}

impl 足す基準 {
    pub(super) fn calc足す親と位置(&self, 今の選び: Option<ゲームオブジェクトの識別子>, 木: &ゲームオブジェクトの木) -> 持ち込む先 {
        let 場所 = match *self {
            Self::今の選び => 今の選び.and_then(|行| find直後の位置(木, 行)),
            Self::右クリックした行(行) => find直後の位置(木, 行),
            Self::ドロップ(先) => 先.find親と位置(木, ドロップする物::足すプレハブ),
        };
        let (親, 位置) = 場所.or_else(|| find根の子の末尾の親と位置(木)).unwrap_or((ゲームオブジェクトの識別子::根, 0));
        持ち込む先::from親と位置(親, 兄弟の中の添字::from添字(位置))
    }

    /// 親をもう一度計算せず、コマンドに渡した親が落とした行だった場合だけ開く。
    pub(super) fn find開く行(&self, 親: ゲームオブジェクトの識別子) -> Option<ゲームオブジェクトの識別子> {
        match *self {
            Self::ドロップ(木のドロップ先::行の中(行)) if 行 == 親 => Some(行),
            _ => None,
        }
    }
}
