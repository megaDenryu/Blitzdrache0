//! @explain @purpose @external 移動キーの出来事への写し: シーンビューのイベントのうち W・A・S・D・Q・E と矢印キーの押し下げと放したことと、シフトキーの変化と、ウインドウがフォーカスを失ったことを、移動キーの出来事へ写すメソッド。W・E はギズモの操作の種類を選ぶショートカットでもあり、移動キーとして効くのは右ボタンで見回しているあいだだけである(`シーンビューのカメラ`)。
//! 呼ばれるのは出来事が届くたびであり、キーの入力をシーンビューへ流すかは読まない。押したことを書き留めるかは受け取った側(移動キーの押し下げ)が決める。
//! キーはキーボードの上の位置(物理キー)で読む。日本語の入力を有効にしたままでも、配列が違っても、同じ位置のキーで動かすためである。ブラウザ版は文字(`KeyboardEvent.key`)で読む。

use winit::event::ElementState;
use winit::keyboard::{KeyCode, PhysicalKey};

use super::シーンビューのイベント;
use crate::シーンビューdef::{移動キー, 移動キーの出来事, 移動キーの場所};

impl シーンビューのイベント<'_> {
    /// @explain 移動キーを押したか放したなら、その出来事。シフトキーが変わったなら、その状態。フォーカスを失ったなら、全部を放した出来事。ほかの出来事とほかのキーは無い。
    pub(crate) fn to移動キーの出来事(&self) -> Option<移動キーの出来事> {
        match self {
            Self::キー(キー) => {
                let (押したキー, 場所) = 物理キーを読む(キー.physical_key)?;
                Some(match キー.state {
                    ElementState::Pressed => 移動キーの出来事::押した(押したキー, 場所),
                    ElementState::Released => 移動キーの出来事::放した(押したキー, 場所),
                })
            }
            Self::シフトキーの変化(状態) => Some(移動キーの出来事::シフトキーの変化(*状態)),
            Self::フォーカスを失った => Some(移動キーの出来事::すべて放した),
            Self::カーソルの移動(_) | Self::カーソルがウインドウを出た | Self::ボタンの押し下げ(_) | Self::ボタンを放した(_) | Self::ホイール(_) | Self::寸法か倍率の変更 | Self::読まない出来事 => {
                None
            }
        }
    }
}

// @explain @contract W で前、S で後ろ、D で右、A で左、E で上、Q で下(Unity と同じ割り当て)。矢印キーは W・A・S・D と同じ向きである。文字キーを押したことを書き留めるのは、右ボタンで見回しているあいだだけである(`シーンビューのカメラ::on移動キーの出来事`)。W・E は、見回していないあいだはギズモの操作の種類を選ぶショートカットであり、見回しているあいだだけ移動キーになる。
fn 物理キーを読む(キー: PhysicalKey) -> Option<(移動キー, 移動キーの場所)> {
    let 文字キー = |向き| Some((向き, 移動キーの場所::文字キー));
    let 矢印キー = |向き| Some((向き, 移動キーの場所::矢印キー));
    match キー {
        PhysicalKey::Code(KeyCode::KeyW) => 文字キー(移動キー::前へ),
        PhysicalKey::Code(KeyCode::KeyS) => 文字キー(移動キー::後ろへ),
        PhysicalKey::Code(KeyCode::KeyD) => 文字キー(移動キー::右へ),
        PhysicalKey::Code(KeyCode::KeyA) => 文字キー(移動キー::左へ),
        PhysicalKey::Code(KeyCode::KeyE) => 文字キー(移動キー::上へ),
        PhysicalKey::Code(KeyCode::KeyQ) => 文字キー(移動キー::下へ),
        PhysicalKey::Code(KeyCode::ArrowUp) => 矢印キー(移動キー::前へ),
        PhysicalKey::Code(KeyCode::ArrowDown) => 矢印キー(移動キー::後ろへ),
        PhysicalKey::Code(KeyCode::ArrowRight) => 矢印キー(移動キー::右へ),
        PhysicalKey::Code(KeyCode::ArrowLeft) => 矢印キー(移動キー::左へ),
        _ => None,
    }
}
