//! @explain @contract 入口、入口の関数、世界実行のいずれも同じ順序で破棄し、それまで DLL の持ち主を離さない。
//! 値の呼び出しの panic は、本文をエディター側の String へ写して中身を DLL が残るうちに捨ててから、ゲームのpanicの本文として外へ出す。

use crate::dllの持ち主def::DLLの持ち主;
use crate::{dllの操作, panicの後始末, ゲームのDLLの操作Error, ゲームのpanicの本文};
use std::any::Any;
use std::mem;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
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

    /// @explain 値を呼び、panic したら本文を String へ写して中身を DLL が残るうちに捨て、ゲームのpanicの本文だけを投げ直す。
    pub(crate) fn 呼び出す<U>(&self, 呼び出し: impl FnOnce(&T) -> U) -> U {
        match catch_unwind(AssertUnwindSafe(|| 呼び出し(self.値()))) {
            Ok(値) => 値,
            Err(中身) => self.panicの本文を投げ直す(中身),
        }
    }

    /// @explain 値を可変で呼び、panic したら `呼び出す` と同じくゲームのpanicの本文だけを投げ直す。
    pub(crate) fn 呼び出すmut<U>(&mut self, 呼び出し: impl FnOnce(&mut T) -> U) -> U {
        match catch_unwind(AssertUnwindSafe(|| 呼び出し(self.値mut()))) {
            Ok(値) => 値,
            Err(中身) => self.panicの本文を投げ直す(中身),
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

    // @explain 中身を捨てる処理が panic したときは、本文の後始末が DLL を外せない状態にし、その誤りの文言を本文として投げる。
    fn panicの本文を投げ直す(&self, 中身: Box<dyn Any + Send>) -> ! {
        let 本文 = panicの後始末::try_本文へコピーして捨てる(中身, &self.持ち主).unwrap_or_else(|後始末のエラー| 後始末のエラー.to_string());
        resume_unwind(Box::new(ゲームのpanicの本文::from文字列(本文)))
    }

    fn try_値を捨てる(&mut self) -> Result<(), ゲームのDLLの操作Error> {
        let Some(値) = self.値.take() else { return Ok(()) };
        match dllの操作::try_値を捨てる(値) {
            Ok(()) => Ok(()),
            Err(中身) => {
                self.持ち主.外さずに残す("ゲームの値の後始末が panic した");
                let 本文 = panicの後始末::to本文の文字列(中身.as_ref());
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
