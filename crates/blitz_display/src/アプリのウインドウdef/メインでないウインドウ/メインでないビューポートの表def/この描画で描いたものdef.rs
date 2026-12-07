//! この描画で描いたもの: メインのウインドウの画面の1回の実行のあいだに、即時のビューポートを描く役が描いたビューポートの順番と、OS のウインドウへ描いた図形と、入れ子の実行が出したテクスチャの差分を保持する型。
//! 描いた順と図形は画面の実行のたびに始め直し、egui が1回の描画で画面を複数回実行したとき最後の実行の分だけを残す。テクスチャの差分は、どの実行の分も egui が1度しか渡さないため、取り出すまで溜める。
//! テクスチャの差分は実行の論理画素あたりの物理画素数と組で残す。同じ倍率のグリフアトラスを共有し、異なる倍率のアトラスを上書きしないためである。

use crate::アプリのウインドウdef::ui描画::{UI実行のテクスチャ差分, 論理画素あたりの物理画素数};

/// 入れ子の描画の図形とは、即時のビューポートの1回の実行が描いた図形と、その実行の論理画素あたりの物理画素数の組のことである。
pub(in crate::アプリのウインドウdef) struct 入れ子の描画の図形 {
    pub(in crate::アプリのウインドウdef) 図形: Vec<egui::epaint::ClippedShape>,
    pub(in crate::アプリのウインドウdef) 論理画素あたりの物理画素数: 論理画素あたりの物理画素数,
}

/// この描画で描いたものとは、この描画で描く役が描いたビューポートの順と、OS のウインドウへ描いた図形と、溜めたテクスチャの差分の組のことである。描画のたびに書き換えるため、設計解釈マーカーを付けない。
#[derive(Default)]
pub(super) struct この描画で描いたもの {
    描いた順: Vec<egui::ViewportId>,
    図形map: egui::ViewportIdMap<入れ子の描画の図形>,
    テクスチャの差分list: Vec<UI実行のテクスチャ差分>,
}

impl この描画で描いたもの {
    pub(super) fn 画面の実行を始める(&mut self) {
        self.描いた順.clear();
        self.図形map.clear();
    }

    pub(super) fn 描いた(&mut self, 識別子: egui::ViewportId) {
        if !self.描いた順.contains(&識別子) {
            self.描いた順.push(識別子);
        }
    }

    pub(super) fn 描いたか(&self, 識別子: egui::ViewportId) -> bool {
        self.描いた順.contains(&識別子)
    }

    pub(super) fn テクスチャの差分を足す(&mut self, 差分: UI実行のテクスチャ差分) {
        self.テクスチャの差分list.push(差分);
    }

    pub(super) fn 図形を足す(&mut self, 識別子: egui::ViewportId, 図形: 入れ子の描画の図形) {
        self.図形map.insert(識別子, 図形);
    }

    pub(super) fn takeテクスチャの差分list(&mut self) -> Vec<UI実行のテクスチャ差分> {
        std::mem::take(&mut self.テクスチャの差分list)
    }

    // OS のウインドウへ描いたビューポートの図形を、描いた順に手元を空にして取り出す。
    pub(super) fn take描いた順の図形(&mut self) -> Vec<(egui::ViewportId, 入れ子の描画の図形)> {
        let mut 図形 = std::mem::take(&mut self.図形map);
        self.描いた順.iter().filter_map(|識別子| 図形.remove(識別子).map(|描いた| (*識別子, 描いた))).collect()
    }
}
