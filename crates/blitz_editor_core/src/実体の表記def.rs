//! @explain @purpose @external 在る部分を正規化したパスを、同じ実ファイルかを比べるための成分の列にした値。作るのは `プロジェクトフォルダーの実体` だけであり、この型はファイルシステムを読まない。
//!
//! Windows のファイルシステムは名前の大文字と小文字を区別しないため、Windows では成分を大文字へそろえて持ち、区別せずに比べる。まだ無いファイルの名前は正規化で OS の表記にそろわないため、そろえないと `a.story` と `A.story` を別の保存先として開けてしまう。

use std::ffi::OsStr;
use std::path::Path;

use blitz_design::{MValueObject, M不変Data};

// @explain 在る部分を正規化したパスの、比べるための成分の列。等しければ同じ実ファイルを指す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 実体の表記 {
    比べる成分list: Vec<String>,
}

impl M不変Data for 実体の表記 {}
impl MValueObject for 実体の表記 {}

impl 実体の表記 {
    // @contract 前提: 渡すパスは、`プロジェクトフォルダーの実体` が在る部分を正規化したパスである。
    pub(crate) fn from正規化したパス(パス: &Path) -> Self {
        Self {
            比べる成分list: パス.components().map(|成分| 比べる表記(成分.as_os_str())).collect(),
        }
    }

    // @explain 親の実体の下にあるか(親と同じ表記も含む)。成分の単位で比べる。
    pub(crate) fn 下にあるか(&self, 親: &実体の表記) -> bool {
        self.比べる成分list.starts_with(&親.比べる成分list)
    }
}

// @external @explain NTFS は名前を大文字へそろえる表で比べるため、大文字へそろえる。
#[cfg(windows)]
fn 比べる表記(成分: &OsStr) -> String {
    成分.to_string_lossy().to_uppercase()
}

#[cfg(not(windows))]
fn 比べる表記(成分: &OsStr) -> String {
    成分.to_string_lossy().into_owned()
}
