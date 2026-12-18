//! @purpose @contract f64大域ワールド位置からf32へ狭める唯一の変換境界。狭める先はカメラ大域原点を基準にしたカメラ相対位置と、
//! 描画の基準原点を基準にしたワールド位置の2つであり、どちらも同じ有限性とf32範囲の検査を通る。

use glam::DVec3;

use super::position::位置;
use super::space::ワールド;
use super::カメラ相対位置def::{カメラ相対位置, 大域ワールド位置の変換Error};
use crate::units::{メートル, 大域メートル};

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(transparent)]
pub struct 大域ワールド位置(DVec3);

impl 大域ワールド位置 {
    pub fn new(x: 大域メートル, y: 大域メートル, z: 大域メートル) -> Self {
        Self(DVec3::new(x.値(), y.値(), z.値()))
    }

    /// @contract x・y・z の順の倍精度の成分から作る。成分は有限でなければならず、前提は `new` と同じである。
    pub fn from_xyz配列(成分: [f64; 3]) -> Self {
        let [x, y, z] = 成分;
        Self::new(大域メートル::new(x), 大域メートル::new(y), 大域メートル::new(z))
    }

    /// @purpose 世界の原点。所有チャンクを持たない対象と、大域位置を持たない値の基準として使う。
    pub fn 原点() -> Self {
        Self(DVec3::ZERO)
    }

    pub fn from局所ワールド位置(位置: 位置<ワールド>) -> Self {
        Self(DVec3::new(f64::from(位置.x().値()), f64::from(位置.y().値()), f64::from(位置.z().値())))
    }

    /// @purpose 成分ごとに大域位置を足す。世界全体へ同じ平行移動を加える原点移動不変性の検査で使う。
    #[must_use]
    pub fn 平行移動する(self, ずれ: Self) -> Self {
        Self(self.0 + ずれ.0)
    }

    /// @see @purpose @contract @external 相手の位置の側へ係数ぶん寄せた位置。0でこの位置そのもの、1で相手の位置になる。
    /// 描画補間が現在の確定値から前の確定値の側へ戻すのに使う(参照: `_doc/設計/時間の規律.md`「判断6」)。
    ///
    /// 注意: 係数0でこの位置を1ビットも変えずに返すことが、フレーム数の決まった実行の絵を補間の導入前と
    /// 一致させる根拠である。2つの位置へ重みを掛けて足す形も、差へ0を掛けた値を足す形もこれを満たさない。
    /// 後者が満たさないのは負のゼロがあるためである。成分が-0.0でその成分の相手が正のとき、差は正、差へ0を
    /// 掛けた値は+0.0、-0.0に+0.0を足した値は+0.0になり、符号のビットが落ちる。係数0の場合はそのまま返すことで塞ぐ。
    #[must_use]
    pub fn 線形補間する(self, 相手: Self, 係数: f32) -> Self {
        if 係数 == 0.0 {
            return self;
        }
        Self(self.0 + (相手.0 - self.0) * f64::from(係数))
    }

    pub fn try_toカメラ相対位置(self, カメラ原点: Self) -> Result<カメラ相対位置, 大域ワールド位置の変換Error> {
        Ok(カメラ相対位置::from内部(self.try_calc_f32へ狭めた差分(カメラ原点)?))
    }

    /// @purpose @contract 基準の大域位置を原点とする局所ワールド位置へ狭める。動く個体の変換を描画の基準原点からの相対で表すときと、
    /// 大域位置をカメラの注視点(局所ワールド位置)へ写すときの両方が使う。
    /// カメラ相対位置と別の型を返すのは、引く相手がカメラ大域原点ではないためである。カメラ大域原点を引いた値を
    /// 個体の変換に使うと、その個体がカメラの動きに引きずられて動く。
    pub fn try_to局所ワールド位置(self, 基準の大域位置: Self) -> Result<位置<ワールド>, 大域ワールド位置の変換Error> {
        let 差分 = self.try_calc_f32へ狭めた差分(基準の大域位置)?;
        Ok(位置::new(メートル::from検査なしの値(差分.x), メートル::from検査なしの値(差分.y), メートル::from検査なしの値(差分.z)))
    }

    pub(crate) fn 倍精度の内部(self) -> DVec3 {
        self.0
    }

    pub(crate) fn from倍精度の内部(内部: DVec3) -> Self {
        Self(内部)
    }

    fn try_calc_f32へ狭めた差分(self, 基準: Self) -> Result<glam::Vec3, 大域ワールド位置の変換Error> {
        let 差分 = self.0 - 基準.0;
        if !差分.is_finite() {
            return Err(大域ワールド位置の変換Error::非有限値);
        }
        if 差分.abs().max_element() > f64::from(f32::MAX) {
            return Err(大域ワールド位置の変換Error::単精度範囲外);
        }
        Ok(差分.as_vec3())
    }

    pub fn x(&self) -> 大域メートル {
        大域メートル::from検査なしの値(self.0.x)
    }

    pub fn y(&self) -> 大域メートル {
        大域メートル::from検査なしの値(self.0.y)
    }

    pub fn z(&self) -> 大域メートル {
        大域メートル::from検査なしの値(self.0.z)
    }

    /// @explain 境界向けの生値の出口。x・y・z の順の倍精度の成分を返し、`from_xyz配列` と対になる。
    pub fn 境界用xyz配列(&self) -> [f64; 3] {
        self.0.to_array()
    }

    /// @purpose x・y・z の成分がどれも有限か。保存の形やコマンドから来た位置を検査するときに使う。
    pub fn 有限か(&self) -> bool {
        self.0.is_finite()
    }
}
