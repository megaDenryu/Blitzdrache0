//! @explain @contract シグナルを変える操作。タイムラインCommandの一部である。置くときに運んだ種類の名前とデータは、動かしてもそのまま残る。

use blitz_design::M不変Data;
use blitz_timeline::{シグナルの番号, タイムラインの時刻, トラックの番号, 種類のデータ, 種類の名前};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum シグナルCommand {
    /// @explain トラックのシグナルの並びの末尾へ、シグナルを置く。
    置く {
        トラック: トラックの番号,
        時刻: タイムラインの時刻,
        種類: Option<種類の名前>,
        データ: 種類のデータ,
    },
    動かす {
        トラック: トラックの番号,
        シグナル: シグナルの番号,
        新しい時刻: タイムラインの時刻,
    },
    消す {
        トラック: トラックの番号,
        シグナル: シグナルの番号,
    },
}

impl M不変Data for シグナルCommand {}

impl シグナルCommand {
    /// @explain 取り消しとやり直しのメニューに出す操作の名前。
    pub fn 操作の名前(&self) -> &'static str {
        match self {
            Self::置く { .. } => "シグナルを置く",
            Self::動かす { .. } => "シグナルを動かす",
            Self::消す { .. } => "シグナルを消す",
        }
    }
}
