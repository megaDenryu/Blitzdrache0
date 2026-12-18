//! @explain メッシュのreadError: メッシュの頂点と索引を読めなかった理由。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum メッシュのreadError {
    #[error("メッシュ「{メッシュ名}」のプリミティブに位置が無い")]
    位置が無い {
        メッシュ名: String,
    },
    /// @explain 位置を読めない(f32 の3成分でない・量子化されている・buffer の外を指す、など)。
    #[error("メッシュ「{メッシュ名}」の位置を読めない(f32 の3成分以外か、buffer の外を指す)")]
    位置を読めない {
        メッシュ名: String,
    },
    #[error("メッシュ「{メッシュ名}」の位置に有限でない成分がある")]
    位置が有限でない {
        メッシュ名: String,
    },
    #[error("メッシュ「{メッシュ名}」の索引を読めない(buffer の外を指す)")]
    索引を読めない {
        メッシュ名: String,
    },
    /// @explain 索引が頂点の数以上である。
    #[error("メッシュ「{メッシュ名}」の索引{索引}が頂点の数{頂点の数}以上である")]
    索引が範囲の外 {
        メッシュ名: String,
        索引: u32,
        頂点の数: usize,
    },
    /// @explain TRIANGLES の索引の数が3の倍数でない。
    #[error("メッシュ「{メッシュ名}」の三角形の索引の数{索引の数}が3の倍数でない")]
    三角形の索引の数が3の倍数でない {
        メッシュ名: String,
        索引の数: usize,
    },
    /// @explain TEXCOORD_0 を読めない(対応しない型、頂点の数との不一致、buffer の外を指す、有限でない、など)。
    #[error("メッシュ「{メッシュ名}」の TEXCOORD_0 を読めない")]
    UVを読めない {
        メッシュ名: String,
    },
}

impl M不変Data for メッシュのreadError {}
impl MValueObject for メッシュのreadError {}
