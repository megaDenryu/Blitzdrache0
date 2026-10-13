//! 受けたキーの種類: メインでないウインドウが受けた OS の出来事を、メインのウインドウの入力へ渡すかと、そのウインドウの入力欄へ渡すかを決めるために分けた種類。
//! 取り消しとやり直しのキーを分けるのは、入力欄で文字を打っている最中も、そのキーをファイルの取り消しとやり直しとしてメインのウインドウの近道の照合へ渡し、入力欄の中の取り消しにしないためである。
//! 参照: `_doc/設計/ネイティブ版エディターの使い方.md`「2.5 キーが効くとき」。

use blitz_design::{MValueObject, M不変Data};
use winit::event::WindowEvent;
use winit::keyboard::{Key, KeyCode, PhysicalKey};

/// 受けたキーの種類とは、修飾キーの変化か、取り消しかやり直しのキー(Ctrl+Z・Ctrl+Y・Ctrl+Shift+Z)の入力か、ほかのキーの入力か、キーでない出来事かの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 受けたキーの種類 {
    修飾キーの変化,
    取り消しかやり直しのキー,
    ほかのキーの入力,
    キーでない,
}

impl M不変Data for 受けたキーの種類 {}
impl MValueObject for 受けたキーの種類 {}

impl 受けたキーの種類 {
    /// OS の出来事と、その出来事を受けた時点の修飾キーから分ける。
    pub(super) fn from出来事(出来事: &WindowEvent, 修飾キー: egui::Modifiers) -> Self {
        match 出来事 {
            WindowEvent::ModifiersChanged(_) => Self::修飾キーの変化,
            WindowEvent::KeyboardInput { event, .. } => Self::from押したキー(&event.logical_key, &event.physical_key, 修飾キー),
            WindowEvent::Ime(_) => Self::ほかのキーの入力,
            _ => Self::キーでない,
        }
    }

    // メインのウインドウの egui_winit が egui のキーを作るのと同じ規則で読む。押したキーが出す文字が egui の知るキーならそれで読み、知らない(日本語の入力が文字を変換している・ラテン文字でない配列)ならキーボードの上の位置で読む。
    // Shift の有無は問わず、Ctrl+Shift+Z のやり直しも含める。どの組み合わせが操作になるかは、メインのウインドウの近道の照合が決める。
    fn from押したキー(押したキー: &Key, 位置: &PhysicalKey, 修飾キー: egui::Modifiers) -> Self {
        let 文字で読んだキー = match 押したキー {
            Key::Character(文字) => egui::Key::from_name(文字.as_str()),
            _ => None,
        };
        let 位置で読んだキー = match 位置 {
            PhysicalKey::Code(KeyCode::KeyZ) => Some(egui::Key::Z),
            PhysicalKey::Code(KeyCode::KeyY) => Some(egui::Key::Y),
            _ => None,
        };
        let 履歴のキーか = matches!(文字で読んだキー.or(位置で読んだキー), Some(egui::Key::Z | egui::Key::Y));
        if 履歴のキーか && 修飾キー.command && !修飾キー.alt {
            Self::取り消しかやり直しのキー
        } else {
            Self::ほかのキーの入力
        }
    }
}

#[cfg(test)]
#[path = "受けたキーの種類def/受けたキーの種類tests.rs"]
mod 受けたキーの種類tests;
