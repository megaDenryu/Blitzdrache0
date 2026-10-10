//! 操作の履歴の中の位置。位置は添字でなく履歴の項目の通し番号で持つ。添字は上限で古い項目を捨てるたびにずれるためである。

use blitz_design::{MValueObject, M不変Data};

use crate::履歴の通し番号;

/// 履歴の位置とは、開いている編集ファイルの内容が、開いた時点のままか、どの通し番号の項目まで適用した内容かのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 履歴の位置 {
    /// ファイルを開いた時点の内容。
    開いた時点,
    /// その通し番号の項目まで適用した内容。
    項目まで適用した(履歴の通し番号),
}

impl M不変Data for 履歴の位置 {}
impl MValueObject for 履歴の位置 {}
