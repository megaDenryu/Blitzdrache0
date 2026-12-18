//! @purpose @contract @see 開発バージョンの番号。保存の形のバージョンの要素の1つである。リリースバージョンの番号と同じ整数であり、取り違えても型で止まらないため、別の型にしている。
//! ファイルから読んだ値を表すので、`from番号` は値の検査をせず、そのまま受け取る。
//! 参照: `.claude/規約/保存の形のバージョン.md`、`~/.claude/規約/保存するデータの形式の版.md`。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 開発バージョンの番号とは、最後にリリースバージョンを決めた後に、保存する型を変えた回数のことである。リリースバージョンを上げると0に戻る。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 開発バージョンの番号(u32);

impl M不変Data for 開発バージョンの番号 {}
impl MValueObject for 開発バージョンの番号 {}

impl 開発バージョンの番号 {
    /// @explain 番号から作る。形式の宣言では定数として、読み込みではファイルから読んだ値で作る。
    pub const fn from番号(番号: u32) -> Self {
        Self(番号)
    }

    /// @purpose 番号。ファイルへ書くときと、形式ごとの型へ振り分けるときに読む。
    pub const fn 番号(&self) -> u32 {
        self.0
    }
}

impl std::fmt::Display for 開発バージョンの番号 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
