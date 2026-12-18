//! @explain ピッチの範囲を作れない理由: 下限と上限が有限の閉区間を作らないことを知らせる。

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ピッチの範囲の生成Error {
    /// @explain 下限が上限を超えたか、どちらかの端が非数である。
    #[error("ピッチの範囲は下限が上限以下であり、両端が非数でない必要がある")]
    空の範囲,
    #[error("ピッチの範囲の両端は有限である必要がある")]
    無限大の端,
}
