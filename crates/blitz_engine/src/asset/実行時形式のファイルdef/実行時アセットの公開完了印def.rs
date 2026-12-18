//! @contract @explain 実行時アセットの公開完了を示す生成台帳のファイル名を、書き手と監視側で共有する契約。

pub struct 実行時アセットの公開完了印;

impl 実行時アセットの公開完了印 {
    pub const fn ファイル名() -> &'static str {
        "generation_ledger.txt"
    }

    /// @coupled @explain 生成台帳の世界に1つ置くアセットの行の、先頭の欄の文字列。書く側(資産のコンパイラ)と読む側(動いている世界)が同じ1つを見る。
    pub const fn 世界に1つ置くアセットの欄() -> &'static str {
        "world_asset"
    }
}
