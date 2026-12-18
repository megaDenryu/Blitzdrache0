//! @proof @contract @see 動物のコマンド: 世界の動物を変える1回の操作。置く・Transformを置き換える・名前を置き換える・削除するの4つである。
//! どのコマンドも世界の動物だけを変え、地表とチャンクごとの資源を変えない。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「動物」の4。

use blitz_design::{MCommand, MEntity, MStateMachineCommandInput, M不変Data};

use crate::{三次元の回転, 動物の識別子, 動物の配置, 画面に出す名前, 軸ごとの大きさ, 配置情報のTransform};

#[derive(Debug, Clone, PartialEq)]
pub enum 動物Command {
    置く {
        配置: 動物の配置,
    },
    Transformを置き換える {
        識別子: 動物の識別子,
        transform: 配置情報のTransform<三次元の回転, 軸ごとの大きさ>,
    },
    名前を置き換える {
        識別子: 動物の識別子,
        名前: 画面に出す名前,
    },
    削除する {
        識別子: 動物の識別子,
    },
}

impl M不変Data for 動物Command {}
impl MStateMachineCommandInput for 動物Command {}
impl MCommand for 動物Command {}

impl 動物Command {
    /// @explain @coupled 動物を置くコマンドなら、置く動物の識別子。ほかのコマンドなら無い。層6が置いた動物を選ぶために読む。
    pub fn 置く動物の識別子(&self) -> Option<&動物の識別子> {
        match self {
            Self::置く { 配置 } => Some(配置.識別子()),
            Self::Transformを置き換える { .. } | Self::名前を置き換える { .. } | Self::削除する { .. } => None,
        }
    }
}
