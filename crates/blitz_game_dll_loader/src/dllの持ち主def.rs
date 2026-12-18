//! @explain Library の最後の持ち主が取り外す。後始末が失敗した DLL は共有の参照を漏らして残す。

use crate::dllに属する値def::DLLに属する値;
use crate::ゲームのdllの操作kind::ゲームのDLLの操作Kind;
use crate::照合済みのゲームdll::照合済みのゲームDLL;
use crate::{dllの操作, ゲームのDLLの操作Error};
use blitz_world_execution::ホストが使う名前::ゲームのDLLの入口の関数;
use libloading::Library;
use std::mem;
use std::sync::{Arc, OnceLock};

static 外せない理由: OnceLock<String> = OnceLock::new();

pub(crate) struct DLLの持ち主 {
    ライブラリ: Option<Library>,
}

impl DLLの持ち主 {
    pub(crate) fn check読み込めること() -> Result<(), ゲームのDLLの操作Error> {
        match 外せない理由.get() {
            Some(理由) => Err(ゲームのDLLの操作Error::外せないDLLがある { 理由: 理由.clone() }),
            None => Ok(()),
        }
    }

    pub(crate) fn 外せないdllがあるか() -> bool {
        外せない理由.get().is_some()
    }

    pub(crate) fn try_from照合済み(照合済み: 照合済みのゲームDLL) -> Result<Arc<Self>, ゲームのDLLの操作Error> {
        Self::check読み込めること()?;
        let ライブラリ = dllの操作::try_readライブラリ(&照合済み).map_err(|理由| ゲームのDLLの操作Error::ライブラリ {
            操作: ゲームのDLLの操作Kind::読み込み,
            理由: 理由.to_string(),
        })?;
        // @contract 照合済みの手は Library::new が返った後に離す。以後の寿命は持ち主が保つ。
        Ok(Arc::new(Self { ライブラリ: Some(ライブラリ) }))
    }

    pub(crate) fn try_入口の関数(self: &Arc<Self>) -> Result<DLLに属する値<ゲームのDLLの入口の関数>, ゲームのDLLの操作Error> {
        dllの操作::try_read入口の関数(Arc::clone(self)).map_err(|理由| ゲームのDLLの操作Error::ライブラリ {
            操作: ゲームのDLLの操作Kind::入口の検索,
            理由: 理由.to_string(),
        })
    }

    pub(crate) fn ライブラリ(&self) -> &Library {
        let Some(ライブラリ) = &self.ライブラリ else {
            panic!("生きている DLL の持ち主が Library を持たない")
        };
        ライブラリ
    }

    pub(crate) fn 外さずに残す(self: &Arc<Self>, 理由: &str) {
        let _ = 外せない理由.set(理由.to_owned());
        mem::forget(Arc::clone(self));
    }

    pub(crate) fn try_外す(self: Arc<Self>) -> Result<(), ゲームのDLLの操作Error> {
        if let Ok(mut 最後の持ち主) = Arc::try_unwrap(self) {
            最後の持ち主.try_ライブラリを外す()?;
        }
        Self::check読み込めること()
    }

    fn try_ライブラリを外す(&mut self) -> Result<(), ゲームのDLLの操作Error> {
        if let Some(ライブラリ) = self.ライブラリ.take() {
            ライブラリ.close().map_err(|理由| {
                let 理由 = 理由.to_string();
                let _ = 外せない理由.set(理由.clone());
                ゲームのDLLの操作Error::ライブラリ {
                    操作: ゲームのDLLの操作Kind::取り外し, 理由
                }
            })?;
        }
        Ok(())
    }
}

impl Drop for DLLの持ち主 {
    fn drop(&mut self) {
        // @explain Drop では返せない失敗もプロセスの状態へ残し、次の読み込みと明示的な取り外しで報告する。
        let _ = self.try_ライブラリを外す();
    }
}
