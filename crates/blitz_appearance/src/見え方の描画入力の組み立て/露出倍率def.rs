//! @explain @contract @purpose @rejected 明るさの圧縮の前に高ダイナミックレンジ輝度へ掛ける露出倍率。担当するのは、正の有限値だけを受け取ることと、補正段を2の冪として掛けることである。
//!
//! 裸の`f32`で持たないのは、この値と自動露出の補正段(2の冪で表す段数)と露出の経過秒が、どれも`f32`の姿で
//! 同じ経路を流れるためである。倍率と段数を取り違えると絵は破綻せず、明るさが黙って別の値になる。
//! 画面へ重ねるUIのスライダーが動かせる範囲はUIの語彙であるため、ここに置かず`blitz_app`が持つ。

use blitz_engine::sky::露出補正段;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum 露出倍率Error {
    #[error("正の有限値でない: {実測}")]
    正の有限値でない {
        実測: f32,
    },

    #[error("露出倍率{元の倍率}へ補正段{補正段}を掛けた積が正の有限値でない: {積}")]
    補正段を掛けた積が正の有限値でない {
        元の倍率: f32,
        補正段: f32,
        積: f32,
    },
}

/// @explain 明るさの圧縮の前に高ダイナミックレンジ輝度へ掛ける倍率。1.0が起動時の既定である。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct 露出倍率(f32);

impl Default for 露出倍率 {
    /// @contract 起動指定が無いときの倍率。明るさを1つも動かさない。
    fn default() -> Self {
        Self(1.0)
    }
}

impl 露出倍率 {
    /// @contract 正の有限値だけを受け取る。
    pub fn try_new(値: f32) -> Result<Self, 露出倍率Error> {
        if !値.is_finite() || 値 <= 0.0 {
            return Err(露出倍率Error::正の有限値でない { 実測: 値 });
        }
        Ok(Self(値))
    }

    /// @explain @purpose @contract 天空状態の露出補正段を2の冪として掛けた倍率。時刻別固定の選択肢が使う。
    ///
    /// 補正段を`露出補正段`のまま受けるのは、掛ける相手が段数であって倍率でないことを型で言うためである。
    /// 積を`try_new`へ通すのは、正の有限値どうしの積が正の有限値になるとは限らないためである。
    /// `--exposure`は`f32`の最大に近い倍率を受け取れ、そこへ補正段を掛けると積が無限大になる。
    pub fn try_補正段を掛ける(self, 補正段: 露出補正段) -> Result<Self, 露出倍率Error> {
        let 積 = self.0 * 2.0_f32.powf(補正段.値());
        Self::try_new(積).map_err(|_| 露出倍率Error::補正段を掛けた積が正の有限値でない {
            元の倍率: self.0, 補正段: 補正段.値(), 積
        })
    }

    /// @explain GPU境界と画面へ重ねるUIのスライダーへ渡す生値。
    pub fn 値(self) -> f32 {
        self.0
    }
}
