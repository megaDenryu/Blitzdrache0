//! @explain スキンの形の頂点1つが、骨4本までに割り当てられているときの、関節の添字と重みを持つ。

use super::プレハブの生成Error;
use crate::asset::スキン頂点属性;

/// @explain @contract 骨4本までの重みとは、頂点1つの関節の添字4つと重み4つのことである。使わない要素は添字0・重み0にする。
/// 重みは有限で0以上であり、1つ以上が正であり、重みが0の要素の添字は0である(同じ値から同じバイト列を書くため、使わない要素の添字を1つに決める)。重みの和が1であることは検査しない(エンジンの今の決まり)。全部が0の値は割り当て無しであり、この型の値にはしない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 骨4本までの重み(スキン頂点属性);

impl 骨4本までの重み {
    pub fn try_new(属性: スキン頂点属性) -> Result<Self, プレハブの生成Error> {
        if !属性.ウェイト.into_iter().all(|重み| 重み.is_finite() && 重み >= 0.0) {
            return Err(プレハブの生成Error::頂点の重みが負か非有限);
        }
        if !属性.ウェイト.into_iter().any(|重み| 重み > 0.0) {
            return Err(プレハブの生成Error::骨4本までの重みが全部0);
        }
        if let Some(添字) = 属性.ジョイント添字.into_iter().zip(属性.ウェイト).find_map(|(添字, 重み)| (重み == 0.0 && 添字 != 0).then_some(添字)) {
            return Err(プレハブの生成Error::重みが0の要素の関節の添字が0でない { 添字 });
        }
        Ok(Self(属性))
    }

    pub const fn 属性(self) -> スキン頂点属性 {
        self.0
    }

    pub(super) fn check関節の添字(self, 関節の列の長さ: usize) -> Result<(), プレハブの生成Error> {
        for 添字 in self.0.ジョイント添字 {
            if usize::from(添字) >= 関節の列の長さ {
                return Err(プレハブの生成Error::頂点の重みの関節の添字が範囲外 { 添字 });
            }
        }
        Ok(())
    }
}
