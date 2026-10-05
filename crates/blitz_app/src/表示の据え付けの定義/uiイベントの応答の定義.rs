use super::再描画の要求;

/// UIへ渡した1つのイベントについて、UIが消費したかと、UIが求めた再描画。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UIイベントの応答 {
    消費したか: bool,
    再描画の要求: 再描画の要求,
}

impl UIイベントの応答 {
    pub(super) fn eguiの応答から作る(応答: egui_winit::EventResponse) -> Self {
        let 再描画の要求 = if 応答.repaint { 再描画の要求::直ちに描画する } else { 再描画の要求::要求なし };
        Self {
            消費したか: 応答.consumed, 再描画の要求
        }
    }

    // UIへ渡さなかったイベントは、消費も再描画の要求もしない。
    pub(super) fn 渡さなかった() -> Self {
        Self {
            消費したか: false,
            再描画の要求: 再描画の要求::要求なし,
        }
    }

    /// UIがこのイベントを消費したかを返す。消費したイベントを、呼び出し側は自分の入力へ流さない。
    pub fn 消費したか(&self) -> bool {
        self.消費したか
    }

    /// UIがこのイベントを受けて求めた再描画を返す。
    pub fn 再描画の要求(&self) -> 再描画の要求 {
        self.再描画の要求
    }
}
