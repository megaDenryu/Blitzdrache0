// @explain @purpose ノード列のバイト列: ゲームオブジェクトの木のノードの列を保存する形(プレハブの先頭データのノードの列と同じ JSON)の、書いたか読んだバイト列。
// シーンのファイルがチャンクの部分木を区画へ書くときと、区画から読んで形を持たない木にするときの、受け渡しの型である。

use blitz_design::{MValueObject, M不変Data};

/// @explain ノード列のバイト列とは、ゲームオブジェクトの木のノードの列を保存する形で書いたバイト列のことである。次に発行する識別子は含まない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ノード列のバイト列(Vec<u8>);

impl M不変Data for ノード列のバイト列 {}
impl MValueObject for ノード列のバイト列 {}

impl ノード列のバイト列 {
    /// @explain @contract ファイルから読んだバイト列から作る。中身の形は、形を持たない木を作るときに確かめる。
    pub fn fromバイト列(バイト列: &[u8]) -> Self {
        Self(バイト列.to_vec())
    }

    pub fn asバイト列(&self) -> &[u8] {
        &self.0
    }

    // @explain 書いたバイト列から作る。
    pub(crate) fn from書いたバイト列(バイト列: Vec<u8>) -> Self {
        Self(バイト列)
    }
}
