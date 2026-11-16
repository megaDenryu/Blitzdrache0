//! JSONの本文を読む前にバージョンの組を読み、新しいバージョンを内容の破損と取り違えずに断る。
use blitz_editor_core::保存の形のバージョン;

#[derive(serde::Deserialize)]
pub(crate) struct バージョン確認用の保存の形 {
    リリースバージョン: u32,
    開発バージョン: u32,
}

impl バージョン確認用の保存の形 {
    pub(crate) fn try_from内容(内容: &[u8]) -> serde_json::Result<Self> {
        serde_json::from_slice(内容)
    }

    pub(crate) fn バージョン(&self) -> 保存の形のバージョン {
        保存の形のバージョン::new(self.リリースバージョン, self.開発バージョン)
    }
}
