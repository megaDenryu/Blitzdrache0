//! @explain panic の本文を所有する文字列へ写し、payload 自身の破棄の panic も DLL が残っている間に捕まえる。

use crate::dllの持ち主def::DLLの持ち主;
use crate::{dllの操作, ゲームのDLLの操作Error};
use std::any::Any;
use std::mem;
use std::sync::Arc;

pub(crate) fn try_本文へコピーして捨てる(中身: Box<dyn Any + Send>, 持ち主: &Arc<DLLの持ち主>) -> Result<String, ゲームのDLLの操作Error> {
    let 本文 = to本文の文字列(中身.as_ref());
    match dllの操作::try_値を捨てる(中身) {
        Ok(()) => Ok(本文),
        Err(後始末のpanic) => {
            let 後始末の本文 = to本文の文字列(後始末のpanic.as_ref());
            持ち主.外さずに残す(&後始末の本文);
            mem::forget(後始末のpanic);
            Err(ゲームのDLLの操作Error::後始末のpanic {
                本文: format!("{本文}; panic の中身の後始末: {後始末の本文}"),
            })
        }
    }
}

pub(crate) fn to本文の文字列(中身: &(dyn Any + Send)) -> String {
    if let Some(本文) = 中身.downcast_ref::<String>() {
        本文.clone()
    } else if let Some(本文) = 中身.downcast_ref::<&str>() {
        (*本文).to_owned()
    } else {
        "文字列以外の panic の中身".to_owned()
    }
}
