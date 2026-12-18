//! @explain シーンの描画対象(並び・識別子・形状の判別)の読み書きで返す失敗型。

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 描画対象の読み書きError {
    #[error("シーン内容に描画対象が存在しない")]
    描画対象なし,
    #[error("シーン内容で描画対象ID {0}が重複している")]
    描画対象ID重複(u64),
    #[error("未知の描画形状の判別値だった: {0}")]
    未知の描画形状(u8),
    #[error("地形LODメッシュ群に1段も含まれていない")]
    地形詳細段なし,
}
