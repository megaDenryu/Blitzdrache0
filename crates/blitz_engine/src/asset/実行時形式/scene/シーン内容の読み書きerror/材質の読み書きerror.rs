//! @explain シーンの材質(種別・係数)の読み書きで返す失敗型。

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 材質の読み書きError {
    #[error("未知のマテリアル種別だった: {0}")]
    未知のマテリアル種別(u32),
    #[error("金属粗さPBRの係数が0以上1以下の範囲外だった")]
    マテリアル係数範囲外,
}
