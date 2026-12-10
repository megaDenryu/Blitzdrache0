//! 即時のビューポートを描く役: egui がメインでないビューポートを開く指示を受けるたびに呼ぶ関数を登録する工程と、メインのウインドウの画面を1回実行するたびに表へ実行の開始を知らせる画面のラッパー。
//! 登録した関数は、メインでないビューポートの表から入力を作り、そのビューポートの中身を組む関数を egui の実行の中で呼び、出力を表へ返す(呼ばないと egui が止まる)。
//! 関数は表を弱い参照で持つ。アプリのウインドウを破棄した後も egui の登録は残るため、強い参照で持つと表とウインドウが解放されない。
//! 参照: `_doc/設計/レンダラーとアプリのウインドウのAPI.md`「アプリのウインドウ」。

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use super::super::{UIを描く画面, 画面の応答};
use super::メインでないビューポートの表def::メインでないビューポートの表;

/// メインでないビューポートを OS のウインドウとして開くよう egui を設定し、即時のビューポートを描く役の関数を登録する。
pub(super) fn 即時のビューポートを描く役を登録する(本体: &egui::Context, 表: &Rc<RefCell<メインでないビューポートの表>>, テクスチャの辺の上限: Option<usize>) {
    本体.set_embed_viewports(false);
    let 弱い参照 = Rc::downgrade(表);
    egui::Context::set_immediate_viewport_renderer(move |本体, ビューポート| render即時のビューポート(&弱い参照, 本体, ビューポート, テクスチャの辺の上限));
}

// 表から入力を作って中身を組む関数を実行し、出力を表へ返す。実行のあいだ表を借りないのは、中身を組む関数がさらにビューポートを開くと同じ表を借り直すためである。
fn render即時のビューポート(表: &Weak<RefCell<メインでないビューポートの表>>, 本体: &egui::Context, ビューポート: egui::ImmediateViewport<'_>, テクスチャの辺の上限: Option<usize>) {
    let egui::ImmediateViewport { ids, builder, mut viewport_ui_cb } = ビューポート;
    let Some(表) = 表.upgrade() else {
        let 入力 = egui::RawInput {
            viewport_id: ids.this,
            max_texture_side: テクスチャの辺の上限,
            ..Default::default()
        };
        let _ = 本体.run(入力, |本体| viewport_ui_cb(本体));
        return;
    };
    let mut 入力 = 表.borrow_mut().入れ子の実行の入力を作る(本体, ids, builder);
    入力.max_texture_side = テクスチャの辺の上限;
    let 出力 = 本体.run(入力, |本体| viewport_ui_cb(本体));
    表.borrow_mut().入れ子の実行の出力を受ける(ids.this, 出力);
}

/// 表へ実行の開始を知らせる画面とは、呼び出し側の画面と、メインでないビューポートの表の組であり、画面を実行するたびに表へ実行の開始を知らせてから画面を描く、アプリのウインドウの内側の画面のことである。
pub(in crate::アプリのウインドウdef) struct 表へ実行の開始を知らせる画面<'借用, 画面: ?Sized> {
    pub(in crate::アプリのウインドウdef) 画面: &'借用 mut 画面,
    pub(in crate::アプリのウインドウdef) 表: &'借用 RefCell<メインでないビューポートの表>,
}

impl<画面: UIを描く画面 + ?Sized> UIを描く画面 for 表へ実行の開始を知らせる画面<'_, 画面> {
    type 操作 = 画面::操作;

    fn on_eguiの実行前に入力を受けた(&mut self, 入力: &mut egui::RawInput) {
        self.画面.on_eguiの実行前に入力を受けた(入力);
    }

    fn render_ui(&mut self, コンテキスト: &egui::Context) -> 画面の応答<Self::操作> {
        self.表.borrow_mut().画面の実行を始める();
        self.画面.render_ui(コンテキスト)
    }
}
