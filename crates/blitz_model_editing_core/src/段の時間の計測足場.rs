//! 段の時間の計測足場: 書き捨て。仮の計算の中の段ごとの時間を、example が測るあいだだけ足し合わせる。測った結果を報告へ写したら消す。
//! `始める` を呼んだスレッドだけで記録し、呼ばなければ `測る` は渡した計算を呼ぶだけで何も記録しない(普段の出力を変えない)。
//! 参照: `_codex/性能の続きの命令.md`。

use std::cell::RefCell;
use std::time::{Duration, Instant};

use crate::{操作の層の中身, 単独の操作, 属性の層};

/// 段の名前と、足し合わせた時間と、呼ばれた回数の組。
pub type 段の記録 = (&'static str, Duration, u32);

thread_local! {
    static 記録list: RefCell<Option<Vec<段の記録>>> = const { RefCell::new(None) };
}

/// このスレッドで記録を始める。前の記録は捨てる。
pub fn 始める() {
    記録list.with(|記録| *記録.borrow_mut() = Some(Vec::new()));
}

/// 記録を止めて、段を初めて測った順に返す。
pub fn 止めて取り出す() -> Vec<段の記録> {
    記録list.with(|記録| 記録.borrow_mut().take().unwrap_or_default())
}

/// 記録しているときだけ、計算の時間を段の名前へ足す。
pub fn 測る<値>(名前: &'static str, 計算: impl FnOnce() -> 値) -> 値 {
    if !記録list.with(|記録| 記録.borrow().is_some()) {
        return 計算();
    }
    let 始め = Instant::now();
    let 値 = 計算();
    let 時間 = 始め.elapsed();
    記録list.with(|記録| {
        if let Some(list) = 記録.borrow_mut().as_mut() {
            match list.iter_mut().find(|(段, _, _)| *段 == 名前) {
                Some(段の記録) => {
                    段の記録.1 += 時間;
                    段の記録.2 += 1;
                }
                None => list.push((名前, 時間, 1)),
            }
        }
    });
    値
}

pub(crate) fn 中身の段の名前(中身: &操作の層の中身) -> &'static str {
    match 中身 {
        操作の層の中身::手作業の箱(_) => "層 手作業の箱",
        操作の層の中身::単独の操作(単独の操作::鏡に映す(_)) => "層 鏡",
        操作の層の中身::単独の操作(単独の操作::面取りする { .. }) => "層 面取り",
        操作の層の中身::UVの層(_) => "層 UV",
        操作の層の中身::属性の層(属性の層::スキン(_)) => "層 スキン",
        操作の層の中身::属性の層(属性の層::シェイプキー(_)) => "層 シェイプキー",
    }
}
