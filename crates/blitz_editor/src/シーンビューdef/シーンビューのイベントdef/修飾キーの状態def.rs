//! @explain @purpose @external @rejected 修飾キーの状態: winit が修飾キーの変化の出来事で知らせた、Ctrl・Shift・Alt・Windows のキーを今それぞれ押しているかを持つ値。
//! キーの押し下げの出来事を1つずつ数えずに、OS が知らせる今の状態をそのまま持つ。Ctrl と Alt を押してから片方だけ放したとき、もう片方を押したままであることを取りこぼさないためである。

use blitz_chunk_editing_view::シフトキーの状態;
use blitz_design::{MValueObject, M不変Data};
use winit::keyboard::ModifiersState;

/// @explain 修飾キーの状態とは、Ctrl・Shift・Alt・Windows のキーを今それぞれ押しているかの組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub(crate) struct 修飾キーの状態 {
    押している: ModifiersState,
}

impl M不変Data for 修飾キーの状態 {}
impl MValueObject for 修飾キーの状態 {}

impl 修飾キーの状態 {
    /// @explain どの修飾キーも押していない状態。起動したときの値である。
    pub(crate) fn empty() -> Self {
        Self { 押している: ModifiersState::empty() }
    }

    /// @explain winit が修飾キーの変化の出来事で知らせた状態から作る。
    pub(crate) fn fromウインドウの修飾キー(押している: ModifiersState) -> Self {
        Self { 押している }
    }

    /// @explain Alt のキーを押しているか。Alt を押しながらのドラッグは、どのボタンも視点を動かす。
    pub(crate) fn altを押しているか(&self) -> bool {
        self.押している.alt_key()
    }

    /// @purpose Shift のキーを押しているか。ブラシの道具が、盛ると削るのどちらで押し当てるかを決めるために読む。
    pub(crate) fn シフトキーの状態(&self) -> シフトキーの状態 {
        if self.押している.shift_key() {
            シフトキーの状態::押している
        } else {
            シフトキーの状態::押していない
        }
    }

    /// @explain @purpose 移動キーで視点を動かさない修飾キー(Ctrl・Alt・Windows)のどれかを押しているか。Ctrl+S の S や Ctrl+D の D で視点が動かないためである。Shift は速く動かすキーであるため含めない。
    pub(crate) fn 移動キーを止めるか(&self) -> bool {
        self.押している.control_key() || self.押している.alt_key() || self.押している.super_key()
    }
}
