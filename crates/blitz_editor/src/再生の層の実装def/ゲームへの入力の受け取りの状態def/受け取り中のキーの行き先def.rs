//! 受け取り中のキーの行き先: ゲームへの入力を受け取っているあいだ、キーの出来事がゲームへ行くか、エディターが扱うか、再生を止める求めか、読み捨てるかの区別。
//! 受け取っているあいだ、キーは全部ゲームへ行く。ただし、エディターのショートカットキーのうち Ctrl+P だけは再生を止める求めにし、Alt+F4 は OS が閉じる要求にするためゲームへ渡さない(説明書「11.6 入力の振り分け」)。
use blitz_design::{MValueObject, M不変Data};
use winit::event::ElementState;
use winit::keyboard::{KeyCode, ModifiersState, PhysicalKey};

use super::振り分けるキーの出来事def::振り分けるキーの出来事;

/// 受け取り中のキーの行き先とは、受け取っているあいだのキーの出来事の行き先が、ゲームの入力層・エディター(egui)・再生を止める求め・読み捨てのどれかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 受け取り中のキーの行き先 {
    /// ゲームの入力層へ渡す。
    ゲームへ渡す,
    /// ゲームへ渡さず、エディターへ渡す(Alt+F4)。
    エディターへ渡す,
    /// 再生を止める求めにする(Ctrl+P の押し下げ)。
    再生を止める求めにする,
    /// どこへも渡さない(Ctrl+P の押し続けで来るキーの繰り返し)。
    読み捨てる,
}
impl M不変Data for 受け取り中のキーの行き先 {}
impl MValueObject for 受け取り中のキーの行き先 {}

impl 受け取り中のキーの行き先 {
    /// 押している修飾キーとキーの出来事から、行き先を決める。キーはキーボード上の物理位置で判定する。
    pub(super) fn from修飾キーとキー(修飾キー: ModifiersState, キー: &振り分けるキーの出来事) -> Self {
        match (キー.キー(), キー.状態()) {
            (PhysicalKey::Code(KeyCode::KeyP), ElementState::Pressed) if 修飾キー.control_key() => {
                if キー.繰り返しか() {
                    Self::読み捨てる
                } else {
                    Self::再生を止める求めにする
                }
            }
            (PhysicalKey::Code(KeyCode::F4), _) if 修飾キー.alt_key() => Self::エディターへ渡す,
            _ => Self::ゲームへ渡す,
        }
    }
}
