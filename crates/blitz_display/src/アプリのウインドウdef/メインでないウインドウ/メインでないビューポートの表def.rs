//! @explain @purpose @external @see メインでないビューポートの表: egui のビューポートのうちメインのウインドウでないものを識別子ごとに持ち、即時のビューポートを描く役の関数とアプリのウインドウの両方から触る表。
//!
//! 描く役の関数は egui の決まりで借りた値を持てず、OS のウインドウを作るにはイベントループの今の状態を借りる必要がある。そのため描く役は、まだ OS のウインドウが無いビューポートを見つけたら作る要求として設定を書き留め、中身を組む関数を呼んで結果を捨てる。アプリのウインドウは、次にイベントループから呼ばれたときに要求のあったウインドウを作る。
//! 表は、ビューポートごとの積み重ねた設定(egui の `ViewportBuilder::patch` で積む)と OS のウインドウの有無と、メインのウインドウの位置と大きさの情報と、この描画で描いたもの(`この描画で描いたもの`)を持つ。
//! 位置と大きさを最初の設定にだけ入れる部品(SengenEgui の `パネルを並べる`)があるため、設定は捨てずに積み重ねる。
//! 参照: `_doc/設計/レンダラーとアプリのウインドウのAPI.md`「アプリのウインドウ」、SengenEgui の `docs/他のリポジトリで使う.md`「eframe 以外の起動の部分」。

#[path = "メインでないビューポートの表def/この描画で描いたものdef.rs"]
mod この描画で描いたものdef;
#[path = "メインでないビューポートの表def/ビューポートが受けた出来事def.rs"]
mod ビューポートが受けた出来事def;
#[path = "メインでないビューポートの表def/メインでないビューポートdef.rs"]
mod メインでないビューポートdef;
#[cfg(test)]
#[path = "メインでないビューポートの表def/メインでないビューポートの表tests.rs"]
mod メインでないビューポートの表tests;
#[path = "メインでないビューポートの表def/開いたビューポートdef.rs"]
mod 開いたビューポートdef;

use super::super::ui描画::UI実行のテクスチャ差分;
use blitz_render::ウインドウ寸法;
use winit::event::WindowEvent;
use winit::window::WindowId;
use この描画で描いたものdef::この描画で描いたもの;
use メインでないビューポートdef::メインでないビューポート;

pub(in crate::アプリのウインドウdef) use この描画で描いたものdef::入れ子の描画の図形;
pub(crate) use ビューポートが受けた出来事def::ビューポートが受けた出来事;
#[cfg(test)]
pub(crate) use ビューポートが受けた出来事def::受けたキーの種類;
pub(super) use 開いたビューポートdef::開いたビューポート;

/// @explain @purpose メインでないビューポートの表とは、識別子ごとのメインでないビューポートと、メインのウインドウの位置と大きさの情報と、この描画で描いたものと、OS の題名の後ろに付ける文字列の組のことである。描画のたびに書き換えるため、設計解釈マーカーを付けない。
#[derive(Default)]
pub(in crate::アプリのウインドウdef) struct メインでないビューポートの表 {
    ビューポート: egui::ViewportIdMap<メインでないビューポート>,
    メインのビューポート情報: egui::ViewportInfo,
    描いたもの: この描画で描いたもの,
    題名の末尾に付ける文字列: String, // 呼び出し側が決める。egui から受けた題名の後ろへ付けて OS のウインドウへ適用する。決めなければ空
}

impl メインでないビューポートの表 {
    /// @explain メインでないウインドウの OS の題名の、egui から受けた題名の後ろに付ける文字列を決める。決めた後に受ける設定から付き、OS のウインドウを作るときと、題名が替わったときに当たる。
    pub(in crate::アプリのウインドウdef) fn set題名の末尾に付ける文字列(&mut self, 題名の末尾に付ける文字列: String) {
        self.題名の末尾に付ける文字列 = 題名の末尾に付ける文字列;
    }

    // @explain @contract egui から受けた題名の末尾に、決めた文字列を付ける。毎回同じ文字列を付けるため、積み重ねた設定と比べて題名が違うのは、egui の題名が替わったときだけである。題名を持たない設定は、そのまま使う。
    fn 設定の題名へ末尾の文字列を付ける(&self, mut 設定: egui::ViewportBuilder) -> egui::ViewportBuilder {
        if let Some(題名) = 設定.title.as_mut() {
            題名.push_str(&self.題名の末尾に付ける文字列);
        }
        設定
    }

    /// @explain メインのウインドウの画面を1回実行するたびに、その始めに呼ぶ。
    pub(in crate::アプリのウインドウdef) fn 画面の実行を始める(&mut self) {
        self.描いたもの.画面の実行を始める();
    }

    pub(in crate::アプリのウインドウdef) fn メインのビューポート情報を更新して全ビューポート情報を返す(
        &mut self, メインのビューポート情報: egui::ViewportInfo
    ) -> egui::ViewportIdMap<egui::ViewportInfo> {
        self.メインのビューポート情報 = メインのビューポート情報;
        self.全部の情報()
    }

    fn 全部の情報(&self) -> egui::ViewportIdMap<egui::ViewportInfo> {
        let mut 全部: egui::ViewportIdMap<egui::ViewportInfo> = self.ビューポート.iter().map(|(識別子, ビューポート)| (*識別子, ビューポート.情報())).collect();
        全部.insert(egui::ViewportId::ROOT, self.メインのビューポート情報.clone());
        全部
    }

    /// @explain 描く役が呼び出されたビューポートの設定を積み重ね、描いたものへ足し、その実行の入力を返す。OS のウインドウが無ければ、作る要求として設定を残し、位置と大きさを持たない入力を返す。
    pub(super) fn 入れ子の実行の入力を作る(&mut self, 本体: &egui::Context, 識別子: egui::ViewportIdPair, 設定: egui::ViewportBuilder) -> egui::RawInput {
        self.描いたもの.描いた(識別子.this);
        let 設定 = self.設定の題名へ末尾の文字列を付ける(設定);
        match self.ビューポート.get_mut(&識別子.this) {
            Some(ビューポート) => ビューポート.設定を積み重ねて情報を合わせる(本体, 設定),
            None => {
                self.ビューポート.insert(識別子.this, メインでないビューポート::from設定(設定));
            }
        }
        let 全部 = self.全部の情報();
        let mut 入力 = self.ビューポート.get_mut(&識別子.this).and_then(メインでないビューポート::開いたmut).map(開いたビューポート::take_eguiの入力).unwrap_or_default();
        入力.viewport_id = 識別子.this;
        入力.viewports = 全部;
        入力
    }

    /// @explain 入れ子の実行の出力を受ける。テクスチャの差分は OS のウインドウの有無に関わらず順に残し、OS への出力と図形は OS のウインドウを開いたビューポートの分だけ使う。
    pub(super) fn 入れ子の実行の出力を受ける(&mut self, 識別子: egui::ViewportId, 出力: egui::FullOutput) {
        let テクスチャの差分 = UI実行のテクスチャ差分::from_eguiのテクスチャ差分と実行時の論理画素あたりの物理画素数(出力.textures_delta, 出力.pixels_per_point);
        let 倍率 = テクスチャの差分.倍率();
        self.描いたもの.テクスチャの差分を足す(テクスチャの差分);
        let Some(開いた) = self.ビューポート.get_mut(&識別子).and_then(メインでないビューポート::開いたmut) else {
            return;
        };
        開いた.osへの出力を反映する(出力.platform_output);
        self.描いたもの.図形を足す(
            識別子,
            入れ子の描画の図形 {
                図形: 出力.shapes,
                論理画素あたりの物理画素数: 倍率,
            },
        );
    }

    /// @explain @contract 入れ子の実行が出したテクスチャの差分を、出した順に手元を空にして取り出す。メインのウインドウの実行の差分より先にレンダラーへ適用する。
    pub(in crate::アプリのウインドウdef) fn takeテクスチャの差分list(&mut self) -> Vec<UI実行のテクスチャ差分> {
        self.描いたもの.takeテクスチャの差分list()
    }

    /// @explain この描画で OS のウインドウへ描いたビューポートの図形を、描く役が描いた順に、そのウインドウの今の物理寸法と合わせて手元を空にして取り出す。
    pub(super) fn take描いた順の図形(&mut self) -> Vec<(egui::ViewportId, 入れ子の描画の図形, ウインドウ寸法)> {
        let ビューポート = &self.ビューポート;
        let 寸法 = |識別子: &egui::ViewportId| ビューポート.get(識別子)?.開いた().map(開いたビューポート::物理寸法);
        self.描いたもの.take描いた順の図形().into_iter().filter_map(|(識別子, 図形)| Some((識別子, 図形, 寸法(&識別子)?))).collect()
    }

    /// @explain @purpose @external この描画の最後の画面の実行で描く役が呼ばなかったビューポートを外し、外したもののうち OS のウインドウを開いていたものの識別子を返す。egui は、使われなくなったビューポートを描く役へ渡さないためである。
    pub(super) fn 描かれなかったビューポートを外す(&mut self) -> Vec<egui::ViewportId> {
        let 外す: Vec<egui::ViewportId> = self.ビューポート.keys().copied().filter(|識別子| !self.描いたもの.描いたか(*識別子)).collect();
        外す.into_iter().filter(|識別子| self.ビューポート.remove(識別子).is_some_and(|外した| 外した.開いた().is_some())).collect()
    }

    pub(super) fn iter開いたビューポート(&self) -> impl Iterator<Item = (egui::ViewportId, &開いたビューポート)> {
        self.ビューポート.iter().filter_map(|(識別子, ビューポート)| Some((*識別子, ビューポート.開いた()?)))
    }

    pub(super) fn 作る要求(&self) -> Vec<(egui::ViewportId, egui::ViewportBuilder)> {
        self.ビューポート.iter().filter_map(|(識別子, ビューポート)| ビューポート.作る要求().map(|設定| (*識別子, 設定))).collect()
    }

    /// @explain 作った OS のウインドウを、そのビューポートの開いたビューポートとして持ち、作る前に預かった命令を適用する。要求が消えていれば何もしない。
    pub(super) fn ウインドウを開いた(&mut self, 本体: &egui::Context, 識別子: egui::ViewportId, 開いた: 開いたビューポート) {
        if let Some(ビューポート) = self.ビューポート.get_mut(&識別子) {
            ビューポート.ウインドウを開いた(本体, 開いた);
        }
    }

    /// @explain @purpose @external メインのウインドウの実行が出した、メインでないビューポートごとの命令を、それぞれのビューポートへ渡す。egui は入れ子の実行の命令もメインのウインドウの実行の出力にまとめて出すためである。表に無いビューポートの命令は、適用する OS のウインドウが無いため捨てる。
    pub(in crate::アプリのウインドウdef) fn 命令を渡す(&mut self, 本体: &egui::Context, 命令: egui::ViewportIdMap<Vec<egui::ViewportCommand>>) {
        for (識別子, 命令) in 命令 {
            if let Some(ビューポート) = self.ビューポート.get_mut(&識別子) {
                ビューポート.命令を受ける(本体, 命令);
            }
        }
    }

    /// @explain OS のウインドウを開いているメインでないビューポートを、egui の入力へ何も渡さずに探す。表に無いウインドウなら `None` を返す。
    pub(super) fn findウインドウのビューポート(&self, ウインドウの識別子: WindowId) -> Option<egui::ViewportId> {
        self.ビューポート.iter().find(|(_, ビューポート)| ビューポート.このウインドウを開いているか(ウインドウの識別子)).map(|(識別子, _)| *識別子)
    }

    /// @explain OS の出来事を、そのウインドウの egui の入力へ渡すものならビューポートへ書き留め、受けた出来事を返す。表に無いか OS のウインドウを開いていないビューポートなら `None` を返す。
    pub(super) fn on出来事(&mut self, ビューポートの識別子: egui::ViewportId, 出来事: &WindowEvent) -> Option<ビューポートが受けた出来事> {
        self.ビューポート.get_mut(&ビューポートの識別子)?.on出来事(ビューポートの識別子, 出来事)
    }
}
