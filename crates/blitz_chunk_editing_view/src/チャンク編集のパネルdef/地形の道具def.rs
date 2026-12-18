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
    /// @contract 道具の列に並べる順。ツールバーのモードのボタンの順と同じである。
    pub(super) const 全部: [Self; 4] = [Self::造成, Self::地表ペイント, Self::等高線, Self::粗マス];

    pub(super) fn 名乗り(self) -> 道具の名乗り {
        match self {
            Self::造成 => 造成の名乗り,
            Self::地表ペイント => 地表ペイントの名乗り,
            Self::等高線 => 等高線の名乗り,
            Self::粗マス => 粗マスの名乗り,
        }
    }

    /// @explain 編集モードが地形の道具のどれかに当たるなら、その道具を返す。
    pub(super) fn findモードの道具(モード: 道具の識別子) -> Option<Self> {
        Self::全部.into_iter().find(|道具| 道具.名乗り().識別子() == モード)
    }

    /// @explain 4つの道具の画面の名前を、「・」でつないだ文字列にする。
    pub(super) fn 名前の並び() -> String {
        Self::全部.map(|道具| 道具.名乗り().識別子().表示名()).join("・")
    }
}
