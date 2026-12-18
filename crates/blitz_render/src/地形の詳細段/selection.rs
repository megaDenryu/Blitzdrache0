//! @explain @see 地形詳細段選択: 1つの描画束がそのフレームで描く詳細段。束の識別子と詳細段の対であり、束の中身も詳細段の意味もこの型は知らない。
//! 参照: `_doc/設計/地形とカメラ相対描画.md`「LOD」

use crate::地形の詳細段::地形詳細段;
use crate::描画束id::描画束ID;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 地形詳細段選択 {
    束id: 描画束ID,
    詳細段: 地形詳細段,
}

impl 地形詳細段選択 {
    pub fn new(束id: 描画束ID, 詳細段: 地形詳細段) -> Self {
        Self { 束id, 詳細段 }
    }

    pub(crate) fn 束id(self) -> 描画束ID {
        self.束id
    }

    pub(crate) fn 詳細段(self) -> 地形詳細段 {
        self.詳細段
    }
}

/// @explain @purpose 束の識別子から詳細段を参照する。選択に無い束は最詳細段を描く。詳細段を1つしか持たない束は選択の対象にならず、その束にとって最詳細段が唯一の詳細段だからである。
/// 一覧の件数は常駐チャンク数と同じ数十件であり、束ごとの走査は描画発行の件数と同じ桁に収まる。
pub(crate) fn 詳細段を参照する(一覧: &[地形詳細段選択], 束id: 描画束ID) -> 地形詳細段 {
    一覧.iter().find(|選択| 選択.束id() == 束id).map_or(地形詳細段::最詳細(), |選択| 選択.詳細段())
}
