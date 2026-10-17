//! 動物のコマンド: 世界の動物を変える1回の操作。置く・Transformを置き換える・名前を置き換える・削除するの4つである。
//! どのコマンドも世界の動物の並びだけを変え、地表とチャンクごとの資源を変えない。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「動物」の4。

use blitz_design::{MCommand, MEntity, MStateMachineCommandInput, M不変Data};

use crate::{三次元の回転, 動物の識別子, 動物の配置, 画面に出す名前, 軸ごとの大きさ, 配置情報のTransform};

/// 動物のコマンドとは、世界の動物を変える1回の操作のことである。
#[derive(Debug, Clone, PartialEq)]
pub enum 動物Command {
    /// 動物を置く。
    置く {
        /// 置く動物の配置。
        配置: 動物の配置,
    },
    /// 識別子の動物のTransformを置き換える。
    Transformを置き換える {
        /// 置き換える動物の識別子。
        識別子: 動物の識別子,
        /// 新しいTransform。
        transform: 配置情報のTransform<三次元の回転, 軸ごとの大きさ>,
    },
    /// 識別子の動物の、画面に出す名前を置き換える。
    名前を置き換える {
        /// 置き換える動物の識別子。
        識別子: 動物の識別子,
        /// 新しい名前。
        名前: 画面に出す名前,
    },
    /// 識別子の動物を消す。
    削除する {
        /// 消す動物の識別子。
        識別子: 動物の識別子,
    },
}

impl M不変Data for 動物Command {}
impl MStateMachineCommandInput for 動物Command {}
impl MCommand for 動物Command {}

impl 動物Command {
    /// 動物を置くコマンドなら、置く動物の識別子。ほかのコマンドなら無い。層6が置いた動物を選ぶために読む。
    pub fn 置く動物の識別子(&self) -> Option<&動物の識別子> {
        match self {
            Self::置く { 配置 } => Some(配置.識別子()),
            Self::Transformを置き換える { .. } | Self::名前を置き換える { .. } | Self::削除する { .. } => None,
        }
    }
}
