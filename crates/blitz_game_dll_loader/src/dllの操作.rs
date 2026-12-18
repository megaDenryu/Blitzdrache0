//! @explain Libraryの読み込みと型を指定した公開名の読み取りのunsafeを、この境界だけに置く。

use crate::dllに属する値def::DLLに属する値;
use crate::dllの持ち主def::DLLの持ち主;
use crate::照合済みのゲームdll::照合済みのゲームDLL;
use blitz_world_execution::ホストが使う名前::{ゲームのDLLの入口の公開名, ゲームのDLLの入口の関数};
use libloading::Library;
use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

pub(crate) fn try_readライブラリ(照合済み: &照合済みのゲームDLL) -> Result<Library, libloading::Error> {
    // @safety 安全性: この値は動いているエディターの隣の同じビルドの DLL を照合し、書き換えと削除を防いだ手を保持する。DLL は初期化の処理を持たず、終了処理もゲームの値を残さない持ち主が制御する。
    unsafe { Library::new(照合済み.パス().外部の道具へ渡すパス()) }
}

pub(crate) fn try_read入口の関数(持ち主: Arc<DLLの持ち主>) -> Result<DLLに属する値<ゲームのDLLの入口の関数>, libloading::Error> {
    let 関数 = {
        let ライブラリ = 持ち主.ライブラリ();
        // @safety 安全性: 照合済みの DLL は同じ共有の側の公開名と Rust の関数型で入口を定義する。呼ぶ側は Library の持ち主を保ち、得た関数を持ち主付きの値へ直ちに移す。
        let 公開名の値 = unsafe { ライブラリ.get::<ゲームのDLLの入口の関数>(ゲームのDLLの入口の公開名) }?;
        *公開名の値
    };
    Ok(DLLに属する値::from値と持ち主(関数, 持ち主))
}

pub(crate) fn try_値を捨てる<T>(値: T) -> Result<(), Box<dyn Any + Send>> {
    // @contract 所有権をクロージャへ移すため、panicの後に値を捨て直す経路を持たない。呼ぶ側はDLLを保ち、返したpanicの中身を漏らす。
    catch_unwind(AssertUnwindSafe(move || drop(値)))
}
