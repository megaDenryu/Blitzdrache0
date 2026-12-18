//! @explain @purpose @see 描くウインドウの作業領域。3Dの1フレームの描画がウインドウごとと視点ごとに作る、借用を持たない列を、確保した容量ごとにフレームをまたいで持ち続ける。
//!
//! 3Dの描画は、描くウインドウの予定・描くウインドウ・取得したウインドウの3つの段階の値を、列ごと次の工程へ移していく。工程はこの作業領域から空の列を受け取って値を積み、使い終えた列を中身を空にして書き戻す。
//! 列を渡すメソッドは`take〜`、空にして書き戻すメソッドは`set〜`、ウインドウごとの列を予備の山へ積むメソッドは`〜を予備へ積む`である。書き戻した列は容量を保つため、ウインドウと視点の数が変わらない限り、2フレーム目からはどの列もヒープを確保しない。
//! ウインドウが持つ視点ごとの列は、ウインドウの数だけ要るため、予備の列の山に積んでおき、ウインドウごとに1本ずつ渡す。
//! UIだけの描画が借りる列は、欄の`UIだけの描画の作業領域`が持ち、UIだけの描画の借りた値(`UIだけの描画のウインドウの側`)はその欄だけを借りる。3Dの描画の列を借りないことを型で示すためである。
//! 見送ったウインドウの視点ごとの列は書き戻す。フレームごと見送るか失敗して工程の途中から書き戻さなかった列は捨てられ、次のフレームが改めて確保する。フレームごとの見送りと失敗はまれであり、書き戻す経路を全部の分岐へ通すより手間が小さいためである。
//! 参照: `_doc/設計/映し方と描き方の実装の設計.md`「4.7 ゲームの視点がエディターだけの処理の計算コストを払わない形(性能の要求2)」

use super::super::一フレームの描画::描くウインドウdef::{取得したウインドウ, 描くウインドウ, 描くウインドウの予定, 描く視点};
use super::super::視点ごとの描画資源の表def::描き方ごとの確認済み位置;
use super::uiだけの描画の作業領域def::UIだけの描画の作業領域;

#[derive(Default)]
pub(in crate::renderer) struct 描くウインドウの作業領域 {
    描くウインドウの予定list: Vec<描くウインドウの予定>,
    描き方ごとの確認済み位置list: Vec<描き方ごとの確認済み位置>,            // 同じ視点の2回目をウインドウをまたいで見分けるための、そのフレームで確認した全視点の位置
    描き方ごとの確認済み位置listの予備: Vec<Vec<描き方ごとの確認済み位置>>, // 書き戻された予定が持っていた、空にした視点の位置の列
    描くウインドウlist: Vec<描くウインドウ>,
    描く視点listの予備: Vec<Vec<描く視点>>, // 書き戻された取得したウインドウが持っていた、空にした描く視点の列
    取得したウインドウlist: Vec<取得したウインドウ>,
    uiだけの描画の作業領域: UIだけの描画の作業領域, // UIだけの描画が受け取って書き戻す、メインでないウインドウの列と提示する画像の列
}

impl 描くウインドウの作業領域 {
    pub(in crate::renderer) fn take描くウインドウの予定list(&mut self) -> Vec<描くウインドウの予定> {
        std::mem::take(&mut self.描くウインドウの予定list)
    }

    /// @explain 1つのウインドウの視点の位置を積む空の列を、予備の山から1本渡す。
    pub(in crate::renderer) fn take描き方ごとの確認済み位置list(&mut self) -> Vec<描き方ごとの確認済み位置> {
        self.描き方ごとの確認済み位置listの予備.pop().unwrap_or_default()
    }

    /// @contract そのフレームで確認した視点の位置を空にする。予定を集め始めるときに1回呼ぶ。
    pub(in crate::renderer) fn 確認済みの視点の位置を空にする(&mut self) {
        self.描き方ごとの確認済み位置list.clear();
    }

    /// @explain 確認済みの視点の位置へ足す。そのフレームですでに確認した位置なら足さずに偽を返す。
    pub(in crate::renderer) fn 確認済みの視点の位置へ足せたか(&mut self, 位置: 描き方ごとの確認済み位置) -> bool {
        if self.描き方ごとの確認済み位置list.iter().any(|確認済み| 確認済み.to添字() == 位置.to添字()) {
            return false;
        }
        self.描き方ごとの確認済み位置list.push(位置);
        true
    }

    /// @explain 使い終えた予定の列を空にして書き戻す。予定が持っていた視点の位置の列は空にして予備へ積む。
    pub(in crate::renderer) fn set描くウインドウの予定list(&mut self, mut 描くウインドウの予定list: Vec<描くウインドウの予定>) {
        for 予定 in 描くウインドウの予定list.drain(..) {
            self.描き方ごとの確認済み位置listを予備へ積む(予定.視点の位置一覧);
        }
        self.描くウインドウの予定list = 描くウインドウの予定list;
    }

    /// @explain 使い終えた1つのウインドウの視点の位置の列を、空にして予備へ積む。
    pub(in crate::renderer) fn 描き方ごとの確認済み位置listを予備へ積む(&mut self, mut 描き方ごとの確認済み位置list: Vec<描き方ごとの確認済み位置>) {
        描き方ごとの確認済み位置list.clear();
        self.描き方ごとの確認済み位置listの予備.push(描き方ごとの確認済み位置list);
    }

    pub(in crate::renderer) fn take描くウインドウlist(&mut self) -> Vec<描くウインドウ> {
        std::mem::take(&mut self.描くウインドウlist)
    }

    /// @explain 1つのウインドウの描く視点を積む空の列を、予備の山から1本渡す。
    pub(in crate::renderer) fn take描く視点list(&mut self) -> Vec<描く視点> {
        self.描く視点listの予備.pop().unwrap_or_default()
    }

    /// @explain 中身を次の段階へ移し終えた描くウインドウの列を書き戻す。
    pub(in crate::renderer) fn set描くウインドウlist(&mut self, mut 描くウインドウlist: Vec<描くウインドウ>) {
        for ウインドウ in 描くウインドウlist.drain(..) {
            self.描く視点listを予備へ積む(ウインドウ.描く視点一覧);
        }
        self.描くウインドウlist = 描くウインドウlist;
    }

    pub(in crate::renderer) fn take取得したウインドウlist(&mut self) -> Vec<取得したウインドウ> {
        std::mem::take(&mut self.取得したウインドウlist)
    }

    /// @explain 使い終えた取得したウインドウの列を空にして書き戻す。ウインドウが持っていた描く視点の列は空にして予備へ積む。
    pub(in crate::renderer) fn set取得したウインドウlist(&mut self, mut 取得したウインドウlist: Vec<取得したウインドウ>) {
        for 取得 in 取得したウインドウlist.drain(..) {
            self.描く視点listを予備へ積む(取得.ウインドウ.描く視点一覧);
        }
        self.取得したウインドウlist = 取得したウインドウlist;
    }

    pub(in crate::renderer) fn uiだけの描画の作業領域mut(&mut self) -> &mut UIだけの描画の作業領域 {
        &mut self.uiだけの描画の作業領域
    }

    /// @explain 使い終えた1つのウインドウの描く視点の列を、空にして予備へ積む。
    pub(in crate::renderer) fn 描く視点listを予備へ積む(&mut self, mut 描く視点list: Vec<描く視点>) {
        描く視点list.clear();
        self.描く視点listの予備.push(描く視点list);
    }
}
