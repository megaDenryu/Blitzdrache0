//! @explain エディターでの使用状況を判定できなかった理由。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract エディターでの使用状況の判定Errorとは、ロックのファイルを開くか、共有のロックを試して放す入出力が失敗したために、プロジェクトフォルダーがエディターで開かれているかを判定できなかった理由のことである。ロックのファイルが無いことは失敗でなく、「開いていない」の答えである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum エディターでの使用状況の判定Error {
    /// @explain ロックのファイルを開くか、共有のロックを試すか放す入出力が失敗した。
    #[error("プロジェクトフォルダーの自動保存のロックを調べられない: {説明}")]
    ロックの入出力 {
        説明: String,
    },
}

impl M不変Data for エディターでの使用状況の判定Error {}
impl MValueObject for エディターでの使用状況の判定Error {}
