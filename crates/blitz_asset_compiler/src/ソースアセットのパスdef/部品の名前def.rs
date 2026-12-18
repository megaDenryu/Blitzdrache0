//! @explain @purpose @contract 部品の名前: 部品のglTFのファイル名から拡張子を除いた名前(`Mod_Frame_Bay_Single` の形)。ソースルートの部品のディレクトリの雛形へ入れる鍵である。
//!
//! 安定IDと別の型にするのは、宣言の表が安定IDと部品の名前という同じ形の2つの文字列を並べて持ち、取り違えても型が通るためである。
//! 名前が区切り文字を含むなどの破れは、雛形へ入れる時点でファイル名の規則が拒む。

use std::fmt;

/// @explain 部品のglTFのファイル名から拡張子を除いた名前。
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 部品の名前(&'static str);

impl 部品の名前 {
    /// @purpose 宣言の表が `const` のまま書けるように `const fn` にする。
    pub const fn new(名前: &'static str) -> Self {
        Self(名前)
    }
}

impl fmt::Display for 部品の名前 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        フォーマッタ.write_str(self.0)
    }
}
