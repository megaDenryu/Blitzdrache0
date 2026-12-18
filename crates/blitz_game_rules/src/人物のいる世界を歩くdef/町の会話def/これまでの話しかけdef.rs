//! @explain @see これまでの話しかけ: 町の会話が読み手へ見せてきた会話の、話しかけた回数の合計と、最後に出た台詞と、出した台詞の行の数。報告行は前の2つを、声の再生の指示は声を出した回を読む。
//! 参照: `_doc/設計/会話の台本の実行時の形とベイクの実装の設計.md`「4.5」

use blitz_design::{MModelState, M不変Data};
use blitz_person::台本の台詞の行;
use blitz_world_execution::ゲームが使う名前::声を出した回;

/// @explain @purpose これまでの話しかけとは、会話を開いた回数の合計と、読み手へ最後に見せた台詞の行と、読み手へ見せた台詞の行の数の組のことである。
/// 回数の合計と行の数は、台本を差し替えても数え続ける。行の数は、会話を開いたときと次の行へ進んだときに1つ増え、同じ文の行が続いても変わるので、声を鳴らし直す目印になる。最後に出た台詞は、会話を開いた時と、次の行へ進んだ時に変わる。まだ会話を開いていなければ、台詞は無い。
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct これまでの話しかけ {
    話しかけた回数の合計: usize,
    最後に出た台詞: Option<台本の台詞の行>,
    出した台詞の行の数: u64,
}

impl M不変Data for これまでの話しかけ {}
impl MModelState for これまでの話しかけ {}

impl これまでの話しかけ {
    /// @explain 会話を開いたので、回数の合計を1つ増やし、開いた会話の最初の行を最後に出た台詞にした値。
    #[must_use]
    pub(super) fn with会話を開いた(self, 最初の行: &台本の台詞の行) -> Self {
        Self {
            話しかけた回数の合計: self.話しかけた回数の合計.saturating_add(1),
            最後に出た台詞: Some(最初の行.clone()),
            出した台詞の行の数: self.出した台詞の行の数.saturating_add(1),
        }
    }

    #[must_use]
    pub(super) fn with次の行を見せた(self, 行: &台本の台詞の行) -> Self {
        Self {
            最後に出た台詞: Some(行.clone()),
            出した台詞の行の数: self.出した台詞の行の数.saturating_add(1),
            ..self
        }
    }

    pub(super) fn 話しかけた回数の合計(&self) -> usize {
        self.話しかけた回数の合計
    }

    pub(super) fn 最後に出た台詞(&self) -> Option<&台本の台詞の行> {
        self.最後に出た台詞.as_ref()
    }

    /// @explain これまでに読み手へ見せた台詞の行の数を、声を出した回として返す。
    pub(super) fn to声を出した回(&self) -> 声を出した回 {
        声を出した回::from番号(self.出した台詞の行の数)
    }
}
