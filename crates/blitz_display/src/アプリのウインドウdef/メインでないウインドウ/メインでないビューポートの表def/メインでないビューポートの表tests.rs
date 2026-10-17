//! メインでないビューポートの表が、OS のウインドウを作る前のビューポートについて、作る要求・積み重ねた設定・egui へ渡すビューポートの情報・外すビューポート・入れ子の実行の出力をどう扱うかを、GPU と OS のウインドウを使わずに確かめる。
//! 描く役の関数は表の `入れ子の実行の入力を作る` と `入れ子の実行の出力を受ける` を呼ぶだけであるため、試験はこの2つを直接呼んで描く役が呼ばれたことの代わりにする。
//! 参照: `_doc/設計/レンダラーとアプリのウインドウのAPI.md`「アプリのウインドウ」。

use super::メインでないビューポートの表;

fn 識別子(名前: &str) -> egui::ViewportId {
    egui::ViewportId::from_hash_of(名前)
}

// 描く役が、メインのウインドウの画面が開いたビューポートとして呼ばれたときと同じ組で表へ入力を求める。
fn 描く役が呼ばれる(表: &mut メインでないビューポートの表, 本体: &egui::Context, 名前: &str, 設定: egui::ViewportBuilder) -> egui::RawInput {
    表.入れ子の実行の入力を作る(本体, egui::ViewportIdPair::from_self_and_parent(識別子(名前), egui::ViewportId::ROOT), 設定)
}

fn 作る要求の設定(表: &メインでないビューポートの表, 名前: &str) -> Option<egui::ViewportBuilder> {
    表.作る要求().into_iter().find(|(要求の識別子, _)| *要求の識別子 == 識別子(名前)).map(|(_, 設定)| 設定)
}

#[test]
fn 位置を持つ設定の後に題名だけの設定が来ても作る要求は最初の位置を持つ() {
    let 本体 = egui::Context::default();
    let mut 表 = メインでないビューポートの表::default();
    描く役が呼ばれる(&mut 表, &本体, "出したパネル", egui::ViewportBuilder::default().with_position([120.0, 80.0]));
    描く役が呼ばれる(&mut 表, &本体, "出したパネル", egui::ViewportBuilder::default().with_title("出したパネル"));
    let Some(設定) = 作る要求の設定(&表, "出したパネル") else {
        panic!("初めて描く役が呼ばれたビューポートが作る要求になっていない");
    };
    assert_eq!(設定.position, Some(egui::pos2(120.0, 80.0)));
    assert_eq!(設定.title.as_deref(), Some("出したパネル"));
    assert_eq!(表.作る要求().len(), 1);
}

#[test]
fn 入力のビューポートの情報はメインと各ビューポートを持ち各ビューポートの親はメインである() {
    let 本体 = egui::Context::default();
    let mut 表 = メインでないビューポートの表::default();
    let メインの情報 = egui::ViewportInfo {
        title: Some("メインのウインドウ".to_owned()),
        ..Default::default()
    };
    表.メインの情報を受けて全部の情報を返す(メインの情報);
    描く役が呼ばれる(&mut 表, &本体, "一つ目", egui::ViewportBuilder::default());
    let 入力 = 描く役が呼ばれる(&mut 表, &本体, "二つ目", egui::ViewportBuilder::default());
    assert_eq!(入力.viewport_id, 識別子("二つ目"));
    assert_eq!(入力.viewports.len(), 3);
    assert_eq!(入力.viewports.get(&egui::ViewportId::ROOT).and_then(|情報| 情報.title.as_deref()), Some("メインのウインドウ"));
    for 名前 in ["一つ目", "二つ目"] {
        assert_eq!(入力.viewports.get(&識別子(名前)).and_then(|情報| 情報.parent), Some(egui::ViewportId::ROOT), "{名前}");
    }
}

#[test]
fn 描かれなかったビューポートは外れウインドウを開いていなければ外した識別子として返らない() {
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

#[test]
fn ウインドウの無いビューポートの出力はテクスチャの差分だけを残す() {
    let 本体 = egui::Context::default();
    let mut 表 = メインでないビューポートの表::default();
    表.画面の実行を始める();
    描く役が呼ばれる(&mut 表, &本体, "出したパネル", egui::ViewportBuilder::default());
    let 出力 = egui::FullOutput {
        textures_delta: egui::TexturesDelta {
            set: Vec::new(),
            free: vec![egui::TextureId::Managed(7)],
        },
        pixels_per_point: 1.5,
        ..Default::default()
    };
    表.入れ子の実行の出力を受ける(識別子("出したパネル"), 出力);
    assert!(表.描いた順の図形を引き取る().is_empty());
    let 差分: Vec<Vec<egui::TextureId>> = 表.テクスチャの差分を引き取る().into_iter().map(|差分| 差分.free).collect();
    assert_eq!(差分, vec![vec![egui::TextureId::Managed(7)]]);
}
