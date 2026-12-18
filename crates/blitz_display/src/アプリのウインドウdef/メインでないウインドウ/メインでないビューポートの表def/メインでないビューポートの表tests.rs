//! @explain @see 描かれなかったビューポートは、OS のウインドウを開いていなければ、外した識別子として返らないことをテストする。
//! 参照: `_doc/設計/レンダラーとアプリのウインドウのAPI.md`「アプリのウインドウ」。

use super::メインでないビューポートの表;

fn 識別子(名前: &str) -> egui::ViewportId {
    egui::ViewportId::from_hash_of(名前)
}

// @explain 描く役が、メインのウインドウの画面が開いたビューポートとして呼ばれたときと同じ組で表へ入力を求める。
fn 描く役が呼ばれる(表: &mut メインでないビューポートの表, 本体: &egui::Context, 名前: &str, 設定: egui::ViewportBuilder) -> egui::RawInput {
    表.入れ子の実行の入力を作る(本体, egui::ViewportIdPair::from_self_and_parent(識別子(名前), egui::ViewportId::ROOT), 設定)
}

fn 作る要求の設定(表: &メインでないビューポートの表, 名前: &str) -> Option<egui::ViewportBuilder> {
    表.作る要求().into_iter().find(|(要求の識別子, _)| *要求の識別子 == 識別子(名前)).map(|(_, 設定)| 設定)
}

#[test]
fn 描かれなかったビューポートは表から外れるがウインドウを開いていなければ外した識別子として返らない() {
    let 本体 = egui::Context::default();
    let mut 表 = メインでないビューポートの表::default();
    表.画面の実行を始める();
    描く役が呼ばれる(&mut 表, &本体, "残るもの", egui::ViewportBuilder::default());
    描く役が呼ばれる(&mut 表, &本体, "外れるもの", egui::ViewportBuilder::default());
    表.画面の実行を始める();
    描く役が呼ばれる(&mut 表, &本体, "残るもの", egui::ViewportBuilder::default());
    assert_eq!(表.描かれなかったビューポートを外す(), Vec::new());
    assert!(作る要求の設定(&表, "残るもの").is_some());
    assert!(作る要求の設定(&表, "外れるもの").is_none());
    assert_eq!(表.作る要求().len(), 1);
}
