//! @explain ジョイント: スキン階層の1ノード。親添字・逆バインド行列・バインド時姿勢を持つ。

use blitz_math::{ローカル, 変換};

use super::static_trs::静的TRS;
use super::ジョイントの生成error::ジョイントの生成Error;

/// @explain @contract @coupled @external `親添字`はスキンのジョイント一覧内での添字(ルートは`None`)。
///
/// 不変条件: 親の添字は自分の添字より必ず小さい(トポロジカル順。判断42)。
/// この不変条件は`スキンデータ`を組み立てるローダが保証し、ここでは検査しない。
/// 逆バインド行列の全成分は有限である。構築後は値が変わらない。
///
/// `バインド時姿勢`はglTFノードの静的ローカル姿勢。アニメーションクリップにこの
/// ジョイントの当該成分を動かすチャンネルが無いとき、評価器が既定値として使う
/// (判断49)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ジョイント {
    親添字: Option<usize>,
    逆バインド行列: 変換<ローカル, ローカル>,
    バインド時姿勢: 静的TRS,
}

impl ジョイント {
    /// @contract 逆バインド行列に非有限の成分があれば拒む。
    pub fn try_new(親添字: Option<usize>, 逆バインド行列: 変換<ローカル, ローカル>, バインド時姿勢: 静的TRS) -> Result<Self, ジョイントの生成Error> {
        if !逆バインド行列.全成分が有限か() {
            return Err(ジョイントの生成Error::逆バインド行列が非有限);
        }
        Ok(Self {
            親添字, 逆バインド行列, バインド時姿勢
        })
    }

    pub fn 親添字(&self) -> Option<usize> {
        self.親添字
    }

    pub fn 逆バインド行列(&self) -> 変換<ローカル, ローカル> {
        self.逆バインド行列
    }

    pub fn バインド時姿勢(&self) -> 静的TRS {
        self.バインド時姿勢
    }
}
