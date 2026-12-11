//! ファイルを閉じてよいかの確認Error: 開いているファイルを、宛先のファイルとして今閉じてはいけない理由。
//! 参照: `_doc/設計/骨格のファイルの実装の設計.md` の判断A7・判断A8。

use blitz_design::{MValueObject, M不変Data};

/// ファイルを閉じてよいかの確認Errorとは、開いているファイルを、宛先のファイルを閉じる操作(Ctrl+W)で今閉じてはいけない理由のことである。この失敗を返したときは、どのファイルも閉じていない。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum ファイルを閉じてよいかの確認Error {
    #[error("開いているプレハブがこの骨格のファイルを指している。指しているプレハブを閉じると、一緒に閉じる")]
    開いているプレハブが指している骨格のファイル, // プレハブと一緒に閉じる規則(判断A8)の外で閉じないため
}

impl M不変Data for ファイルを閉じてよいかの確認Error {}
impl MValueObject for ファイルを閉じてよいかの確認Error {}
