//! @explain @contract 道路Commandを今の世界のファイルへ適用できない理由。範囲の外の番号と、ファイルと別の区画割りの範囲と、切土盛土の高さが単精度に収まらないおそれを拒む。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 道路のコマンドの確認Error {
    #[error("道路のコマンドの範囲の区画割りが世界のファイルの区画割りと違う")]
    範囲が世界の区画割りと違う,
    #[error("{道路の番号}番目の道路は無い(このチャンクの道路は{本数}本である)")]
    道路の番号が一覧の外 {
        /// @explain 指した道路の番号(0から数える)。
        道路の番号: usize,
        本数: usize,
    },
    #[error("{道路の番号}番目の道路の{点の番号}番目の点は無い(この道路の点は{点の数}個である)")]
    道路点の番号が列の外 {
        /// @explain 道路の番号(0から数える)。
        道路の番号: usize,
        /// @explain 指した点の番号(0から数える)。
        点の番号: usize,
        点の数: usize,
    },
    /// @contract 道路の曲線の高さが単精度の範囲を外れ、切土盛土した高さを単精度で持てないおそれがある。
    #[error("{道路の番号}番目の道路の曲線の高さが単精度の範囲を外れる")]
    曲線の高さが単精度に収まらない {
        /// @explain 道路の番号(0から数える)。
        道路の番号: usize,
    },
}

impl M不変Data for 道路のコマンドの確認Error {}
impl MValueObject for 道路のコマンドの確認Error {}
