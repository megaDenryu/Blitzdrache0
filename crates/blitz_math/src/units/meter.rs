//! @purpose @explain @contract 長さの単位型。同一次元どうしの加減算・スカラー倍のみ許す。
//!
//! 注意: この型の操作すべてに`#[inline(always)]`を付けるのは、ゼロコストであることを最適化なしの構築でも保つためである。
//! 最適化なしの構築(`opt-level = 0`)では通常の関数呼び出しは呼び出しのまま残り、加算1つが1回の呼び出しになる。
//! アセットコンパイラは最適化なしで走って数千万の標本を測るため、そこで生の`f32`へ逃げる口実を作らないよう、
//! 常に埋め込む指示をここへ置く。`always`でない`inline`はこの最適化水準では効かない。
//! 大小の比較をderiveでなく手動で書いているのも同じ理由であり、deriveマクロによる実装にはインライン指示を付けられない。

use super::単位の量の生成Error;

#[path = "meter/メートルの書式.rs"]
mod メートルの書式;
#[path = "meter/メートルの比較.rs"]
mod メートルの比較;
#[path = "meter/メートルの演算.rs"]
mod メートルの演算;

/// @contract メートル単位の長さ。生値の取り出しは境界（GPU・外部API）専用と明示する。
#[derive(Debug, Clone, Copy, Default)]
#[repr(transparent)]
pub struct メートル(f32);

impl メートル {
    #[inline(always)]
    pub const fn new(値: f32) -> Self {
        assert!(値.is_finite(), "メートル::new に渡す値は有限でなければならない。外から来た値は try_new で作る");
        Self(値)
    }

    /// @contract @explain 非数と無限大を `単位の量の生成Error::非有限値` で拒む。プログラムの外から来た値と、有限であることを保証できない計算の結果から作るときに使う。
    pub fn try_new(値: f32) -> Result<Self, 単位の量の生成Error> {
        if !値.is_finite() {
            return Err(単位の量の生成Error::非有限値 { 値: f64::from(値) });
        }
        Ok(Self(値))
    }

    /// @contract @explain 値を検査せずに作る。単位の型どうしの演算と `blitz_math` の内側が使い、演算は検査しない(0秒で割れば無限大になる)。
    #[inline(always)]
    pub(crate) const fn from検査なしの値(値: f32) -> Self {
        Self(値)
    }

    /// @contract 境界向けの生値取り出し。ドメインAPI内部では使わない。
    #[inline(always)]
    pub fn 値(&self) -> f32 {
        self.0
    }

    /// @explain @contract この長さと、隣の表現できる長さとの差。世界位置の座標がこの刻みでしか表せないため、2つの位置の差から
    /// 作った量がこの刻みを下回るとき、その量は解ける運動ではなく丸めである。
    /// 前提: 有限の長さである(非有限の配置は上流の不変条件の破れであり、隣の値が非数になる)。
    #[inline(always)]
    #[must_use]
    pub fn 表現の刻み幅(&self) -> Self {
        let 絶対値 = self.0.abs();
        Self(f32::from_bits(絶対値.to_bits() + 1) - 絶対値)
    }
}
