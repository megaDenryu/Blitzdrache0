use blitz_design::{MValueObject, M不変Data};
use winit::event::WindowEvent;

/// ビューポートが受けた出来事とは、OS の出来事を受けたビューポートの識別子と、egui がその出来事で再描画を求めたかと、そのウインドウの入力欄が直前の描画で文字を受け付けていたかの組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::表示の据え付けdef) struct ビューポートが受けた出来事 {
    識別子: egui::ViewportId,
    再描画を求めたか: bool,
    文字を打っているか: bool,
}

impl M不変Data for ビューポートが受けた出来事 {}
impl MValueObject for ビューポートが受けた出来事 {}

impl ビューポートが受けた出来事 {
    // 2つの真偽を取り違えないよう、識別子だけから作り、真偽は名前の付いたメソッドで1つずつ置き換える。
    pub(super) fn from識別子(識別子: egui::ViewportId) -> Self {
        Self {
            識別子,
            再描画を求めたか: false,
            文字を打っているか: false,
        }
    }

    pub(super) fn with再描画を求めたか(self, 再描画を求めたか: bool) -> Self {
        Self { 再描画を求めたか, ..self }
    }

    pub(super) fn with文字を打っているか(self, 文字を打っているか: bool) -> Self {
        Self { 文字を打っているか, ..self }
    }

    pub(in crate::表示の据え付けdef) fn 識別子(&self) -> egui::ViewportId {
        self.識別子
    }

    pub(in crate::表示の据え付けdef) fn 再描画を求めたか(&self) -> bool {
        self.再描画を求めたか
    }

    /// そのウインドウの入力欄が文字を受け付けているあいだに来たキーの入力か。この入力は、近道のキーとして読まない。
    pub(in crate::表示の据え付けdef) fn 入力欄が受けたか(&self, 出来事: &WindowEvent) -> bool {
        self.文字を打っているか && キーの入力か(出来事)
    }

    /// メインのウインドウの入力へも渡す出来事か。修飾キーの変化と、入力欄が受けていないキーの入力を渡し、近道のキーをどのウインドウからでも効かせる。
    pub(in crate::表示の据え付けdef) fn メインへも渡すか(&self, 出来事: &WindowEvent) -> bool {
        matches!(出来事, WindowEvent::ModifiersChanged(_)) || (キーの入力か(出来事) && !self.文字を打っているか)
    }
}

fn キーの入力か(出来事: &WindowEvent) -> bool {
    matches!(出来事, WindowEvent::KeyboardInput { .. } | WindowEvent::Ime(_))
}
