//! 入口、入口の関数、世界実行のいずれも同じ順序で破棄し、それまで DLL の持ち主を離さない。

use crate::dllの持ち主def::DLLの持ち主;
use crate::{dllの操作, panicの後始末, ゲームのDLLの操作Error};
use std::mem;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

pub(crate) struct DLLに属する値<T> {
    値: Option<T>,
    持ち主: Arc<DLLの持ち主>,
}

impl<T> DLLに属する値<T> {
    pub(crate) fn from値と持ち主(値: T, 持ち主: Arc<DLLの持ち主>) -> Self {
        Self { 値: Some(値), 持ち主 }
    }

    pub(crate) fn 値(&self) -> &T {
        match &self.値 {
            Some(値) => 値,
            None => panic!("破棄済みの DLL の値を借用した"),
        }
    }

    pub(crate) fn 値mut(&mut self) -> &mut T {
        match &mut self.値 {
            Some(値) => 値,
            None => panic!("破棄済みの DLL の値を可変借用した"),
        }
    }

    pub(crate) fn 持ち主(&self) -> Arc<DLLの持ち主> {
        Arc::clone(&self.持ち主)
    }

    pub(crate) fn try_呼び出す<U>(&self, 呼び出し: impl FnOnce(&T) -> U) -> Result<U, ゲームのDLLの操作Error> {
        match catch_unwind(AssertUnwindSafe(|| 呼び出し(self.値()))) {
            Ok(値) => Ok(値),
            Err(中身) => Err(ゲームのDLLの操作Error::呼び出しのpanic {
                本文: panicの後始末::try_本文へコピーして捨てる(中身, &self.持ち主)?,
            }),
        }
    }

    pub(crate) fn try_外す(mut self) -> Result<(), ゲームのDLLの操作Error> {
        let 後始末 = self.try_値を捨てる();
        let 持ち主 = self.持ち主();
        drop(self);
        let 取り外し = 持ち主.try_外す();
        後始末?;
        取り外し
    }

    fn try_値を捨てる(&mut self) -> Result<(), ゲームのDLLの操作Error> {
        let Some(値) = self.値.take() else { return Ok(()) };
        match dllの操作::try_値を捨てる(値) {
            Ok(()) => Ok(()),
            Err(中身) => {
                self.持ち主.外さずに残す("ゲームの値の後始末が panic した");
                let 本文 = panicの後始末::to所有する本文(中身.as_ref());
                mem::forget(中身);
                Err(ゲームのDLLの操作Error::後始末のpanic { 本文 })
            }
        }
    }
}

impl<T> Drop for DLLに属する値<T> {
    fn drop(&mut self) {
        let _ = self.try_値を捨てる();
    }
}
