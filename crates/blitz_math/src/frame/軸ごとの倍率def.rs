//! @purpose @explain 軸ごとの倍率: 変換の成分のうち、x・y・zの軸ごとの拡大の比。単位を持たない量である。
//! 位置と別の型にするのは、倍率がメートルの量でなく、位置と取り違えて足し合わせると意味が定まらないためである。
//! `位置`・`クォータニオン`と並ぶ変換の成分であるため、変換の合成(`変換::from_trs`)と同じクレートに置く。

use glam::Vec3;

use super::軸ごとの倍率の生成error::軸ごとの倍率の生成Error;

/// @contract 構築後は値が変わらない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 軸ごとの倍率 {
    成分: [f32; 3],
}

impl 軸ごとの倍率 {
    pub const fn 等倍() -> Self {
        Self { 成分: [1.0; 3] }
    }

    /// @contract @explain x・y・zの順に並べた比から作る。非有限の成分を渡すと panic する。有限であることを呼び出し側が保証できる比(リテラル・定数・検査を通した値)だけに使い、外から来た比は `try_from_xyz配列` で作る。
    pub const fn from_xyz配列(成分: [f32; 3]) -> Self {
        assert!(
            成分[0].is_finite() && 成分[1].is_finite() && 成分[2].is_finite(),
            "軸ごとの倍率::from_xyz配列 に渡す成分は有限でなければならない。外から来た比は try_from_xyz配列 で作る"
        );
        Self { 成分 }
    }

    /// @explain x・y・zの順に並べた比から作る。外から読んだ比を受け入れるときに使い、非有限の成分を拒む。
    pub fn try_from_xyz配列(成分: [f32; 3]) -> Result<Self, 軸ごとの倍率の生成Error> {
        if let Some(添字) = 成分.iter().position(|値| !値.is_finite()) {
            return Err(軸ごとの倍率の生成Error::非有限の成分 { 添字 });
        }
        Ok(Self { 成分 })
    }

    /// @explain @contract `係数`0で自分、1で`後`と一致する、軸ごとの線形補間。演算は値を検査しない。
    #[must_use]
    pub fn 線形補間する(&self, 後: &Self, 係数: f32) -> Self {
        Self {
            成分: std::array::from_fn(|軸| self.成分[軸] + (後.成分[軸] - self.成分[軸]) * 係数),
        }
    }

    /// @purpose x・y・zの順の比。実行時形式への書き出しへ渡す境界で使う。
    pub fn 境界用xyz配列(&self) -> [f32; 3] {
        self.成分
    }

    pub(crate) fn 内部ベクトル(&self) -> Vec3 {
        Vec3::from_array(self.成分)
    }

    pub(crate) fn from内部(内部: Vec3) -> Self {
        Self { 成分: 内部.to_array() }
    }
}

impl Default for 軸ごとの倍率 {
    fn default() -> Self {
        Self::等倍()
    }
}
