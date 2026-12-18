//! @explain 読んだ進行の定義: 進行の定義のファイルの読み込みの状態と、場面を照らすのに使う進行の定義。

use blitz_design::{MValueObject, M不変Data};
use blitz_progress::進行の定義;
use blitz_progress_editing_core::{進行のフォルダー, 進行の定義のファイルの状態};

use super::進行の定義の読み込みの状態def::進行の定義の読み込みの状態;

/// @proof @contract 読んだ進行の定義とは、進行の定義のファイルの読み込みの状態と、人物の場面を照らすのに使う進行の定義の組のことである。ファイルが無いときと読めなかったときは、章も時間帯も無い進行の定義を持つ。章と時間帯の表を出せるかは、状態で決める。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 読んだ進行の定義 {
    状態: 進行の定義の読み込みの状態,
    使う定義: 進行の定義,
}

impl M不変Data for 読んだ進行の定義 {}
impl MValueObject for 読んだ進行の定義 {}

impl 読んだ進行の定義 {
    // @coupled @explain 進行の定義のファイルを、人物のフォルダーを読むときと同じ読み方(`進行のフォルダー::try_read`)で読む。
    pub(super) fn fromフォルダー(フォルダー: &進行のフォルダー) -> Self {
        let ファイルが無いか = フォルダー.ファイルの状態() == 進行の定義のファイルの状態::無い;
        match フォルダー.try_read() {
            Ok(使う定義) => Self {
                状態: if ファイルが無いか {
                    進行の定義の読み込みの状態::無い
                } else {
                    進行の定義の読み込みの状態::読めた
                },
                使う定義,
            },
            Err(理由) => Self {
                状態: 進行の定義の読み込みの状態::読めない { 理由 },
                使う定義: 進行の定義::default(),
            },
        }
    }

    pub fn 状態(&self) -> &進行の定義の読み込みの状態 {
        &self.状態
    }

    /// @explain @contract 人物の場面を照らすのに使う進行の定義。ファイルが無いときと読めなかったときは、章も時間帯も無い。
    pub fn 照らすのに使う定義(&self) -> &進行の定義 {
        &self.使う定義
    }
}
