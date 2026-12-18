//! @contract @coupled @see @explain 布の固定刻み1本の長さ。値は時間の規律の正本(`crates/blitz_world_execution/src/世界実行def/刻みの秒数.rs`)からコンポジションルートが注入し、
//! レンダラーは刻み幅の値を1つも自分で持たない(`_doc/設計/XPBD共通拘束基盤.md`「判断9」)。`blitz_sim::刻み幅`のコピーであり、
//! 値だけを運ぶ(blitz_renderはblitz_simに依存しないため型を共有しない)。GPUの積分が読むdtと、コンプライアンスから刻み依存量α̃を
//! 導く刻み幅の2乗の逆数はこの値から作るため、0と非有限を生成で拒み、2乗の逆数が正の有限にならない刻み(極端に小さい刻みでは2乗が0になって逆数が無限大に、極端に大きい刻みでは2乗が無限大になって逆数が0になり、どちらも布全体が非数か静止になる)も生成で拒む。

use blitz_math::秒;

use super::布素材の生成Error;

/// @contract 布の固定刻み1本の長さ。正の有限の秒だけを持つ。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct 布の刻み幅(秒);

impl 布の刻み幅 {
    /// @contract 0以下と非有限を `刻み幅が正の有限値でない` で、2乗の逆数が正の有限にならない刻みを `刻み幅の2乗の逆数が正の有限値にならない` で拒む。
    pub fn try_new(長さ: 秒) -> Result<Self, 布素材の生成Error> {
        if !(長さ.値().is_finite() && 長さ.値() > 0.0) {
            return Err(布素材の生成Error::刻み幅が正の有限値でない { 秒: 長さ.値() });
        }
        let 逆数 = calc刻み幅の2乗の逆数(長さ.値());
        if !(逆数.is_finite() && 逆数 > 0.0) {
            return Err(布素材の生成Error::刻み幅の2乗の逆数が正の有限値にならない { 秒: 長さ.値() });
        }
        Ok(Self(長さ))
    }

    pub fn 秒(&self) -> 秒 {
        self.0
    }

    // @coupled @explain シェーダー定数の`misc.y`へ書く刻み幅の2乗の逆数。境界向けの生値であり、GPUのバイト列化だけが読む。
    // 作る時点で同じ式を確認済みで、正の有限の値になる。
    pub(crate) fn 刻み幅の2乗の逆数(&self) -> f32 {
        calc刻み幅の2乗の逆数(self.0.値())
    }
}

fn calc刻み幅の2乗の逆数(刻み: f32) -> f32 {
    1.0 / (刻み * 刻み)
}
