//! 登録した順の編集の道具List: エディターが登録した順に並べた、種類で分けた編集の道具の一覧。道具を識別子か位置で探すメソッドを、この型の1か所に置く。
//! 選んでいるものの持ち主は、パネルが答える選んでいる道具の識別子であり、その識別子から道具を探す処理も、この型の `find識別子の道具` と `find識別子の道具mut` を通る(`find選んでいるものを持つ世界の道具`・`find選んでいるものを持つ世界の道具mut`)。
//! 道具一覧の持ち主はこの型であり、編集の道具Listは、この型と、押し下げを受けた道具の位置の組として、出来事と操作の受け渡しだけを行う。押し下げを受けた道具を読まない問い(名乗りの一覧・選んでいるものを持つ道具を探す)は、登録した道具Listがこの型を直接呼ぶ。
//! 入力の出来事のたびに道具を書き換えるため、設計解釈マーカーを付けない。

use blitz_chunk_editing_view::チャンク編集のパネル;
use blitz_editor_view::{道具の名乗りList, 道具の識別子};

use super::super::super::世界を編集する道具def::世界を編集する道具;
use super::super::super::種類で分けた編集の道具def::種類で分けた編集の道具;

/// 登録した順の編集の道具Listとは、エディターが登録した順に並べた、種類で分けた編集の道具の一覧のことである。
pub(in super::super) struct 登録した順の編集の道具List {
    道具list: Vec<種類で分けた編集の道具>,
}

impl 登録した順の編集の道具List {
    pub(super) fn new(道具list: Vec<種類で分けた編集の道具>) -> Self {
        Self { 道具list }
    }

    /// 登録した順の道具の名乗り一覧を返す。同じ識別子の道具を2つ登録しているか、1つも登録していないのは、登録を書いたコードの誤りであるためパニックで止める。
    pub(in super::super) fn 登録した順の名乗り(&self) -> 道具の名乗りList {
        道具の名乗りList::try_from名乗りlist(self.道具list.iter().map(|道具| 道具.as編集の道具().名乗り()).collect()).unwrap_or_else(|エラー| panic!("編集の道具の登録の並びが誤っている: {エラー}"))
    }

    /// 識別子の道具の一覧の中での位置を返す。一覧に無ければ None を返す。
    pub(super) fn find識別子の位置(&self, 識別子: 道具の識別子) -> Option<usize> {
        self.道具list.iter().position(|道具| 道具.as編集の道具().名乗り().識別子() == 識別子)
    }

    /// 識別子に一致する道具を返す。一覧に無ければ None を返す。
    pub(super) fn find識別子の道具(&self, 識別子: 道具の識別子) -> Option<&種類で分けた編集の道具> {
        self.道具list.iter().find(|道具| 道具.as編集の道具().名乗り().識別子() == 識別子)
    }

    /// 識別子に一致する道具を可変参照で返す。一覧に無ければ None を返す。
    pub(super) fn find識別子の道具mut(&mut self, 識別子: 道具の識別子) -> Option<&mut 種類で分けた編集の道具> {
        self.道具list.iter_mut().find(|道具| 道具.as編集の道具().名乗り().識別子() == 識別子)
    }

    /// パネルが選んでいるものを持つと答えた道具のうち、世界を編集する道具を返す。何も選んでいないか、一覧に無いか、モデルを編集する道具なら None を返す。
    pub(in super::super) fn find選んでいるものを持つ世界の道具(&self, パネル: &チャンク編集のパネル) -> Option<&dyn 世界を編集する道具> {
        self.find識別子の道具(パネル.選択対象パネル().選んでいる道具()?)?.世界の道具()
    }

    /// パネルが選んでいるものを持つと答えた道具のうち、世界を編集する道具を可変参照で返す。
    pub(in super::super) fn find選んでいるものを持つ世界の道具mut(&mut self, パネル: &チャンク編集のパネル) -> Option<&mut (dyn 世界を編集する道具 + 'static)> {
        self.find識別子の道具mut(パネル.選択対象パネル().選んでいる道具()?)?.世界の道具mut()
    }

    /// 指定位置の道具を返す。一覧の範囲外なら None を返す。
    pub(super) fn 指定位置の道具(&self, 位置: usize) -> Option<&種類で分けた編集の道具> {
        self.道具list.get(位置)
    }

    /// 指定位置の道具を可変参照で返す。一覧の範囲外なら None を返す。
    pub(super) fn 指定位置の道具mut(&mut self, 位置: usize) -> Option<&mut 種類で分けた編集の道具> {
        self.道具list.get_mut(位置)
    }

    /// 登録した順の道具を、書き換え可能な参照で順に取り出す。
    pub(super) fn iter道具mut(&mut self) -> impl Iterator<Item = &mut 種類で分けた編集の道具> {
        self.道具list.iter_mut()
    }
}
