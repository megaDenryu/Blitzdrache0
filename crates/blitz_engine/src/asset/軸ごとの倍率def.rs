//! 軸ごとの倍率: ジョイントの姿勢や配置が持つ、x・y・zの軸ごとの拡大の比。単位を持たない量である。
//! 位置と別の型にするのは、倍率がメートルの量でなく、位置と取り違えて足し合わせると意味が定まらないためである。

use super::軸ごとの倍率の生成errordef::軸ごとの倍率の生成Error;

/// 構築後は値が変わらない。作り方を通して作った値の成分は有限である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 軸ごとの倍率 {
    成分: [f32; 3],
}

impl 軸ごとの倍率 {
    /// どの軸も1倍の倍率。
    pub const fn 等倍() -> Self {
        Self { 成分: [1.0; 3] }
    }

    /// x・y・zの順に並べた比から作る。外から読んだ比を受け入れるときに使い、非有限の成分を拒む。
    pub fn try_fromxyz配列(成分: [f32; 3]) -> Result<Self, 軸ごとの倍率の生成Error> {
        if let Some(添字) = 成分.iter().position(|値| !値.is_finite()) {
            return Err(軸ごとの倍率の生成Error::非有限の成分 { 添字 });
        }
        Ok(Self { 成分 })
    }

    /// `係数`0で自分、1で`後`と一致する、軸ごとの線形補間。有限の倍率と有限の係数からは有限の倍率ができる。
    #[must_use]
    pub fn 線形補間する(&self, 後: &Self, 係数: f32) -> Self {
        Self {
            成分: std::array::from_fn(|軸| self.成分[軸] + (後.成分[軸] - self.成分[軸]) * 係数),
        }
    }

    /// x・y・zの順の比。変換の合成(`変換::from_trs`)と実行時形式への書き出しへ渡すときに使う。
    pub fn 境界用xyz配列(&self) -> [f32; 3] {
        self.成分
    }
}

impl Default for 軸ごとの倍率 {
    fn default() -> Self {
        Self::等倍()
    }
}
