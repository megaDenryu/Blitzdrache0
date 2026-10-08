//! 修飾キーの状態: winit が修飾キーの変化の出来事で知らせた、Ctrl・Shift・Alt・Windows のキーを今それぞれ押しているかを持つ値。
//! キーの押し下げの出来事を1つずつ数えずに、OS が知らせる今の状態をそのまま持つ。Ctrl と Alt を押してから片方だけ放したとき、もう片方を押したままであることを取りこぼさないためである。

use blitz_design::{M不変データ, M値オブジェクト};
use winit::keyboard::ModifiersState;

/// 修飾キーの状態とは、Ctrl・Shift・Alt・Windows のキーを今それぞれ押しているかの組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub(crate) struct 修飾キーの状態 {
    押している: ModifiersState,
}

impl M不変データ for 修飾キーの状態 {}
impl M値オブジェクト for 修飾キーの状態 {}

impl 修飾キーの状態 {
    /// どの修飾キーも押していない状態。起動したときの値である。
    pub(crate) fn 押していない() -> Self {
        Self {
            押している: ModifiersState::empty(),
        }
    }

    /// winit が修飾キーの変化の出来事で知らせた状態から作る。
    pub(crate) fn winitの状態から作る(押している: ModifiersState) -> Self {
        Self { 押している }
    }

    /// Alt のキーを押しているか。Alt を押しながらのドラッグは、どのボタンも視点を動かす。
    pub(crate) fn altを押しているか(&self) -> bool {
        self.押している.alt_key()
    }

    /// 移動キーで視点を動かさない修飾キー(Ctrl・Alt・Windows)のどれかを押しているか。Ctrl+S の S や Ctrl+D の D で視点が動かないためである。Shift は速く動かすキーであるため含めない。
    pub(crate) fn 移動キーを止めるか(&self) -> bool {
        self.押している.control_key() || self.押している.alt_key() || self.押している.super_key()
    }
}

#[cfg(test)]
mod tests {
    use winit::keyboard::ModifiersState;

    use super::修飾キーの状態;

    #[test]
    fn ctrlとaltを押してから片方だけ放してももう片方で移動キーを止め続ける() {
        let 両方 = 修飾キーの状態::winitの状態から作る(ModifiersState::CONTROL | ModifiersState::ALT);
        assert!(両方.移動キーを止めるか());
        let altだけ = 修飾キーの状態::winitの状態から作る(ModifiersState::ALT);
        assert!(altだけ.移動キーを止めるか(), "Ctrl を放したら、押したままの Alt があるのに移動キーが効いた");
        assert!(altだけ.altを押しているか());
        assert!(!修飾キーの状態::winitの状態から作る(ModifiersState::SHIFT).移動キーを止めるか(), "Shift で移動キーが止まった");
        assert!(!修飾キーの状態::押していない().移動キーを止めるか());
    }
}
