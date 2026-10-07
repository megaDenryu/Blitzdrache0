//! 移動キーの出来事への写し: シーンビューのイベントのうち W・A・S・D・Q・E と Ctrl・Alt・Windows のキーの押し下げと放したことと、ウィンドウがフォーカスを失ったことを、移動キーの出来事へ写すメソッド。
//! 呼ばれるのは出来事が届くたびであり、欄がキーを受け取っているかは読まない。押したことを書き留めるかは受け取った側(移動キーの押し下げ)が欄の状態で決める。
//! キーはキーボードの上の位置(物理キー)で読む。日本語の入力を有効にしたままでも、配列が違っても、同じ位置のキーで動かすためである。ブラウザ版は文字(`KeyboardEvent.key`)で読む。

use blitz_design::{M不変データ, M値オブジェクト};
use winit::event::ElementState;
use winit::keyboard::{KeyCode, PhysicalKey};

use super::シーンビューのイベント;
use crate::シーンビューの定義::{移動キー, 移動キーの出来事};

impl シーンビューのイベント<'_> {
    /// 移動キーか修飾キーを押したか放したなら、その出来事。フォーカスを失ったなら、全部を放した出来事。ほかの出来事とほかのキーは無い。
    pub(crate) fn 移動キーの出来事へ写す(&self) -> Option<移動キーの出来事> {
        match self {
            Self::キー(キー) => match (物理キーを読む(キー.physical_key)?, キー.state) {
                (移動か修飾キー::移動(押したキー), ElementState::Pressed) => Some(移動キーの出来事::押した(押したキー)),
                (移動か修飾キー::移動(押したキー), ElementState::Released) => Some(移動キーの出来事::放した(押したキー)),
                (移動か修飾キー::修飾キー, ElementState::Pressed) => Some(移動キーの出来事::修飾キーを押した),
                (移動か修飾キー::修飾キー, ElementState::Released) => Some(移動キーの出来事::修飾キーを放した),
            },
            Self::フォーカスを失った => Some(移動キーの出来事::すべて放した),
            Self::カーソルの移動(_) | Self::ボタンの押し下げ(_) | Self::ボタンを放した(_) | Self::ホイール(_) | Self::シフトキーの変化(_) | Self::寸法か倍率の変更 | Self::読まない出来事 => None,
        }
    }
}

// 移動か修飾キーとは、読んだ物理キーが移動キーか、Ctrl・Alt・Windows の修飾キーかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
enum 移動か修飾キー {
    移動(移動キー),
    修飾キー,
}

impl M不変データ for 移動か修飾キー {}
impl M値オブジェクト for 移動か修飾キー {}

// W で前、S で後ろ、D で右、A で左、E で上、Q で下(ブラウザ版の `キー移動割り当て.ts` と同じ割り当て)。左右どちらの Ctrl・Alt・Windows のキーも修飾キーとして読む。
fn 物理キーを読む(キー: PhysicalKey) -> Option<移動か修飾キー> {
    match キー {
        PhysicalKey::Code(KeyCode::KeyW) => Some(移動か修飾キー::移動(移動キー::前へ)),
        PhysicalKey::Code(KeyCode::KeyS) => Some(移動か修飾キー::移動(移動キー::後ろへ)),
        PhysicalKey::Code(KeyCode::KeyD) => Some(移動か修飾キー::移動(移動キー::右へ)),
        PhysicalKey::Code(KeyCode::KeyA) => Some(移動か修飾キー::移動(移動キー::左へ)),
        PhysicalKey::Code(KeyCode::KeyE) => Some(移動か修飾キー::移動(移動キー::上へ)),
        PhysicalKey::Code(KeyCode::KeyQ) => Some(移動か修飾キー::移動(移動キー::下へ)),
        PhysicalKey::Code(KeyCode::ControlLeft | KeyCode::ControlRight | KeyCode::AltLeft | KeyCode::AltRight | KeyCode::SuperLeft | KeyCode::SuperRight) => Some(移動か修飾キー::修飾キー),
        _ => None,
    }
}
