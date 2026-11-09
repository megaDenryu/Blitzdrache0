//! 区画の内容の版: 区画の外枠に書く内容の版の番号を、このエディターが読める版だけに絞った値。
//! 版の番号が裸の整数のまま読み手へ流れると、読み手が「1か2のどちらでもない」枝を作ることになる。外枠を確かめる場所で版にし、読み手は網羅した分岐で読み分ける。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::保存の形の版の番号;

// 区画の内容の版とは、このエディターが読める区画の内容の版の番号の、版1と版2のどちらかのことである。版2は建物の区画だけが持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 区画の内容の版 {
    版1,
    版2,
}

impl M不変Data for 区画の内容の版 {}
impl MValueObject for 区画の内容の版 {}

impl 区画の内容の版 {
    // 区画の外枠に書く内容の版の番号。
    pub(super) const fn 番号(self) -> u16 {
        match self {
            Self::版1 => 1,
            Self::版2 => 2,
        }
    }

    // 保存の形の版の枠が数える番号。読める版の範囲を、この列挙の選択肢から導くために使う。
    pub(super) const fn to保存の形の版の番号(self) -> 保存の形の版の番号 {
        let [下位, 上位] = self.番号().to_le_bytes();
        保存の形の版の番号::new(u32::from_le_bytes([下位, 上位, 0, 0]))
    }

    // 番号の版。このエディターが知らない番号(0を含む)なら無い。
    pub(super) fn find番号の版(番号: u16) -> Option<Self> {
        [Self::版1, Self::版2].into_iter().find(|版| 版.番号() == 番号)
    }
}
