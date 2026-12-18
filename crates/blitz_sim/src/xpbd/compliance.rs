//! @explain @see 拘束の柔らかさを表す物性の値。単位はメートル毎ニュートン(秒の2乗毎キログラム)であり、0で硬い拘束、正で有限の柔らかさになる。
//! 参照: `_doc/設計/XPBD共通拘束基盤.md`「判断1」「判断2」。

use blitz_math::逆キログラム;
use thiserror::Error;

use super::刻み幅def::刻み幅;

/// @contract メートル毎ニュートン単位のコンプライアンス。0以上の有限値だけを持つ。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct コンプライアンス(f32);

impl コンプライアンス {
    /// @contract 負と非有限を型付きエラーで拒む。0は硬い拘束として許す。
    pub fn try_new(値: f32) -> Result<Self, コンプライアンスの生成Error> {
        if !値.is_finite() {
            return Err(コンプライアンスの生成Error::非有限値 { 値 });
        }
        if 値 < 0.0 {
            return Err(コンプライアンスの生成Error::負の値 { 値 });
        }
        Ok(Self(値))
    }

    pub fn 硬い() -> Self {
        Self(0.0)
    }

    /// @explain 反復の式に現れる刻み依存量 α̃ = コンプライアンス ÷ 刻み幅の2乗。次元は逆質量と同じ(毎キログラム)であり、有効逆質量へそのまま足せる。
    /// 物理刻みの開始時に1度だけ導く(判断8の工程6)。単精度の表現範囲を超える組み合わせは型付きエラーで拒む。
    pub fn try_刻み依存量(&self, 刻み幅: 刻み幅) -> Result<逆キログラム, コンプライアンスの生成Error> {
        let 刻み = 刻み幅.秒().値();
        let 値 = self.0 / (刻み * 刻み);
        逆キログラム::try_new(値).map_err(|_| コンプライアンスの生成Error::刻み依存量が範囲を外れた { 値 })
    }

    /// @contract 境界向けの生値取り出し。ドメインAPI内部では使わない。
    pub fn 値(&self) -> f32 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Error)]
pub enum コンプライアンスの生成Error {
    #[error("コンプライアンスは有限値でなければならない(指定値: {値})")]
    非有限値 { 値: f32 },
    #[error("コンプライアンスは0以上でなければならない(指定値: {値})")]
    負の値 { 値: f32 },
    #[error("コンプライアンスを刻み幅の2乗で割った量が単精度の範囲を外れた(結果: {値})")]
    刻み依存量が範囲を外れた { 値: f32 },
}
