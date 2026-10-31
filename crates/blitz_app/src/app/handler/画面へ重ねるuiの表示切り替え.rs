//! F3キーによる開発用UIの表示切替(判断34)。触れるフィールドは`ゲームのウインドウ`だけであり、
//! winitイベントを読んで押下の立ち上がりだけを拾う。

use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

use crate::app::アプリ;

impl アプリ {
    /// F3キー押下(リピートでない立ち上がりのみ)で開発用UIをトグルする。
    pub(super) fn f3押下を確認する(&mut self, event: &WindowEvent) {
        let WindowEvent::KeyboardInput {
            event: KeyEvent {
                physical_key: PhysicalKey::Code(KeyCode::F3),
                state: ElementState::Pressed,
                repeat: false,
                ..
            },
            ..
        } = event
        else {
            return;
        };
        if let Some(ゲームのウインドウ) = self.段階.ゲームのウインドウmut() {
            ゲームのウインドウ.ゲームの画面を借りる().開発パネルの表示を切り替える();
        }
    }
}
