//! @purpose 実行時アセットの公開ライブラリ入口が、直すべきソース不正と実行環境の入出力失敗を区別して返す。

#[derive(Debug, thiserror::Error)]
pub enum 実行時アセットのコンパイルError {
    #[error("ソースアセットが不正である: {0}")]
    ソース不正(String),
    #[error("実行時アセットの入出力に失敗した: {0}")]
    入出力(String),
    #[error("{原因}。さらに、失敗した実行の生成物を消すことにも失敗した: {後始末の原因}")]
    後始末失敗 {
        #[source]
        原因: Box<実行時アセットのコンパイルError>,
        後始末の原因: crate::アセットの配置Error,
    },
}

impl 実行時アセットのコンパイルError {
    pub(crate) fn ソースが不正(エラー: impl ToString) -> Self {
        Self::ソース不正(エラー.to_string())
    }

    pub(crate) fn 入出力に失敗(エラー: impl ToString) -> Self {
        Self::入出力(エラー.to_string())
    }
}
