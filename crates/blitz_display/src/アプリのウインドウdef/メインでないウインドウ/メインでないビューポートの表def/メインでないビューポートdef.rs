//! @explain @purpose @external メインでないビューポート: egui のメインでないビューポート1つが持つ、egui から受けた設定を積み重ねたものと、OS のウインドウを作った後の開いたビューポート。
//! 設定を捨てずに積み重ねるのは、位置と大きさを最初の設定にだけ入れる部品(SengenEgui の `パネルを並べる`)があり、OS のウインドウを後の描画で作るときに位置と大きさを失わないためである。
//! OS のウインドウを作る前に届いた命令も、同じ理由で捨てずに預かり、作った直後に適用する。OS のウインドウはイベントループから呼ばれたときにしか作れず、egui が命令を出してから作るまでの間があるためである。

use winit::event::WindowEvent;
use winit::window::WindowId;

use super::{ビューポートが受けた出来事, 開いたビューポート};

/// @explain @purpose メインでないビューポートとは、積み重ねた設定と、OS のウインドウを作る前に届いた命令と、OS のウインドウを開いていればその開いたビューポートの組のことである。描画のたびに書き換えるため、設計解釈マーカーを付けない。
pub(super) struct メインでないビューポート {
    積み重ねた設定: egui::ViewportBuilder,
    開くまで預かる命令list: Vec<egui::ViewportCommand>, // OS のウインドウを作った後は空
    開いた: Option<開いたビューポート>,                 // OS のウインドウを作る前は無い
}

impl メインでないビューポート {
    pub(super) fn from設定(設定: egui::ViewportBuilder) -> Self {
        Self {
            積み重ねた設定: 設定,
            開くまで預かる命令list: Vec::new(),
            開いた: None,
        }
    }

    /// @explain 今回の設定を積み重ね、OS のウインドウを開いていれば、設定の変化が求めた命令を適用し、位置と大きさの情報を今のウインドウに合わせる。
    pub(super) fn 設定を積み重ねて情報を合わせる(&mut self, 本体: &egui::Context, 設定: egui::ViewportBuilder) {
        let (命令, _) = self.積み重ねた設定.patch(設定);
        if let Some(開いた) = self.開いた.as_mut() {
            開いた.命令を適用する(本体, 命令);
            開いた.情報を今のウインドウに合わせる(本体);
        }
    }

    /// @explain egui がこのビューポートへ求めた命令を、OS のウインドウを開いていれば適用し、まだ開いていなければ開くまで預かる。
    pub(super) fn 命令を受ける(&mut self, 本体: &egui::Context, 命令: Vec<egui::ViewportCommand>) {
        match self.開いた.as_mut() {
            Some(開いた) => 開いた.命令を適用する(本体, 命令),
            None => self.開くまで預かる命令list.extend(命令),
        }
    }

    /// @explain @external egui へ渡すこのビューポートの情報。OS のウインドウを作る前は位置と大きさを持たず、そのビューポートはタブのドラッグに加わらない。どのメインでないビューポートもメインのウインドウの画面が開くため、親はメインのウインドウである。
    pub(super) fn 情報(&self) -> egui::ViewportInfo {
        self.開いた.as_ref().map_or_else(
            || egui::ViewportInfo {
                parent: Some(egui::ViewportId::ROOT),
                ..Default::default()
            },
            |開いた| 開いた.情報().clone(),
        )
    }

    /// @explain OS のウインドウを作る前なら、作るときに使う積み重ねた設定。
    pub(super) fn 作る要求(&self) -> Option<egui::ViewportBuilder> {
        self.開いた.is_none().then(|| self.積み重ねた設定.clone())
    }

    /// @explain 作った OS のウインドウを開いたビューポートとして持ち、作る前に預かった命令を適用する。
    pub(super) fn ウインドウを開いた(&mut self, 本体: &egui::Context, mut 開いた: 開いたビューポート) {
        開いた.命令を適用する(本体, std::mem::take(&mut self.開くまで預かる命令list));
        self.開いた = Some(開いた);
    }

    pub(super) fn 開いた(&self) -> Option<&開いたビューポート> {
        self.開いた.as_ref()
    }

    pub(super) fn 開いたmut(&mut self) -> Option<&mut 開いたビューポート> {
        self.開いた.as_mut()
    }

    /// @explain @contract OS のウインドウを開いていて、そのウインドウの識別子が指定したものと一致するか。出来事が来たメインでないウインドウを見分ける規則であり、この1か所にある。
    pub(super) fn このウインドウを開いているか(&self, ウインドウの識別子: WindowId) -> bool {
        self.開いた.as_ref().is_some_and(|開いた| 開いた.ウインドウ().id() == ウインドウの識別子)
    }

    /// @explain @coupled OS の出来事を、このビューポートの開いた OS のウインドウの egui の入力へ渡すものなら書き留め、受けた出来事を返す。OS のウインドウを開いていなければ `None` を返す。出来事が来たウインドウは、呼び出し側が `このウインドウを開いているか` で見分けてある。
    pub(super) fn on出来事(&mut self, 識別子: egui::ViewportId, 出来事: &WindowEvent) -> Option<ビューポートが受けた出来事> {
        let 開いた = self.開いた.as_mut()?;
        let 受けた = ビューポートが受けた出来事::from出来事(識別子, 出来事, 開いた.修飾キー()).with文字を打っているか(開いた.文字を打っているか());
        let 再描画を求めたか = 受けた.このウインドウのuiへ渡すか() && 開いた.on出来事(出来事);
        Some(受けた.with再描画を求めたか(再描画を求めたか))
    }
}
