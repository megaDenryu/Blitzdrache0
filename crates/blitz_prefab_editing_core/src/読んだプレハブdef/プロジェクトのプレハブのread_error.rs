use blitz_design::M不変Data;
use blitz_editor_core::プロジェクトフォルダーの中のファイルの位置;

use super::読めなかった場所;

/// プロジェクトのプレハブのreadErrorとは、プロジェクトからプレハブや骨格のファイルを探すか読むときに失敗した場所と理由の組のことである。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, thiserror::Error)]
#[error("{場所}を読めなかった。{理由}")]
pub struct プロジェクトのプレハブのreadError {
    場所: 読めなかった場所,
    理由: String,
}

impl M不変Data for プロジェクトのプレハブのreadError {}

impl プロジェクトのプレハブのreadError {
    pub(super) fn fromプロジェクトフォルダーと理由(理由: impl ToString) -> Self {
        Self {
            場所: 読めなかった場所::プロジェクトフォルダー,
            理由: 理由.to_string(),
        }
    }

    /// たどる途中で読めずに飛ばした項目の数から作る。
    pub(super) fn fromたどる途中で飛ばした項目の数(数: usize) -> Self {
        Self {
            場所: 読めなかった場所::たどる途中で飛ばした項目,
            理由: format!("{数}件の項目(読めないフォルダー・リンクの行き先を確認できないファイル・位置として表せない項目)を飛ばした。そこにプレハブと骨格のファイルがあったかは分からない"),
        }
    }

    pub(super) fn fromファイルと理由(位置: &プロジェクトフォルダーの中のファイルの位置, 理由: impl ToString) -> Self {
        Self {
            場所: 読めなかった場所::ファイル(位置.clone()),
            理由: 理由.to_string(),
        }
    }

    /// 失敗した場所。
    pub fn 場所(&self) -> &読めなかった場所 {
        &self.場所
    }

    /// 読めなかった理由。
    pub fn 理由(&self) -> &str {
        &self.理由
    }
}
