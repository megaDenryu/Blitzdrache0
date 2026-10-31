//! Library の読み込み、型を指定した公開名の検索、再試行しない破棄の unsafe を、この境界だけに置く。

use crate::dllに属する値def::DLLに属する値;
use crate::dllの持ち主def::DLLの持ち主;
use crate::照合済みのゲームdlldef::照合済みのゲームDLL;
use blitz_world_execution::ホストが使う名前::{ゲームのDLLの入口の公開名, ゲームのDLLの入口の関数};
use libloading::Library;
use std::any::Any;
use std::mem::{self, ManuallyDrop};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

pub(crate) fn try_readライブラリ(照合済み: &照合済みのゲームDLL) -> Result<Library, libloading::Error> {
    // 安全性: この値は動いているエディターの隣の同じビルドの DLL を照合し、書き換えと削除を防いだ手を保持する。DLL は初期化の処理を持たず、終了処理もゲームの値を残さない持ち主が制御する。
    unsafe { Library::new(照合済み.パス().外部の道具へ渡すパス()) }
}

pub(crate) fn try_find入口の関数(持ち主: Arc<DLLの持ち主>) -> Result<DLLに属する値<ゲームのDLLの入口の関数>, libloading::Error> {
    let 関数 = {
        let ライブラリ = 持ち主.ライブラリ();
        // 安全性: 照合済みの DLL は同じ共有の側の公開名と Rust の関数型で入口を定義する。呼ぶ側は Library の持ち主を保ち、得た関数を持ち主付きの値へ直ちに移す。
        let 公開名の値 = unsafe { ライブラリ.get::<ゲームのDLLの入口の関数>(ゲームのDLLの入口の公開名) }?;
        *公開名の値
    };
    Ok(DLLに属する値::new(関数, 持ち主))
}

pub(crate) fn try_値を捨てる<T>(値: T) -> Result<(), Box<dyn Any + Send>> {
    let mut 値 = Box::new(ManuallyDrop::new(値));
    let 結果 = catch_unwind(AssertUnwindSafe(|| {
        // 安全性: 値を所有権ごと受け取り、ここだけで1回捨てる。破棄後の ManuallyDrop<T> を動かさないよう独立した Box に置く。panic 時は外側の Box の手だけを漏らし、値の読み直しも破棄の再試行もしない。呼ぶ側が DLL の持ち主を保持する。
        unsafe { ManuallyDrop::drop(&mut *値) };
    }));
    if 結果.is_err() {
        mem::forget(値);
    }
    結果
}
