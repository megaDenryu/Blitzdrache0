//! @explain @purpose @coupled 画面の自動テストの観測Errorとは、画面の自動テストが描画の途中の観測(自動露出の観測の読み戻しと、描く前の地面の絵の観測)に失敗した理由のことである。
//! 本体の入口のトレイトの各メソッドは失敗を返さないため、画面の自動テストは失敗しても描き続け、この値を結果に持って不合格にし、報告の行に理由を出す。
//! 理由を元のエラー型でなく文で持つのは、結果が複製できる値(`M不変Data`)であり、元のエラー型(`レンダラーError`・`地面の表示Error`)が複製できないためである。報告の行に要るのは理由の文だけである。

use blitz_chunk_editing_view::地面の表示Error;
use blitz_design::{MValueObject, M不変Data};
use blitz_render::レンダラーError;
use thiserror::Error;

/// @explain 画面の自動テストの観測Errorとは、画面の自動テストが、3Dを描いた描画で読み戻す視点のシーンビューを得られなかったか、自動露出の観測を読み戻せなかったか、描く前の地面の絵を観測できなかったかの区別と、その理由の文のことである。
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub(crate) enum 画面の自動テストの観測Error {
    #[error("3Dを描いた描画に、読み戻す視点のシーンビューが無かった")]
    読み戻す視点のシーンビューが無い,
    #[error("自動露出の観測を読み戻せなかった: {0}")]
    自動露出の観測を読み戻せない(String),
    #[error("描く前の地面の絵を観測できなかった: {0}")]
    地面の絵を観測できない(String),
}

impl M不変Data for 画面の自動テストの観測Error {}
impl MValueObject for 画面の自動テストの観測Error {}

impl 画面の自動テストの観測Error {
    pub(crate) fn fromレンダラーerror(理由: &レンダラーError) -> Self {
        Self::自動露出の観測を読み戻せない(理由.to_string())
    }

    /// @explain 描く前の地面の絵を観測するときに、映すチャンクをベイクできなかった失敗から作る。
    pub(crate) fn from地面の表示error(理由: &地面の表示Error) -> Self {
        Self::地面の絵を観測できない(理由.to_string())
    }
}
