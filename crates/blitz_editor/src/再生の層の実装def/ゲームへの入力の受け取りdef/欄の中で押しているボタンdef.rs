//! 欄の中で押しているボタン: ゲームビューの欄の中で押し始めて、まだ放していないマウスのボタン。
use winit::event::MouseButton;

/// 欄の中で押しているボタンとは、ゲームビューの欄の中で押し始めて、まだ放していないマウスのボタンの並びのことである。1つでもあるあいだは、カーソルが欄の外へ出てもマウスをゲームへ渡す(ドラッグ)。出来事のたびに書き換えるため、設計解釈マーカーを付けない。
#[derive(Debug, Default)]
pub(super) struct 欄の中で押しているボタン(Vec<MouseButton>);

impl 欄の中で押しているボタン {
    /// ボタンを押し始めたことを書き留める。
    pub(super) fn 押した(&mut self, ボタン: MouseButton) {
        if !self.0.contains(&ボタン) {
            self.0.push(ボタン);
        }
    }

    /// ボタンを放したことを書き留め、そのボタンを欄の中で押し始めていたかを返す。
    pub(super) fn 放した(&mut self, ボタン: MouseButton) -> bool {
        let 前の数 = self.0.len();
        self.0.retain(|押しているボタン| *押しているボタン != ボタン);
        self.0.len() != 前の数
    }

    /// 欄の中で押し始めたボタンが1つでもあるか。
    pub(super) fn 押しているか(&self) -> bool {
        !self.0.is_empty()
    }

    /// 全部放したものとして書き留める。
    pub(super) fn 全部放す(&mut self) {
        self.0.clear();
    }
}
