//! 描き手の呼ばれ方の記録: 升ごとに、描き手が呼ばれた部品の種類を、描いたときに記録して持つ共有の値。
//! 描き手は描くとき(`部品の描き手::地と輪郭を描く`)に、今のフレームの記録へ書く。画面を組むときは、前のフレームの記録を読む。木を組むのは描く前であり、今のフレームの記録がまだ無いためである。
//! 描き手は `Send + Sync` を求められるため、記録は `Arc<Mutex<…>>` で描き手と共有する。

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::前のフレームの記録def::前のフレームの記録;
use super::記録した種類def::記録した種類;
use crate::見本の行::升の鍵;

type 升ごとの記録 = BTreeMap<升の鍵, BTreeSet<記録した種類>>;

#[derive(Default)]
struct 記録の表 {
    今: 升ごとの記録,
    前: Option<升ごとの記録>,
}

/// 描き手の呼ばれ方の記録とは、升ごとの、描き手が呼ばれた部品の種類を、今のフレームと前のフレームの2つ持つ共有の値のことである。複製は同じ記録を指す。
#[derive(Clone, Default)]
pub(crate) struct 描き手の呼ばれ方の記録 {
    表: Arc<Mutex<記録の表>>,
}

impl 描き手の呼ばれ方の記録 {
    /// 升の描き手が呼ばれたことを、今のフレームの記録へ書く。
    pub(crate) fn 記録する(&self, 鍵: 升の鍵, 種類: 記録した種類) {
        self.表を借りる().今.entry(鍵).or_default().insert(種類);
    }

    /// 1フレームを描く前に呼ぶ。今のフレームの記録を前のフレームの記録へ進め、今のフレームの記録を空にする。前のフレームの記録が、その前の記録から変わったかを返す。
    /// 変わったなら、画面の注記が今の記録と食い違うため、もう1回描いて注記を揃える。
    pub(crate) fn 進める(&self) -> bool {
        let mut 表 = self.表を借りる();
        let 描いた記録 = std::mem::take(&mut 表.今);
        let 変わったか = 表.前.as_ref() != Some(&描いた記録);
        表.前 = Some(描いた記録);
        変わったか
    }

    /// 升の前のフレームの記録を読む。
    pub(crate) fn 前のフレームの記録を読む(&self, 鍵: 升の鍵) -> 前のフレームの記録 {
        let 表 = self.表を借りる();
        let Some(前) = &表.前 else {
            return 前のフレームの記録::まだ描いていない;
        };
        match 前.get(&鍵) {
            Some(種類set) => 前のフレームの記録::描き手を呼んだ(種類set.iter().copied().collect()),
            None => 前のフレームの記録::描き手を呼ばなかった,
        }
    }

    // 記録を書く側が途中でpanicして記録を壊すことは無い(書くのは挿入1回だけ)ため、毒された錠は中身をそのまま使う。
    fn 表を借りる(&self) -> MutexGuard<'_, 記録の表> {
        self.表.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
