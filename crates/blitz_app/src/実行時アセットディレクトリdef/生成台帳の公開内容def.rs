//! @explain 公開完了印である生成台帳の内容を、時刻の分解能に依存せず比較する値として持つ。

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 生成台帳の公開内容(Vec<u8>);

impl 生成台帳の公開内容 {
    pub(super) fn try_ファイルから読む(生成台帳: &blitz_file::絶対ファイルパス) -> Result<Self, std::io::Error> {
        生成台帳.try_readバイト列().map(Self)
    }
}
