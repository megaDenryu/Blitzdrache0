//! @explain 検査の成否: `cargo xtask conform` の1回の実行の結末。工程の時間の履歴の1行へ書く。違反を集め終えて0件なら違反なし、1件以上なら違反あり、違反を集める途中で検査を実行できなかったなら途中で失敗である。

#[derive(Clone, Copy)]
pub(super) enum 検査の成否 {
    違反なし,
    違反あり,
    途中で失敗,
}

impl 検査の成否 {
    pub(super) fn from違反の件数(件数: usize) -> Self {
        if 件数 == 0 { Self::違反なし } else { Self::違反あり }
    }

    /// @explain 履歴の1行へ書く文字列。
    pub(super) fn 文字列(self) -> &'static str {
        match self {
            Self::違反なし => "違反なし",
            Self::違反あり => "違反あり",
            Self::途中で失敗 => "途中で失敗",
        }
    }
}
