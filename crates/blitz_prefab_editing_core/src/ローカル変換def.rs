//! @explain @purpose @see ローカル変換: 親の空間で表した、位置・回転・軸ごとの大きさの組。Transform付きゲームオブジェクトが持ち、子を自分の空間に置く。
//! 数値は単精度で持つ。1つのプレハブはアセット1つであり、中の距離は家1軒ほどの大きさに収まるためである。
//! ゲームオブジェクトの空間と親の空間は、どちらも `ローカル` の空間の型で表す。ファイルの根の空間は `ワールド` で表す。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断5。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{クォータニオン, ローカル, 位置, 変換, 軸ごとの倍率};

/// @explain ローカル変換とは、親の空間で表した、位置(メートル)・回転(長さ1のクォータニオン)・軸ごとの大きさ(x・y・z のどれも正の有限の倍率)の組のことである。既定の値は、原点・回転なし・等倍である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ローカル変換 {
    位置: 位置<ローカル>,
    回転: クォータニオン<ローカル, ローカル>,
    大きさ: 軸ごとの倍率,
}

impl M不変Data for ローカル変換 {}
impl MValueObject for ローカル変換 {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ローカル変換の生成Error {
    #[error("ローカル変換の位置の成分が有限でない")]
    位置が有限でない,
    #[error("ローカル変換の大きさの成分(x・y・z の順の{軸の添字}番目)が正でない")]
    大きさが正でない {
        /// @explain 正でない成分の、x・y・z の順の添字。
        軸の添字: usize,
    },
}

impl M不変Data for ローカル変換の生成Error {}
impl MValueObject for ローカル変換の生成Error {}

impl Default for ローカル変換 {
    fn default() -> Self {
        Self {
            位置: 位置::zero(),
            回転: クォータニオン::恒等(),
            大きさ: 軸ごとの倍率::等倍(),
        }
    }
}

impl ローカル変換 {
    /// @explain @contract 位置と回転と大きさからローカル変換を作る。位置が有限でないか、大きさのどれかの成分が正でなければ断る。
    pub fn try_from位置と回転と大きさ(位置: 位置<ローカル>, 回転: クォータニオン<ローカル, ローカル>, 大きさ: 軸ごとの倍率) -> Result<Self, ローカル変換の生成Error> {
        if !位置.有限か() {
            return Err(ローカル変換の生成Error::位置が有限でない);
        }
        if let Some(軸の添字) = 大きさ.境界用xyz配列().iter().position(|成分| *成分 <= 0.0) {
            return Err(ローカル変換の生成Error::大きさが正でない { 軸の添字 });
        }
        Ok(Self { 位置, 回転, 大きさ })
    }

    /// @explain 親の空間での位置。
    pub fn 位置(&self) -> 位置<ローカル> {
        self.位置
    }

    /// @explain 親の空間での回転。
    pub fn 回転(&self) -> クォータニオン<ローカル, ローカル> {
        self.回転
    }

    pub fn 大きさ(&self) -> 軸ごとの倍率 {
        self.大きさ
    }

    /// @explain 自分の空間から親の空間への変換。大きさを掛け、回転させ、位置へ動かす。
    pub fn to変換(&self) -> 変換<ローカル, ローカル> {
        変換::from平行移動と回転と倍率(self.位置, self.回転, self.大きさ)
    }
}
