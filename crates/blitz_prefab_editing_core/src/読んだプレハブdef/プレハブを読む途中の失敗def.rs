use std::path::{Path, PathBuf};

use blitz_design::M不変Data;

/// プレハブを読む途中の失敗とは、プレハブや骨格のファイルを探すか読むときに失敗した場所と理由の組のことである。
#[derive(Debug, Clone, thiserror::Error)]
#[error("{}を読めなかった。{理由}", .パス.display())]
pub struct プレハブを読む途中の失敗 {
    パス: PathBuf,
    理由: String,
}

impl M不変Data for プレハブを読む途中の失敗 {}

impl プレハブを読む途中の失敗 {
    pub(super) fn new(パス: PathBuf, 理由: impl ToString) -> Self {
        Self { パス, 理由: 理由.to_string() }
    }

    /// ファイルのパス。フォルダーを探せなかったときはそのフォルダーのパス。
    pub fn パス(&self) -> &Path {
        &self.パス
    }

    /// 読めなかった理由。
    pub fn 理由(&self) -> &str {
        &self.理由
    }
}
