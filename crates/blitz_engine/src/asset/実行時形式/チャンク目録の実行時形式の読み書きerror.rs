//! @explain チャンク目録の内容だけが返す復元失敗。

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum チャンク目録の実行時形式の読み書きError {
    #[error("座標のu64表現{0}が重複している")]
    座標重複(u64),
    #[error("一辺が正の有限値でなかった")]
    一辺の長さ不正,
    #[error("項目の中身の有無が0でも1でもない値{0}だった")]
    中身の有無の値不正(u8),
}
