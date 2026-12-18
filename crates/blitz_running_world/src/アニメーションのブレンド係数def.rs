//! @purpose @explain アニメーションクリップ2本を混ぜる割合(判断45)。担当するのは、0から1の割合だけを受け取ることと、
//! 画面へ重ねるUIのスライダーが動かせる範囲を自分で決めることである。
//!
//! 裸の`f32`で持たないのは、割合と時刻(秒)と倍率がどれも`f32`の姿で同じ経路を流れるためである。
//! 0から1の割合を1から100の百分率と取り違えても計算は成立し、姿勢が黙って片方のクリップへ張り付く。

use std::ops::RangeInclusive;

use blitz_engine::animation::姿勢のブレンド係数;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ブレンド係数の生成Error {
    #[error("0から1の範囲でない: {実測}")]
    範囲の外 { 実測: f32 },
}

/// @explain 2本目のクリップの混ざる割合。0で1本目だけ、1で2本目だけになる。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct アニメーションのブレンド係数(f32);

const スライダーの下限: f32 = 0.0;
const スライダーの上限: f32 = 1.0;

impl Default for アニメーションのブレンド係数 {
    /// @explain 起動指定が無いときの割合。1本目のクリップだけを使う。
    fn default() -> Self {
        Self(スライダーの下限)
    }
}

impl アニメーションのブレンド係数 {
    /// @contract @explain 0から1の範囲の値だけを受け取り、範囲の外ならエラーを返す。
    pub fn try_new(値: f32) -> Result<Self, ブレンド係数の生成Error> {
        if !(スライダーの下限..=スライダーの上限).contains(&値) {
            return Err(ブレンド係数の生成Error::範囲の外 { 実測: 値 });
        }
        Ok(Self(値))
    }

    /// @explain 2本目のクリップが1画素も混ざらないか。混ざらない割合では2本目の姿勢を評価しない。
    pub(crate) fn 二本目が混ざらないか(self) -> bool {
        self.0 <= スライダーの下限
    }

    /// @coupled @contract blitz_engineの混ぜる計算へ渡す割合。この型の受理範囲が姿勢のブレンド係数の受理範囲と同じであるため、
    /// この変換は失敗しない。破れたら不変条件の違反であり、到達したらバグとしてpanicさせる。
    pub(crate) fn into姿勢のブレンド係数(self) -> 姿勢のブレンド係数 {
        姿勢のブレンド係数::try_new(self.0).unwrap_or_else(|エラー| panic!("0から1の割合を姿勢のブレンド係数へ変換できなかった(不変条件違反): {エラー}"))
    }

    /// @purpose @explain 画面へ重ねるUIのスライダーが直に書き換える生値。UIの部品が`&mut f32`しか受けないための境界である。
    pub fn スライダーへ貸す(&mut self) -> &mut f32 {
        &mut self.0
    }

    /// @explain 画面へ重ねるUIのスライダーが動かせる範囲。
    pub fn スライダーの範囲() -> RangeInclusive<f32> {
        スライダーの下限..=スライダーの上限
    }
}
