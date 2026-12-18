//! @explain @see 反発係数: 衝突の前後の法線方向の相対速度の比を表す無次元の量(判断15)。0で跳ね返らず、1で速さが保たれる。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断15: 接触物性は両表面の物性から混合則で決め、既定則と材質対の上書き表を持つ」

use blitz_math::メートル毎秒;

use super::接触物性の生成error::接触物性の生成Error;

/// @contract 0以上1以下の有限の無次元量。1を超える値は衝突がエネルギーを生む状態であるため拒む。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct 反発係数(f32);

impl 反発係数 {
    /// @explain 0未満と1超と非有限を型付きエラーで拒む。
    pub fn try_new(値: f32) -> Result<Self, 接触物性の生成Error> {
        if !値.is_finite() || !(0.0..=1.0).contains(&値) {
            return Err(接触物性の生成Error::反発係数が値域の外 { 値 });
        }
        Ok(Self(値))
    }

    /// @explain 跳ね返らない表面。
    pub fn 零() -> Self {
        Self(0.0)
    }

    /// @explain @contract 既定則が2つの表面の反発を混ぜる規則である最大値。よく弾む側が知覚を支配し、引数の順で結果が変わらない。
    #[must_use]
    pub fn calc大きい方(self, 相手: Self) -> Self {
        if 相手.0 > self.0 { 相手 } else { self }
    }

    /// @external @explain ニュートンの反発則が求める、衝突の後の法線方向の分離の速さ −e v_n⁻(判断14)。
    /// 法線相対速度は接近が負・分離が正であるため、既に離れていた接触では負になる。その場合は分離を要求しない0を返す。
    pub fn calc跳ね返り後の分離の速さ(&self, 予測の前の法線相対速度: メートル毎秒) -> メートル毎秒 {
        let 速さ = 予測の前の法線相対速度.比で伸ばす(-self.0);
        if 速さ > メートル毎秒::new(0.0) { 速さ } else { メートル毎秒::new(0.0) }
    }

    /// @contract 境界向けの生値取り出し。ドメインAPI内部では使わない。
    pub fn 値(&self) -> f32 {
        self.0
    }
}
