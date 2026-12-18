//! @explain 非同期読込からGPU使用完了後の解除までのチャンク状態。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum チャンク状態 {
    読込待ち,
    読込中,
    準備済み,
    GPU転送中,
    フレーム反映待ち,
    常駐,
    解除待ち,
}

impl チャンク状態 {
    /// @explain @purpose 状態から導く資源の持ち方のうち、CPU側のデータを持つか。ストリーミングの使用量のRAM側と、ほかの判断が同じ答えを読む。
    pub fn cpuデータを持つか(self) -> bool {
        matches!(self, チャンク状態::読込中 | チャンク状態::準備済み | チャンク状態::GPU転送中)
    }

    /// @explain @purpose GPU資源(描画束とVRAM)を持つか。転送が始まってから実破棄が報告されるまでである。使用量のVRAM側と、目録差し替え前の描画束の列挙が同じ答えを読む。
    pub fn gpu資源を持つか(self) -> bool {
        matches!(self, チャンク状態::GPU転送中 | チャンク状態::フレーム反映待ち | チャンク状態::常駐 | チャンク状態::解除待ち)
    }
}
