//! 実行時アセット一式の公開完了を示す生成台帳のファイル名を、書き手と監視側で共有する契約。

pub struct 実行時アセットの公開完了印;

impl 実行時アセットの公開完了印 {
    pub const fn ファイル名() -> &'static str {
        "generation_ledger.txt"
    }

    // 接尾辞の正本は一時ファイル経由の書き込みのクレートが持ち、書き手が付けた接尾辞と監視側が読む接尾辞を1つに保つ。
    pub const fn 公開前の一時ファイル接尾辞() -> &'static str {
        blitz_atomic_file_write::一時ファイル経由の書き込み::公開前の一時ファイル接尾辞()
    }
}
