//! @explain @purpose @see 見下ろし図Commandを今のシーンのファイルへ適用できない理由。お知らせ欄へ出す文はこの値から作る。
//! 導く間隔が正でないことは、等高線の間隔の型が作る時点で拒むため、ここには無い。
//! 参照: `_doc/設計/ネイティブ版エディターの使い方.md`「4.9 等高線(見下ろし図)」。

use blitz_design::{MValueObject, M不変Data};

use crate::見下ろし図::{等高線からの高さ場の生成Error, 粗マスの計算Error};

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 見下ろし図のコマンドの確認Error {
    #[error("コマンドのチャンクの区画割りがシーンのファイルの区画割りと違う")]
    範囲が世界の区画割りと違う,
    /// @contract コマンドが名指す等高線の番号が、下書きの等高線の一覧の外を指す。
    #[error("等高線{番号}は、下書きの{本数}本の等高線の中に無い")]
    等高線が無い {
        /// @explain 名指した番号(最初を0とする)。
        番号: usize,
        本数: usize,
    },
    #[error(transparent)]
    等高線から生成できない(#[from] 等高線からの高さ場の生成Error),
    #[error(transparent)]
    粗マスの計算を行えない(#[from] 粗マスの計算Error),
}

impl M不変Data for 見下ろし図のコマンドの確認Error {}
impl MValueObject for 見下ろし図のコマンドの確認Error {}
