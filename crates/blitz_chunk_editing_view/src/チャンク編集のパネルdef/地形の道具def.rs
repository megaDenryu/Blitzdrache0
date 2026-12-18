use blitz_editor_view::{道具の名乗り, 道具の識別子};

use crate::見下ろし図の編集::{等高線の名乗り, 粗マスの名乗り};
use crate::{地表ペイントの名乗り, 造成の名乗り};

/// @contract 地形の道具とは、インスペクターの「地形の道具」の区画に出す、造成・地表ペイント・等高線・粗マスの4つの道具のことである。`道具の識別子` は道具を足せる開いた名前であり、この列挙は区画に出す4つに限る。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 地形の道具 {
    造成,
    地表ペイント,
    等高線,
    粗マス,
}

impl 地形の道具 {
    /// @coupled 道具の列に並べる順。ツールバーのモードのボタンの順と同じである。
    pub(super) fn 全部() -> impl Iterator<Item = Self> {
        std::iter::successors(Some(Self::造成), |道具| 道具.次())
    }

    /// @contract 道具の列の並びで次の道具。道具を足すと、ここを網羅した match に書かないとコンパイルが通らず、全部・道具の列・案内の名前の並びへ自動で入る。
    fn 次(self) -> Option<Self> {
        match self {
            Self::造成 => Some(Self::地表ペイント),
            Self::地表ペイント => Some(Self::等高線),
            Self::等高線 => Some(Self::粗マス),
            Self::粗マス => None,
        }
    }

    pub(super) fn 名乗り(self) -> 道具の名乗り {
        match self {
            Self::造成 => 造成の名乗り,
            Self::地表ペイント => 地表ペイントの名乗り,
            Self::等高線 => 等高線の名乗り,
            Self::粗マス => 粗マスの名乗り,
        }
    }

    pub(super) fn findモードの道具(モード: 道具の識別子) -> Option<Self> {
        Self::全部().find(|道具| 道具.名乗り().識別子() == モード)
    }

    pub(super) fn 名前の並び() -> String {
        Self::全部().map(|道具| 道具.名乗り().識別子().表示名()).collect::<Vec<_>>().join("・")
    }
}
