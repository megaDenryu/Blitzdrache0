//! @explain シーンの木のreadError: シーンのノードの木を読めなかった理由。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum シーンの木のreadError {
    #[error("このファイルにはシーンが無い")]
    シーンが無い,
    /// @explain 同じノードを2回たどった(2つの親を持つか、閉路がある)。
    #[error("ノード「{ノード名}」を2回たどった(2つの親を持つか、閉路がある壊れたファイル)")]
    ノードを2回たどった {
        ノード名: String,
    },
    /// @explain 変換の線形の部分の行列式が0で、大きさが0の軸を持つ。
    #[error("ノード「{ノード名}」は大きさが0の軸を持つので、形も変換も表せない")]
    大きさが0のノード {
        ノード名: String,
    },
    #[error("ノード「{ノード名}」の変換に有限でない成分がある")]
    変換が有限でない {
        ノード名: String,
    },
}

impl M不変Data for シーンの木のreadError {}
impl MValueObject for シーンの木のreadError {}
